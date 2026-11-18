use crate::*;
//@ upstream: tests/libtransmission/completion-test.cc
//| // This file Copyright (C) 2021-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeSet;
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/bitfield.h>
use crate::bitfield::*;
//| #include <libtransmission/block-info.h>
use crate::block_info::*;
//| #include <libtransmission/crypto-utils.h> // for tr_rand_obj()
use crate::crypto_utils::*;
//| #include <libtransmission/completion.h>
use crate::completion::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using CompletionTest = ::libtransmission::test::TransmissionTest;
pub type CompletionTest = TransmissionTest;
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| struct TestTorrent
//| {
//|     std::set<tr_piece_index_t> dnd_pieces;
// [no-equivalent: field; see struct TestTorrent below]
//|
//|     [[nodiscard]] tr_completion makeCompletion(tr_block_info const& block_info) const
//|     {
impl TestTorrent {
    // [deviation: completion_test.002]
    pub fn makeCompletion(this: *const TestTorrent, block_info: &tr_block_info) -> tr_completion {
//|         return { [this](tr_piece_index_t const piece) { return dnd_pieces.count(piece) == 0; }, &block_info };
        // the completion keeps no predicate (BUG-11b): the tests pass `TestTorrent::wanted` to each call.
        let _ = this;
        return tr_completion::new(block_info);
    }
    // the dnd-set predicate that `makeCompletion` used to capture, now passed per call
    pub fn wanted(this: *const TestTorrent) -> impl Fn(tr_piece_index_t) -> bool {
        move |piece: tr_piece_index_t| {
            // SAFETY: the torrent outlives the call, as upstream's captured this
            unsafe { !(*this).dnd_pieces.contains(&piece) }
        }
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Debug)]
struct TestTorrent {
    pub dnd_pieces: BTreeSet<tr_piece_index_t>,
}
//|
//| auto constexpr BlockSize = uint64_t{ 16 } * 1024U;
const BlockSize: u64 = 16 * 1024;
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| TEST_F(CompletionTest, MagnetLink)
//| {
TEST_F!(CompletionTest, MagnetLink, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto block_info = tr_block_info{};
    let mut block_info = tr_block_info::new();
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|
//|     EXPECT_FALSE(completion.has_all());
    EXPECT_FALSE!(completion.has_all());
//|     EXPECT_TRUE(completion.has_none());
    EXPECT_TRUE!(completion.has_none());
//|     EXPECT_FALSE(completion.has_blocks({ 0, 1 }));
    EXPECT_FALSE!(completion.has_blocks(tr_block_span_t { begin: 0, end: 1 }));
//|     EXPECT_FALSE(completion.has_blocks({ 0, 1000 }));
    EXPECT_FALSE!(completion.has_blocks(tr_block_span_t { begin: 0, end: 1000 }));
//|     EXPECT_FALSE(completion.has_piece(0));
    EXPECT_FALSE!(completion.has_piece(0));
//|     EXPECT_DOUBLE_EQ(0.0, completion.percent_done());
    EXPECT_DOUBLE_EQ!(0.0, completion.percent_done(&TestTorrent::wanted(&raw const torrent)));
//|     EXPECT_DOUBLE_EQ(0.0, completion.percent_complete());
    EXPECT_DOUBLE_EQ!(0.0, completion.percent_complete());
//|     EXPECT_EQ(TR_LEECH, completion.status());
    EXPECT_EQ!(TR_LEECH, completion.status(&TestTorrent::wanted(&raw const torrent)));
//|     EXPECT_EQ(0, completion.has_total());
    EXPECT_EQ!(0, completion.has_total());
//|     EXPECT_EQ(0, completion.has_valid());
    EXPECT_EQ!(0, completion.has_valid());
//|     EXPECT_EQ(0, completion.left_until_done());
    EXPECT_EQ!(0, completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|     EXPECT_EQ(0, completion.size_when_done());
    EXPECT_EQ!(0, completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//| }
});
//|
//| TEST_F(CompletionTest, setBlocks)
//| {
TEST_F!(CompletionTest, setBlocks, |this| {
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 64 * 50000 }; // 50GB
    const TotalSize: u64 = BlockSize.wrapping_mul(64).wrapping_mul(50000);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|     EXPECT_FALSE(completion.blocks().has_all());
    EXPECT_FALSE!(completion.blocks().has_all());
//|     EXPECT_FALSE(completion.has_all());
    EXPECT_FALSE!(completion.has_all());
//|     EXPECT_EQ(0, completion.has_total());
    EXPECT_EQ!(0, completion.has_total());
//|
//|     auto bitfield = tr_bitfield{ block_info.block_count() };
    let mut bitfield = tr_bitfield::new(block_info.block_count() as usize);
//|     bitfield.set_has_all();
    bitfield.set_has_all();
//|
//|     // test that the bitfield did get replaced
//|     completion.set_blocks(bitfield);
    completion.set_blocks(bitfield);
//|     EXPECT_TRUE(completion.blocks().has_all());
    EXPECT_TRUE!(completion.blocks().has_all());
//|     EXPECT_TRUE(completion.has_all());
    EXPECT_TRUE!(completion.has_all());
//|     EXPECT_EQ(block_info.total_size(), completion.has_total());
    EXPECT_EQ!(block_info.total_size(), completion.has_total());
//| }
});
//|
//| TEST_F(CompletionTest, hasBlock)
//| {
TEST_F!(CompletionTest, hasBlock, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 };
    const TotalSize: u64 = BlockSize.wrapping_mul(4096);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|
