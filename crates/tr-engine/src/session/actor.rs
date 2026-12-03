#![forbid(unsafe_code)]

//! Own the session state on a single reactor task.

use std::io;
use std::time::Duration;

use tokio::sync::{broadcast, oneshot, watch};
use tokio::time::{Instant, sleep_until, timeout_at};

use crate::disk::lock::ConfigLock;
use crate::error::EngineError;
use crate::log::LogRing;
use crate::seams::{EngineSeams, load_local_zone};
use crate::spawner::ReactorTasks;
use crate::torrent::TorrentState;
use crate::torrent::state::TorrentEntry;

use super::init::StartupState;
use super::settings;
use super::{
    CloseReport, ENGINE_EVENT_CAPACITY, Engine, EngineConfig, EngineHandle, EngineInbox,
    MAX_CLOSE_TIME,
};

#[path = "actor_commands.rs"]
mod actor_commands;
#[path = "actor_dial.rs"]
mod actor_dial;
#[path = "actor_discovery.rs"]
mod actor_discovery;
#[path = "actor_fetch.rs"]
mod actor_fetch;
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
#[path = "actor_reload.rs"]
mod actor_reload;
#[path = "actor_settings.rs"]
mod actor_settings;
#[path = "actor_transfer.rs"]
mod actor_transfer;
#[path = "actor_verify.rs"]
mod actor_verify;
#[path = "actor_view.rs"]
mod actor_view;
#[path = "actor_wire.rs"]
mod actor_wire;

use actor_commands::{WORK_CAPACITY, busy};
use actor_network::Network;
use actor_persist::{Completion, Work};

pub(super) fn spawn_actor(
    mut config: EngineConfig,
    seams: EngineSeams,
    lock: ConfigLock,
) -> Result<Engine, EngineError> {
    settings::normalize(&mut config.raw_settings)?;
    let mut state = StartupState::load(&config, &seams)?;
    settings::sync_alt_speeds(&mut config, &mut state);
    state.load_torrents(&config, &seams, false)?;
    let restored = state.torrents.torrents.keys().copied().collect();
    let log = LogRing::new(load_local_zone(&seams.env), None);
    let (handle, commands) = EngineHandle::channel();
    let (events, _) = broadcast::channel(ENGINE_EVENT_CAPACITY);
    let ((failure, died), (close, shutdown)) = (watch::channel(None), oneshot::channel());
    let inbox = EngineInbox {
        config,
        state,
        restored,
        seams,
        commands,
        events: events.clone(),
        failure,
        close: shutdown,
    };
    let actor = SessionActor::new(inbox, log.clone(), lock.try_clone()?)?;
    let mut task = ReactorTasks::default();
    task.spawn(actor.run()).map_err(io::Error::other)?;
    Ok(Engine {
        handle,
        log,
        events,
        died,
        close,
        task,
        lock,
    })
}

pub(super) async fn close_actor(
    mut engine: Engine,
    duration: Duration,
) -> (CloseReport, ConfigLock) {
    let start = Instant::now();
    let deadline = start + duration.min(MAX_CLOSE_TIME);
    let _ = engine.close.send(deadline);
    let mut report = match timeout_at(deadline, engine.task.join_next()).await {
        Ok(Some(Ok(actor))) => actor.shutdown(&engine.lock, deadline).await,
        Ok(Some(Err(error))) => {
            log::warn!("Session reactor stopped before shutdown: {error}");
            CloseReport::default()
        }
        Ok(None) => CloseReport::default(),
        Err(_) => {
            engine.task.shutdown().await;
            CloseReport {
                timed_out: true,
                ..CloseReport::default()
            }
        }
    };
    report.elapsed = start.elapsed();
    (report, engine.lock)
}

pub(super) fn accepts_wire(entry: &TorrentEntry) -> bool {
    entry.torrent.state == TorrentState::Running && !entry.flags.is_deleting
}

pub(super) struct SessionActor {
    inbox: EngineInbox,
    log: LogRing,
    lock: ConfigLock,
    network: Network,
    work: Work,
    revision: u64,
    removed: Vec<(u32, i64)>,
    session_id: String,
}

