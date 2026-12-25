use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;

use super::announcer::{
    AnnounceEvent, AnnounceUpdate, Announcer, ScrapeUpdate, TierKey, TrackerFailure,
    filter_tracker_peers, retry_delay,
};
use super::blocklist::Blocklist;
use super::{DiscoveryPolicy, DiscoveryToggles};
use crate::net::bind::BindAddresses;
use crate::seams::{PrivacyProfile, RngMode};

#[path = "tracker_transport_tests.rs"]
mod transport;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;

fn hash(n: u8) -> InfoHash {
    InfoHash::from_bytes([n; 20])
}

fn trackers(urls: &[&str]) -> AnnounceList {
    AnnounceList::from_tiers(&[urls.iter().map(|url| (*url).to_owned()).collect()])
}

#[test]
fn scheduler_prioritizes_stop_and_dispatches_twenty_per_tick() -> TestResult {
    let mut announcer = Announcer::new(false);
    let trackers = trackers(&["https://tracker.test/stream"]);
    for n in 1..=23 {
        announcer.register(hash(n), &trackers, 100);
        announcer.queue_event(hash(n), AnnounceEvent::Started, 100);
    }
    announcer.queue_event(hash(23), AnnounceEvent::Completed, 100);
    announcer.queue_event(hash(23), AnnounceEvent::Stopped, 100);
    let batch = announcer.tick(100);
    assert_eq!(batch.announces.len(), 20);
    let first = batch.announces.first().ok_or("priority event")?;
    assert_eq!(first.tier.info_hash, hash(23));
    assert_eq!(first.event, AnnounceEvent::Completed);
    let overflow = announcer.tick(100);
    assert_eq!(overflow.announces.len(), 3);
    assert_eq!(announcer.tick(100).announces.len(), 0);
    let mut rng = RngMode::Seeded(9);
    assert!(announcer.finish_announce(first, Ok(AnnounceUpdate::default()), 100, &mut rng));
    let stop = announcer.tick(100).announces.pop().ok_or("queued stop")?;
    assert_eq!(stop.tier.info_hash, hash(23));
    assert_eq!(stop.event, AnnounceEvent::Stopped);
    Ok(())
}

#[test]
fn scheduler_rotates_then_reuses_successful_tracker_with_token_and_manual_interval() -> TestResult {
    let mut announcer = Announcer::new(false);
    let failed = "https://first.test/source?passkey=secret";
    let promoted = "https://next.test:8443/private/path?key=secret";
    let list = trackers(&[failed, promoted]);
    let hash = hash(7);
    let mut rng = RngMode::Seeded(22);
    announcer.register(hash, &list, 100);
    announcer.queue_event(hash, AnnounceEvent::Started, 100);
    let first = announcer.tick(100).announces.pop().ok_or("first tracker")?;
    assert_eq!(first.url, failed);
    assert_eq!(first.log_name(), "https://first.test:443");
    let error = TrackerFailure {
        message: "connect timed out",
        retry_after: 0,
    };
    assert!(announcer.finish_announce(&first, Err(error), 100, &mut rng));
    let second = announcer
        .tick(100)
        .announces
        .pop()
        .ok_or("fallback tracker")?;
    assert_eq!(second.url, promoted);
    assert_eq!(second.log_name(), "https://next.test:8443");
    assert!(announcer.finish_announce(
        &second,
        Ok(AnnounceUpdate {
            interval: 50,
            min_interval: 20,
            tracker_id: Some("server-token".into()),
            ..AnnounceUpdate::default()
        }),
        100,
        &mut rng
    ));
    assert!(!announcer.manual_announce(hash, 119));
    assert!(announcer.manual_announce(hash, 120));
    let manual = announcer
        .tick(120)
        .announces
        .pop()
        .ok_or("manual request")?;
    assert_eq!(manual.url, promoted);
    assert_eq!(manual.tracker_token.as_deref(), Some("server-token"));
    assert_eq!(manual.event, AnnounceEvent::None);
    announcer.register(hash, &list, 121);
    assert!(!announcer.finish_announce(&manual, Ok(AnnounceUpdate::default()), 121, &mut rng));
    Ok(())
}

#[test]
fn retry_steps_and_tracker_requested_retry_are_applied() -> TestResult {
    let delays: Vec<_> = (0..=7).map(|failures| retry_delay(failures, 17)).collect();
    assert_eq!(delays, [0, 20, 317, 917, 1817, 3617, 7217, 7217]);
    let mut announcer = Announcer::new(false);
    let hash = hash(8);
    let mut rng = RngMode::Seeded(3);
    announcer.register(hash, &trackers(&["http://tracker.test/message"]), 100);
    announcer.queue_event(hash, AnnounceEvent::Started, 100);
    let first = announcer
        .tick(100)
        .announces
        .pop()
        .ok_or("initial request")?;
    let failure = TrackerFailure {
        message: "Retry Later",
        retry_after: 40,
    };
    assert!(announcer.finish_announce(&first, Err(failure), 100, &mut rng));
    assert!(announcer.tick(139).announces.is_empty());
    let second = announcer.tick(140).announces.pop().ok_or("retry")?;
    let failure = TrackerFailure {
        message: "TORRENT NOT REGISTERED",
        retry_after: 0,
    };
    assert!(announcer.finish_announce(&second, Err(failure), 140, &mut rng));
    assert!(announcer.tick(i64::MAX).announces.is_empty());
    Ok(())
}

