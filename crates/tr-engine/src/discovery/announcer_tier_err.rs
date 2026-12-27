use crate::discovery::announcer::TrackerFailure;
use crate::seams::RngMode;

#[cfg(test)]
use super::Tracker;
use super::{Tier, retry_delay};

impl Tier {
    pub(in crate::discovery::announcer) fn fail(&mut self, rng: &mut RngMode) -> u64 {
        if let Some(mut tracker) = self.trackers.pop_front() {
            tracker.failures = tracker.failures.saturating_add(1);
            self.trackers.push_back(tracker);
        }
        self.announce_interval = None;
        self.manual_interval = None;
        let failures = self.trackers.front().map_or(0, |tracker| tracker.failures);
        retry_delay(
            failures,
            if failures >= 2 {
                rng.next_u64().unwrap_or_default() % 60
            } else {
                0
            },
        )
    }

    /// Back off a failed scrape without rotating or resetting a working announce tier.
    pub(super) fn scrape_fail(&mut self, rng: &mut RngMode) -> u64 {
        let failures = self.trackers.front_mut().map_or(0, |tracker| {
            tracker.scrape_failures = tracker.scrape_failures.saturating_add(1);
            tracker.scrape_failures
        });
        retry_delay(
            failures,
            if failures >= 2 {
                rng.next_u64().unwrap_or_default() % 60
            } else {
                0
            },
        )
    }
}

impl TrackerFailure<'_> {
    pub(in crate::discovery::announcer) fn unregistered(&self) -> bool {
        let message = self.message.to_ascii_lowercase();
        message.contains("unregistered torrent") || message.contains("torrent not registered")
    }

    pub(super) fn scrape_too_long(&self) -> bool {
        let message = self.message.to_ascii_lowercase();
        [
            "bad request",
            "get string too long",
            "uri too long",
            "scrape too long",
        ]
        .iter()
        .any(|text| message.contains(text))
    }
}

#[cfg(test)]
mod tests {
    use tr_codec::InfoHash;
    use tr_codec::metainfo::{AnnounceEntry, AnnounceList};

    use super::*;
    use crate::discovery::announcer::{
        AnnounceEvent, AnnounceUpdate, Announcer, ScrapeUpdate, TierKey,
    };

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn hash(n: u8) -> InfoHash {
        InfoHash::from_bytes([n; 20])
    }

    fn trackers(urls: &[&str]) -> AnnounceList {
        AnnounceList::from_tiers(&[urls.iter().map(|url| (*url).to_owned()).collect()])
    }

    #[test]
    fn due_at_ignores_scrape_at_for_unscrapable_tracker() -> TestResult {
        let mut tier = Tier::default();
        tier.trackers.push_back(Tracker::new(&AnnounceEntry {
            announce: "https://tracker.test/stream".into(),
            scrape: None,
            tier: 0,
            id: 1,
        }));
        tier.scrape_at = Some(100);
        assert_eq!(tier.due_at(), None);

        tier.enqueue(AnnounceEvent::None, 500);
        assert_eq!(tier.due_at(), Some(500));

        tier.trackers.push_front(Tracker::new(&AnnounceEntry {
            announce: "https://tracker.test/announce".into(),
            scrape: None,
            tier: 0,
            id: 2,
        }));
        assert_eq!(tier.due_at(), Some(100));
        tier.events.clear();
        assert_eq!(tier.due_at(), Some(100));

        let mut announcer = Announcer::new(true);
        let list = trackers(&["https://tracker.test/stream"]);
        announcer.register(hash(1), &list, 100);
        let idle = announcer.tick(100);
        assert!(idle.scrapes.is_empty());
        assert!(idle.announces.is_empty());

        announcer.queue_event(hash(1), AnnounceEvent::Started, 100);
        let req = announcer.tick(100).announces.pop().ok_or("started")?;
        let mut rng = RngMode::Seeded(7);
        assert!(announcer.finish_announce(
            &req,
            Ok(AnnounceUpdate {
                interval: 600,
                ..AnnounceUpdate::default()
            }),
            100,
            &mut rng,
        ));
        assert!(announcer.tick(100).scrapes.is_empty());
        assert!(announcer.tick(699).announces.is_empty());
        assert_eq!(announcer.tick(700).announces.len(), 1);
        Ok(())
    }

