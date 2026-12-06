#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceEntry, AnnounceList};
use tr_codec::url::Url;

use crate::torrent::peers_stats::{TrackerAttempt, TrackerState, TrackerTierStats};
use crate::view::object;

pub(in crate::view) fn tracker_list(announces: &[AnnounceEntry]) -> Value {
    let mut result = String::new();
    let mut last = None;
    for tracker in announces {
        if last.is_some_and(|tier| tier != tracker.tier) {
            result.push('\n');
        }
        result.push_str(&tracker.announce);
        result.push('\n');
        last = Some(tracker.tier);
    }
    result.into()
}

pub(in crate::view) fn trackers(announces: &[AnnounceEntry]) -> Value {
    Value::Array(
        announces
            .iter()
            .map(|tracker| {
                let url = Url::parse_tracker(&tracker.announce).ok();
                object([
                    ("announce", tracker.announce.as_str().into()),
                    ("id", tracker.id.into()),
                    (
                        "scrape",
                        tracker.scrape.as_deref().unwrap_or_default().into(),
                    ),
                    (
                        "sitename",
                        url.as_ref().map_or("", |url| url.sitename.as_str()).into(),
                    ),
                    ("tier", tracker.tier.into()),
                ])
            })
            .collect(),
    )
}

pub(in crate::view) fn tracker_stats(
    announces: &[AnnounceEntry],
    stats: &[TrackerTierStats],
) -> Value {
    let rows = if announces.is_empty() {
        stats.iter().map(tracker_stat).collect()
    } else {
        let mut tiers = BTreeSet::new();
        announces
            .iter()
            .map(|tracker| {
                let backup = !tiers.insert(tracker.tier);
                stats
                    .iter()
                    .find(|stats| stats.id == tracker.id)
                    .map_or_else(
                        || {
                            let url = Url::parse_tracker(&tracker.announce).ok();
                            let (host, sitename) = url
                                .map_or_else(<(String, String)>::default, |url| {
                                    (format!("{}:{}", url.host, url.port), url.sitename)
                                });
                            tracker_stat(&TrackerTierStats {
                                id: tracker.id,
                                tier: tracker.tier as usize,
                                announce_url: tracker.announce.clone(),
                                scrape_url: tracker.scrape.clone().unwrap_or_default(),
                                host_and_port: host,
                                backup,
                                sitename,
                                ..TrackerTierStats::default()
                            })
                        },
                        tracker_stat,
                    )
            })
            .collect()
    };
    Value::Array(rows)
}

fn tracker_stat(tracker: &TrackerTierStats) -> Value {
    let finished = |attempt: &&TrackerAttempt| attempt.finished_at != 0 && !tracker.backup;
    let announce = tracker.announce.last.as_ref().filter(finished);
    let scrape = tracker.scrape.last.as_ref().filter(finished);
    let state = |state| {
        if tracker.backup {
            TrackerState::Inactive
        } else {
            state
        }
    };
    let next = |at: Option<i64>, st| {
        if matches!(state(st), TrackerState::Waiting | TrackerState::Queued) {
            at.unwrap_or(0)
        } else {
            0
        }
    };
    let count = |count: Option<u32>| count.map_or(-1, i64::from);
    object([
        ("announce", tracker.announce_url.as_str().into()),
        (
            "announce_state",
            (state(tracker.announce.state) as u8).into(),
        ),
        ("download_count", count(tracker.downloads).into()),
        ("downloader_count", count(tracker.downloaders).into()),
        ("has_announced", announce.is_some().into()),
        ("has_scraped", scrape.is_some().into()),
        ("host", tracker.host_and_port.as_str().into()),
        ("id", tracker.id.into()),
        ("is_backup", tracker.backup.into()),
        (
            "last_announce_peer_count",
            announce
                .and(tracker.peers_in_last_announce)
                .unwrap_or_default()
                .into(),
        ),
        (
            "last_announce_result",
            announce.map_or("", |a| a.result.as_str()).into(),
        ),
        (
            "last_announce_start_time",
            tracker
                .announce
                .last
                .as_ref()
                .filter(|_| !tracker.backup)
                .map_or(0, |a| a.started_at)
                .into(),
        ),
        (
            "last_announce_succeeded",
            announce.is_some_and(|a| a.succeeded).into(),
        ),
        (
            "last_announce_time",
            announce.map_or(0, |a| a.finished_at).into(),
        ),
        (
            "last_announce_timed_out",
            announce.is_some_and(|a| a.timed_out).into(),
        ),
        (
            "last_scrape_result",
            scrape.map_or("", |a| a.result.as_str()).into(),
        ),
        (
            "last_scrape_start_time",
            tracker
                .scrape
                .last
                .as_ref()
                .filter(|_| !tracker.backup)
                .map_or(0, |a| a.started_at)
                .into(),
        ),
        (
            "last_scrape_succeeded",
            scrape.is_some_and(|a| a.succeeded).into(),
        ),
        (
            "last_scrape_time",
            scrape.map_or(0, |a| a.finished_at).into(),
        ),
        (
            "last_scrape_timed_out",
            scrape.is_some_and(|a| a.timed_out).into(),
        ),
        ("leecher_count", count(tracker.leechers).into()),
        (
            "next_announce_time",
            next(tracker.announce.next_at, tracker.announce.state).into(),
        ),
        (
            "next_scrape_time",
            next(tracker.scrape.next_at, tracker.scrape.state).into(),
        ),
        ("scrape", tracker.scrape_url.as_str().into()),
        ("scrape_state", (state(tracker.scrape.state) as u8).into()),
        ("seeder_count", count(tracker.seeders).into()),
        ("sitename", tracker.sitename.as_str().into()),
        ("tier", tracker.tier.into()),
    ])
}

pub(in crate::view) fn announce_entries(list: Option<&AnnounceList>) -> &[AnnounceEntry] {
    list.map_or(&[], AnnounceList::entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_views_populate_sitename() {
        let list =
            AnnounceList::from_tiers(&[vec!["http://tracker.example.com:80/announce".to_owned()]]);
        let t = trackers(list.entries());
        assert_eq!(
            t.pointer("/0/sitename").and_then(Value::as_str),
            Some("example")
        );
        let ts = tracker_stats(list.entries(), &[]);
        assert_eq!(
            ts.pointer("/0/sitename").and_then(Value::as_str),
            Some("example")
        );
    }
}