//|     EXPECT_FALSE(completion.has_block(0));
    EXPECT_FALSE!(completion.has_block(0));
//|     EXPECT_FALSE(completion.has_block(1));
    EXPECT_FALSE!(completion.has_block(1));
//|
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_TRUE(completion.has_block(0));
    EXPECT_TRUE!(completion.has_block(0));
//|     EXPECT_FALSE(completion.has_block(1));
    EXPECT_FALSE!(completion.has_block(1));
//|
//|     completion.add_piece(0);
    completion.add_piece(0);
//|     EXPECT_TRUE(completion.has_block(0));
    EXPECT_TRUE!(completion.has_block(0));
//|     EXPECT_TRUE(completion.has_block(1));
    EXPECT_TRUE!(completion.has_block(1));
//| }
});
//|
//| TEST_F(CompletionTest, hasBlocks)
//| {
TEST_F!(CompletionTest, hasBlocks, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 };
    const TotalSize: u64 = BlockSize.wrapping_mul(4096);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|     EXPECT_FALSE(completion.has_blocks({ 0, 1 }));
    EXPECT_FALSE!(completion.has_blocks(tr_block_span_t { begin: 0, end: 1 }));
//|     EXPECT_FALSE(completion.has_blocks({ 0, 2 }));
    EXPECT_FALSE!(completion.has_blocks(tr_block_span_t { begin: 0, end: 2 }));
//|
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_TRUE(completion.has_blocks({ 0, 1 }));
    EXPECT_TRUE!(completion.has_blocks(tr_block_span_t { begin: 0, end: 1 }));
//|     EXPECT_FALSE(completion.has_blocks({ 0, 2 }));
    EXPECT_FALSE!(completion.has_blocks(tr_block_span_t { begin: 0, end: 2 }));
//| }
});
//|
//| TEST_F(CompletionTest, hasNone)
//| {
TEST_F!(CompletionTest, hasNone, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 };
    const TotalSize: u64 = BlockSize.wrapping_mul(4096);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|     EXPECT_TRUE(completion.has_none());
    EXPECT_TRUE!(completion.has_none());
//|
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_FALSE(completion.has_none());
    EXPECT_FALSE!(completion.has_none());
//| }
});
//|
//| TEST_F(CompletionTest, hasPiece)
//| {
TEST_F!(CompletionTest, hasPiece, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 };
    const TotalSize: u64 = BlockSize.wrapping_mul(4096);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // check that the initial state does not have it
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|     EXPECT_FALSE(completion.has_piece(0));
    EXPECT_FALSE!(completion.has_piece(0));
//|     EXPECT_FALSE(completion.has_piece(1));
    EXPECT_FALSE!(completion.has_piece(1));
//|     EXPECT_EQ(0, completion.has_valid());
    EXPECT_EQ!(0, completion.has_valid());
//|
//|     // check that adding a piece means we have it
//|     completion.add_piece(0);
    completion.add_piece(0);
//|     EXPECT_TRUE(completion.has_piece(0));
    EXPECT_TRUE!(completion.has_piece(0));
//|     EXPECT_FALSE(completion.has_piece(1));
    EXPECT_FALSE!(completion.has_piece(1));
//|     EXPECT_EQ(PieceSize, completion.has_valid());
    EXPECT_EQ!(PieceSize, completion.has_valid());
//|
//|     // check that removing a piece means we don't have it
//|     completion.remove_piece(0);
    completion.remove_piece(0);
//|     EXPECT_FALSE(completion.has_piece(0));
    EXPECT_FALSE!(completion.has_piece(0));
//|     EXPECT_FALSE(completion.has_piece(1));
    EXPECT_FALSE!(completion.has_piece(1));
//|     EXPECT_EQ(0, completion.has_valid());
    EXPECT_EQ!(0, completion.has_valid());
//|
//|     // check that adding all the blocks in a piece means we have it
//|     for (tr_block_index_t i = 1, n = block_info.piece_loc(1).block; i < n; ++i)
//|     {
    {
        let mut i: tr_block_index_t = 1;
        let n = block_info.piece_loc(1, 0, 0).block;
        while i < n {
//|         completion.add_block(i);
            completion.add_block(i);
//|     }
            i = i.wrapping_add(1);
        } }
//|     EXPECT_FALSE(completion.has_piece(0));
    EXPECT_FALSE!(completion.has_piece(0));
//|     EXPECT_EQ(0, completion.has_valid());
    EXPECT_EQ!(0, completion.has_valid());
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_TRUE(completion.has_piece(0));
    EXPECT_TRUE!(completion.has_piece(0));
//|     EXPECT_EQ(PieceSize, completion.has_valid());
    EXPECT_EQ!(PieceSize, completion.has_valid());
