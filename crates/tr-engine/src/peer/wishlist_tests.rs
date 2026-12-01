use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use tr_codec::geometry::Span;
use tr_codec::wire::pex::{PexPeer4, PexPeer6, UtPex};
use tr_codec::{SocketAddr4, SocketAddr6};

use crate::discovery::blocklist::Blocklist;
use crate::net::FamilyPolicy;
use crate::peer::choke::{
    ChokePeerInput, ChokeScheduler, OPTIMISTIC_UNCHOKE_MULTIPLIER, RECHOKE_PERIOD, RechokeConfig,
    choke_rate,
};
use crate::peer::mgr::{
    DEFAULT_GLOBAL_PEER_LIMIT, DEFAULT_TORRENT_PEER_LIMIT, PeerManager, bep40_priority,
};
use crate::peer::pex::{
    MAX_PEX_PEER_COUNT, PexPeerInfo, PexPeerState, SEND_PEX_INTERVAL, decode_ut_pex,
};
use crate::peer::wishlist::{MAX_REQUEST_WINDOW, Wishlist, WishlistMediator, requested_block_span};
use crate::peer::{PeerAddr, PeerConnectionId, PeerDirection, PeerSource, TransportKind};
use crate::torrent::TorrentId;

fn v4(d: u8, port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, d)), port)
}
fn v4_net(b: u8, d: u8, port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, b, 0, d)), port)
}
fn v6(last: u16, port: u16) -> SocketAddr {
    SocketAddr::new(
        IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, last)),
        port,
    )
}
fn acc(m: &mut PeerManager, t: u64, ip: SocketAddr, bl: &Blocklist) -> bool {
    m.accept_connection(
        TorrentId(t),
        ip,
        TransportKind::Tcp,
        PeerDirection::Inbound,
        bl,
    )
    .is_ok()
}

struct MockMed(u32, u32, Vec<usize>, Vec<i8>);
impl WishlistMediator for MockMed {
    fn client_has_block(&self, _: u32) -> bool {
        false
    }
    fn client_has_piece(&self, _: u32) -> bool {
        false
    }
    fn client_wants_piece(&self, _: u32) -> bool {
        true
    }
    fn is_sequential_download(&self) -> bool {
        false
    }
    fn sequential_download_from_piece(&self) -> u32 {
        0
    }
    fn count_piece_replication(&self, p: u32) -> usize {
        self.2.get(p as usize).copied().unwrap_or(0)
    }
    fn block_span(&self, p: u32) -> Span<u32> {
        Span {
            begin: p * self.1,
            end: (p + 1) * self.1,
        }
    }
    fn piece_count(&self) -> u32 {
        self.0
    }
    fn priority(&self, p: u32) -> i8 {
        self.3.get(p as usize).copied().unwrap_or(0)
    }
}

#[test]
fn peer_mgr_caps_and_duplicate_ip() {
    assert_eq!(
        (DEFAULT_GLOBAL_PEER_LIMIT, DEFAULT_TORRENT_PEER_LIMIT),
        (200, 50)
    );
    let bl = Blocklist::new(false);
    let mut mgr = PeerManager::new(200, FamilyPolicy::DualStack);
    for t in 1..=5 {
        mgr.register_torrent(TorrentId(t), None);
    }
    for t in 1..=4 {
        for i in 1..=50u16 {
            assert!(acc(&mut mgr, t, v4_net(t as u8, i as u8, 5000 + i), &bl));
        }
        assert!(!acc(&mut mgr, t, v4(99, 6000), &bl));
    }
    assert_eq!(
        (
            mgr.total_connected(),
            mgr.swarm(TorrentId(1)).map(|s| s.connected.len())
        ),
        (200, Some(50))
    );
    assert!(!acc(&mut mgr, 5, v4(1, 5001), &bl));
    assert_eq!(mgr.remove_torrent(TorrentId(1)).len(), 50);
    assert_eq!(mgr.total_connected(), 150);
    assert!(acc(&mut mgr, 5, v4(10, 5001), &bl) && !acc(&mut mgr, 5, v4(10, 5002), &bl));
}

#[test]
fn peer_mgr_blocklist_v6_bep40_and_pacing() {
    let mut bl = Blocklist::new(true);
    assert!(bl.reload(b"192.0.2.0/24\n").is_ok());
    let mut mgr = PeerManager::new(200, FamilyPolicy::V4Only);
    mgr.local_v4 = Some(v4(1, 51413));
    mgr.register_torrent(TorrentId(1), Some(10));
    mgr.set_torrent_state(TorrentId(1), true, false);
    let blocked = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 5)), 6881);
    assert!(
        mgr.add_candidate(TorrentId(1), blocked, PeerSource::Pex, &bl)
            .is_err()
    );
    assert!(
        mgr.add_candidate(TorrentId(1), v6(1, 6881), PeerSource::Dht, &bl)
            .is_err()
            && !acc(&mut mgr, 1, v6(2, 6881), &bl)
    );
    for d in [9, 10] {
        assert_eq!(
            mgr.add_candidate(TorrentId(1), v4(d, 6881), PeerSource::Tracker, &bl)
                .ok(),
            Some(true)
        );
    }
    assert_eq!(mgr.next_dial_candidates(100, 1, 10, &bl).len(), 1);
    assert!(acc(&mut mgr, 1, v4(20, 6881), &bl) && bl.reload(b"198.51.100.20/32\n").is_ok());
    assert_eq!(mgr.prune_blocked(&bl).len(), 1);
    let (a, b, c) = (v4(10, 51413), v4(20, 6881), v4(10, 9000));
    assert_eq!(
        (bep40_priority(a, b), bep40_priority(a, c)),
        (bep40_priority(b, a), bep40_priority(c, a))
    );
    assert_ne!(bep40_priority(a, b), 0);
}

