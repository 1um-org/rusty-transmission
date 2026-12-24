#![forbid(unsafe_code)]

//! Apply reload settings and read local blocklists through the disk pool.

use std::io;
use tr_codec::json::Value;

use crate::bandwidth::GroupUpdate;
use crate::discovery::blocklist::Blocklist;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::net::bind::BindAddresses;
use crate::net::ip_cache::{IpCache, IpQuery};
use crate::session::init::load_blocklist;
use crate::session::on_io::on_piece_failed;
use crate::session::on_peer::PeerControl;
use crate::session::scripts::CheckedPiece;
use crate::session::timers::PieceSource;
use crate::session::{EngineConfig, EngineEvent, Reply, settings};
use crate::torrent::TorrentState;
use crate::torrent::verify::apply_piece_result;

use super::actor_commands::{invalid, object, respond};
use super::actor_local::LocalCompletion;
use super::actor_peer::torrent_changed;
use super::{Completion, SessionActor, busy};

#[path = "actor_reload_pin.rs"]
mod actor_reload_pin;
pub(super) use actor_reload_pin::{DialDone, DialState, ReloadPin, RemovedLog};
#[path = "actor_restore.rs"]
mod actor_restore;
pub(super) use actor_restore::prepare_done_hook;

pub(super) enum BlocklistReply {
    Update(Reply<Value>),
    Reload(Reply<()>, bool),
}

impl SessionActor {
    pub(super) async fn reload(&mut self, mut config: EngineConfig, reply: Reply<()>) {
        let prior = &self.inbox.config;
        let err = Err(EngineError::PrivacyBlocked(
            "startup configuration differs".into(),
        ));
        if config.config_dir != prior.config_dir
            || config.profile != prior.profile
            || config.roots.roots() != prior.roots.roots()
            || !self.reload_pin.matches_boot(&config)
        {
            return respond(reply, err);
        }
        if let Err(error) = settings::normalize(&mut config.raw_settings) {
            return respond(reply, Err(error));
        }
        if self.work.saving {
            if let Some((_, old)) = self.reload_pin.defer(config, reply) {
                respond(old, Err(busy("superseded by newer reload")));
            }
            return;
        }
        if self.work.reloading_blocklist || self.work.blocklist_updates != 0 {
            return respond(reply, Err(busy("blocklist work is pending")));
        }
        let cloned = self
            .work
            .reserve()
            .and_then(|()| self.inbox.state.dirs.blocklists.try_clone());
        let dir = match cloned {
            Ok(dir) => dir,
            Err(error) => return respond(reply, Err(error)),
        };
        let defer_enable = !self.inbox.state.blocklist.is_enabled()
            && settings::flag(&config.raw_settings, "blocklist_enabled", false);
        let mut apply_raw = config.raw_settings.clone();
        if defer_enable && let Some(obj) = apply_raw.as_object_mut() {
            match prior.raw_settings.get("blocklist_enabled").cloned() {
                Some(v) => drop(obj.insert("blocklist_enabled".into(), v)),
                None => drop(obj.remove("blocklist_enabled")),
            }
        }
        let change = settings::SettingsChange {
            rebind: self.network.port.is_none()
                || [
                    "peer_port",
                    "bind_address_ipv4",
                    "bind_address_ipv6",
                    "proxy_url",
                ]
                .into_iter()
                .any(|k| config.raw_settings.get(k) != prior.raw_settings.get(k)),
            network_flags_changed: settings::has_network_changes(
                &prior.raw_settings,
                &config.raw_settings,
            ),
            raw: apply_raw,
        };
        // Submit first so a busy pool rejects the reload before any state mutates.
        let load_config = config.clone();
        let disk_res = self.work.disk.try_submit(DiskJobKind::Read, move || {
            load_blocklist(&dir, &load_config)
        });
        let work = match disk_res {
            Ok(work) => work,
            Err(error) => return respond(reply, Err(busy(error))),
        };
        self.work.pending += 1;
        if let Err(error) = self.apply_settings(change).await {
            self.work.pending = self.work.pending.saturating_sub(1);
            return respond(reply, Err(error));
        }
        self.work.pending = self.work.pending.saturating_sub(1);
        let fut = async move {
            let res = work
                .await
                .map_err(|e| EngineError::from(io::Error::other(e)))
                .and_then(std::convert::identity);
            Completion::Blocklist(BlocklistReply::Reload(reply, defer_enable), res)
        };
        if let Err(error) = self.work.spawn(fut) {
            log::warn!("Blocklist reload could not start: {error}");
        } else {
            self.work.reloading_blocklist = true;
        }
    }

    pub(super) fn finish_blocklist(
        &mut self,
        reply: BlocklistReply,
        result: Result<Blocklist, EngineError>,
    ) {
        let enable_after = match &reply {
            BlocklistReply::Update(_) => {
                self.work.blocklist_updates = self.work.blocklist_updates.saturating_sub(1);
                false
            }
            BlocklistReply::Reload(_, enable) => {
                self.work.reloading_blocklist = false;
                *enable
            }
        };
        let result = result.map(|mut blocklist| {
            blocklist.inherit_counters(&mut self.inbox.state.blocklist);
            blocklist.note_reload(true);
            let enabled = enable_after || self.inbox.state.blocklist.is_enabled();
            blocklist.set_enabled(enabled);
            if enable_after && let Some(obj) = self.inbox.config.raw_settings.as_object_mut() {
                obj.insert("blocklist_enabled".into(), Value::Bool(true));
                self.inbox.state.settings_dirty = true;
            }
            let blocked = self.network.manager.prune_blocked(&blocklist);
            for peer in blocked {
                self.disconnect_with(peer, crate::stats::telemetry::DisconnectReason::Banned);
            }
            let count = blocklist.ranges().len();
            self.inbox.state.blocklist = blocklist;
            self.publish(EngineEvent::SessionChanged);
            count
        });
        if result.is_err() {
            self.inbox.state.blocklist.note_reload(false);
        }
        match reply {
            BlocklistReply::Update(reply) => respond(
                reply,
                result.map(|count| object([("blocklist_size", count.into())])),
            ),
            BlocklistReply::Reload(reply, _) => respond(reply, result.map(|_| ())),
        }
    }

