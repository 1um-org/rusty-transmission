use std::net::SocketAddr;

use super::SeedCooldown;
use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::net::FamilyPolicy;
use crate::peer::mgr::PeerManager;
use crate::peer::mgr::dial::{
    SEED_COOLDOWN_MAX_SEC, SEED_COOLDOWN_MIN_SEC, SEED_COOLDOWN_REPEAT_SEC,
};
use crate::peer::{PeerDirection, PeerSource, TransportKind};
use crate::stats::telemetry::Telemetry;
use crate::torrent::TorrentId;

const TOR: TorrentId = TorrentId(1);

fn setup() -> Result<(PeerManager, Blocklist, SocketAddr), EngineError> {
    let (mut m, bl) = (
        PeerManager::new(50, FamilyPolicy::V4Only),
        Blocklist::new(false),
    );
    let addr = SocketAddr::from(([10, 1, 0, 1], 6881));
    m.register_torrent(TOR, None);
    m.set_torrent_state(TOR, true, true);
    m.add_candidate(TOR, addr, PeerSource::Tracker, &bl)?;
    Ok((m, bl, addr))
}

fn retries(m: &mut PeerManager) -> (u64, u64) {
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    let x = &t.transport;
    (
        x.retries_after_redundant_seed,
        x.repeat_retries_after_redundant_seed,
    )
}

#[test]
fn remote_that_accepts_then_closes_gets_one_dial_per_hold() -> Result<(), EngineError> {
    let (mut m, bl, addr) = setup()?;
    m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
    let (start, mut dials) = (SEED_COOLDOWN_MAX_SEC, Vec::new());
    for now in start..start + 7200 {
        if m.next_dial_candidates(now, 8, 5, &bl).is_empty() {
            continue;
        }
        dials.push(now);
        // The accept clears `fail_count`; the remote then closes, so nothing re-notes it.
        let out = PeerDirection::Outbound;
        let c = m.accept_connection(TOR, addr, TransportKind::Tcp, out, &bl)?;
        assert!(m.disconnect(c.id).is_some());
    }
    let gaps: Vec<i64> = dials
        .iter()
        .zip(dials.iter().skip(1))
        .map(|(a, b)| b - a)
        .collect();
    assert_eq!(gaps, [300, 600, 1200, 1800, 1800], "{dials:?}");
    assert_eq!(retries(&mut m), (6, 5));
    Ok(())
}

#[test]
fn retry_hold_escalates_to_the_cap_and_undo_takes_one_step_back() {
    let mut cd = SeedCooldown::new(0, 1);
    let mut now = 0;
    for minutes in [5, 10, 20, 30, 30] {
        cd.retry(now);
        assert_eq!(cd.until - now, minutes * 60);
        now = cd.until;
    }
    let mut cd = SeedCooldown::new(0, 1);
    cd.retry(0);
    cd.retry(300);
    assert_eq!(cd.undo_retry(300), Some(true));
    cd.retry(300);
    assert_eq!(cd.until, 300 + 600);
}

#[test]
fn undone_retry_is_due_again_and_uncounted() -> Result<(), EngineError> {
    let (mut m, bl, addr) = setup()?;
    m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
    let first = SEED_COOLDOWN_MAX_SEC;
    for now in [first, first + SEED_COOLDOWN_MIN_SEC] {
        assert_eq!(m.next_dial_candidates(now, 8, 5, &bl).len(), 1);
        m.undo_dial_attempt(TOR, addr, now - 1);
        assert!(m.next_dial_candidates(now, 8, 5, &bl).is_empty());
        m.undo_dial_attempt(TOR, addr, now);
        m.undo_dial_attempt(TOR, addr, now);
        assert_eq!(m.next_dial_candidates(now, 8, 5, &bl).len(), 1);
    }
    assert_eq!(retries(&mut m), (2, 1));
    Ok(())
}

#[test]
fn retries_and_undo_never_extend_the_drop_history() {
    let mut cd = SeedCooldown::new(1_000, 2);
    let edge = 1_000 + SEED_COOLDOWN_REPEAT_SEC;
    assert!(!cd.retry(edge - 1));
    assert_eq!(cd.until, edge - 1 + SEED_COOLDOWN_MIN_SEC);
    assert!(!cd.stale(edge + 1));
    assert_eq!((cd.hits_at(edge), cd.hits_at(edge + 1)), (2, 0));
    assert_eq!(cd.undo_retry(edge - 1), Some(false));
    assert_eq!(cd, SeedCooldown::new(1_000, 2));
    assert!(!cd.stale(edge) && cd.stale(edge + 1));
}

#[test]
fn long_idle_candidate_is_dialed_fresh() -> Result<(), EngineError> {
    let (mut m, bl, addr) = setup()?;
    m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
    let first = SEED_COOLDOWN_MAX_SEC;
    assert_eq!(m.next_dial_candidates(first, 8, 5, &bl).len(), 1);
    let later = first + 12 * 3600;
    assert_eq!(m.next_dial_candidates(later, 8, 5, &bl).len(), 1);
    assert_eq!(retries(&mut m), (1, 0));
    assert!(m.swarm(TOR).is_some_and(|s| s.seed_cooldowns.is_empty()));
    Ok(())
}

#[test]
fn inbound_drop_after_old_history_starts_the_short_hold() -> Result<(), EngineError> {
    let (mut m, bl, addr) = setup()?;
    m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 0);
    // Retries keep the entry alive until the drop itself is too old to count.
    let (mut now, mut hold) = (SEED_COOLDOWN_MAX_SEC, SEED_COOLDOWN_MIN_SEC);
    while now <= SEED_COOLDOWN_MAX_SEC + SEED_COOLDOWN_REPEAT_SEC {
        assert_eq!(m.next_dial_candidates(now, 8, 5, &bl).len(), 1);
        now += hold;
        hold = (hold * 2).min(SEED_COOLDOWN_REPEAT_SEC);
    }
    m.note_redundant_seed(TOR, addr, PeerDirection::Inbound, now);
    let due = now + SEED_COOLDOWN_MAX_SEC;
    assert_eq!(m.next_dial_candidates(due, 8, 5, &bl).len(), 1);
    Ok(())
}

#[test]
fn seed_cooldown_retained_across_rediscovery_and_reset_cleared_only_when_incomplete()
-> Result<(), EngineError> {
    let (mut m, bl, addr) = setup()?;
    m.note_redundant_seed(TOR, addr, PeerDirection::Outbound, 100);
    m.add_candidate(TOR, addr, PeerSource::Pex, &bl)?;
    m.reset_candidates(TOR);
    m.set_torrent_state(TOR, true, true);
    assert!(m.next_dial_candidates(110, 8, 5, &bl).is_empty());
    m.set_torrent_state(TOR, true, false);
    assert_eq!(m.next_dial_candidates(110, 8, 5, &bl).len(), 1);
    Ok(())
}
