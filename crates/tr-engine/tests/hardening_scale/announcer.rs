use std::time::{Duration, Instant};

use tr_codec::metainfo::AnnounceList;
use tr_engine::discovery::announcer::{
    AnnounceEvent, AnnounceUpdate, Announcer, MAX_ANNOUNCES_PER_TICK,
};
use tr_engine::seams::RngMode;

use super::common::{TestResult, hash};

const N: u32 = 10_000;
const NOW: i64 = 1_000_000;

fn tiers(n: u32) -> AnnounceList {
    AnnounceList::from_tiers(&[
        vec![format!("http://10.0.{}.{}:6969/announce", n / 250, n % 250)],
        vec![
            format!("http://10.1.{}.{}:6969/announce", n / 250, n % 250),
            "http://10.2.0.1:6969/announce".to_owned(),
        ],
    ])
}

#[test]
fn ten_thousand_torrents_with_tiers_tick_fast_and_drain() -> TestResult {
    let start = Instant::now();
    let mut announcer = Announcer::new(false);
    for n in 0..N {
        announcer.register(hash(n), &tiers(n), NOW);
        announcer.queue_event(hash(n), AnnounceEvent::Started, NOW);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut rng = RngMode::Seeded(7);
    let mut ticks = 0;
    // Repeated ticks must drain every torrent's first tier with bounded per-tick work.
    while seen.len() < N as usize && ticks < 200 {
        let batch = announcer.tick(NOW);
        assert!(batch.announces.len() <= 500, "per-tick budget exceeded");
        assert!(
            !batch.announces.is_empty(),
            "scheduler stalled at {}",
            seen.len()
        );
        for due in &batch.announces {
            seen.insert(due.tier.info_hash);
            let update = AnnounceUpdate {
                interval: 1800,
                ..AnnounceUpdate::default()
            };
            announcer.finish_announce(due, Ok(update), NOW, &mut rng);
        }
        ticks += 1;
    }
    assert_eq!(seen.len(), N as usize);
    assert!(ticks > 1 && ticks < 200, "ticks={ticks}");
    const { assert!(MAX_ANNOUNCES_PER_TICK < 500) };
    // Everything is now scheduled in the future: an immediate tick announces nothing.
    assert!(announcer.tick(NOW).announces.is_empty());
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "announcer took {:?}",
        start.elapsed()
    );
    Ok(())
}

#[test]
fn removing_ten_thousand_torrents_is_fast() -> TestResult {
    let mut announcer = Announcer::new(true);
    for n in 0..N {
        announcer.register(hash(n), &tiers(n), NOW);
    }
    let start = Instant::now();
    for n in 0..N {
        announcer.remove(hash(n));
    }
    assert!(start.elapsed() < Duration::from_secs(10));
    let batch = announcer.tick(NOW + 10_000);
    assert!(batch.announces.is_empty() && batch.scrapes.is_empty());
    Ok(())
}