    pub(super) fn group_set(&mut self, args: &Value) -> Result<Value, EngineError> {
        let name = args.get("name").and_then(Value::as_str).unwrap_or_default();
        let b = |k| args.get(k).and_then(Value::as_bool);
        let i = |k| args.get(k).and_then(Value::as_i64);
        let update = GroupUpdate {
            download_limit: i("speed_limit_down"),
            upload_limit: i("speed_limit_up"),
            download_limited: b("speed_limit_down_enabled"),
            upload_limited: b("speed_limit_up_enabled"),
            honors_session_limits: b("honors_session_limits"),
        };
        let bw = &mut self.inbox.state.bandwidth;
        bw.update_group(name, update)
            .map_err(|e| invalid(&e.to_string()))?;
        self.publish(EngineEvent::SessionChanged);
        Ok(object([]))
    }

    pub(super) fn commit_piece(&mut self, checked: CheckedPiece) {
        let culprit = self.work.take_piece_blame(checked.id, checked.piece);
        let plans = &mut self.network.dial.want_plans;
        super::actor_dial::clear_partial(plans, checked.id, checked.piece);
        let now = self.inbox.seams.clock.now_unix();
        let options = self.wire_options();
        let ms = self.now_utp();
        let state = &mut self.inbox.state;
        let Some(entry) = state.torrents.torrents.get_mut(&checked.id).filter(|e| {
            !e.flags.is_deleting && !matches!(e.torrent.state, TorrentState::Relocating(_))
        }) else {
            return;
        };
        let piece_bytes = u64::from(entry.torrent.blocks.piece_size_at(checked.piece));
        let telemetry = self.network.manager.telemetry_mut();
        telemetry.note_piece_hash(checked.passed, piece_bytes);
        let ws = &mut self.work.webseeds;
        ws.piece_checked(&entry.torrent, culprit, checked.passed);
        if !checked.passed {
            let _ = on_piece_failed(entry, checked.piece, now);
            if matches!(culprit, Some(PieceSource::Webseed { .. })) {
                return;
            }
            let ann = &mut self.network.discovery.announcer;
            ann.corrupt(entry.torrent.info_hash, piece_bytes);
            if let Some(PieceSource::Peer(peer)) = culprit {
                self.strike_peer(peer, crate::session::peer_strikes::StrikeReason::PieceHash);
            }
            return;
        }
        apply_piece_result(&mut entry.torrent, checked.piece, true);
        for &(file, stamp) in &checked.files {
            crate::torrent::state::record_file_stamp(entry, file, stamp);
            let mtimes = &mut entry.resume.mtimes;
            mtimes.resize(mtimes.len().max(file + 1), 0);
            if let Some(slot) = mtimes.get_mut(file) {
                *slot = stamp.mtime;
            }
        }
        entry.flags.mark_dirty(&mut entry.torrent);
        entry.torrent.mark_changed(now);
        let updated: Vec<_> = checked
            .files
            .iter()
            .filter_map(|&(f, _)| {
                crate::torrent::storage_loc::file_subpath(entry, f)
                    .map(|p| (f, std::path::PathBuf::from(p)))
            })
            .collect();
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let book = &mut self.network.book;
        let _ = book.broadcast_have(&mut control, checked.id, checked.piece, options, ms);
        self.prune_utp_orphans();
        if !updated.is_empty() {
            self.work.close_torrent_files(checked.id);
            if let Some(ready) = self.network.layouts.get_mut(&checked.id) {
                for (f, p) in updated {
                    if let Some(slot) = ready.paths.get_mut(f) {
                        *slot = p;
                    }
                }
            }
        }
        self.publish(torrent_changed(checked.id));
    }

    pub(super) fn refresh_global_ip(&mut self) {
        if self.inbox.config.profile.is_strict() || self.work.reserve().is_err() {
            return;
        }
        let Some(port) = self.network.port else {
            return;
        };
        let config = &self.inbox.config;
        let addr = |k| {
            config
                .raw_settings
                .get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
        };
        let Ok(binds) = BindAddresses::parse(
            addr("bind_address_ipv4"),
            addr("bind_address_ipv6"),
            config.profile,
        ) else {
            return;
        };
        let fresh = IpCache::new(config.profile, binds);
        let cache = std::mem::replace(&mut self.network.discovery.ip_cache, fresh);
        let (now, profile) = (
            self.inbox.seams.clock.now_unix(),
            self.network.discovery.policy.family_policy(),
        );
        let _ = self.work.disk(
            DiskJobKind::Read,
            move || super::actor_local::discover_ip_routes(cache, profile, now, port),
            |res| Completion::Local(Box::new(LocalCompletion::IpRoute(res.ok()))),
        );
    }
}

pub(super) struct IpRouteDone {
    pub(super) port: tr_codec::Port,
    pub(super) cache: IpCache,
    pub(super) queries: Vec<IpQuery>,
}
