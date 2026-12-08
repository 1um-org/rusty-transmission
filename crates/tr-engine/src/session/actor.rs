#![forbid(unsafe_code)]

//! Own the session state on a single reactor task.

use tokio::time::{Instant, sleep_until};

use crate::stats::{proc::sample_proc_self, telemetry::Telemetry};
use crate::torrent::state::TorrentEntry;
use crate::{disk::lock::ConfigLock, error::EngineError, log::LogRing};

use super::{EngineEvent, EngineInbox, settings};

#[path = "actor_boot.rs"]
mod actor_boot;
#[path = "actor_commands.rs"]
mod actor_commands;
#[path = "actor_dial.rs"]
mod actor_dial;
#[path = "actor_discovery.rs"]
mod actor_discovery;
#[path = "actor_fetch.rs"]
mod actor_fetch;
#[path = "actor_layout.rs"]
mod actor_layout;
#[path = "actor_local.rs"]
mod actor_local;
#[path = "actor_metadata.rs"]
mod actor_metadata;
#[path = "actor_mutation.rs"]
mod actor_mutation;
#[path = "actor_network.rs"]
mod actor_network;
#[path = "actor_peer.rs"]
mod actor_peer;
#[path = "actor_persist.rs"]
mod actor_persist;
#[path = "actor_rebind.rs"]
mod actor_rebind;
#[path = "actor_reload.rs"]
mod actor_reload;
#[path = "actor_settings.rs"]
mod actor_settings;
#[path = "actor_stop_announce.rs"]
mod actor_stop_announce;
#[path = "actor_telemetry.rs"]
mod actor_telemetry;
#[path = "actor_transfer.rs"]
mod actor_transfer;
#[path = "actor_verify.rs"]
mod actor_verify;
#[path = "actor_view.rs"]
mod actor_view;
#[path = "actor_wire.rs"]
mod actor_wire;
#[path = "actor_work.rs"]
mod actor_work;

pub(super) use super::timers::{accepts_wire, survive};
pub(in crate::session) use actor_boot::{close_actor, spawn_actor};
use actor_commands::{WORK_CAPACITY, busy};
pub(in crate::session) use actor_discovery::effective_trackers;
use actor_network::Network;
use actor_reload::{ReloadPin, RemovedLog};
use actor_work::{Completion, Work};

pub(super) struct SessionActor {
    inbox: EngineInbox,
    log: LogRing,
    lock: ConfigLock,
    network: Network,
    work: Work,
    reload_pin: ReloadPin,
    revision: u64,
    removed: RemovedLog,
    session_id: String,
    pub(super) telemetry: Telemetry,
    tel_aux: actor_telemetry::TelemetryAux,
}

impl SessionActor {
    fn new(mut inbox: EngineInbox, log: LogRing, lock: ConfigLock) -> Result<Self, EngineError> {
        let mut work = Work::new();
        work.free_space = actor_work::download_free_space(&inbox.config);
        let reload_pin = ReloadPin::from_boot(&inbox.config)?;
        let Some(dns) = work.dns.as_mut() else {
            return Err(busy("DNS/process pool is unavailable"));
        };
        let network = Network::start(
            &inbox.config,
            &inbox.state,
            &inbox.seams,
            dns,
            reload_pin.live_rpc_port(),
        )?;
        let mut telemetry = Telemetry::default();
        let now = u64::try_from(inbox.seams.clock.now_unix()).unwrap_or(0);
        telemetry.record_proc_sample(sample_proc_self(), now);
        let session_id = format!("{:016x}", inbox.seams.rng.next_u64()?);
        Ok(Self {
            inbox,
            log,
            lock,
            network,
            work,
            reload_pin,
            revision: 0,
            removed: RemovedLog::default(),
            session_id,
            telemetry,
            tel_aux: actor_telemetry::TelemetryAux::default(),
        })
    }

    fn next_deadline(&self) -> Instant {
        let t = self.network.timers.deadline();
        self.work.disk_flush.map_or(t, |d| d.min(t))
    }

    async fn run(mut self) -> Self {
        let mut armed = self.next_deadline();
        let timer = sleep_until(armed);
        tokio::pin!(timer);
        loop {
            if (self.network.utp.connection_count() != 0 || self.network.timers.has_utp())
                && let Err(error) = self
                    .network
                    .timers
                    .sync_utp(Instant::now(), &mut self.network.utp)
            {
                self.inbox.failure.send_replace(Some(error.to_string()));
                break;
            }
            let target = self.next_deadline();
            if target != armed {
                armed = target;
                timer.as_mut().reset(armed);
            }
            let result = tokio::select! {
                biased;
                _ = &mut self.inbox.close => break,
                () = &mut timer => {
                    self.note_tick_lag(armed);
                    let res = self.on_timer();
                    if res.is_ok() {
                        self.maybe_retry_rebind().await;
                    }
                    res
                }
                command = self.inbox.commands.recv() => {
                    let Some(command) = command else { break; };
                    self.on_command(command).await;
                    Ok(())
                }
                Some(event) = self.work.completed.recv() => {
                    self.work.pending = self.work.pending.saturating_sub(1);
                    self.on_completion(event).await;
                    self.work.disk.pump();
                    self.pump_uploads();
                    Ok(())
                }
                _ = self.work.disk.wait_next(), if self.work.disk.has_active() => {
                    self.pump_uploads();
                    Ok(())
                }
                Some(event) = self.network.peers.recv() => survive("peer batch", self.on_peer_batch(event)),
                Some(packet) = self.network.udp.packets.recv() => survive("udp", self.on_udp(packet)),
                Some(command) = self.network.utp_commands.recv() => {
                    survive("utp command", self.on_utp_command(command))
                }
                Some(result) = self.network.handshakes.join_next() => {
                    survive("handshake", self.on_handshake(result))
                }
                Some(peer) = self.network.tcp.recv() => survive("tcp", self.on_tcp(peer)),
                Some(event) = self.network.dht.recv() => survive("dht", self.on_dht(event)),
            };
            if let Err(error) = result {
                self.inbox.failure.send_replace(Some(error.to_string()));
                break;
            }
        }
        self.inbox.commands.close();
        self
    }

