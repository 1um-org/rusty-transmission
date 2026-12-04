#![forbid(unsafe_code)]

//! Apply reload settings and read local blocklists through the disk pool.

use std::{collections::BTreeMap, io};

use tr_codec::{InfoHash, json::Value};

use crate::bandwidth::GroupUpdate;
use crate::discovery::blocklist::Blocklist;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::net::bind::BindAddresses;
use crate::net::ip_cache::{IpCache, IpQuery};
use crate::net::proxy::ProxyConfig;
use crate::peer::{PeerAddr, PeerConnectionId, utp::UtpConnectionId};
use crate::session::init::load_blocklist;
use crate::session::on_io::{on_piece_failed, run_done_hook};
use crate::session::on_peer::PeerControl;
use crate::session::scripts::CheckedPiece;
use crate::session::{EngineConfig, EngineEvent, Reply, settings};
use crate::torrent::state::is_complete;
use crate::torrent::verify::apply_piece_result;

use super::actor_commands::{object, respond};
use super::actor_dial::WantPlan;
use super::actor_local::LocalCompletion;
use super::actor_network::HandshakeReady;
use super::actor_peer::torrent_changed;
use super::{Completion, SessionActor, accepts_wire, busy};

pub(super) struct DialState {
    pub(super) proxy: Option<ProxyConfig>,
    pub(super) waiting: BTreeMap<UtpConnectionId, (InfoHash, PeerAddr)>,
    pub(super) cursor: BTreeMap<PeerConnectionId, u32>,
    pub(super) want_plans: BTreeMap<crate::torrent::TorrentId, WantPlan>,
}

impl DialState {
    pub(super) fn new(
        config: &EngineConfig,
        env: &crate::seams::EnvMode,
    ) -> Result<Self, EngineError> {
        let url = config.raw_settings.get("proxy_url").and_then(Value::as_str);
        let proxy = ProxyConfig::from_settings(url, env)?;
        Ok(Self {
            proxy,
            waiting: BTreeMap::new(),
            cursor: BTreeMap::new(),
            want_plans: BTreeMap::new(),
        })
    }
}

pub(super) struct DialDone {
    pub(super) result: Result<HandshakeReady, EngineError>,
}

pub(super) enum BlocklistReply {
    Update(Reply<Value>),
    Reload(Reply<()>),
}

impl SessionActor {
    pub(super) fn reload(&mut self, mut config: EngineConfig, reply: Reply<()>) {
        let prior = &self.inbox.config;
        let err = Err(EngineError::PrivacyBlocked(
            "startup configuration differs".into(),
        ));
        if config.config_dir != prior.config_dir
            || config.profile != prior.profile
            || config.roots.roots() != prior.roots.roots()
        {
            return respond(reply, err);
        }
        if let Err(error) = settings::normalize(&mut config.raw_settings) {
            return respond(reply, Err(error));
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
        let change = settings::SettingsChange {
            rebind: config.raw_settings.get("peer_port") != prior.raw_settings.get("peer_port"),
            network_flags_changed: settings::has_network_changes(
                &prior.raw_settings,
                &config.raw_settings,
            ),
            raw: config.raw_settings.clone(),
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
        if let Err(error) = self.apply_settings(change) {
            return respond(reply, Err(error));
        }
        self.inbox.config = config;
        let fut = async move {
            let res = work
                .await
                .map_err(|e| EngineError::from(io::Error::other(e)))
                .and_then(std::convert::identity);
            Completion::Blocklist(BlocklistReply::Reload(reply), res)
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
        match &reply {
            BlocklistReply::Update(_) => {
                self.work.blocklist_updates = self.work.blocklist_updates.saturating_sub(1);
            }
            BlocklistReply::Reload(_) => self.work.reloading_blocklist = false,
        }
        let result = result.map(|mut blocklist| {
            blocklist.set_enabled(self.inbox.state.blocklist.is_enabled());
            let blocked = self.network.manager.prune_blocked(&blocklist);
            for peer in blocked {
                self.disconnect(peer);
            }
            let count = blocklist.ranges().len();
            self.inbox.state.blocklist = blocklist;
            self.publish(EngineEvent::SessionChanged);
            count
        });
        match reply {
            BlocklistReply::Update(reply) => respond(
                reply,
                result.map(|count| object([("blocklist_size", count.into())])),
            ),
            BlocklistReply::Reload(reply) => respond(reply, result.map(|_| ())),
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
        bw.update_group(name, update).map_err(io::Error::other)?;
        self.publish(EngineEvent::SessionChanged);
        Ok(object([]))
    }

    pub(super) fn activate_restored(&mut self, paused: bool) -> Result<usize, EngineError> {
        let ids = std::mem::take(&mut self.inbox.restored);
        let now = self.inbox.seams.clock.now_unix();
        for &id in &ids {
            if paused {
                let torrents = &mut self.inbox.state.torrents;
                torrents.stop(id, now, true).map_err(io::Error::other)?;
            }
            self.prepare_layout(id);
        }
        if !ids.is_empty() {
            self.register_torrents();
            self.touch_view();
        }
        Ok(ids.len())
    }

    pub(super) fn commit_piece(&mut self, checked: CheckedPiece) {
        let now = self.inbox.seams.clock.now_unix();
        let options = self.wire_options();
        let ms = self.now_utp();
        let state = &mut self.inbox.state;
        let Some(entry) = state
            .torrents
            .torrents
            .get_mut(&checked.id)
            .filter(|e| accepts_wire(e))
        else {
            return;
        };
        if !checked.passed {
            let _ = on_piece_failed(entry, checked.piece, now);
            return;
        }
        apply_piece_result(&mut entry.torrent, checked.piece, true);
        for &file in &checked.files {
            let mtimes = &mut entry.resume.mtimes;
            mtimes.resize(mtimes.len().max(file + 1), 0);
            if let Some(mtime) = mtimes.get_mut(file) {
                *mtime = now;
            }
        }
        entry.flags.mark_dirty(&mut entry.torrent);
        entry.torrent.mark_changed(now);
        if is_complete(&entry.torrent)
            && entry.resume.done_date.is_none()
            && let Some(dns) = self.work.dns.as_mut()
            && let Some(dir) = entry.resume.download_dir.as_deref()
        {
            entry.resume.done_date = Some(now);
            let _ = run_done_hook(
                dns,
                &self.inbox.config,
                &self.inbox.seams,
                entry,
                std::path::Path::new(dir),
            );
        }
        let updated: Vec<_> = checked
            .files
            .iter()
            .filter_map(|&f| {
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
