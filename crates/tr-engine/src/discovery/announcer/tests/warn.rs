//! Tracker warning redaction and suppression.

use super::*;

#[test]
fn tracker_warn_uses_group_id_phase_bounded_cause_and_hourly_suppression()
-> Result<(), &'static str> {
    let url_a = "https://Secret-Tracker.example/announce?passkey=TOPSECRET";
    let url_a_scrape = "https://secret-tracker.example:443/scrape?passkey=OTHER";
    let url_b = "udp://other-tracker.example:6969/announce";
    let gid_a = tracker_group_id(url_a);
    let gid_b = tracker_group_id(url_b);
    assert!(gid_a.starts_with("tracker-") && gid_a.len() == 16);
    assert_eq!(gid_a, tracker_group_id(url_a_scrape));
    assert_ne!(gid_a, gid_b);
    assert!(!gid_a.contains("secret") && !gid_a.contains("TOPSECRET"));

    let mut ann = Announcer::new(true);
    let m1 = ann
        .record_tracker_warn(url_a, "announce", "HTTP status 503", 100)
        .ok_or("first warn")?;
    assert!(m1.contains("announce"));
    assert!(m1.contains(&gid_a));
    assert!(m1.contains("HTTP status 503"));
    assert!(!m1.contains("Secret-Tracker") && !m1.contains("TOPSECRET"));

    // Subsequent failures within 1 hour for group A are suppressed and counted.
    for t in [110, 500, 3699] {
        assert!(
            ann.record_tracker_warn(url_a_scrape, "scrape", "HTTP status 503", t)
                .is_none()
        );
    }
    assert_eq!(ann.warn_suppressed_count(url_a), 3);

    // Group B has an independent suppression window.
    let mb = ann
        .record_tracker_warn(url_b, "announce", "tracker request timed out", 200)
        .ok_or("group b warn")?;
    assert!(mb.contains(&gid_b) && mb.contains("announce"));

    // At +3600s, group A rolls over and reports the previous hour's suppressed total.
    let m2 = ann
        .record_tracker_warn(url_a, "scrape", "HTTP status 502", 3700)
        .ok_or("rollover warn")?;
    assert!(m2.contains("scrape"));
    assert!(m2.contains(&gid_a));
    assert!(m2.contains("HTTP status 502"));
    assert!(m2.contains("suppressed=3"));
    assert_eq!(ann.warn_suppressed_count(url_a), 0);

    // Raw URLs inside reason text are never echoed into WARN messages.
    let redacted = ann
        .record_tracker_warn(
            url_b,
            "announce",
            "https://leaked.example/passkey=1234",
            3800,
        )
        .ok_or("redacted warn")?;
    assert!(!redacted.contains("leaked.example") && !redacted.contains("1234"));
    Ok(())
}
