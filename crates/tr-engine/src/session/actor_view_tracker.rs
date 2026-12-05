use crate::discovery::announcer::{AnnounceUpdate, ScrapeUpdate, TrackerCounts, TrackerFailure};
use crate::discovery::tracker_http::{parse_announce, parse_scrape};
use crate::net::FamilyPolicy;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_discovery::TrackerJob;

impl SessionActor {
    pub(super) fn tracker_failed(&mut self, job: TrackerJob) {
        self.tracker_failed_with_message(job, None);
    }

    pub(super) fn tracker_failed_with_message(&mut self, job: TrackerJob, message: Option<&str>) {
        let failure = TrackerFailure {
            message: sanitized_tracker_message(message),
            retry_after: 0,
        };
        let now = self.inbox.seams.clock.now_unix();
        let rng = &mut self.inbox.seams.rng;
        let announcer = &mut self.network.discovery.announcer;
        match job {
            TrackerJob::Announce(job) => {
                announcer.finish_announce(&job, Err(failure), now, rng);
            }
            TrackerJob::Scrape(job) => {
                announcer.finish_scrape(&job, Err(failure), now, rng);
            }
        }
    }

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
                    return self.tracker_failed_with_message(
                        TrackerJob::Announce(job),
                        response.failure.as_deref(),
                    );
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
                    return self.tracker_failed_with_message(
                        TrackerJob::Scrape(job),
                        response.failure.as_deref(),
                    );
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

fn sanitized_tracker_message(message: Option<&str>) -> &'static str {
    let Some(message) = message else {
        return "tracker request failed";
    };
    let lower = message.to_ascii_lowercase();
    if lower.contains("unregistered torrent") || lower.contains("torrent not registered") {
        "unregistered torrent"
    } else if lower.contains("scrape") && lower.contains("too long") {
        "scrape too long"
    } else {
        "tracker request failed"
    }
}
