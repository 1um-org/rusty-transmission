use crate::discovery::announcer::{AnnounceUpdate, ScrapeUpdate, TrackerCounts};
use crate::discovery::tracker_http::{parse_announce, parse_scrape};
use crate::net::FamilyPolicy;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_discovery::TrackerJob;

impl SessionActor {
    pub(in crate::session::actor) fn tracker_http_result(
        &mut self,
        job: TrackerJob,
        bytes: Vec<u8>,
    ) {
        match job {
            TrackerJob::Announce(job) => {
                let v6 = self.network.discovery.policy.family_policy() == FamilyPolicy::DualStack;
                let Ok(response) = parse_announce(&bytes, v6) else {
                    return self.tracker_failed(TrackerJob::Announce(job));
                };
                if response.failure.is_some() {
                    return self.tracker_failed(TrackerJob::Announce(job));
                }
                let counts = TrackerCounts {
                    seeders: response.complete,
                    leechers: response.incomplete,
                    downloads: response.downloaded,
                    downloaders: None,
                };
                self.tracker_announced(
                    job,
                    AnnounceUpdate {
                        interval: response.interval.unwrap_or(1800),
                        min_interval: response.min_interval.unwrap_or(0),
                        counts,
                        tracker_id: response.tracker_id,
                    },
                    response.peers.into_iter().chain(response.peers6),
                );
            }
            TrackerJob::Scrape(job) => {
                let Ok(response) = parse_scrape(&bytes) else {
                    return self.tracker_failed(TrackerJob::Scrape(job));
                };
                if response.failure.is_some() {
                    return self.tracker_failed(TrackerJob::Scrape(job));
                }
                let rows = response
                    .files
                    .into_iter()
                    .map(|(hash, row)| {
                        (
                            hash,
                            TrackerCounts {
                                seeders: row.complete,
                                leechers: row.incomplete,
                                downloads: row.downloaded,
                                downloaders: row.downloaders,
                            },
                        )
                    })
                    .collect();
                self.tracker_scraped(
                    job,
                    ScrapeUpdate {
                        min_interval: response.min_interval.unwrap_or(0),
                        rows,
                    },
                );
            }
        }
    }
}
