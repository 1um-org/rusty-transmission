//! Canonical command dispatch and session projections.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

use crate::discovery::tracker_http::AnnounceRequest;
use tr_codec::CodecError;
use tr_codec::json::Value;
use tr_codec::wire::tracker_dht::UdpAnnounceReq;

use super::actor_reload::BlocklistReply;
use super::actor_verify::layout_spec;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::EngineCommand;
use crate::session::Reply;
use crate::session::cmd_torrent::{AddRequest, read_metainfo_path};
use crate::session::on_io::{ReadyLayout, resolve_layout};
use crate::torrent::TorrentId;
use crate::view::session_view::group_get;

use super::{Completion, SessionActor};

impl SessionActor {
    pub(super) fn on_command(&mut self, command: EngineCommand) {
        match command {
            EngineCommand::LoadTorrents(paused, reply) => {
                respond(reply, self.activate_restored(paused))
            }
            EngineCommand::TorrentAdd(args, reply) => self.add(args, reply),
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
                self.with_torrents(reply, |ctx| ctx.action(&ids, action))
            }
            EngineCommand::TorrentRemove(args, reply) => {
                self.torrent_disk(reply, |ctx| ctx.prepare_remove(&args))
            }
            EngineCommand::TorrentSetLocation(args, reply) => self.set_location(args, reply),
            EngineCommand::TorrentRenamePath(args, reply) => {
                self.torrent_disk(reply, |ctx| ctx.prepare_rename(&args))
            }
            EngineCommand::SessionGet(fields, reply) => {
                let _ = reply.send(Ok(self.session_view().session_get(fields.as_deref())));
            }
            EngineCommand::SessionSet(args, reply) => self.prepare_settings(args, reply),
            EngineCommand::SessionStats(reply) => respond(reply, Ok(self.session_stats())),
            EngineCommand::GroupGet(names, reply) => {
                let groups = self
                    .inbox
                    .state
                    .bandwidth
                    .groups()
                    .iter()
                    .map(|group| (group.name().to_owned(), group.settings()))
                    .collect::<BTreeMap<_, _>>();
                let _ = reply.send(Ok(group_get(&groups, names.as_deref())));
            }
            EngineCommand::GroupSet(args, reply) => respond(reply, self.group_set(&args)),
            EngineCommand::BlocklistUpdate(reply) => self.update_blocklist(reply),
            EngineCommand::PortTest(args, reply) => self.port_test(args, reply),
            EngineCommand::FreeSpace(path, reply) => self.query_space(path, reply),
            EngineCommand::Reload(new, reply) => self.reload(new, reply),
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
            EngineCommand::DrainLog(reply) => respond(reply, Ok(self.log.drain())),
        }
    }
}

pub(super) fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

pub(super) fn invalid(reason: &str) -> EngineError {
    CodecError::Invalid(reason.into()).into()
}

impl SessionActor {
    pub(super) fn add_from_path(
        &mut self,
        request: AddRequest,
        path: PathBuf,
        reply: Reply<tr_codec::json::Value>,
    ) {
        if let Err(error) = self.work.reserve() {
            let _ = reply.send(Err(error));
            return;
        }
        let config = self.inbox.config.clone();
        if let Err(error) = self.work.disk(
            DiskJobKind::Read,
            move || read_metainfo_path(&config, &path),
            |result| {
                Completion::Metainfo(
                    Box::new(request),
                    reply,
                    result.and_then(std::convert::identity),
                )
            },
        ) {
            log::warn!("Reading metainfo could not start: {error}");
        }
    }
}

impl SessionActor {
    pub(super) fn replace_blocklist(
        &mut self,
        bytes: Vec<u8>,
        reply: Reply<tr_codec::json::Value>,
    ) {
        if self.work.reloading_blocklist {
            return respond(reply, Err(busy("blocklist reload is pending")));
        }
        let state = &self.inbox.state;
        let prepared = self
            .work
            .reserve()
            .and_then(|()| state.dirs.blocklists.try_clone());
        let dir = match prepared {
            Ok(dir) => dir,
            Err(error) => {
                let _ = reply.send(Err(error));
                return;
            }
        };
        let enabled = state.blocklist.is_enabled();
        let submitted = self.work.disk(
            DiskJobKind::DurableWrite,
            move || {
                let mut blocklist = crate::discovery::blocklist::Blocklist::new(enabled);
                crate::session::mediators::reload_blocklist(&mut blocklist, &bytes)?;
                crate::disk::lock::write_state_atomic(
                    &dir,
                    "blocklist.bin",
                    &blocklist.encode_v3(),
                    false,
                )?;
                Ok(blocklist)
            },
            |result| {
                Completion::Blocklist(
                    BlocklistReply::Update(reply),
                    result.and_then(std::convert::identity),
                )
            },
        );
        if submitted.is_ok() {
            self.work.blocklist_updates += 1;
        }
    }
}

impl SessionActor {
    pub(super) fn query_space(&mut self, path: PathBuf, reply: Reply<Value>) {
        if let Err(error) = self.work.reserve() {
            let _ = reply.send(Err(error));
            return;
        }
        let cfg = self.inbox.config.clone();
        let _ = self.work.disk(
            DiskJobKind::Read,
            move || crate::session::cmd_torrent::free_space(&cfg, &path),
            move |result| Completion::Space(reply, result.and_then(std::convert::identity)),
        );
    }
}

impl SessionActor {
    pub(super) fn prepare_layout(&mut self, id: TorrentId) {
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        self.network
            .manager
            .register_torrent(id, entry.resume.max_peers.map(usize::from));
        self.network.manager.set_torrent_state(
            id,
            self.accepts_handshake(entry),
            crate::torrent::state::is_complete(&entry.torrent),
        );
        let Ok(spec) = layout_spec(entry) else {
            return;
        };
        let profile = self.inbox.config.profile;
        let epoch = self.network.local.reserve_layout(id);
        self.network.layouts.remove(&id);
        let _ = self.work.disk(
            DiskJobKind::Read,
            move || resolve_layout(spec, profile),
            move |result| {
                super::Completion::Layout(id, epoch, result.and_then(std::convert::identity))
            },
        );
    }
}

pub(super) fn respond<T>(reply: Reply<T>, result: Result<T, EngineError>) {
    let _ = reply.send(result);
}

pub(super) const WORK_CAPACITY: usize = 256;

pub(super) fn busy(error: impl std::fmt::Display) -> EngineError {
    io::Error::new(io::ErrorKind::WouldBlock, error.to_string()).into()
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
    pub(super) fn finish_layout(
        &mut self,
        id: crate::torrent::TorrentId,
        epoch: u64,
        result: Result<ReadyLayout, EngineError>,
    ) {
        let pending = &mut self.network.local.layout_pending;
        let torrents = &self.inbox.state.torrents.torrents;
        if pending.get(&id) == Some(&epoch) {
            pending.remove(&id);
            let active = torrents.get(&id).is_some_and(|e| {
                !matches!(e.torrent.state, crate::torrent::TorrentState::Relocating(_))
            });
            if active
                && !self.work.torrent_jobs.contains(&id)
                && let Ok(layout) = result
            {
                self.network.layouts.insert(id, layout);
                let (opts, now) = (self.wire_options(), self.now_utp());
                for p in self.network.book.torrent_peers(id).to_vec() {
                    self.refill_peer(p, id, opts, now);
                }
            }
        }
    }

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