#[test]
fn wishlist_rarest_endgame_window_and_empty_guard() {
    let med = MockMed(4, 10, vec![5, 2, 2, 1], vec![0, 0, 1, 0]);
    let mut wl = Wishlist::new(&med, 42);
    assert_eq!(
        (
            wl.candidates().first().map(|c| c.piece),
            wl.candidates().get(1).map(|c| c.piece)
        ),
        (Some(2), Some(3))
    );
    let spans = wl.next(64, |_| true);
    assert_eq!(
        spans.iter().map(|s| s.end - s.begin).sum::<u32>(),
        MAX_REQUEST_WINDOW as u32
    );
    assert_eq!(
        requested_block_span(&[0, 1, 2, 5, 6]),
        vec![Span { begin: 0, end: 3 }, Span { begin: 5, end: 7 }]
    );
    wl.on_sent_request(Span { begin: 0, end: 40 });
    wl.on_sent_request(Span { begin: 0, end: 40 });
    assert!(wl.is_endgame());
    assert_eq!(wl.next(16, |p| p == 3), vec![Span { begin: 30, end: 40 }]);
}

#[test]
fn choke_optimistic_50s_rotation_and_seed_choking() {
    assert_eq!(
        (RECHOKE_PERIOD.as_secs(), OPTIMISTIC_UNCHOKE_MULTIPLIER),
        (10, 4)
    );
    assert_eq!(
        (
            choke_rate(false, false, 500, 100),
            choke_rate(false, true, 500, 100),
            choke_rate(true, true, 500, 100)
        ),
        (500, 600, 100)
    );
    let mut sched = ChokeScheduler::new(7);
    let peer = |id, rate, is_upload_only| ChokePeerInput {
        id: PeerConnectionId(id),
        rate,
        is_interested: true,
        was_choked: true,
        is_upload_only,
    };
    let peers = vec![
        peer(1, 1000, false),
        peer(2, 10, false),
        peer(3, 5, false),
        peer(4, 9999, true),
    ];
    let cfg = RechokeConfig {
        upload_slots: 1,
        client_can_upload: true,
        is_maxed_out: false,
    };
    assert!(
        sched
            .rechoke_uploads(&peers, cfg, 0)
            .iter()
            .any(|d| d.peer == PeerConnectionId(4) && d.choke)
    );
    let first_opt = sched.optimistic_peer();
    assert!(first_opt == Some(PeerConnectionId(2)) || first_opt == Some(PeerConnectionId(3)));
    assert_eq!(sched.optimistic_passes_remaining(), 4);
    for pass in 1..=4i64 {
        let _ = sched.rechoke_uploads(&peers, cfg, pass * 10_000);
        assert_eq!(sched.optimistic_peer(), first_opt);
    }
    let _ = sched.rechoke_uploads(&peers, cfg, 50_000);
    assert!(sched.optimistic_peer().is_some());
}

#[test]
fn pex_caps_ipv6_drop_and_private_suppression() {
    assert_eq!((SEND_PEX_INTERVAL.as_secs(), MAX_PEX_PEER_COUNT), (90, 50));
    let bl = Blocklist::new(false);
    let mut state = PexPeerState::new();
    let peers: Vec<_> = (1..=60u16)
        .flat_map(|i| [v4(i as u8, 6000 + i), v6(i, 7000 + i)])
        .filter_map(|sa| {
            PeerAddr::new(sa)
                .ok()
                .map(|addr| PexPeerInfo { addr, flags: 0x04 })
        })
        .collect();
    assert!(
        state
            .build_diff(&peers, FamilyPolicy::DualStack, true, true, 0)
            .is_none()
    );
    let v4_only = state.build_diff(&peers, FamilyPolicy::V4Only, false, true, 90_000);
    assert_eq!(
        v4_only.as_ref().map(|p| (p.added.len(), p.added6.len())),
        Some((50, 0))
    );
    let wire = UtPex {
        added: vec![PexPeer4 {
            addr: SocketAddr4 {
                ip: [198, 51, 100, 5],
                port: 6881,
            },
            flags: 0,
        }],
        dropped: Vec::new(),
        added6: vec![PexPeer6 {
            addr: SocketAddr6 {
                ip: [0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9],
                port: 6881,
            },
            flags: 0,
        }],
        dropped6: Vec::new(),
    }
    .encode();
    assert_eq!(
        decode_ut_pex(&wire, FamilyPolicy::V4Only, false, true, &bl)
            .map(|v| v.len())
            .ok(),
        Some(1)
    );
    assert_eq!(
        decode_ut_pex(&wire, FamilyPolicy::DualStack, false, true, &bl)
            .map(|v| v.len())
            .ok(),
        Some(2)
    );
    assert_eq!(
        decode_ut_pex(b"bad", FamilyPolicy::DualStack, true, true, &bl)
            .map(|v| v.len())
            .ok(),
        Some(0)
    );
}
