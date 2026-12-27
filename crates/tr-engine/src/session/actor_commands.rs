//! Canonical command dispatch and session projections.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

use crate::discovery::tracker_http::AnnounceRequest;
use tr_codec::CodecError;
use tr_codec::json::Value;
use tr_codec::wire::tracker_dht::UdpAnnounceReq;

use super::actor_disk_queue::MutationKind::{Remove, RenamePath, SetLocation};
use super::actor_reload::BlocklistReply;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::{EngineCommand, EngineHandleError, Reply, TorrentAction};
use crate::view::session_view::group_get;

use super::{Completion, SessionActor};

#[path = "actor_commands_timing.rs"]
mod timing;

impl SessionActor {
    pub(super) async fn on_command(&mut self, command: EngineCommand) {
        match command {
            EngineCommand::LoadTorrents(paused, reply) => {
                respond(reply, self.activate_restored(paused))
            }
            EngineCommand::TorrentAdd(args, reply) => self.add(args, false, reply),
            EngineCommand::TorrentAddSynced(args, reply) => self.add(args, true, reply),
            EngineCommand::TorrentGet(req, mode, reply) => {
                respond(reply, self.torrent_get(&req, mode))
            }
            EngineCommand::TorrentSet(args, reply) => {
                if [
                    "tracker_add",
                    "tracker_remove",
                    "tracker_replace",
                    "tracker_list",
                ]
                .iter()
                .any(|key| args.get(*key).is_some())
                {
                    self.torrent_disk(reply, |ctx| ctx.prepare_tracker_set(args));
                } else {
                    self.with_torrents(reply, |ctx| ctx.set(&args));
                }
            }
            EngineCommand::TorrentAction(ids, action, reply) => {
                self.with_torrents(reply, |ctx| ctx.action(&ids, action));
                if matches!(
                    action,
                    TorrentAction::Start
                        | TorrentAction::StartNow
                        | TorrentAction::Stop
                        | TorrentAction::Reannounce
                ) {
                    self.flush_due_announces();
                }
            }
            EngineCommand::TorrentRemove(args, reply) => self.submit_mutation(Remove, args, reply),
            EngineCommand::TorrentSetLocation(args, reply) => {
                self.submit_mutation(SetLocation, args, reply)
            }
            EngineCommand::TorrentRenamePath(args, reply) => {
                self.submit_mutation(RenamePath, args, reply)
            }
            EngineCommand::SessionGet(fields, reply) => {
                let _ = reply.send(Ok(self.session_view().session_get(fields.as_deref())));
            }
            EngineCommand::SessionSet(args, reply) => self.prepare_settings(args, reply),
            EngineCommand::SessionStats(reply) => respond(reply, Ok(self.session_stats())),
            EngineCommand::GroupGet(names, reply) => {
                let mut groups = BTreeMap::new();
                for group in self.inbox.state.bandwidth.groups() {
                    groups.insert(group.name().to_owned(), group.settings());
                }
                let _ = reply.send(Ok(group_get(&groups, names.as_deref())));
            }
            EngineCommand::GroupSet(args, reply) => respond(reply, self.group_set(&args)),
            EngineCommand::BlocklistUpdate(reply) => {
                if self.work.reloading_blocklist || self.work.blocklist_updates != 0 {
                    respond(reply, Err(busy("blocklist update is pending")));
                } else {
                    self.update_blocklist(reply);
                }
            }
            EngineCommand::PortTest(args, reply) => self.port_test(args, reply),
            EngineCommand::FreeSpace(path, reply) => self.query_space(path, reply),
            EngineCommand::Reload(new, reply) => self.reload(new, reply).await,
            EngineCommand::Settings(reply) => {
                respond(reply, Ok(self.inbox.config.raw_settings.clone()))
            }
            EngineCommand::SaveState(reply) => {
                let mut reply = Some(reply);
                if let Err(error) = self.save_state(&mut reply)
                    && let Some(reply) = reply
                {
                    let _ = reply.send(Err(error));
                }
            }
            EngineCommand::TelemetryJson(rpc, reply) => {
                let json = self.telemetry_json(&rpc);
                respond(reply, Ok(json))
            }
            EngineCommand::DrainLog(reply) => respond(reply, Ok(self.log.drain())),
            EngineCommand::NotePreviousExit(code, reply) => {
                self.telemetry.process.prev_exit_reason = code;
                respond(reply, Ok(()))
            }
        }
    }
}

pub(super) fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    crate::view::object_from(&mut entries.into_iter())
}

pub(super) fn invalid(reason: &str) -> EngineError {
    CodecError::Invalid(reason.into()).into()
}