impl SessionActor {
    fn new(mut inbox: EngineInbox, log: LogRing, lock: ConfigLock) -> Result<Self, EngineError> {
        let mut work = Work::new();
        let dns = work
            .dns
            .as_mut()
            .ok_or_else(|| busy("DNS/process pool is unavailable"))?;
        let network = Network::start(&inbox.config, &inbox.state, &inbox.seams, dns)?;
        let session_id = format!("{:016x}", inbox.seams.rng.next_u64()?);
        Ok(Self {
            inbox,
            log,
            lock,
            network,
            work,
            revision: 0,
            removed: Vec::new(),
            session_id,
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
            let target = self.next_deadline();
            if target != armed {
                armed = target;
                timer.as_mut().reset(armed);
            }
            let result = tokio::select! {
                biased;
                _ = &mut self.inbox.close => break,
                command = self.inbox.commands.recv() => {
                    let Some(command) = command else { break; };
                    self.on_command(command);
                    Ok(())
                }
                Some(event) = self.work.completed.recv() => {
                    self.work.pending = self.work.pending.saturating_sub(1);
                    self.on_completion(event);
                    self.pump_uploads();
                    Ok(())
                }
                () = &mut timer => self.on_timer(),
                Some(event) = self.network.peers.recv() => self.on_peer_batch(event),
                Some(packet) = self.network.udp.packets.recv() => self.on_udp(packet),
                Some(command) = self.network.utp_commands.recv() => self.on_utp_command(command),
                Some(result) = self.network.handshakes.join_next() => self.on_handshake(result),
                Some(peer) = self.network.tcp.recv() => self.on_tcp(peer),
                Some(event) = self.network.dht.recv() => self.on_dht(event),
            };
            if let Err(error) = result {
                self.inbox.failure.send_replace(Some(error.to_string()));
                break;
            }
        }
        self.inbox.commands.close();
        self
    }

    fn on_completion(&mut self, event: Completion) {
        match event {
            Completion::Settings(done) => self.finish_settings(*done),
            Completion::Dial(done) => self.finish_dial(*done),
            Completion::Metadata(done) => self.finish_metadata(*done),
            Completion::WireDisk(done) => self.finish_wire_disk(*done),
            Completion::Local(done) => self.finish_local(*done),
            Completion::AddRequest(reply, result) => self.dispatch_add(reply, result),
            Completion::TorrentDisk(done) => self.finish_torrent_disk(*done),
            Completion::Add(hash, reply, result) => self.finish_add(hash, reply, result),
            Completion::Blocklist(reply, result) => self.finish_blocklist(reply, result),
            Completion::Http(done) => self.finish_http(*done),
            Completion::Metainfo(req, rep, bytes) => self.complete_add(*req, rep, Some(bytes)),
            Completion::Move(tickets, reply, res) => self.finish_relocation(tickets, reply, res),
            Completion::Save(done) => self.finish_save(done),
            Completion::Space(reply, result) => drop(reply.send(result)),
            Completion::Upload(peer, request, result) => self.finish_upload(peer, request, result),
            Completion::Verify(done) if !self.work.closing => self.finish_verify(done),
            Completion::ResolvedTracker(done) if !self.work.closing => {
                self.start_udp_tracker(*done)
            }
            Completion::Verify(_) | Completion::ResolvedTracker(_) => {}
            Completion::Layout(id, epoch, result) => self.finish_layout(id, epoch, result),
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
        let pulse = self.network.timers.advance(now, &mut self.network.utp)?;
        self.on_utp_events(pulse.utp_events)?;
        self.work.disk.pump();
        if let Some(dns) = &mut self.work.dns {
            dns.pump();
        }
        while self.work.tasks.try_join_next().is_some() {}
        self.pump_http();
        self.pump_uploads();
        self.network.reap();
        if pulse.maintenance {
            self.maintenance(now)?;
        }
        if pulse.rechoke {
            self.rechoke();
        }
        if pulse.peer_info {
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

    fn publish(&mut self, event: super::EngineEvent) {
        let now = self.inbox.seams.clock.now_unix();
        self.removed
            .retain(|&(_, at)| now.saturating_sub(at) < crate::view::RECENTLY_ACTIVE_SECONDS);
        if let super::EngineEvent::TorrentRemoved(id) = event {
            self.removed.push((id, now));
            let tid = crate::torrent::TorrentId(id.into());
            for peer in self.network.manager.remove_torrent(tid) {
                self.disconnect(peer);
            }
        }
        if !matches!(event, super::EngineEvent::TorrentChanged(_)) {
            self.touch_view();
        }
        let _ = self.inbox.events.send(event);
    }
}

pub(super) use super::listeners::{apply_utp_command, close_conn};