    #[test]
    fn scrape_too_long_steps_down_without_rotating_working_announce_tier() -> TestResult {
        let mut announcer = Announcer::new(true);
        let primary = "https://primary.test/announce";
        let backup = "https://backup.test/announce";
        let list = trackers(&[primary, backup]);
        let mut rng = RngMode::Seeded(19);

        announcer.register(hash(1), &list, 100);
        let init_scrape = announcer.tick(100).scrapes.pop().ok_or("init scrape")?;
        assert_eq!(
            announcer.finish_scrape(&init_scrape, Ok(ScrapeUpdate::default()), 100, &mut rng),
            1
        );

        announcer.queue_event(hash(1), AnnounceEvent::Started, 100);
        let started = announcer.tick(100).announces.pop().ok_or("started")?;
        assert_eq!(started.url, primary);
        assert!(announcer.finish_announce(
            &started,
            Ok(AnnounceUpdate {
                interval: 600,
                min_interval: 20,
                tracker_id: Some("tok-1".into()),
                ..AnnounceUpdate::default()
            }),
            100,
            &mut rng,
        ));
        announcer.request_scrape(
            TierKey {
                info_hash: hash(1),
                tier: 0,
            },
            100,
        );
        for n in 2..=61 {
            announcer.register(hash(n), &list, 100);
        }

        let batch = announcer.tick(100);
        let [big, small] = batch.scrapes.as_slice() else {
            return Err("expected 60 + 1 multiscrape batches".into());
        };
        assert_eq!((big.hashes.len(), small.hashes.len()), (60, 1));
        assert_eq!(big.url, "https://primary.test/scrape");

        let too_long = TrackerFailure {
            message: "scrape too long",
            retry_after: 0,
        };
        assert!(too_long.scrape_too_long());
        assert_eq!(
            announcer.finish_scrape(big, Err(too_long), 100, &mut rng),
            60
        );
        assert_eq!(
            announcer.finish_scrape(small, Ok(ScrapeUpdate::default()), 100, &mut rng),
            1
        );

        assert!(!announcer.manual_announce(hash(1), 119));
        assert!(announcer.manual_announce(hash(1), 120));
        let rescrape = announcer.tick(120);
        let sizes: Vec<_> = rescrape
            .scrapes
            .iter()
            .map(|req| req.hashes.len())
            .collect();
        assert_eq!(sizes, [55, 5]);
        assert!(
            rescrape
                .scrapes
                .iter()
                .all(|req| req.url == "https://primary.test/scrape")
        );
        for req in &rescrape.scrapes {
            announcer.finish_scrape(req, Ok(ScrapeUpdate::default()), 120, &mut rng);
        }

        let manual = announcer
            .tick(120)
            .announces
            .pop()
            .ok_or("manual announce")?;
        assert_eq!(manual.url, primary);
        assert_eq!(manual.tracker_token.as_deref(), Some("tok-1"));
        Ok(())
    }

    #[test]
    fn generic_scrape_failure_does_not_rotate_working_announce_tier() -> TestResult {
        let mut announcer = Announcer::new(true);
        let primary = "https://primary.test/announce";
        let backup = "https://backup.test/announce";
        let list = trackers(&[primary, backup]);
        let mut rng = RngMode::Seeded(23);

        announcer.register(hash(9), &list, 100);
        let scrape = announcer.tick(100).scrapes.pop().ok_or("scrape")?;
        assert_eq!(scrape.url, "https://primary.test/scrape");
        let failure = TrackerFailure {
            message: "tracker request failed",
            retry_after: 0,
        };
        assert!(!failure.scrape_too_long());
        assert_eq!(
            announcer.finish_scrape(&scrape, Err(failure), 100, &mut rng),
            1
        );

        announcer.queue_event(hash(9), AnnounceEvent::Started, 100);
        let announce = announcer.tick(100).announces.pop().ok_or("announce")?;
        assert_eq!(announce.url, primary);
        Ok(())
    }

    #[test]
    fn rotation_uses_next_tracker_failure_count_and_backs_off_when_all_fail() -> TestResult {
        let mut announcer = Announcer::new(false);
        let primary = "https://primary.test/announce";
        let backup = "https://backup.test/announce";
        let list = trackers(&[primary, backup]);
        let mut rng = RngMode::Seeded(5);
        let fail = TrackerFailure {
            message: "tracker request timed out",
            retry_after: 0,
        };

        announcer.register(hash(10), &list, 100);
        announcer.queue_event(hash(10), AnnounceEvent::Started, 100);

        // Primary fails (1st) -> rotates to fresh backup (failures == 0) -> immediate retry.
        let r1 = announcer.tick(100).announces.pop().ok_or("r1")?;
        assert_eq!(r1.url, primary);
        assert!(announcer.finish_announce(&r1, Err(TrackerFailure { ..fail }), 100, &mut rng,));
        let r2 = announcer.tick(100).announces.pop().ok_or("r2")?;
        assert_eq!(r2.url, backup);

        // Backup also fails (1st) -> rotates back to primary (failures == 1) -> 20s backoff.
        assert!(announcer.finish_announce(&r2, Err(TrackerFailure { ..fail }), 100, &mut rng,));
        assert!(announcer.tick(119).announces.is_empty());
        let r3 = announcer.tick(120).announces.pop().ok_or("r3")?;
        assert_eq!(r3.url, primary);

        // Primary fails (2nd) -> rotates to backup (failures == 1) -> 20s backoff.
        assert!(announcer.finish_announce(&r3, Err(TrackerFailure { ..fail }), 120, &mut rng,));
        assert!(announcer.tick(139).announces.is_empty());
        let r4 = announcer.tick(140).announces.pop().ok_or("r4")?;
        assert_eq!(r4.url, backup);

        // Backup fails (2nd) -> rotates to primary (failures == 2) -> >= 300s backoff.
        assert!(announcer.finish_announce(&r4, Err(fail), 140, &mut rng));
        assert!(announcer.tick(140 + 299).announces.is_empty());
        assert_eq!(announcer.tick(140 + 360).announces.len(), 1);
        Ok(())
    }
}
