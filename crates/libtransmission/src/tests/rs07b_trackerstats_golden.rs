// RS-07b golden test for the wire form of the announcer's "unknown" counts: torrent-get `trackerStats` (seederCount, leecherCount,
// downloadCount, downloader_count; -1 when the tracker has not told) and `manualAnnounceTime` (-1 when no tier is running).
// Not translated from upstream; no line format. The expected values were captured on the code before the Option change
// (the sentinel inside tr_tracker_view / tr_announcerNextManualAnnounce) and are kept unmodified after it.
use super::test_fixtures::*;
use crate::announcer::*;
use crate::announcer_common::*;
use crate::rpcimpl::*;
use crate::session::tr_session;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::variant::*;
use crate::TEST_F;

pub type Rs07bTrackerStatsTest = SessionTest;

fn exec(session: *mut tr_session, request: &str) -> String {
    let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();
    let out2 = out.clone();
    tr_rpc_request_exec__2(
        session,
        request.as_bytes(),
        Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
            let mut serde_tmp = tr_variant_serde::json();
            let serde = serde_tmp.inplace().compact();
            *out2.borrow_mut() = Some(serde.to_string(&resp));
        })),
    );
    let text = out
        .borrow()
        .as_ref()
        .map(|v| String::from_utf8_lossy(v).to_string());
    text.unwrap_or_default()
}

/// Every integer value of `"<key>":<n>` in a response, in order.
fn values(resp: &str, key: &str) -> Vec<i64> {
    let pat = format!("\"{key}\":");
    let mut out = Vec::new();
    let mut rest = resp;
    while let Some(i) = rest.find(&pat) {
        rest = &rest[i + pat.len()..];
        let end = rest
            .find(|c: char| c != '-' && !c.is_ascii_digit())
            .unwrap_or(rest.len());
        out.push(rest[..end].parse().unwrap());
        rest = &rest[end..];
    }
    out
}

// SAFETY helper of these tests: every pointer passed is the live torrent, its announcer or session, used only by the calling test
fn raw<'a, T: ?Sized>(p: *mut T) -> &'a mut T {
    // SAFETY: see above
    unsafe { &mut *p }
}

fn impl_of(tor: *mut crate::torrent::tr_torrent) -> *mut tr_announcer_impl {
    let root = raw(raw(tor).session).announcer_.as_deref_mut().unwrap() as *mut dyn tr_announcer
        as *mut tr_announcer_root;
    raw(root).inner_ptr()
}

fn announcer_of(tor: *mut crate::torrent::tr_torrent) -> &'static mut tr_torrent_announcer {
    let id = raw(tor).id();
    raw(impl_of(tor))
        .torrent_announcer(id)
        .expect("the torrent has an announcer")
}

fn scrape(
    tor: *mut crate::torrent::tr_torrent,
    tracker: usize,
    seeders: Option<i64>,
    leechers: Option<i64>,
    downloads: Option<i64>,
    downloaders: Option<i64>,
) {
    let scrape_url = announcer_of(tor).tiers[tracker].trackers[0]
        .scrape_info
        .expect("http tracker has a scrape url");
    let mut response = tr_scrape_response::new();
    response.did_connect = true;
    response.row_count = 1;
    response.scrape_url = scrape_url;
    response.min_request_interval = 4000;
    response.rows[0].info_hash = *raw(tor).info_hash();
    response.rows[0].seeders = seeders;
    response.rows[0].leechers = leechers;
    response.rows[0].downloads = downloads;
    response.rows[0].downloaders = downloaders;
    // SAFETY: the impl is the live announcer of the session
    unsafe { tr_announcer_impl::onScrapeDone(impl_of(tor), &response) };
}

fn stats(this: &SessionTest, id: i32, tag: i64) -> (String, String) {
    let jsonrpc = exec(
        this.session_,
        &format!(
            r#"{{"jsonrpc":"2.0","method":"torrent_get","params":{{"ids":[{id}],"fields":["tracker_stats","manual_announce_time"]}},"id":{tag}}}"#
        ),
    );
    let legacy = exec(
        this.session_,
        &format!(
            r#"{{"method":"torrent-get","arguments":{{"ids":[{id}],"fields":["trackerStats","manualAnnounceTime"]}},"tag":{tag}}}"#
        ),
    );
    (jsonrpc, legacy)
}

TEST_F!(
    Rs07bTrackerStatsTest,
    GoldenUnknownCountsAndManualAnnounce,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        assert!(!tor.is_null());
        let id = crate::torrent::torrent_from_ptr(tor).id();
        let c = std::ffi::CString::new(
            "http://rs07b1.example/announce\n\nhttp://rs07b2.example/announce",
        )
        .unwrap();
        assert!(tr_torrentSetTrackerList(torr_mut(tor), Some(c.as_c_str())));
        let mut got: Vec<(String, Vec<i64>)> = Vec::new();
        let mut take = |label: &str, this: &SessionTest, tag: i64| {
            let (j, l) = stats(this, id, tag);
            let mut v = Vec::new();
            for key in [
                "seeder_count",
                "leecher_count",
                "download_count",
                "downloader_count",
                "manual_announce_time",
            ] {
                v.extend(values(&j, key));
            }
            for key in [
                "seederCount",
                "leecherCount",
                "downloadCount",
                "downloader_count",
                "manualAnnounceTime",
            ] {
                v.extend(values(&l, key));
            }
            got.push((label.to_string(), v));
        };
        // 1: nothing known yet, no running tier
        announcer_of(tor).tiers[0].isRunning = false;
        announcer_of(tor).tiers[1].isRunning = false;
        take("unknown", &this, 1);
        // 2: tracker 0 has real values, tracker 1 stays unknown except one saturated count; two running tiers give the minimum
        scrape(tor, 0, Some(11), Some(12), Some(13), Some(14));
        scrape(tor, 1, None, None, None, Some(3_000_000_000));
        announcer_of(tor).tiers[0].isRunning = true;
        announcer_of(tor).tiers[0].manualAnnounceAllowedAt = 5000;
        announcer_of(tor).tiers[1].isRunning = true;
        announcer_of(tor).tiers[1].manualAnnounceAllowedAt = 3000;
        take("mixed", &this, 2);
        announcer_of(tor).tiers[0].isRunning = false;
        announcer_of(tor).tiers[1].isRunning = false;
        if let Ok(path) = std::env::var("RS07B_STATS_DUMP") {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap();
            for (label, v) in &got {
                writeln!(f, "{label}\t{v:?}").unwrap();
            }
        }
        crate::torrent::tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
        // per request: jsonrpc seeder/leecher/download/downloader (2 trackers each) + manual, then the same for the legacy form
        let m = i32::MAX as i64;
        assert_eq!(
            got[0].1,
            vec![-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]
        );
        assert_eq!(
            got[1].1,
            vec![11, -1, 12, -1, 13, -1, 14, m, 3000, 11, -1, 12, -1, 13, -1, 14, m, 3000]
        );
    }
);
