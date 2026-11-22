// A91 R3 (BUG-94) regression tests. Not translated from upstream; no line format, no ledger row.
// `tr_session::WebMediator::clamp` runs on the curl thread. It used to reach the torrent through `torrents_.get(id)` and
// form `&mut tr_torrent` (`bandwidth()`) there while the session thread holds and uses its own `&mut tr_torrent` without the
// session lock (RPC setters): an aliasing-model defect (Miri SB/TB), not a data race (the band state is mutex-protected).
// Now the table keeps a share of each torrent's bandwidth node (deviation torrents.003) and clamp reads only that.
// - The two `a91_r3_miri_` tests are session-less and Miri-runnable (no libevent): they pin the table and share pieces.
//   The first one is also the base demonstration (R3-note.md): with the curl-side read put back to the base form it fails
//   under Miri.
// - The `A91R3Test_` test is session-level (cargo only, not Miri: the session needs libevent) and pins the production
//   wiring: addTorrent registers the share, remove clears it, WebMediator::clamp reads it.
use super::test_fixtures::*;
use crate::bandwidth::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::torrent_metainfo::*;
use crate::torrents::*;
use crate::transmission::*;
use crate::*;
use std::sync::Barrier;

/// Adds a session-less torrent to `torrents` as `tr_session::addTorrent` does (add, share, init_id), without unsafe: the
/// id `add` hands out is set first, the share is taken from the Box, then the Box becomes the raw pointer the table keeps
/// (as the session's torrents are). `remove_and_free` undoes it.
fn add_like_session(
    torrents: &mut tr_torrents,
    mut tor: Box<tr_torrent>,
    expected_id: tr_torrent_id_t,
) -> *mut tr_torrent {
    tor.init_id(expected_id);
    let share = tor.bandwidth__2().share();
    let tor = Box::into_raw(tor);
    let id = torrents.add(tor);
    assert_eq!(expected_id, id);
    torrents.set_bandwidth_share(id, share);
    tor
}

/// Removes `tor` from `torrents` (as tr_torrentFreeInSessionThread does) and frees it.
fn remove_and_free(torrents: &mut tr_torrents, tor: *mut tr_torrent) {
    torrents.remove(torr(tor), 0);
    // SAFETY: tor came from Box::into_raw in add_like_session, it is no longer in the table, the test's other threads have
    // been joined and no reference to it is live, so this is the only owner.
    drop(unsafe { Box::from_raw(tor) });
}

/// The mediator's read (curl thread) runs while the session thread holds `&mut tr_torrent` and uses it again after each
/// read (RPC setters). Base form: the curl-side `bandwidth()` retag pops/freezes the session thread's tag (Miri SB/TB UB).
#[test]
fn a91_r3_miri_mediator_read_races_session_setters() {
    let mut torrents = tr_torrents::new();
    let tor = add_like_session(
        &mut torrents,
        tr_torrent::new(tr_torrent_metainfo::new()),
        1,
    );
    let addr = tor as usize;
    let barrier = Barrier::new(2);
    let (a, b) = std::thread::scope(|s| {
        // the session thread: one `&mut tr_torrent`, used before and after each curl-side read
        let session = s.spawn(|| {
            let t = torr_mut(addr as *mut tr_torrent);
            t.use_speed_limit(TR_DOWN, true);
            barrier.wait(); // 1
            barrier.wait(); // 2
            let _ = t.bandwidth().honor_parent_limits(TR_DOWN, false);
            t.use_speed_limit(TR_DOWN, false);
            barrier.wait(); // 3
            barrier.wait(); // 4
            let _ = t.speed_limit(TR_DOWN);
        });
        // this thread plays the curl thread: WebMediator::clamp's lookup and clamp (production pieces)
        let read = || {
            torrents
                .bandwidth_share(1)
                .map_or(0, |share| share.clamp(TR_DOWN, 1000))
        };
        barrier.wait(); // 1
        let a = read();
        barrier.wait(); // 2
        barrier.wait(); // 3
        let b = read();
        barrier.wait(); // 4
        let joined = session.join();
        assert!(joined.is_ok(), "session thread panicked");
        (a, b)
    });
    assert_eq!(0, a, "limited with no bytes left clamps to 0");
    assert_eq!(1000, b, "unlimited and no parent limits: unclamped");
    assert!(torrents.bandwidth_share(1).is_some());
    remove_and_free(&mut torrents, tor);
    assert!(
        torrents.bandwidth_share(1).is_none(),
        "remove clears the share with the entry"
    );
}

/// The registered share is the torrent's own node (not a copy), follows its limits, and does not keep the node alive past
/// the torrent: the node is unlinked from its parent when the torrent is freed, as before.
#[test]
fn a91_r3_miri_share_is_the_torrent_node_and_leaves_with_the_entry() {
    let top = tr_bandwidth::new_shared(None, true);
    let mut owned = tr_torrent::new(tr_torrent_metainfo::new());
    owned.bandwidth__2().set_parent_shared(Some(&*top));
    owned.use_speed_limit(TR_DOWN, true);
    let mut torrents = tr_torrents::new();
    let tor = add_like_session(&mut torrents, owned, 1);
    assert_eq!(1, top.child_count());

    let share = torrents.bandwidth_share(1);
    assert!(
        share
            .as_ref()
            .is_some_and(|s| s.is_node_of(torr(tor).bandwidth__2())),
        "the share is the torrent's node"
    );
    assert_eq!(
        Some(0),
        share.as_ref().map(|s| s.clamp(TR_DOWN, 1000)),
        "limited with no bytes left clamps to 0"
    );
    assert_eq!(0, torr(tor).bandwidth__2().clamp(TR_DOWN, 1000));
    torr_mut(tor).use_speed_limit(TR_DOWN, false);
    assert_eq!(
        Some(1000),
        share.as_ref().map(|s| s.clamp(TR_DOWN, 1000)),
        "the share follows the torrent's limit"
    );
    drop(share);

    assert!(torrents.bandwidth_share(2).is_none(), "unknown id");
    assert!(torrents.bandwidth_share(-1).is_none(), "negative id");
    remove_and_free(&mut torrents, tor);
    assert!(torrents.bandwidth_share(1).is_none(), "removed id");
    assert_eq!(
        0,
        top.child_count(),
        "the table kept no owner of the freed torrent's node"
    );
}

pub type A91R3Test = SessionTest;

// Production wiring (review MF-2): the session's own WebMediator::clamp for a live torrent, an unknown id and a removed id.
TEST_F!(
    A91R3Test,
    a91_r3_session_web_mediator_clamp_follows_the_table,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        // addTorrent registered the share: an unlimited torrent of an unlimited session is not clamped
        EXPECT_EQ!(1000, this.session().web_mediator_.clamp(id, 1000));
        EXPECT_EQ!(0, this.session().web_mediator_.clamp(id + 1, 1000));
        EXPECT_EQ!(0, this.session().web_mediator_.clamp(-1, 1000));
        // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
        unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
        let removed = waitFor__2(
            &mut || tr_torrentFindFromId(this.session(), id).is_none(),
            5000,
        );
        ASSERT_TRUE!(removed);
        // remove cleared the share with the table entry
        EXPECT_EQ!(0, this.session().web_mediator_.clamp(id, 1000));
    }
);
