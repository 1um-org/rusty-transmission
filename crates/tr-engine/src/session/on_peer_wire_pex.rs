#![forbid(unsafe_code)]

//! Periodic BEP 11 peer-exchange broadcasts and private-transition PEX state cleanup.

use std::collections::BTreeMap;

use tr_codec::json::Value;

use crate::discovery::dht::DhtTelemetryDetail;
use crate::peer::pex::{PexPeerState, pex_info};
use crate::peer::wire::WireOptions;
use crate::peer::{PeerDirection, TransportKind};
use crate::seams::EnvMode;
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::session::settings;
use crate::stats::telemetry::DiscoveryTelemetry;
use crate::torrent::TorrentId;
use crate::torrent::state::{Privacy, TorrentEntry};

impl PeerBook {
    /// Minimum seconds between DHT announces for the same torrent (25 minutes).
    pub(in crate::session) const DHT_TORRENT_INTERVAL_SECS: i64 = 25 * 60;

    pub(in crate::session) fn dht_cooldown_allows(due: Option<i64>, now: i64) -> bool {
        due.is_none_or(|d| now >= d || d > now.saturating_add(Self::DHT_TORRENT_INTERVAL_SECS))
    }

    pub(in crate::session) fn tracker_first_enabled(raw: &Value, env: &EnvMode) -> bool {
        settings::flag(raw, "tracker_first_magnets", false)
            || settings::flag(raw, "dht_tracker_first_magnets", false)
            || env
                .var("TR_TRACKER_FIRST_MAGNETS")
                .or_else(|| env.var("TR_DHT_TRACKER_FIRST"))
                .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true"))
    }

    pub(in crate::session) fn apply_dht_detail(
        d: &mut DiscoveryTelemetry,
        seen: &mut DhtTelemetryDetail,
        snap: Option<DhtTelemetryDetail>,
        effective_running: bool,
        closing: bool,
    ) {
        if let Some(s) = snap {
            for (dst, (cur, prev)) in d
                .dht_queries_by_kind
                .iter_mut()
                .zip(s.queries_by_kind.into_iter().zip(seen.queries_by_kind))
            {
                *dst = dst.saturating_add(cur.saturating_sub(prev));
            }
            d.dht_krpc_errors = d
                .dht_krpc_errors
                .saturating_add(s.krpc_errors.saturating_sub(seen.krpc_errors));
            d.dht_send_drops = d
                .dht_send_drops
                .saturating_add(s.send_drops.saturating_sub(seen.send_drops));
            d.dht_inbound_queries = d
                .dht_inbound_queries
                .saturating_add(s.inbound_queries.saturating_sub(seen.inbound_queries));
            d.dht_inbound_rate_limit_drops = d.dht_inbound_rate_limit_drops.saturating_add(
                s.inbound_rate_limit_drops
                    .saturating_sub(seen.inbound_rate_limit_drops),
            );
            d.dht_outbound_queries = d
                .dht_outbound_queries
                .saturating_add(s.outbound_queries.saturating_sub(seen.outbound_queries));
            d.dht_outbound_timeouts = d
                .dht_outbound_timeouts
                .saturating_add(s.outbound_timeouts.saturating_sub(seen.outbound_timeouts));
            d.dht_outbound_rate_limit_drops = d.dht_outbound_rate_limit_drops.saturating_add(
                s.outbound_rate_limit_drops
                    .saturating_sub(seen.outbound_rate_limit_drops),
            );
            d.dht_stored_peers = s.stored_peers;
            *seen = s;
        }
        if closing || snap.is_none() {
            (d.dht_stored_peers, *seen) = (0, DhtTelemetryDetail::default());
        }
        d.dht_effective_running = !closing && effective_running;
    }

    pub fn clear_torrent_pex(&mut self, torrent: TorrentId) {
        let Some(ids) = self.by_torrent.get(&torrent) else {
            return;
        };
        for &pid in ids {
            if let Some(peer) = self.peers.get_mut(&pid) {
                peer.wire.set_private(true);
                peer.pex = PexPeerState::new();
            }
        }
    }

