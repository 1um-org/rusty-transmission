//! Applies the outcome of a dispatched announce to its tier.

use super::{
    AnnounceEvent, AnnounceUpdate, Announcer, DueAnnounce, MANUAL_INTERVAL, TrackerFailure, at,
};
use crate::seams::RngMode;

impl Announcer {
    pub fn finish_announce(
        &mut self,
        request: &DueAnnounce,
        result: Result<AnnounceUpdate, TrackerFailure<'_>>,
        now: i64,
        rng: &mut RngMode,
    ) -> bool {
        self.finish_announce_with_cause(request, result, now, rng, None)
    }

    pub fn finish_announce_with_cause(
        &mut self,
        request: &DueAnnounce,
        result: Result<AnnounceUpdate, TrackerFailure<'_>>,
        now: i64,
        rng: &mut RngMode,
        cause: Option<&str>,
    ) -> bool {
        let (unix, now) = (now, self.mono(now));
        let Some(tier) = self.tiers.get_mut(&request.tier) else {
            return false;
        };
        if tier.announcing != Some((request.sequence, request.event)) {
            return false;
        }
        tier.announcing = None;
        if request.retired.is_some() {
            return self.finish_retired(request, result, unix, now, cause);
        }
        let (msg, ok) = match &result {
            Ok(_) => ("Success", true),
            Err(f) => (f.message, false),
        };
        tier.record_announce(unix, msg, ok);
        match result {
            Ok(update) => {
                tier.accept_transfer(request);
                tier.last_error = None;
                tier.announce_success(request.event, update, now, self.scrape_paused);
            }
            Err(failure) => {
                tier.last_error = Some(failure.message.to_owned());
                let retry = tier.fail(rng).max(failure.retry_after);
                if !failure.unregistered()
                    && (tier.running
                        || matches!(
                            request.event,
                            AnnounceEvent::Completed | AnnounceEvent::Stopped
                        ))
                {
                    tier.events.push_front(request.event);
                    tier.announce_at = at(now, retry);
                }
                tier.manual_at = at(now, MANUAL_INTERVAL);
                let reason = cause.unwrap_or(failure.message);
                if let Some(msg) = self.record_tracker_warn(&request.url, "announce", reason, now) {
                    log::warn!("{msg}");
                }
            }
        }
        self.reindex(request.tier);
        true
    }

    /// The old row's `stopped` is tried once, on a tracker that may no longer be listed, so its
    /// outcome never touches the replacement trackers or holds back their `started`.
    fn finish_retired(
        &mut self,
        request: &DueAnnounce,
        result: Result<AnnounceUpdate, TrackerFailure<'_>>,
        unix: i64,
        now: i64,
        cause: Option<&str>,
    ) -> bool {
        let Some(tier) = self.tiers.get_mut(&request.tier) else {
            return false;
        };
        tier.retiring = None;
        let failure = result.err();
        let msg = failure.as_ref().map_or("Success", |f| f.message);
        tier.record_announce(unix, msg, failure.is_none());
        // A tier the new list does not have existed only to send this `stopped`.
        if tier.trackers.is_empty() {
            self.tiers.remove(&request.tier);
        }
        if let Some(failure) = failure {
            let reason = cause.unwrap_or(failure.message);
            if let Some(msg) = self.record_tracker_warn(&request.url, "announce", reason, now) {
                log::warn!("{msg}");
            }
        }
        self.reindex(request.tier);
        true
    }
}