impl SessionActor {
    pub(super) fn replace_blocklist(
        &mut self,
        bytes: Vec<u8>,
        reply: Reply<tr_codec::json::Value>,
    ) {
        if self.work.reloading_blocklist {
            self.work.blocklist_updates = self.work.blocklist_updates.saturating_sub(1);
            return respond(reply, Err(busy("blocklist reload is pending")));
        }
        let prepared = self.work.admit().and_then(|()| {
            let handle = self.work.reserve_handle()?;
            let dir = self.inbox.state.dirs.blocklists.try_clone()?;
            Ok((handle, dir))
        });
        let (handle, dir) = match prepared {
            Ok(pair) => pair,
            Err(error) => {
                self.work.blocklist_updates = self.work.blocklist_updates.saturating_sub(1);
                return respond(reply, Err(error));
            }
        };
        let enabled = self.inbox.state.blocklist.is_enabled();
        let rx = match self
            .work
            .disk
            .try_submit(DiskJobKind::DurableWrite, move || {
                let mut blocklist = crate::discovery::blocklist::Blocklist::new(enabled);
                crate::session::mediators::reload_blocklist(&mut blocklist, &bytes)?;
                crate::disk::lock::write_state_atomic(
                    &dir,
                    "blocklist.bin",
                    &blocklist.encode_v3(),
                    false,
                )?;
                Ok(blocklist)
            }) {
            Ok(rx) => rx,
            Err(error) => {
                self.work.blocklist_updates = self.work.blocklist_updates.saturating_sub(1);
                return respond(reply, Err(busy(error)));
            }
        };
        self.work.spawn_reserved(&handle, async move {
            let result = rx
                .await
                .map_err(|e| EngineError::from(io::Error::other(e)))
                .and_then(std::convert::identity);
            Completion::Blocklist(BlocklistReply::Update(reply), result)
        });
        self.work.blocklist_updates = self.work.blocklist_updates.max(1);
    }
}

impl SessionActor {
    pub(super) fn query_space(&mut self, path: PathBuf, reply: Reply<Value>) {
        if let Err(error) = self.work.admit() {
            let _ = reply.send(Err(error));
            return;
        }
        let cfg = self.inbox.config.clone();
        let _ = self.work.disk(
            DiskJobKind::Sample,
            move || crate::session::cmd_torrent::free_space(&cfg, &path),
            move |result| Completion::Space(reply, result.and_then(std::convert::identity)),
        );
    }
}

pub(super) fn respond<T>(reply: Reply<T>, result: Result<T, EngineError>) {
    let _ = reply.send(result);
}

pub(super) const WORK_CAPACITY: usize = 256;

pub(super) fn busy(error: impl std::fmt::Display) -> EngineError {
    log::debug!("Engine busy: {error}");
    io::Error::new(io::ErrorKind::WouldBlock, EngineHandleError::Busy).into()
}

pub(super) fn udp_announce(request: &AnnounceRequest<'_>) -> UdpAnnounceReq {
    UdpAnnounceReq {
        conn_id: 0,
        tid: 0,
        info_hash: request.info_hash,
        peer_id: tr_codec::PeerId(request.peer_id),
        down: request.downloaded,
        left: request.left,
        up: request.uploaded,
        event: request.event,
        ip_v4: 0,
        key: request.key,
        num_want: request.num_want as u32,
        port: request.port,
    }
}

impl SessionActor {
    pub(super) fn finish_ip_route(&mut self, done: super::actor_view::IpRouteDone) {
        if self.network.port != Some(done.port) {
            return;
        }
        self.network.discovery.ip_cache = done.cache;
        for query in done.queries {
            self.http(
                super::actor_fetch::Operation::GlobalIp(done.port, query),
                query.url.into(),
                http::HeaderMap::new(),
                Some(query.family),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_maps_to_engine_handle_error_busy() {
        let error = busy("disk pool is full");
        assert_eq!(
            EngineHandleError::from_engine_error(&error),
            Some(EngineHandleError::Busy)
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn blocklist_single_flight_and_remove_save_guard()
    -> Result<(), Box<dyn std::error::Error>> {
        let clock = crate::seams::ManualClock::new(200_000_000);
        let (mut actor, tmp) =
            crate::session::actor::actor_verify::post::memleak_tests::make_actor(&clock, "cmd")?;
        let is_busy = |res: Result<Value, EngineError>| {
            res.err()
                .and_then(|e| EngineHandleError::from_engine_error(&e))
                == Some(EngineHandleError::Busy)
        };
        actor.work.blocklist_updates = 1;
        let (tx, rx) = tokio::sync::oneshot::channel();
        actor.on_command(EngineCommand::BlocklistUpdate(tx)).await;
        assert!(is_busy(rx.await?));
        actor.work.reloading_blocklist = true;
        let (tx, rx) = tokio::sync::oneshot::channel();
        actor.replace_blocklist(Vec::new(), tx);
        assert_eq!(actor.work.blocklist_updates, 0);
        assert!(is_busy(rx.await?));
        actor.work.reloading_blocklist = false;
        actor.work.blocklist_updates = 1;
        actor.work.pending = WORK_CAPACITY;
        let (tx, rx) = tokio::sync::oneshot::channel();
        actor.replace_blocklist(Vec::new(), tx);
        assert_eq!(actor.work.blocklist_updates, 0);
        assert!(is_busy(rx.await?));
        actor.work.pending = 0;
        let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
        let id = crate::session::actor::actor_remove_tests::add_seeding(&mut actor, downloads)?;
        actor.work.saving = true;
        let (tx, mut rx) = tokio::sync::oneshot::channel();
        let args = crate::session::actor::actor_remove_tests::remove_args(id);
        actor
            .on_command(EngineCommand::TorrentRemove(args, tx))
            .await;
        assert!(rx.try_recv().is_err() && actor.work.torrent_jobs.is_empty());
        assert!(
            actor.work.mutation_fence.contains(&id),
            "remove was not deferred"
        );
        actor.work.saving = false;
        actor.drain_deferred_mutations();
        let done = actor.work.completed.recv().await.ok_or("done")?;
        actor.work.pending = actor.work.pending.saturating_sub(1);
        actor.on_completion(done).await;
        assert!(rx.await?.is_ok());
        Ok(())
    }
}
