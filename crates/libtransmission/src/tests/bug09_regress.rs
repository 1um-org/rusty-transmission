// BUG-09 tests (not translated from upstream; no line format, no ledger row): the request timeout scales with the
// download limit so a queued block is not cancelled before the limited link can deliver it.
use crate::peer_msgs::request_timeout_secs_for;

const BLOCK: u64 = 16 * 1024;

#[test]
fn bug09_no_limit_keeps_base_timeout() {
    assert_eq!(request_timeout_secs_for(None, 32), 25);
    assert_eq!(request_timeout_secs_for(None, 2000), 25);
    assert_eq!(request_timeout_secs_for(Some(0), 32), 25);
}

#[test]
fn bug09_limit_scales_timeout_with_queue_drain_time() {
    // 32 blocks (512 KiB) at 10 KiB/s need 52 s: the timeout must exceed that, not stay 25 s.
    let t = request_timeout_secs_for(Some(10 * 1024), 32);
    assert!(t > 52, "timeout {t} does not cover the 52 s drain time");
    assert_eq!(t, 25 + 52);
}

#[test]
fn bug09_fast_limit_adds_at_most_a_second_and_is_capped() {
    assert_eq!(request_timeout_secs_for(Some(100 * BLOCK * 1024), 32), 26);
    assert_eq!(request_timeout_secs_for(Some(1), 2000), 600);
}
