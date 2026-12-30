#![forbid(unsafe_code)]

//! Own the session state on a single reactor task.

use super::{EngineEvent, EngineInbox, settings};
use crate::stats::{proc::sample_proc_self, telemetry::HandlerKind, telemetry::Telemetry};
use crate::{disk::lock::ConfigLock, error::EngineError, log::LogRing};
use tokio::time::{Instant, sleep_until};

#[path = "actor_boot.rs"]
mod actor_boot;
#[path = "actor_commands.rs"]
mod actor_commands;
#[path = "actor_dial.rs"]
mod actor_dial;
#[path = "actor_discovery.rs"]
mod actor_discovery;
#[path = "actor_disk_queue.rs"]
mod actor_disk_queue;
#[cfg(test)]
#[path = "actor_disk_queue_tests.rs"]
mod actor_disk_queue_tests;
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
#[path = "actor_publish.rs"]
mod actor_publish;
#[path = "actor_rebind.rs"]
mod actor_rebind;
#[path = "actor_reload.rs"]
mod actor_reload;
#[cfg(test)]
#[path = "actor_remove_fence_tests.rs"]
mod actor_remove_fence_tests;
#[cfg(test)]
#[path = "actor_remove_tests.rs"]
mod actor_remove_tests;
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

pub(super) use super::timers::{accepts_wire, poll_timed, survive};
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
    identity: actor_view::actor_identity::PeerIdentity,
    work: Work,
    reload_pin: ReloadPin,
    removed: RemovedLog,
    peer_work: actor_wire::PeerWork,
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
            identity: actor_view::actor_identity::PeerIdentity::load(&inbox.state.dirs.config)?,
            inbox,
            log,
            lock,
            network,
            work,
            reload_pin,
            removed: RemovedLog::default(),
            peer_work: actor_wire::PeerWork::default(),
            session_id,
            telemetry,
            tel_aux: actor_telemetry::TelemetryAux::new(now),
        })
    }

    fn next_deadline(&self) -> Instant {
        let t = self.network.timers.deadline();
        self.work.disk_flush.map_or(t, |d| d.min(t))
    }

    async fn run(mut self) -> Self {
        macro_rules! timed {
            ($kind:ident, async $body:expr) => {{
                let started = Instant::now();
                let (res, us) = poll_timed(async { $body }).await;
                self.note_handler(HandlerKind::$kind, started, Some(us));
                res
            }};
            ($kind:ident, $body:expr) => {{
                let started = Instant::now();
                let res = $body;
                self.note_handler(HandlerKind::$kind, started, None);
                res
            }};
        }
        let mut armed = self.next_deadline();
        let timer = sleep_until(armed);
        tokio::pin!(timer);
        loop {
            let net = &mut self.network;
            if (net.utp.connection_count() != 0 || net.timers.has_utp())
                && let Err(error) = net.timers.sync_utp(Instant::now(), &mut net.utp)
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
                () = &mut timer => timed!(Timer, async {
                    self.note_tick_lag(armed);
                    let mut worked = self.on_timer_counted()?;
                    worked |= self.maybe_retry_rebind().await;
                    Ok(worked)
                }),
                command = self.inbox.commands.recv() => {
                    let Some((queued, command)) = command else { break; };
                    timed!(Command, async {
                        self.on_queued_command(queued, command).await;
                        Ok(true)
                    })
                }
                Some(event) = self.work.completed.recv() => timed!(Completion, async {
                    self.work.pending = self.work.pending.saturating_sub(1);
                    self.on_completion(event).await;
                    self.work.disk.pump();
                    self.pump_uploads();
                    Ok(true)
                }),
                _ = self.work.disk.wait_next(), if self.work.disk.has_active() => timed!(DiskWait, {
                    self.pump_uploads();
                    Ok(true)
                }),
                Some(ev) = self.network.peers.recv() => timed!(Peer, survive_worked("peer batch", self.on_peer_batch_counted(ev))),
                Some(pkt) = self.network.udp.packets.recv() => timed!(Udp, survive_worked("udp", self.on_udp_counted(pkt))),
                Some(cmd) = self.network.utp_commands.recv() => timed!(UtpCommand, survive_worked("utp command", self.on_utp_command(cmd).map(|()| true))),
                Some(res) = self.network.handshakes.join_next() => timed!(Handshake, survive_worked("handshake", self.on_handshake(res).map(|()| true))),
                Some(peer) = self.network.tcp.recv() => timed!(Tcp, survive_worked("tcp", self.on_tcp(peer).map(|()| true))),
                Some(ev) = self.network.dht.recv() => timed!(Dht, survive_worked("dht", self.on_dht_counted(ev))),
            };
            match result {
                Err(error) => {
                    self.inbox.failure.send_replace(Some(error.to_string()));
                    break;
                }
                Ok(worked) => {
                    let t = self.tel();
                    t.reactor_wakeups = t.reactor_wakeups.saturating_add(1);
                    if !worked {
                        t.reactor_empty_wakeups = t.reactor_empty_wakeups.saturating_add(1);
                    }
                }
            }
        }
        self.inbox.commands.close();
        self
    }

    async fn on_completion(&mut self, event: Completion) {
        match event {
            #[cfg(test)]
            Completion::TestHandler(run) => run.await,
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
            Completion::Move(done) => self.finish_relocation(*done),
            Completion::Save(done) => self.finish_save_then_drain(done).await,
            Completion::TorrentSync(report) => self.finish_torrent_sync(report),
            Completion::DuplicateSync(done) => self.finish_duplicate_sync(*done),
            Completion::Space(reply, result) => drop(reply.send(result)),
            Completion::Upload(done) => self.finish_upload_batch(*done),
            Completion::Verify(done) if !self.work.closing => self.finish_verify(done),
            Completion::ResolvedTracker(d) if !self.work.closing => self.start_udp_tracker(*d),
            Completion::Verify(done) => self.finish_closing_verify(done),
            Completion::ResolvedTracker(_) => {}
            Completion::VerifiedPaths(done) => self.finish_verified_paths(*done),
            Completion::FreeSpaceRefresh(bytes) => self.work.free_space = bytes,
            Completion::Layout(id, epoch, result) => self.finish_layout(id, epoch, result),
            Completion::Hook(out) => self.record_hook_outcome(out),
            Completion::ProcSample(s) => self.finish_proc_sample(s),
        }
        self.drain_mutations_after_completion();
    }

    #[cfg(test)]
    fn on_timer(&mut self) -> Result<(), EngineError> {
        self.on_timer_counted().map(|_| ())
    }

    fn on_timer_counted(&mut self) -> Result<bool, EngineError> {
        let now = Instant::now();
        let mut did_work = false;
        if self.work.disk_flush.is_some_and(|d| d <= now) {
            self.work.disk_flush = None;
            self.flush_wire_disk_if_needed(true);
            did_work = true;
        }
        if self.network.timers.deadline() > now {
            return Ok(did_work);
        }
        did_work = true;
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
            self.expire_deferred_mutations();
            self.drain_subsystems();
        }
        self.resume_followups();
        if pulse.rechoke {
            self.rechoke();
        }
        if pulse.peer_info {
            let now_unix = self.inbox.seams.clock.now_unix();
            self.removed
                .prune(now_unix.saturating_sub(crate::view::RECENTLY_ACTIVE_SECONDS));
            self.work.refresh_free_space(&self.inbox.config);
            self.work.prune_idle(
                &mut self.inbox.state.open_files,
                &mut self.telemetry.process,
            );
            self.schedule_proc_sample(true);
            self.announce_dht();
        }
        match pulse.save.then(|| self.save_state(&mut None)) {
            Some(Err(EngineError::Io(e))) if e.kind() == std::io::ErrorKind::WouldBlock => {
                self.network.timers.save_soon(Instant::now());
            }
            Some(Err(e)) => log::warn!("Periodic session save failed: {e}"),
            _ => {}
        }
        Ok(did_work)
    }
}

fn survive_worked(what: &str, result: Result<bool, EngineError>) -> Result<bool, EngineError> {
    match result {
        Ok(worked) => Ok(worked),
        Err(error) => {
            log::warn!("Dropping failed {what} event: {error}");
            Ok(false)
        }
    }
}

pub(super) use super::listeners::{apply_utp_command, close_conn};
