#![forbid(unsafe_code)]

use tr_codec::InfoHash;

use crate::net::proxy::ProxyConfig;
use crate::peer::{PeerDirection, PeerSource};
use crate::seams::ManualClock;
use crate::session::actor::WORK_CAPACITY;
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::stats::telemetry::Telemetry;
use crate::torrent::{TorrentState, lifecycle::AddTorrentParams};

#[test]
fn undialed_candidates_keep_no_attempt_stamp() -> Result<(), Box<dyn std::error::Error>> {
    let clock = ManualClock::new(2_000_000);
    let (mut actor, tmp) = make_actor(&clock, "dial-undo")?;
    let tid = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: InfoHash::from_bytes([0x55; 20]),
        metainfo: None,
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: tmp.0.join("downloads").to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(true),
    })?;
    let entry = actor.inbox.state.torrents.torrents.get_mut(&tid);
    entry.ok_or("torrent")?.torrent.state = TorrentState::Running;
    let addr: std::net::SocketAddr = "10.1.0.1:6881".parse()?;
    let manager = &mut actor.network.manager;
    manager.register_torrent(tid, None);
    manager.set_torrent_state(tid, true, true);
    let blocklist = &actor.inbox.state.blocklist;
    manager.add_candidate(tid, addr, PeerSource::Tracker, blocklist)?;
    manager.note_redundant_seed(tid, addr, PeerDirection::Outbound, 0);
    actor.network.port = Some(tr_codec::Port::new(51413)?);
    actor.network.dial.proxy = Some(ProxyConfig::parse("socks5h://proxy.invalid:1080")?);
    actor.work.pending = WORK_CAPACITY;

    actor.dial_peers();

    let manager = &mut actor.network.manager;
    let stamp = manager.swarm(tid).and_then(|s| s.candidates.get(&addr));
    assert_eq!(stamp.map(|c| c.last_attempt_sec), Some(0));
    let mut tel = Telemetry::default();
    manager.drain_telemetry(&mut tel);
    assert_eq!(tel.transport.retries_after_redundant_seed, 0);
    assert_eq!(tel.transport.peer_redials_by_reason, [0; 4]);

    // Banned peers are never picked, so they are not stamped either.
    for _ in 0..3 {
        let wire = crate::session::peer_strikes::StrikeReason::Wire;
        let strikes = &mut actor.network.strikes;
        strikes.record_strike(addr.ip(), 0, wire);
    }
    assert!(actor.next_dial_candidates(2_000).is_empty());
    actor.network.strikes = Default::default();

    // A moving torrent must not be picked at all, or its unstamped peers hog every pulse.
    let entry = actor.inbox.state.torrents.torrents.get_mut(&tid);
    let torrent = &mut entry.ok_or("torrent")?.torrent;
    torrent.state = TorrentState::Relocating(crate::disk::MoveJournal {
        info_hash: torrent.info_hash,
        source_root: tmp.0.clone(),
        destination_root: tmp.0.clone(),
        files: Vec::new(),
        phase: crate::disk::MovePhase::Copying,
    });
    assert!(actor.next_dial_candidates(2_000).is_empty());
    let swarm = actor.network.manager.swarm(tid);
    let stamp = swarm.and_then(|s| s.candidates.get(&addr));
    assert_eq!(stamp.map(|c| c.last_attempt_sec), Some(0));

    // The same peer is picked once nothing excludes it.
    let entry = actor.inbox.state.torrents.torrents.get_mut(&tid);
    entry.ok_or("torrent")?.torrent.state = TorrentState::Running;
    assert_eq!(actor.next_dial_candidates(2_000).len(), 1);

    // Single uTP failure immediately prefers TCP for 2h.
    actor.note_utp_failed(addr, 2_000);
    assert!(actor.prefers_tcp(addr, 2_000));
    assert!(actor.prefers_tcp(addr, 2_000 + 2 * 3600 - 1));
    assert!(!actor.prefers_tcp(addr, 2_000 + 2 * 3600));
    Ok(())
}