//| }
});
//|
//| TEST_F(CompletionTest, percentCompleteAndDone)
//| {
TEST_F!(CompletionTest, percentCompleteAndDone, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
    // [deviation: completion_test.002]
    let torrent__p: *mut TestTorrent = &raw mut torrent;
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 };
    const TotalSize: u64 = BlockSize.wrapping_mul(4096);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // check that in blank-slate initial state, isDone() is false
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(torrent__p, &block_info);
//|     EXPECT_DOUBLE_EQ(0.0, completion.percent_complete());
    EXPECT_DOUBLE_EQ!(0.0, completion.percent_complete());
//|     EXPECT_DOUBLE_EQ(0.0, completion.percent_done());
    EXPECT_DOUBLE_EQ!(0.0, completion.percent_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // add half the pieces
//|     for (size_t i = 0; i < 32; ++i)
//|     {
    {
        let mut i: usize = 0;
        while i < 32 {
//|         completion.add_piece(i);
            completion.add_piece(i as u32);
//|     }
            i = i.wrapping_add(1);
        } }
//|     EXPECT_DOUBLE_EQ(0.5, completion.percent_complete());
    EXPECT_DOUBLE_EQ!(0.5, completion.percent_complete());
//|     EXPECT_DOUBLE_EQ(0.5, completion.percent_done());
    EXPECT_DOUBLE_EQ!(0.5, completion.percent_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // but marking some of the pieces we have as unwanted
//|     // should not change percent_done
//|     for (size_t i = 0; i < 16; ++i)
//|     {
    {
        let mut i: usize = 0;
        while i < 16 {
//|         torrent.dnd_pieces.insert(i);
            // [deviation: completion_test.002]
            // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
            unsafe { (*torrent__p).dnd_pieces.insert(i as u32); }
//|     }
            i = i.wrapping_add(1);
        } }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|     EXPECT_DOUBLE_EQ(0.5, completion.percent_complete());
    EXPECT_DOUBLE_EQ!(0.5, completion.percent_complete());
//|     EXPECT_DOUBLE_EQ(0.5, completion.percent_done());
    EXPECT_DOUBLE_EQ!(0.5, completion.percent_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // but marking some of the pieces we DON'T have as unwanted
//|     // SHOULD change percent_done
//|     for (size_t i = 32; i < 48; ++i)
//|     {
    {
        let mut i: usize = 32;
        while i < 48 {
//|         torrent.dnd_pieces.insert(i);
            // [deviation: completion_test.002]
            // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
            unsafe { (*torrent__p).dnd_pieces.insert(i as u32); }
//|     }
            i = i.wrapping_add(1);
        } }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|     EXPECT_DOUBLE_EQ(0.5, completion.percent_complete());
    EXPECT_DOUBLE_EQ!(0.5, completion.percent_complete());
//|     EXPECT_DOUBLE_EQ(2.0 / 3.0, completion.percent_done());
    EXPECT_DOUBLE_EQ!(2.0 / 3.0, completion.percent_done(&TestTorrent::wanted(&raw const torrent)));
//| }
});
//|
//| TEST_F(CompletionTest, hasTotalAndValid)
//| {
TEST_F!(CompletionTest, hasTotalAndValid, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 } + 1;
    const TotalSize: u64 = BlockSize.wrapping_mul(4096).wrapping_add(1);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // check that the initial blank-slate state has nothing
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|     EXPECT_EQ(0, completion.has_total());
    EXPECT_EQ!(0, completion.has_total());
//|     EXPECT_EQ(completion.has_valid(), completion.has_total());
    EXPECT_EQ!(completion.has_valid(), completion.has_total());
//|
//|     // check that adding the final piece adjusts by block_info.final_piece_size
//|     completion.set_has_piece(block_info.piece_count() - 1, true);
    completion.set_has_piece(block_info.piece_count().wrapping_sub(1), true);
//|     EXPECT_EQ(block_info.piece_size(block_info.piece_count() - 1), completion.has_total());
    EXPECT_EQ!(block_info.piece_size__2(block_info.piece_count().wrapping_sub(1)) as u64, completion.has_total());
//|     EXPECT_EQ(completion.has_valid(), completion.has_total());
    EXPECT_EQ!(completion.has_valid(), completion.has_total());
//|
//|     // check that adding a non-final piece adjusts by block_info.pieceSize()
//|     completion.set_has_piece(0, true);
    completion.set_has_piece(0, true);
//|     EXPECT_EQ(block_info.piece_size(block_info.piece_count() - 1) + block_info.piece_size(), completion.has_total());
    EXPECT_EQ!(block_info.piece_size__2(block_info.piece_count().wrapping_sub(1)).wrapping_add(block_info.piece_size()) as u64, completion.has_total());
//|     EXPECT_EQ(completion.has_valid(), completion.has_total());
    EXPECT_EQ!(completion.has_valid(), completion.has_total());
//|
//|     // check that removing the final piece adjusts by block_info.final_piece_size
//|     completion.set_has_piece(block_info.piece_count() - 1, false);
    completion.set_has_piece(block_info.piece_count().wrapping_sub(1), false);
//|     EXPECT_EQ(block_info.piece_size(), completion.has_valid());
    EXPECT_EQ!(block_info.piece_size() as u64, completion.has_valid());
//|     EXPECT_EQ(completion.has_valid(), completion.has_total());
    EXPECT_EQ!(completion.has_valid(), completion.has_total());
//|
//|     // check that removing a non-final piece adjusts by block_info.pieceSize()
//|     completion.set_has_piece(0, false);
    completion.set_has_piece(0, false);
//|     EXPECT_EQ(0, completion.has_valid());
    EXPECT_EQ!(0, completion.has_valid());
//|     EXPECT_EQ(completion.has_valid(), completion.has_total());
    EXPECT_EQ!(completion.has_valid(), completion.has_total());
//|
//|     // check that adding an incomplete piece adjusts hasTotal but not hasValid
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_EQ(0, completion.has_valid());
    EXPECT_EQ!(0, completion.has_valid());
//|     EXPECT_EQ(BlockSize, completion.has_total());
    EXPECT_EQ!(BlockSize, completion.has_total());
//| }
});
//|
//| TEST_F(CompletionTest, leftUntilDone)
//| {
TEST_F!(CompletionTest, leftUntilDone, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
    // [deviation: completion_test.002]
    let torrent__p: *mut TestTorrent = &raw mut torrent;
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 } + 1;
    const TotalSize: u64 = BlockSize.wrapping_mul(4096).wrapping_add(1);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // check that the initial blank-slate state has nothing
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(torrent__p, &block_info);
//|     EXPECT_EQ(block_info.total_size(), completion.left_until_done());
    EXPECT_EQ!(block_info.total_size(), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // check that adding the final piece adjusts by block_info.final_piece_size
//|     completion.add_piece(block_info.piece_count() - 1);
    completion.add_piece(block_info.piece_count().wrapping_sub(1));
//|     EXPECT_EQ(block_info.total_size() - block_info.piece_size(block_info.piece_count() - 1), completion.left_until_done());
    EXPECT_EQ!(block_info.total_size().wrapping_sub(block_info.piece_size__2(block_info.piece_count().wrapping_sub(1)) as u64), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // check that adding a non-final piece adjusts by block_info.pieceSize()
//|     completion.add_piece(0);
    completion.add_piece(0);
//|     EXPECT_EQ(
//|         block_info.total_size() - block_info.piece_size(block_info.piece_count() - 1) - block_info.piece_size(),
//|         completion.left_until_done());
    EXPECT_EQ!(block_info.total_size().wrapping_sub(block_info.piece_size__2(block_info.piece_count().wrapping_sub(1)) as u64).wrapping_sub(block_info.piece_size() as u64), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // check that removing the final piece adjusts by block_info.final_piece_size
//|     completion.remove_piece(block_info.piece_count() - 1);
    completion.remove_piece(block_info.piece_count().wrapping_sub(1));
//|     EXPECT_EQ(block_info.total_size() - block_info.piece_size(), completion.left_until_done());
    EXPECT_EQ!(block_info.total_size().wrapping_sub(block_info.piece_size() as u64), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // check that dnd-flagging a piece we already have affects nothing
//|     torrent.dnd_pieces.insert(0);
    // [deviation: completion_test.002]
    // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
    unsafe { (*torrent__p).dnd_pieces.insert(0); }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|     EXPECT_EQ(block_info.total_size() - block_info.piece_size(), completion.left_until_done());
    EXPECT_EQ!(block_info.total_size().wrapping_sub(block_info.piece_size() as u64), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|     torrent.dnd_pieces.clear();
    // [deviation: completion_test.002]
    // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
    unsafe { (*torrent__p).dnd_pieces.clear(); }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|
//|     // check that dnd-flagging a piece we DON'T already have adjusts by block_info.pieceSize()
//|     torrent.dnd_pieces.insert(1);
    // [deviation: completion_test.002]
    // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
    unsafe { (*torrent__p).dnd_pieces.insert(1); }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|     EXPECT_EQ(block_info.total_size() - (block_info.piece_size() * uint64_t{ 2U }), completion.left_until_done());
    EXPECT_EQ!(block_info.total_size().wrapping_sub((block_info.piece_size() as u64).wrapping_mul(2)), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|     torrent.dnd_pieces.clear();
    // [deviation: completion_test.002]
    // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
    unsafe { (*torrent__p).dnd_pieces.clear(); }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|
//|     // check that removing a non-final piece adjusts by block_info.pieceSize()
//|     completion.remove_piece(0);
    completion.remove_piece(0);
//|     EXPECT_EQ(block_info.total_size(), completion.left_until_done());
    EXPECT_EQ!(block_info.total_size(), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // check that adding a block adjusts by block_info.block_size
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_EQ(block_info.total_size() - tr_block_info::BlockSize, completion.left_until_done());
    EXPECT_EQ!(block_info.total_size().wrapping_sub(tr_block_info::BlockSize as u64), completion.left_until_done(&TestTorrent::wanted(&raw const torrent)));
//| }
});
//|
//| TEST_F(CompletionTest, sizeWhenDone)
//| {
TEST_F!(CompletionTest, sizeWhenDone, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
    // [deviation: completion_test.002]
    let torrent__p: *mut TestTorrent = &raw mut torrent;
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 64 * 50000 }; // 50GB
    const TotalSize: u64 = BlockSize.wrapping_mul(64).wrapping_mul(50000);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // check that adding or removing blocks or pieces does not affect size_when_done
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(torrent__p, &block_info);
//|     EXPECT_EQ(block_info.total_size(), completion.size_when_done());
    EXPECT_EQ!(block_info.total_size(), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_EQ(block_info.total_size(), completion.size_when_done());
    EXPECT_EQ!(block_info.total_size(), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|     completion.add_piece(0);
    completion.add_piece(0);
//|     EXPECT_EQ(block_info.total_size(), completion.size_when_done());
    EXPECT_EQ!(block_info.total_size(), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|     completion.remove_piece(0);
    completion.remove_piece(0);
//|     EXPECT_EQ(block_info.total_size(), completion.size_when_done());
    EXPECT_EQ!(block_info.total_size(), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // check that flagging complete pieces as dnd does not affect size_when_done
//|     for (size_t i = 0; i < 32; ++i)
//|     {
    {
        let mut i: usize = 0;
        while i < 32 {
//|         completion.add_piece(i);
            completion.add_piece(i as u32);
//|         torrent.dnd_pieces.insert(i);
            // [deviation: completion_test.002]
            // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
            unsafe { (*torrent__p).dnd_pieces.insert(i as u32); }
//|     }
            i = i.wrapping_add(1);
        } }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|     EXPECT_EQ(block_info.total_size(), completion.size_when_done());
    EXPECT_EQ!(block_info.total_size(), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|
//|     // check that flagging missing pieces as dnd does not affect size_when_done
//|     for (size_t i = 32; i < 48; ++i)
//|     {
    {
        let mut i: usize = 32;
        while i < 48 {
//|         torrent.dnd_pieces.insert(i);
            // [deviation: completion_test.002]
            // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
            unsafe { (*torrent__p).dnd_pieces.insert(i as u32); }
//|     }
            i = i.wrapping_add(1);
        } }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|     EXPECT_EQ(block_info.total_size() - (uint64_t{ 16U } * block_info.piece_size()), completion.size_when_done());
    EXPECT_EQ!(block_info.total_size().wrapping_sub(16u64.wrapping_mul(block_info.piece_size() as u64)), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//| }
});
//|
//| TEST_F(CompletionTest, createPieceBitfield)
//| {
TEST_F!(CompletionTest, createPieceBitfield, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 } + 1;
    const TotalSize: u64 = BlockSize.wrapping_mul(4096).wrapping_add(1);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // make a completion object that has a random assortment of pieces
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|     auto buf = tr_rand_obj<std::array<char, 65>>();
    let mut buf = tr_rand_obj::<[u8; 65]>();
//|     ASSERT_EQ(std::size(buf), block_info.piece_count());
    ASSERT_EQ!(buf.len(), block_info.piece_count() as usize);
//|     for (uint64_t i = 0; i < block_info.piece_count(); ++i)
//|     {
    {
        let mut i: u64 = 0;
        while i < block_info.piece_count() as u64 {
//|         if ((buf[i] % 2) != 0)
//|         {
            if ((buf[i as usize] as i32) % 2) != 0 {
//|             completion.add_piece(i);
                completion.add_piece(i as u32);
//|         }
            }
//|     }
            i = i.wrapping_add(1);
        } }
//|
//|     // serialize it to a raw bitfield, read it back into a bitfield,
//|     // and test that the new bitfield matches
//|     auto const pieces_raw_bitfield = completion.create_piece_bitfield();
    let pieces_raw_bitfield = completion.create_piece_bitfield();
//|     tr_bitfield pieces{ size_t{ block_info.piece_count() } };
    let mut pieces = tr_bitfield::new(block_info.piece_count() as usize);
//|     pieces.set_raw(std::data(pieces_raw_bitfield), std::size(pieces_raw_bitfield));
    pieces.set_raw(pieces_raw_bitfield.as_ptr(), pieces_raw_bitfield.len());
//|     for (uint64_t i = 0; i < block_info.piece_count(); ++i)
//|     {
    {
        let mut i: u64 = 0;
        while i < block_info.piece_count() as u64 {
//|         EXPECT_EQ(completion.has_piece(i), pieces.test(i));
            EXPECT_EQ!(completion.has_piece(i as u32), pieces.test(i as usize));
//|     }
            i = i.wrapping_add(1);
        } }
//| }
});
//|
//| TEST_F(CompletionTest, setHasPiece)
//| {
TEST_F!(CompletionTest, setHasPiece, |this| {
//| }
});
//|
//| TEST_F(CompletionTest, countMissingBytesInPiece)
//| {
TEST_F!(CompletionTest, countMissingBytesInPiece, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 } + 1;
    const TotalSize: u64 = BlockSize.wrapping_mul(4096).wrapping_add(1);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|
//|     EXPECT_EQ(block_info.piece_size(0), completion.count_missing_bytes_in_piece(0));
    EXPECT_EQ!(block_info.piece_size__2(0) as usize, completion.count_missing_bytes_in_piece(0));
//|     completion.add_block(0);
    completion.add_block(0);
//|     EXPECT_EQ(block_info.piece_size(0) - tr_block_info::BlockSize, completion.count_missing_bytes_in_piece(0));
    EXPECT_EQ!(block_info.piece_size__2(0).wrapping_sub(tr_block_info::BlockSize) as usize, completion.count_missing_bytes_in_piece(0));
//|     completion.add_piece(0);
    completion.add_piece(0);
//|     EXPECT_EQ(0U, completion.count_missing_bytes_in_piece(0));
    EXPECT_EQ!(0, completion.count_missing_bytes_in_piece(0));
//|
//|     auto const final_piece = block_info.piece_count() - 1;
    let final_piece = block_info.piece_count().wrapping_sub(1);
//|     auto const final_block = block_info.block_count() - 1;
    let final_block = block_info.block_count().wrapping_sub(1);
//|     EXPECT_EQ(block_info.piece_size(final_piece), completion.count_missing_bytes_in_piece(final_piece));
    EXPECT_EQ!(block_info.piece_size__2(final_piece) as usize, completion.count_missing_bytes_in_piece(final_piece));
//|     completion.add_block(final_block);
    completion.add_block(final_block);
//|     EXPECT_EQ(1U, block_info.piece_size(block_info.piece_count() - 1));
    EXPECT_EQ!(1, block_info.piece_size__2(block_info.piece_count().wrapping_sub(1)));
//|     EXPECT_TRUE(completion.has_piece(final_piece));
    EXPECT_TRUE!(completion.has_piece(final_piece));
//|     EXPECT_EQ(0U, completion.count_missing_bytes_in_piece(final_piece));
    EXPECT_EQ!(0, completion.count_missing_bytes_in_piece(final_piece));
//| }
});
//|
//| TEST_F(CompletionTest, amountDone)
//| {
TEST_F!(CompletionTest, amountDone, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 } + 1;
    const TotalSize: u64 = BlockSize.wrapping_mul(4096).wrapping_add(1);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|
//|     // make bins s.t. each bin is a single piece
//|     auto bins = std::array<float, TotalSize / PieceSize>{};
    let mut bins = [0.0f32; (TotalSize / PieceSize) as usize];
//|
//|     for (tr_piece_index_t piece = 0; piece < block_info.piece_count(); ++piece)
//|     {
    {
        let mut piece: tr_piece_index_t = 0;
        while piece < block_info.piece_count() {
//|         completion.remove_piece(piece);
            completion.remove_piece(piece);
//|     }
            piece = piece.wrapping_add(1);
        } }
//|     completion.amount_done(std::data(bins), std::size(bins));
    completion.amount_done(bins.as_mut_ptr(), bins.len());
//|     std::for_each(std::begin(bins), std::end(bins), [](float bin) { EXPECT_DOUBLE_EQ(0.0, bin); });
    bins.iter().for_each(|&bin| { EXPECT_DOUBLE_EQ!(0.0, bin as f64); });
//|
//|     // one block
//|     completion.add_block(0);
    completion.add_block(0);
//|     completion.amount_done(std::data(bins), std::size(bins));
    completion.amount_done(bins.as_mut_ptr(), bins.len());
//|     EXPECT_DOUBLE_EQ(0.0, bins[1]);
    EXPECT_DOUBLE_EQ!(0.0, bins[1] as f64);
//|
//|     // one piece
//|     completion.add_piece(0);
    completion.add_piece(0);
//|     completion.amount_done(std::data(bins), std::size(bins));
    completion.amount_done(bins.as_mut_ptr(), bins.len());
//|     EXPECT_DOUBLE_EQ(1.0, bins[0]);
    EXPECT_DOUBLE_EQ!(1.0, bins[0] as f64);
//|     EXPECT_DOUBLE_EQ(0.0, bins[1]);
    EXPECT_DOUBLE_EQ!(0.0, bins[1] as f64);
//|
//|     // all pieces
//|     for (tr_piece_index_t piece = 0; piece < block_info.piece_count(); ++piece)
//|     {
    {
        let mut piece: tr_piece_index_t = 0;
        while piece < block_info.piece_count() {
//|         completion.add_piece(piece);
            completion.add_piece(piece);
//|     }
            piece = piece.wrapping_add(1);
        } }
//|     completion.amount_done(std::data(bins), std::size(bins));
    completion.amount_done(bins.as_mut_ptr(), bins.len());
//|     std::for_each(std::begin(bins), std::end(bins), [](float bin) { EXPECT_DOUBLE_EQ(1.0, bin); });
    bins.iter().for_each(|&bin| { EXPECT_DOUBLE_EQ!(1.0, bin as f64); });
//|
//|     // don't do anything if fed bad input
//|     auto const backup = bins;
    let backup = bins;
//|     completion.amount_done(std::data(bins), 0);
    completion.amount_done(bins.as_mut_ptr(), 0);
//|     EXPECT_EQ(backup, bins);
    EXPECT_EQ!(backup, bins);
//| }
});
//|
//| TEST_F(CompletionTest, countHasBytesInSpan)
//| {
TEST_F!(CompletionTest, countHasBytesInSpan, |this| {
//|     // set up a fake torrent
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 } + 1;
    const TotalSize: u64 = BlockSize.wrapping_mul(4096).wrapping_add(1);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
//|
//|     // torrent is complete
//|     auto blocks = tr_bitfield{ block_info.block_count() };
    let mut blocks = tr_bitfield::new(block_info.block_count() as usize);
//|     blocks.set_has_all();
    blocks.set_has_all();
//|     completion.set_blocks(blocks);
    completion.set_blocks(blocks.clone());
//|
//|     EXPECT_EQ(TotalSize, completion.count_has_bytes_in_span({ 0, TotalSize }));
    EXPECT_EQ!(TotalSize, completion.count_has_bytes_in_span(tr_byte_span_t { begin: 0, end: TotalSize }));
//|     EXPECT_EQ(TotalSize, completion.count_has_bytes_in_span({ 0, TotalSize + 1 }));
    EXPECT_EQ!(TotalSize, completion.count_has_bytes_in_span(tr_byte_span_t { begin: 0, end: TotalSize.wrapping_add(1) }));
//|     // test span that's entirely in a single block
//|     EXPECT_EQ(1, completion.count_has_bytes_in_span({ 16, 17 }));
    EXPECT_EQ!(1, completion.count_has_bytes_in_span(tr_byte_span_t { begin: 16, end: 17 }));
//|     EXPECT_EQ(16, completion.count_has_bytes_in_span({ 16, 32 }));
    EXPECT_EQ!(16, completion.count_has_bytes_in_span(tr_byte_span_t { begin: 16, end: 32 }));
//|     // test edge cases on block boundary
//|     EXPECT_EQ(1, completion.count_has_bytes_in_span({ BlockSize - 1, BlockSize }));
    EXPECT_EQ!(1, completion.count_has_bytes_in_span(tr_byte_span_t { begin: BlockSize.wrapping_sub(1), end: BlockSize }));
//|     EXPECT_EQ(1, completion.count_has_bytes_in_span({ BlockSize, BlockSize + 1 }));
    EXPECT_EQ!(1, completion.count_has_bytes_in_span(tr_byte_span_t { begin: BlockSize, end: BlockSize.wrapping_add(1) }));
//|     EXPECT_EQ(2, completion.count_has_bytes_in_span({ BlockSize - 1, BlockSize + 1 }));
    EXPECT_EQ!(2, completion.count_has_bytes_in_span(tr_byte_span_t { begin: BlockSize.wrapping_sub(1), end: BlockSize.wrapping_add(1) }));
//|     // test edge cases on piece boundary
//|     EXPECT_EQ(1, completion.count_has_bytes_in_span({ PieceSize - 1, PieceSize }));
    EXPECT_EQ!(1, completion.count_has_bytes_in_span(tr_byte_span_t { begin: PieceSize.wrapping_sub(1), end: PieceSize }));
//|     EXPECT_EQ(1, completion.count_has_bytes_in_span({ PieceSize, PieceSize + 1 }));
    EXPECT_EQ!(1, completion.count_has_bytes_in_span(tr_byte_span_t { begin: PieceSize, end: PieceSize.wrapping_add(1) }));
//|     EXPECT_EQ(2, completion.count_has_bytes_in_span({ PieceSize - 1, PieceSize + 1 }));
    EXPECT_EQ!(2, completion.count_has_bytes_in_span(tr_byte_span_t { begin: PieceSize.wrapping_sub(1), end: PieceSize.wrapping_add(1) }));
//|
//|     // test span that has a middle block
//|     EXPECT_EQ(BlockSize * 3, completion.count_has_bytes_in_span({ 0, BlockSize * 3 }));
    EXPECT_EQ!(BlockSize.wrapping_mul(3), completion.count_has_bytes_in_span(tr_byte_span_t { begin: 0, end: BlockSize.wrapping_mul(3) }));
//|     EXPECT_EQ(BlockSize * 2, completion.count_has_bytes_in_span({ BlockSize / 2, (BlockSize * 2) + (BlockSize / 2) }));
    EXPECT_EQ!(BlockSize.wrapping_mul(2), completion.count_has_bytes_in_span(tr_byte_span_t { begin: BlockSize / 2, end: BlockSize.wrapping_mul(2).wrapping_add(BlockSize / 2) }));
//|
//|     // test span where first block is missing
//|     blocks.unset(0);
    blocks.unset(0);
//|     completion.set_blocks(blocks);
    completion.set_blocks(blocks.clone());
//|     EXPECT_EQ(BlockSize * 2, completion.count_has_bytes_in_span({ 0, BlockSize * 3 }));
    EXPECT_EQ!(BlockSize.wrapping_mul(2), completion.count_has_bytes_in_span(tr_byte_span_t { begin: 0, end: BlockSize.wrapping_mul(3) }));
//|     EXPECT_EQ(BlockSize * 1.5, completion.count_has_bytes_in_span({ BlockSize / 2, (BlockSize * 2) + (BlockSize / 2) }));
    EXPECT_EQ!((BlockSize as f64) * 1.5, completion.count_has_bytes_in_span(tr_byte_span_t { begin: BlockSize / 2, end: BlockSize.wrapping_mul(2).wrapping_add(BlockSize / 2) }) as f64);
//|     // test span where final block is missing
//|     blocks.set_has_all();
    blocks.set_has_all();
//|     blocks.unset(2);
    blocks.unset(2);
//|     completion.set_blocks(blocks);
    completion.set_blocks(blocks.clone());
//|     EXPECT_EQ(BlockSize * 2, completion.count_has_bytes_in_span({ 0, BlockSize * 3 }));
    EXPECT_EQ!(BlockSize.wrapping_mul(2), completion.count_has_bytes_in_span(tr_byte_span_t { begin: 0, end: BlockSize.wrapping_mul(3) }));
//|     EXPECT_EQ(BlockSize * 1.5, completion.count_has_bytes_in_span({ BlockSize / 2, (BlockSize * 2) + (BlockSize / 2) }));
    EXPECT_EQ!((BlockSize as f64) * 1.5, completion.count_has_bytes_in_span(tr_byte_span_t { begin: BlockSize / 2, end: BlockSize.wrapping_mul(2).wrapping_add(BlockSize / 2) }) as f64);
//| }
});
//|
//| TEST_F(CompletionTest, wantNone)
//| {
TEST_F!(CompletionTest, wantNone, |this| {
//|     auto torrent = TestTorrent{};
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
    // [deviation: completion_test.002]
    let torrent__p: *mut TestTorrent = &raw mut torrent;
//|     auto constexpr TotalSize = uint64_t{ BlockSize * 4096 };
    const TotalSize: u64 = BlockSize.wrapping_mul(4096);
//|     auto constexpr PieceSize = uint64_t{ BlockSize * 64 };
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
//|     auto const block_info = tr_block_info{ TotalSize, PieceSize };
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|     auto completion = torrent.makeCompletion(block_info);
    let mut completion = TestTorrent::makeCompletion(torrent__p, &block_info);
//|
//|     // we have some data
//|     completion.add_block(0);
    completion.add_block(0);
//|
//|     // and want nothing
//|     for (tr_piece_index_t i = 0, n = block_info.block_count(); i < n; ++i)
//|     {
    {
        let mut i: tr_piece_index_t = 0;
        let n = block_info.block_count();
        while i < n {
//|         torrent.dnd_pieces.insert(i);
            // [deviation: completion_test.002]
            // SAFETY: torrent__p points at the live local `torrent`, which is only reached through it from here on, as C++'s captured `this`
            unsafe { (*torrent__p).dnd_pieces.insert(i); }
//|     }
            i = i.wrapping_add(1);
        } }
//|     completion.invalidate_size_when_done();
    completion.invalidate_size_when_done();
//|
//|     EXPECT_LE(completion.has_total(), completion.size_when_done());
    EXPECT_LE!(completion.has_total(), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|     EXPECT_EQ(completion.has_total(), block_info.BlockSize);
    EXPECT_EQ!(completion.has_total(), tr_block_info::BlockSize as u64);
//|     EXPECT_EQ(completion.size_when_done(), block_info.BlockSize);
    EXPECT_EQ!(completion.size_when_done(&TestTorrent::wanted(&raw const torrent)), tr_block_info::BlockSize as u64);
//|     EXPECT_LE(completion.left_until_done(), completion.size_when_done());
    EXPECT_LE!(completion.left_until_done(&TestTorrent::wanted(&raw const torrent)), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|     EXPECT_EQ(completion.left_until_done(), 0);
    EXPECT_EQ!(completion.left_until_done(&TestTorrent::wanted(&raw const torrent)), 0);
//|
//|     // but we magically get a block anyway
//|     completion.add_block(1);
    completion.add_block(1);
//|
//|     EXPECT_LE(completion.has_total(), completion.size_when_done());
    EXPECT_LE!(completion.has_total(), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|     EXPECT_EQ(completion.has_total(), 2 * block_info.BlockSize);
    EXPECT_EQ!(completion.has_total(), tr_block_info::BlockSize.wrapping_mul(2) as u64);
//|     EXPECT_EQ(completion.size_when_done(), 2 * block_info.BlockSize);
    EXPECT_EQ!(completion.size_when_done(&TestTorrent::wanted(&raw const torrent)), tr_block_info::BlockSize.wrapping_mul(2) as u64);
//|     EXPECT_LE(completion.left_until_done(), completion.size_when_done());
    EXPECT_LE!(completion.left_until_done(&TestTorrent::wanted(&raw const torrent)), completion.size_when_done(&TestTorrent::wanted(&raw const torrent)));
//|     EXPECT_EQ(completion.left_until_done(), 0);
    EXPECT_EQ!(completion.left_until_done(&TestTorrent::wanted(&raw const torrent)), 0);
//| }
});

// BUG-05 regression test (A12-B13): more tabs than blocks must give finite bins
TEST_F!(CompletionTest, amountDoneMoreTabsThanBlocksBug05, |this| {
    let mut torrent = TestTorrent { dnd_pieces: BTreeSet::new() };
    const TotalSize: u64 = BlockSize.wrapping_mul(4096).wrapping_add(1);
    const PieceSize: u64 = BlockSize.wrapping_mul(64);
    let block_info = tr_block_info::new__2(TotalSize, PieceSize as u32);
    let mut completion = TestTorrent::makeCompletion(&raw const torrent, &block_info);
    let n_tabs: usize = block_info.block_count() as usize + 3;
    let mut bins = vec![0.0f32; n_tabs];
    completion.amount_done(bins.as_mut_ptr(), bins.len());
    bins.iter().for_each(|&bin| { EXPECT_TRUE!(bin.is_finite() && (0.0..=1.0).contains(&bin)); });
});
