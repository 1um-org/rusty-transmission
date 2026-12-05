#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use crate::peer::wire::WireOptions;
use crate::peer::{PeerDirection, TransportKind, pex::pex_info};
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::torrent::TorrentId;
use crate::torrent::state::TorrentEntry;

use super::is_private;

impl PeerBook {
    pub fn broadcast_pex(
        &mut self,
        control: &mut PeerControl<'_>,
        torrents: &BTreeMap<TorrentId, TorrentEntry>,
        options: WireOptions,
        now_ms: i64,
    ) {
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
                && torrents.get(&tid).is_some_and(|e| !is_private(e))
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
                    let (p, c) = (self.peers.get(&pid)?, &self.peers.get(&pid)?.connection);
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
