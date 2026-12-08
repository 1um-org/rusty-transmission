//! Plain, single-threaded transport/swarm counters accumulated by `PeerManager`.

use std::fmt;

use crate::peer::wire::piece_io::PieceCounts;
use crate::peer::{PeerSource, TransportKind};
use crate::stats::telemetry::Telemetry;

#[derive(Default)]
pub struct PeerTelemetryDelta {
    accepts: [u64; 2],
    by_source: [u64; 6],
    peers_peak: u64,
    endgame_blocks: u64,
    dup_block_bytes: u64,
    corrupt_bytes: u64,
    hash: [u64; 2],
    wire: [u64; 2],
    speed_peak: [u64; 2],
}

impl fmt::Debug for PeerTelemetryDelta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeerTelemetryDelta")
    }
}

fn add(slot: &mut u64, n: u64) {
    *slot = slot.saturating_add(n);
}

fn bump(slots: &mut [u64], idx: usize, n: u64) {
    if let Some(slot) = slots.get_mut(idx) {
        add(slot, n);
    }
}

impl PeerTelemetryDelta {
    pub fn record_accept(&mut self, transport: TransportKind, src: PeerSource, connected: usize) {
        bump(
            &mut self.accepts,
            usize::from(transport == TransportKind::Utp),
            1,
        );
        let slot = match src {
            PeerSource::Ltep => PeerSource::Pex,
            other => other,
        };
        bump(&mut self.by_source, source_index(slot), 1);
        self.peers_peak = self.peers_peak.max(connected as u64);
    }

    /// Counts a received block; `endgame` marks blocks requested while in endgame mode.
    pub fn note_block(&mut self, bytes: u64, endgame: bool) {
        add(&mut self.wire[0], bytes);
        add(&mut self.endgame_blocks, u64::from(endgame));
    }

    pub fn note_uploaded(&mut self, bytes: u64) {
        add(&mut self.wire[1], bytes);
    }

    pub fn note_piece_hash(&mut self, ok: bool, bytes: u64) {
        bump(&mut self.hash, usize::from(!ok), 1);
        if !ok {
            add(&mut self.corrupt_bytes, bytes);
        }
    }

    pub fn note_speed(&mut self, down_bps: u64, up_bps: u64) {
        self.speed_peak[0] = self.speed_peak[0].max(down_bps);
        self.speed_peak[1] = self.speed_peak[1].max(up_bps);
    }

    pub fn absorb_pieces(&mut self, c: PieceCounts) {
        add(&mut self.dup_block_bytes, c.dup_block_bytes);
        add(&mut self.wire[0], c.block_bytes);
    }

    pub fn drain_into(&mut self, out: &mut Telemetry, peers_now: usize) {
        let (t, s) = (&mut out.transport, &mut out.swarm);
        t.peers_now = peers_now as u64;
        t.peers_peak = t.peers_peak.max(self.peers_peak.max(t.peers_now));
        add(&mut t.accepts_tcp, self.accepts[0]);
        add(&mut t.accepts_utp, self.accepts[1]);
        for (dst, n) in t.peers_by_source.iter_mut().zip(self.by_source) {
            add(dst, n);
        }
        add(&mut s.endgame_blocks, self.endgame_blocks);
        add(&mut s.dup_block_bytes, self.dup_block_bytes);
        add(&mut s.corrupt_bytes, self.corrupt_bytes);
        add(&mut s.piece_hash_ok, self.hash[0]);
        add(&mut s.piece_hash_fail, self.hash[1]);
        add(&mut s.downloaded_bytes, self.wire[0]);
        add(&mut s.uploaded_bytes, self.wire[1]);
        s.speed_down_peak_bps = s.speed_down_peak_bps.max(self.speed_peak[0]);
        s.speed_up_peak_bps = s.speed_up_peak_bps.max(self.speed_peak[1]);
        let peak = self.peers_peak;
        *self = Self::default();
        self.peers_peak = peak.min(peers_now as u64);
    }
}

fn source_index(src: PeerSource) -> usize {
    match src {
        PeerSource::Incoming => 0,
        PeerSource::Lpd => 1,
        PeerSource::Tracker => 2,
        PeerSource::Dht => 3,
        PeerSource::Pex | PeerSource::Ltep => 4,
        PeerSource::Resume => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_accumulate_and_drain() {
        let mut d = PeerTelemetryDelta::default();
        d.record_accept(TransportKind::Tcp, PeerSource::Tracker, 1);
        d.record_accept(TransportKind::Utp, PeerSource::Ltep, 2);
        d.record_accept(TransportKind::Utp, PeerSource::Incoming, 3);
        d.note_block(100, true);
        d.note_block(50, false);
        d.note_uploaded(7);
        d.note_piece_hash(true, 16);
        d.note_piece_hash(false, 16);
        d.note_speed(9, 3);
        d.note_speed(4, 8);
        d.absorb_pieces(PieceCounts {
            dup_block_bytes: 11,
            block_bytes: 5,
        });
        let mut t = Telemetry::default();
        d.drain_into(&mut t, 2);
        let (x, s) = (&t.transport, &t.swarm);
        assert_eq!((x.accepts_tcp, x.accepts_utp), (1, 2));
        assert_eq!(x.peers_by_source, [1, 0, 1, 0, 1, 0]);
        assert_eq!((x.peers_now, x.peers_peak), (2, 3));
        assert_eq!((s.endgame_blocks, s.dup_block_bytes), (1, 11));
        assert_eq!(
            (s.piece_hash_ok, s.piece_hash_fail, s.corrupt_bytes),
            (1, 1, 16)
        );
        assert_eq!((s.downloaded_bytes, s.uploaded_bytes), (155, 7));
        assert_eq!((s.speed_down_peak_bps, s.speed_up_peak_bps), (9, 8));
        d.drain_into(&mut t, 2);
        assert_eq!(t.swarm.downloaded_bytes, 155);
    }

    #[test]
    fn manager_accepts_feed_drain() -> Result<(), Box<dyn std::error::Error>> {
        use crate::discovery::blocklist::Blocklist;
        use crate::net::FamilyPolicy;
        use crate::peer::PeerDirection;
        use crate::peer::mgr::PeerManager;
        use crate::torrent::TorrentId;
        use std::net::{IpAddr, Ipv4Addr, SocketAddr};
        let mut m = PeerManager::new(10, FamilyPolicy::default());
        m.register_torrent(TorrentId(1), None);
        m.set_torrent_state(TorrentId(1), true, false);
        let bl = Blocklist::new(false);
        for (n, tr) in [(1u8, TransportKind::Tcp), (2, TransportKind::Utp)] {
            let a = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, n)), 6881);
            m.accept_connection(TorrentId(1), a, tr, PeerDirection::Inbound, &bl)?;
        }
        let mut t = Telemetry::default();
        m.drain_telemetry(&mut t);
        let x = &t.transport;
        assert_eq!(
            (x.accepts_tcp, x.accepts_utp, x.peers_now, x.peers_peak),
            (1, 1, 2, 2)
        );
        assert_eq!(x.peers_by_source, [2, 0, 0, 0, 0, 0]);
        m.telemetry_mut().note_uploaded(5);
        m.drain_telemetry(&mut t);
        assert_eq!(t.swarm.uploaded_bytes, 5);
        Ok(())
    }
}