    pub fn broadcast_pex(
        &mut self,
        control: &mut PeerControl<'_>,
        torrents: &BTreeMap<TorrentId, TorrentEntry>,
        options: WireOptions,
        now_ms: i64,
    ) {
        for peer in self.peers.values_mut() {
            if torrents
                .get(&peer.connection.torrent)
                .is_some_and(|e| e.privacy() == Privacy::Private)
            {
                peer.wire.set_private(true);
                peer.pex = PexPeerState::new();
            }
        }
        if !options.pex_enabled {
            return;
        }
        let mut targets = Vec::new();
        for (&id, p) in &self.peers {
            let tid = p.connection.torrent;
            let tor_len = self.by_torrent.get(&tid).map_or(0, Vec::len);
            if p.pex.is_due(now_ms)
                && p.wire.allows_pex()
                && p.wire.remote_extensions.ut_pex.is_some()
                && (tor_len > 1 || !p.pex.is_due(i64::MIN))
                && torrents
                    .get(&tid)
                    .is_some_and(|e| e.privacy() == Privacy::Public)
            {
                targets.push((id, tid, tor_len > 1));
            }
        }
        if targets.is_empty() {
            return;
        }
        let mut by_tor: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for &(_, tid, need_others) in &targets {
            if !need_others || by_tor.contains_key(&tid) {
                continue;
            }
            let list = self
                .by_torrent
                .get(&tid)
                .into_iter()
                .flatten()
                .filter_map(|&pid| {
                    let p = self.peers.get(&pid)?;
                    let c = &p.connection;
                    pex_info(
                        c.addr.socket_addr(),
                        c.direction == PeerDirection::Inbound,
                        c.transport == TransportKind::Utp,
                        p.encrypted,
                        p.wire.remote_listen_port,
                    )
                    .map(|info| (pid, info))
                });
            by_tor.insert(tid, list.collect());
        }
        for (id, tid, need_others) in targets {
            let others: Vec<_> = if !need_others {
                Vec::new()
            } else {
                by_tor.get(&tid).map_or(Vec::new(), |list| {
                    list.iter()
                        .filter(|&&(oid, _)| oid != id)
                        .map(|&(_, i)| i)
                        .collect()
                })
            };
            let _ = self.send_pex(control, id, &others, options, now_ms);
        }
    }
}

#[cfg(test)]
mod dht_test_support {
    use std::path::PathBuf;

    use tr_codec::InfoHash;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    use super::PeerBook;
    use crate::discovery::{
        DhtEvent, DiscoveryPolicy, DiscoveryToggles,
        dht::{DhtConfig, DhtHandle},
    };
    use crate::disk::ConfinedDir;
    use crate::error::EngineError;
    use crate::net::{bind::BindAddresses, udp_mux::UdpTx};
    use crate::seams::{DnsHandle, EngineSeams, PrivacyProfile};
    use crate::spawner::ReactorTasks;
    use crate::torrent::lifecycle::AddTorrentParams;

    impl PeerBook {
        #[allow(clippy::too_many_arguments)]
        pub(in crate::session) fn start_test_dht(
            prof: PrivacyProfile,
            v4: &str,
            max_nodes: usize,
            dir: &ConfinedDir,
            seams: &EngineSeams,
            udp: UdpTx,
            tx: tokio::sync::mpsc::Sender<DhtEvent>,
            tasks: &mut ReactorTasks<()>,
            dns: DnsHandle,
            active: bool,
        ) -> Result<(DiscoveryPolicy, DhtHandle), EngineError> {
            let toggles = DiscoveryToggles {
                dht: true,
                lpd: false,
                portmap: false,
                cookies: false,
            };
            let policy = DiscoveryPolicy::new(prof, BindAddresses::parse(v4, "", prof)?, toggles);
            let cfg = DhtConfig {
                bootstrap_file: PathBuf::new(),
                bootstrap_host: String::new(),
                max_nodes,
                state_dir: dir.try_clone()?,
                v4_enabled: true,
                v6_enabled: false,
            };
            let h = DhtHandle::start_with_dns(cfg, seams, policy, udp, tx, tasks, dns, active)?;
            Ok((policy, h))
        }

        pub(in crate::session) fn sample_meta(tag: u8, is_private: bool) -> TorrentMetainfo {
            let f = TorrentFile {
                path: "f0".into(),
                length: 16_384,
                begin_piece: 0,
                end_piece: 1,
                is_pad: false,
            };
            TorrentMetainfo {
                info_hash: Some(InfoHash::from_bytes([tag; 20])),
                name: format!("dht-{tag}"),
                piece_size: 16_384,
                piece_count: 1,
                pieces: vec![[tag; 20]],
                total_size: 16_384,
                files: vec![f],
                is_private,
                ..TorrentMetainfo::default()
            }
        }

        pub(in crate::session) fn add_params(
            info_hash: InfoHash,
            metainfo: Option<TorrentMetainfo>,
            dl: &str,
            now_unix: i64,
        ) -> AddTorrentParams<'_> {
            AddTorrentParams {
                info_hash,
                metainfo,
                resume_bytes: None,
                is_new_torrent: false,
                ctor_paused: Some(false),
                download_dir: dl.into(),
                incomplete_dir: None,
                now_unix,
                has_local_data_override: Some(false),
            }
        }
    }

    #[test]
    fn dht_cooldown_enforces_twenty_five_minutes_and_handles_clock_step_back() {
        assert!(PeerBook::dht_cooldown_allows(None, 1_000));
        let due = Some(1_000 + PeerBook::DHT_TORRENT_INTERVAL_SECS);
        assert!(!PeerBook::dht_cooldown_allows(due, 1_000));
        assert!(!PeerBook::dht_cooldown_allows(due, 2_499));
        assert!(PeerBook::dht_cooldown_allows(due, 2_500));
        assert!(PeerBook::dht_cooldown_allows(Some(10_000), 1_000));
    }
}
