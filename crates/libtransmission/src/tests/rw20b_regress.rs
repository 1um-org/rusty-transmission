// RW-20 rest golden tests (B65; not translated from upstream, no line format, no ledger row). They pin the announcer's walk over
// tiers (scrapeAndAnnounceMore, multiscrape, tierAnnounce) and the torrent-facing lookups before and after the announcer state became
// id-keyed. No network: the announce and scrape transport seams stand in for HTTP/UDP.
use super::test_fixtures::*;
use crate::announcer::*;
use crate::announcer_common::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;

fn rw20b_ref<'a, T: ?Sized>(p: *mut T) -> &'a mut T {
    // SAFETY: every pointer passed is the live torrent, its announcer or session, exclusively used by the calling test
    unsafe { &mut *p }
}

fn rw20b_set_trackers(tor: *mut tr_torrent, list: &str) {
    let c = std::ffi::CString::new(list).unwrap();
    assert!(tr_torrentSetTrackerList(torr_mut(tor), Some(c.as_c_str())));
}

fn rw20b_impl(tor: *mut tr_torrent) -> *mut tr_announcer_impl {
    let root = rw20b_ref(rw20b_ref(tor).session)
        .announcer_
        .as_deref_mut()
        .unwrap() as *mut dyn tr_announcer as *mut tr_announcer_root;
    rw20b_ref(root).inner_ptr()
}

fn rw20b_announcer(tor: *mut tr_torrent) -> &'static mut tr_torrent_announcer {
    let id = rw20b_ref(tor).id();
    rw20b_ref(rw20b_impl(tor))
        .torrent_announcer(id)
        .expect("the torrent has an announcer")
}

// one upkeep pass with both seams installed; the session lock keeps the session thread's own upkeep out
fn rw20b_upkeep(
    tor: *mut tr_torrent,
) -> (Vec<(Vec<u8>, tr_announce_event)>, Vec<(Vec<u8>, usize)>) {
    let announce_sink = announce_test_sink::install();
    let scrape_sink = announce_test_sink::install_scrape();
    let session = rw20b_ref(tor).session;
    {
        let _lock = rw20b_ref(session).session_lock();
        // SAFETY: the impl is the live announcer of the session, and the session lock is held
        unsafe { tr_announcer_impl::upkeep(rw20b_impl(tor)) };
    }
    announce_test_sink::uninstall();
    announce_test_sink::uninstall_scrape();
    let announces = announce_sink.borrow().clone();
    let scrapes = scrape_sink
        .borrow()
        .iter()
        .map(|(u, h)| (u.clone(), h.len()))
        .collect();
    (announces, scrapes)
}

TEST_F!(
    SessionTest,
    rw20b_upkeep_walk_announces_and_scrapes_tiers,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        rw20b_set_trackers(tor, "http://rw20ba.example/announce\n\nhttp://rw20bb.example/announce\n\nhttp://rw20bc.example/announce");
        let session = rw20b_ref(tor).session;
        let _lock = rw20b_ref(session).session_lock();
        let ta = rw20b_announcer(tor);
        ASSERT_EQ!(3, ta.tiers.len());
        // tiers 0 and 2 have a pending announce, tier 1 has none
        for (i, tier) in ta.tiers.iter_mut().enumerate() {
            tier.announce_events.clear();
            tier.isAnnouncing = false;
            tier.isScraping = false;
            tier.announceAt = 1;
            tier.scrapeAt = 1;
            if i != 1 {
                tier.announce_events.push_back(TR_ANNOUNCE_EVENT_STARTED);
            }
        }
        let (announces, scrapes) = rw20b_upkeep(tor);
        // announce order of one torrent: the tiers in list order (ties in every sort key)
        let mut urls: Vec<Vec<u8>> = announces.iter().map(|a| a.0.clone()).collect();
        urls.sort();
        EXPECT_EQ!(
            vec![
                b"http://rw20ba.example/announce".to_vec(),
                b"http://rw20bc.example/announce".to_vec()
            ],
            urls
        );
        EXPECT_TRUE!(announces.iter().all(|a| a.1 == TR_ANNOUNCE_EVENT_STARTED));
        // each tier has its own scrape url, so three scrape requests of one info hash each (tier 1 scrapes though it does not announce)
        let mut s = scrapes.clone();
        s.sort();
        EXPECT_EQ!(
            vec![
                (b"http://rw20ba.example/scrape".to_vec(), 1usize),
                (b"http://rw20bb.example/scrape".to_vec(), 1usize),
                (b"http://rw20bc.example/scrape".to_vec(), 1usize)
            ],
            s
        );
        // state after the walk: announcing tiers are announcing with their event pulled, scraping tiers are scraping
        let ta = rw20b_announcer(tor);
        EXPECT_TRUE!(ta.tiers[0].isAnnouncing);
        EXPECT_TRUE!(ta.tiers[0].announce_events.is_empty());
        EXPECT_FALSE!(ta.tiers[1].isAnnouncing);
        EXPECT_TRUE!(ta.tiers[2].isAnnouncing);
        EXPECT_TRUE!(ta.tiers.iter().all(|t| t.isScraping));
        // a second pass finds nothing to do: everything is announcing or scraping
        let (announces2, scrapes2) = rw20b_upkeep(tor);
        EXPECT_TRUE!(announces2.is_empty());
        EXPECT_TRUE!(scrapes2.is_empty());
        // let the session thread run again before the torrent goes
        for tier in rw20b_announcer(tor).tiers.iter_mut() {
            tier.isAnnouncing = false;
            tier.isScraping = false;
            tier.announceAt = 0;
            tier.scrapeAt = 0;
        }
        drop(_lock);
        // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
    }
);