    async fn on_completion(&mut self, event: Completion) {
        match event {
            Completion::Settings(done) => self.finish_settings(*done).await,
            Completion::Dial(done) => self.finish_dial(*done),
            Completion::Metadata(done) => self.finish_metadata(*done),
            Completion::WireDisk(done) => self.finish_wire_disk(*done),
            Completion::Local(done) => self.finish_local(*done),
            Completion::AddRequest(reply, result) => self.dispatch_add(reply, result),
            Completion::TorrentDisk(done) => self.finish_torrent_disk(*done),
            Completion::Add(hash, reply, result) => self.finish_add(hash, reply, result),
            Completion::Blocklist(reply, result) => self.finish_blocklist(reply, result),
            Completion::Http(done) => self.finish_http(*done),
            Completion::Move(tickets, reply, res) => self.finish_relocation(tickets, reply, res),
            Completion::Save(done) => {
                self.finish_save(done);
                self.drain_deferred_removes();
                self.drain_deferred_reload().await;
            }
            Completion::TorrentSync(report) => self.finish_torrent_sync(report),
            Completion::DuplicateSync(done) => self.finish_duplicate_sync(*done),
            Completion::Space(reply, result) => drop(reply.send(result)),
            Completion::Upload(done) => self.finish_upload_batch(*done),
            Completion::Verify(done) if !self.work.closing => self.finish_verify(done),
            Completion::ResolvedTracker(d) if !self.work.closing => self.start_udp_tracker(*d),
            Completion::Verify(done) => {
                self.tel().verify_cancelled += 1;
                self.work.cancel_verify(done.id);
            }
            Completion::ResolvedTracker(_) => {}
            Completion::VerifiedPaths(done) => self.finish_verified_paths(*done),
            Completion::FreeSpaceRefresh(bytes) => self.work.free_space = bytes,
            Completion::Layout(id, epoch, result) => self.finish_layout(id, epoch, result),
            Completion::Hook(out) => self.record_hook_outcome(out),
        }
    }

    fn on_timer(&mut self) -> Result<(), EngineError> {
        let now = Instant::now();
        if self.work.disk_flush.is_some_and(|d| d <= now) {
            self.work.disk_flush = None;
            self.flush_wire_disk_if_needed(true);
        }
        if self.network.timers.deadline() > now {
            return Ok(());
        }
        self.track_throttle();
        let pulse = self.network.timers.advance(now, &mut self.network.utp)?;
        survive("utp events", self.on_utp_events(pulse.utp_events))?;
        self.work.disk.pump();
        self.pump_layouts();
        if let Some(dns) = &mut self.work.dns {
            dns.pump();
        }
        while self.work.tasks.try_join_next().is_some() {}
        while self.work.portmap_unmaps.try_join_next().is_some() {}
        self.pump_uploads();
        self.network.reap();
        self.retry_completed_metadata();
        if pulse.maintenance {
            self.maintenance(now)?;
        }
        if pulse.peer_tick {
            super::timers::apply_alt_speed_schedule(&mut self.inbox);
            self.tick_peers_now();
            self.drain_subsystems();
        }
        if pulse.rechoke {
            self.rechoke();
        }
        if pulse.peer_info {
            let now_unix = self.inbox.seams.clock.now_unix();
            self.removed
                .prune(now_unix.saturating_sub(crate::view::RECENTLY_ACTIVE_SECONDS));
            self.work.refresh_free_space(&self.inbox.config);
            self.work.prune_idle(&mut self.inbox.state.open_files);
            self.sample_proc();
            self.announce_dht();
            self.touch_view();
        }
        if pulse.save
            && let Err(e) = self.save_state(&mut None)
        {
            log::warn!("Periodic session save failed: {e}");
        }
        Ok(())
    }

    fn accepts_handshake(&self, entry: &TorrentEntry) -> bool {
        accepts_wire(entry) && !self.inbox.restored.contains(&entry.torrent.id)
    }

    fn touch_view(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    fn publish(&mut self, event: EngineEvent) {
        let now = self.inbox.seams.clock.now_unix();
        self.removed
            .prune(now.saturating_sub(crate::view::RECENTLY_ACTIVE_SECONDS));
        if let EngineEvent::TorrentRemoved(id) = event {
            self.removed.push(id, now);
            let tid = crate::torrent::TorrentId(id.into());
            self.network.layout_queue.remove(tid);
            self.network.local.layout_pending.remove(&tid);
            for peer in self.network.manager.remove_torrent(tid) {
                self.disconnect(peer);
            }
        }
        if !matches!(event, EngineEvent::TorrentChanged(_)) {
            self.touch_view();
        }
        let _ = self.inbox.events.send(event);
    }
}

pub(super) use super::listeners::{apply_utp_command, close_conn};
