//! BUG-38 (inout part) regression test. Not translated.
use crate::inout::*;
use crate::shim::gtest::*;
use crate::tests::test_fixtures::*;
use crate::*;

pub type Bug38cTest = SessionTest;

// DISKIO-B13: tr_ioRead / tr_ioWrite take slices; the length comes from the slice and a read never
// exceeds it. Type-level: this does not compile on the parent (the functions take (len, *const u8)).
TEST_F!(Bug38cTest, io_read_write_are_bounded_by_the_slice, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    this.blockingTorrentVerify(tor);
    // SAFETY: tor is the live torrent returned by zeroTorrentInit above.
    let tor_ref = unsafe { &mut *tor };
    let loc = tor_ref.block_loc(0);
    let data: Vec<u8> = (0..16384u32).map(|i| (i % 251) as u8).collect();
    // SAFETY: tor_ref is the live torrent; the write succeeds, so nothing else reaches it during the call
    EXPECT_EQ!(0, unsafe { tr_ioWrite(tor_ref, &loc, &data) });
    let mut got = vec![0xEEu8; 16384];
    // a short slice reads only its own length: the bytes after it are untouched
    EXPECT_EQ!(0, tr_ioRead(tor_ref, &loc, &mut got[..100]));
    EXPECT_EQ!(&data[..100], &got[..100]);
    EXPECT_TRUE!(got[100..].iter().all(|b| *b == 0xEE));
    EXPECT_EQ!(0, tr_ioRead(tor_ref, &loc, &mut got));
    EXPECT_EQ!(data, got);
});