// more than MaxAnnouncesPerUpkeep (20) tiers want to announce: the 20 with the highest event priority leave, highest first
TEST_F!(
    SessionTest,
    rw20b_upkeep_announce_cap_orders_by_priority,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let list: Vec<String> = (0..25)
            .map(|i| format!("http://rw20bp{:02}.example/announce", i))
            .collect();
        rw20b_set_trackers(tor, &list.join("\n\n"));
        let session = rw20b_ref(tor).session;
        let _lock = rw20b_ref(session).session_lock();
        let ta = rw20b_announcer(tor);
        ASSERT_EQ!(25, ta.tiers.len());
        for (i, tier) in ta.tiers.iter_mut().enumerate() {
            tier.announce_events.clear();
            tier.isAnnouncing = false;
            tier.isScraping = false;
            tier.scrapeAt = 0; // keeps the scrape pass out of this test
            tier.announceAt = 1;
            tier.announce_events.push_back(TR_ANNOUNCE_EVENT_STARTED);
            // distinct priorities, lowest for tier 0, highest for tier 24
            tier.announce_event_priority = i as i32;
        }
        let (announces, scrapes) = rw20b_upkeep(tor);
        EXPECT_TRUE!(scrapes.is_empty());
        let urls: Vec<Vec<u8>> = announces.iter().map(|a| a.0.clone()).collect();
        let expected: Vec<Vec<u8>> = (5..25)
            .rev()
            .map(|i| format!("http://rw20bp{:02}.example/announce", i).into_bytes())
            .collect();
        EXPECT_EQ!(expected, urls);
        // the 20 sent tiers are announcing; the 5 left behind still hold their event
        let ta = rw20b_announcer(tor);
        for (i, tier) in ta.tiers.iter().enumerate() {
            EXPECT_EQ!(i >= 5, tier.isAnnouncing);
            EXPECT_EQ!(if i >= 5 { 0 } else { 1 }, tier.announce_events.len());
        }
        for tier in rw20b_announcer(tor).tiers.iter_mut() {
            tier.isAnnouncing = false;
            tier.isScraping = false;
            tier.announceAt = 0;
            tier.scrapeAt = 0;
            tier.announce_events.clear();
        }
        drop(_lock);
        // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
    }
);

// the torrent-facing lookups follow the torrent: a manual announce is possible only while running, and the next manual announce time is the minimum over running tiers
TEST_F!(SessionTest, rw20b_torrent_facing_lookups, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    rw20b_set_trackers(
        tor,
        "http://rw20bl1.example/announce\n\nhttp://rw20bl2.example/announce",
    );
    EXPECT_EQ!(2, tr_announcerTrackerCount(torr(tor)));
    let v0 = tr_announcerTracker(torr(tor), 0);
    let v1 = tr_announcerTracker(torr(tor), 1);
    EXPECT_EQ!(0, v0.tier);
    EXPECT_EQ!(1, v1.tier);
    let session = rw20b_ref(tor).session;
    {
        let _lock = rw20b_ref(session).session_lock();
        for tier in rw20b_announcer(tor).tiers.iter_mut() {
            tier.isRunning = false;
        }
        EXPECT_EQ!(None, tr_announcerNextManualAnnounce(torr(tor)));
        {
            let ta = rw20b_announcer(tor);
            ta.tiers[1].isRunning = true;
            ta.tiers[1].manualAnnounceAllowedAt = 4242;
        }
        EXPECT_EQ!(Some(4242), tr_announcerNextManualAnnounce(torr(tor)));
        let can = tr_announcerCanManualAnnounce(torr(tor));
        EXPECT_EQ!(torr(tor).is_running(), can);
        rw20b_announcer(tor).tiers[1].isRunning = false;
    }
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});