#[test]
fn multiscrape_groups_urls_and_steps_down_once_for_the_failing_batch() -> TestResult {
    let mut announcer = Announcer::new(true);
    let list = trackers(&["https://tracker.test/private/announce?passkey=secret"]);
    for n in 1..=61 {
        announcer.register(hash(n), &list, 100);
    }
    let batch = announcer.tick(100);
    let [big, small] = batch.scrapes.as_slice() else {
        return Err("60 + 1 batch".into());
    };
    assert_eq!((big.hashes.len(), small.hashes.len()), (60, 1));
    assert_eq!(
        big.url,
        "https://tracker.test/private/scrape?passkey=secret"
    );
    assert_eq!(big.log_name(), "https://tracker.test:443");
    let mut rng = RngMode::Seeded(1);
    let failure = || TrackerFailure {
        message: "Request-URI Too Long",
        retry_after: 0,
    };
    assert_eq!(
        announcer.finish_scrape(big, Err(failure()), 100, &mut rng),
        60
    );
    assert_eq!(
        announcer.finish_scrape(big, Err(failure()), 100, &mut rng),
        0
    );
    assert_eq!(
        announcer.finish_scrape(small, Ok(ScrapeUpdate::default()), 100, &mut rng),
        1
    );
    assert!(announcer.tick(119).scrapes.is_empty());
    let rescrape = announcer.tick(120);
    let sizes: Vec<_> = rescrape
        .scrapes
        .iter()
        .map(|req| req.hashes.len())
        .collect();
    assert_eq!(sizes, [55, 5]);
    if let [batch_a, batch_b] = rescrape.scrapes.as_slice() {
        assert_eq!(
            announcer.finish_scrape(batch_b, Err(failure()), 120, &mut rng),
            5
        );
        assert_eq!(
            announcer.finish_scrape(batch_a, Err(failure()), 120, &mut rng),
            55
        );
    }
    let next = announcer.tick(500);
    let next_sizes: Vec<_> = next.scrapes.iter().map(|req| req.hashes.len()).collect();
    assert_eq!(next_sizes, [50, 10]);
    assert_eq!(
        announcer.counts(TierKey {
            info_hash: hash(1),
            tier: 0
        }),
        Some(Default::default())
    );
    Ok(())
}

#[test]
fn blocklist_reload_and_v4_only_tracker_peer_filter_are_transactional() -> TestResult {
    let mut blocklist = Blocklist::new(true);
    assert_eq!(blocklist.reload(b"192.0.2.0/24\r\n192.0.2.25/32\r\n")?, 1);
    let good = SocketAddr::from(([198, 51, 100, 9], 6881));
    let blocked = SocketAddr::from(([192, 0, 2, 25], 6881));
    let v6 = SocketAddr::from((Ipv6Addr::LOCALHOST, 6881));
    let mapped = SocketAddr::from((Ipv4Addr::new(192, 0, 2, 25).to_ipv6_mapped(), 6881));
    let profile = STRICT;
    let policy = DiscoveryPolicy::new(
        profile,
        BindAddresses::parse("192.0.2.31", "", profile)?,
        DiscoveryToggles::defaults_for(profile),
    );
    assert_eq!(
        filter_tracker_peers(policy, &blocklist, [blocked, good, v6, mapped]),
        [good]
    );
    let bin = blocklist.encode_v3();
    assert!(blocklist.reload(b"bad blocklist").is_err());
    assert!(blocklist.is_blocked(blocked.ip()));
    assert!(blocklist.is_blocked(mapped.ip()));
    let mut restored = Blocklist::new(true);
    assert_eq!(restored.reload(&tr_codec::gzip::encode(&bin))?, 1);
    assert!(restored.is_blocked(blocked.ip()));
    Ok(())
}

#[test]
fn tracker_replies_tolerate_trailing_bytes_cut_peers_and_legacy_charsets() -> TestResult {
    use super::tracker_http::{parse_announce, parse_scrape};
    for tail in [&b""[..], b"\n", b"\r\n", b"\0", b"<!-- cached -->"] {
        let body = [
            &b"d8:intervali120e5:peers6:\xc0\x00\x02\x09\x1a\xe1e"[..],
            tail,
        ]
        .concat();
        let reply = parse_announce(&body, true)?;
        assert_eq!(reply.interval, Some(120));
        assert_eq!(reply.peers, [SocketAddr::from(([192, 0, 2, 9], 6881))]);
        assert!(parse_scrape(&[&b"d5:filesdee"[..], tail].concat()).is_ok());
    }
    let cut = b"d5:peers8:\xc0\x00\x02\x09\x1a\xe1\x01\x026:peers63:abce";
    let cut = parse_announce(cut, true)?;
    assert_eq!((cut.peers.len(), cut.peers6.len()), (1, 0));
    // A Latin-1 rejection must stay a rejection instead of turning into a success.
    let refused = parse_announce(b"d14:failure reason4:non\xe9e", true)?;
    assert_eq!(refused.failure.as_deref(), Some("non\u{fffd}"));
    for bad in [
        &b""[..],
        b"<html></html>",
        b"i1e",
        b"d8:interval",
        b"\x1f\x8b\x08",
    ] {
        assert!(parse_announce(bad, true).is_err());
    }
    Ok(())
}
