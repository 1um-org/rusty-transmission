#![forbid(unsafe_code)]
//! X-14: `stop -> start` clears candidate cooldown and fail counts.

use std::net::SocketAddr;

use super::common::TestResult;
use tr_engine::discovery::blocklist::Blocklist;
use tr_engine::net::FamilyPolicy;
use tr_engine::peer::PeerSource;
use tr_engine::peer::mgr::PeerManager;
use tr_engine::torrent::TorrentId;

#[test]
fn stop_start_resets_candidate_cooldown_and_fails() -> TestResult {
    let (tor, bl) = (TorrentId(1), Blocklist::default());
    let addr: SocketAddr = "203.0.113.7:6881".parse()?;
    let mut manager = PeerManager::new(50, FamilyPolicy::V4Only);
    manager.register_torrent(tor, None);
    manager.set_torrent_state(tor, true, false);
    assert!(manager.add_candidate(tor, addr, PeerSource::Tracker, &bl)?);
    assert_eq!(manager.next_dial_candidates(100, 10, 30, &bl).len(), 1);
    for _ in 0..3 {
        manager.record_dial_failure(tor, addr);
    }
    let candidate = |m: &PeerManager| m.swarm(tor).and_then(|s| s.candidates.get(&addr)).cloned();
    let cooled = candidate(&manager).ok_or("candidate")?;
    assert_eq!((cooled.last_attempt_sec, cooled.fail_count), (100, 3));
    assert!(manager.next_dial_candidates(101, 10, 30, &bl).is_empty());
    manager.set_torrent_state(tor, false, false);
    let stopped = candidate(&manager).ok_or("candidate")?;
    assert_eq!(stopped.fail_count, 3);
    manager.set_torrent_state(tor, true, false);
    let reset = candidate(&manager).ok_or("candidate")?;
    assert_eq!((reset.last_attempt_sec, reset.fail_count), (0, 0));
    assert_eq!(manager.next_dial_candidates(102, 10, 30, &bl).len(), 1);
    Ok(())
}
