use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;

use super::TrackerErrorKind as E;
use crate::discovery::announcer::{AnnounceEvent, Announcer, TrackerFailure};
use crate::seams::RngMode;

#[test]
fn timeout_sets_last_announce_timed_out_and_unregistered_stops_retry()
-> Result<(), Box<dyn std::error::Error>> {
    let mut ann = Announcer::new(false);
    let list = AnnounceList::from_tiers(&[vec!["http://t.example/announce".into()]]);
    let (h1, h2) = (InfoHash::from_bytes([1; 20]), InfoHash::from_bytes([2; 20]));
    let mut rng = RngMode::Seeded(9);
    for (h, kind) in [(h1, E::TimedOut), (h2, E::UnregisteredTorrent)] {
        ann.register(h, &list, 100);
        ann.queue_event(h, AnnounceEvent::Started, 100);
        let due = ann.tick(100).announces.pop().ok_or("due")?;
        let f = TrackerFailure {
            message: kind.as_str(),
            retry_after: 0,
        };
        assert!(ann.finish_announce(&due, Err(f), 105, &mut rng));
    }
    let stats = ann.tracker_stats(h1);
    let last = stats
        .first()
        .and_then(|s| s.last_announce.as_ref())
        .ok_or("last")?;
    assert!(last.timed_out && !last.succeeded);
    let due_later = ann.tick(10_000).announces;
    assert!(due_later.iter().any(|a| a.tier.info_hash == h1));
    assert!(due_later.iter().all(|a| a.tier.info_hash != h2));
    Ok(())
}
