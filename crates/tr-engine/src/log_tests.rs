#![forbid(unsafe_code)]

use std::time::{Duration, Instant};

use log::{Level, LevelFilter, Record};

use super::{LogRing, MAX_REPEAT, REPEAT_NOTICE, REPEAT_WINDOW, sanitize};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn emit(ring: &LogRing, level: Level, line: u32, message: &str, now: Instant) {
    ring.log_at_instant(
        &Record::builder()
            .level(level)
            .target("log_tests")
            .file(Some("log_tests.rs"))
            .line(Some(line))
            .args(format_args!("{message}"))
            .build(),
        now,
    );
}

#[test]
fn redacts_passkey_secret_proxy_url_and_trims_wrapped_urls() {
    for (msg, want) in [
        ("'https://t.test/secretpasskey/a'", "'https://t.test:443'"),
        ("proxy_url=socks5h://u:p@127.0.0.1:9050", "[redacted]"),
        ("PROXY-URL: http://u:p@1.1:80", "PROXY-URL: [redacted]"),
        ("a passkey=1 secret: 2", "a [redacted] secret: [redacted]"),
        ("t ('https://u:p@t.test:80/p').", "t ('https://t.test:80')."),
        ("passkey = abc", "[redacted] = [redacted]"),
        ("secret = xyz", "[redacted] = [redacted]"),
        ("proxy_url = http://u:p@1.1:80", "[redacted] = [redacted]"),
        ("proxy-url = socks5://u:p@1.1:9", "[redacted] = [redacted]"),
        ("passkey =abc", "[redacted] =[redacted]"),
        ("passkey : xyz", "[redacted] : [redacted]"),
    ] {
        assert_eq!(sanitize(msg), want, "{msg}");
    }
}

#[test]
fn repeat_budget_resets_after_one_hour_per_site() -> TestResult {
    let ring = LogRing::default();
    ring.set_queue_enabled(true);
    ring.set_level(LevelFilter::Info);
    let t0 = Instant::now();
    let max = usize::from(MAX_REPEAT);

    for _ in 0..(max + 5) {
        emit(&ring, Level::Warn, 10, "warn-a", t0);
    }
    let first = ring.drain();
    assert_eq!(first.len(), max + 1);
    assert_eq!(
        first.last().map(|e| e.message.as_str()),
        Some(REPEAT_NOTICE)
    );

    // One second before the 3600s window expires, the site is still suppressed.
    let before = t0
        .checked_add(REPEAT_WINDOW - Duration::from_secs(1))
        .ok_or("instant overflow")?;
    emit(&ring, Level::Warn, 10, "warn-a", before);
    assert!(ring.drain().is_empty());

    // A distinct site starts its own independent hourly window halfway through.
    let mid = t0
        .checked_add(Duration::from_secs(1800))
        .ok_or("instant overflow")?;
    for _ in 0..(max + 3) {
        emit(&ring, Level::Error, 20, "err-b", mid);
    }
    assert_eq!(ring.drain().len(), max + 1);

    // At exactly +3600s, site 10 resets while site 20 remains suppressed.
    let at_hour = t0.checked_add(REPEAT_WINDOW).ok_or("instant overflow")?;
    for _ in 0..(max + 2) {
        emit(&ring, Level::Warn, 10, "warn-a", at_hour);
    }
    emit(&ring, Level::Error, 20, "err-b", at_hour);
    let after_hour = ring.drain();
    assert_eq!(after_hour.len(), max + 1);
    assert!(after_hour.iter().all(|e| e.message != "err-b"));

    // Site 20 resets once its own 3600s window elapses.
    let at_b_reset = mid.checked_add(REPEAT_WINDOW).ok_or("instant overflow")?;
    emit(&ring, Level::Error, 20, "err-b", at_b_reset);
    assert_eq!(ring.drain().len(), 1);

    // Info logs are never subject to the warn/error repeat cap.
    for _ in 0..(max + 5) {
        emit(&ring, Level::Info, 10, "info-a", at_hour);
    }
    assert_eq!(ring.drain().len(), max + 5);
    Ok(())
}

#[test]
fn register_and_set_level_sync_log_max_level() -> TestResult {
    let ring = LogRing::default();
    ring.set_queue_enabled(true);
    ring.set_level(LevelFilter::Warn);
    ring.register()?;
    assert_eq!(log::max_level(), LevelFilter::Warn);

    // An unregistered ring must not clobber the registered logger's max level.
    let other = LogRing::default();
    other.set_level(LevelFilter::Trace);
    assert_eq!(log::max_level(), LevelFilter::Warn);

    ring.set_level(LevelFilter::Debug);
    assert_eq!(log::max_level(), LevelFilter::Debug);
    ring.clone().set_level(LevelFilter::Off);
    assert_eq!(log::max_level(), LevelFilter::Off);
    ring.set_level(LevelFilter::Error);
    assert_eq!(log::max_level(), LevelFilter::Error);
    Ok(())
}
