use crate::*;
//@ upstream: tests/libtransmission/block-info-test.cc
//| // This file Copyright (C) 2021-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/block-info.h>
use crate::block_info::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using BlockInfoTest = ::libtransmission::test::TransmissionTest;
pub type BlockInfoTest = TransmissionTest;
//|
//| TEST_F(BlockInfoTest, fieldsAreSet)
//| {
TEST_F!(BlockInfoTest, fieldsAreSet, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024 } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 4U };
    const PieceCount: u64 = 4;
//|     static auto constexpr TotalSize = PieceSize * PieceCount;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount);
//|
//|     auto info = tr_block_info{ TotalSize, PieceSize };
    let mut info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     EXPECT_EQ(ExpectedBlockSize, info.block_size(info.block_count() - 1));
    EXPECT_EQ!(ExpectedBlockSize, info.block_size(info.block_count().wrapping_sub(1)) as u64);
//|     EXPECT_EQ(PieceCount, info.piece_count());
    EXPECT_EQ!(PieceCount, info.piece_count() as u64);
//|     EXPECT_EQ(PieceSize, info.piece_size(info.piece_count() - 1));
    EXPECT_EQ!(PieceSize, info.piece_size__2(info.piece_count().wrapping_sub(1)) as u64);
//|     EXPECT_EQ(PieceSize, info.piece_size());
    EXPECT_EQ!(PieceSize, info.piece_size() as u64);
//|     EXPECT_EQ(TotalSize, info.total_size());
    EXPECT_EQ!(TotalSize, info.total_size());
//|
//|     info = tr_block_info{ 0U, 0U };
    info = tr_block_info::new__2(0, 0);
//|     EXPECT_EQ(0U, info.block_size(info.block_count() - 1));
    EXPECT_EQ!(0, info.block_size(info.block_count().wrapping_sub(1)) as u64);
//|     EXPECT_EQ(0U, info.piece_count());
    EXPECT_EQ!(0, info.piece_count());
//|     EXPECT_EQ(0U, info.piece_size(info.piece_count() - 1));
    EXPECT_EQ!(0, info.piece_size__2(info.piece_count().wrapping_sub(1)));
//|     EXPECT_EQ(0U, info.piece_size());
    EXPECT_EQ!(0, info.piece_size());
//|     EXPECT_EQ(0U, info.total_size());
    EXPECT_EQ!(0, info.total_size());
//| }
});
//|
//| TEST_F(BlockInfoTest, handlesOddSize)
//| {
TEST_F!(BlockInfoTest, handlesOddSize, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1U)) + 1U;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto const info = tr_block_info{ TotalSize, PieceSize };
    let info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     EXPECT_EQ(1U, info.block_size(info.block_count() - 1));
    EXPECT_EQ!(1, info.block_size(info.block_count().wrapping_sub(1)));
//|     EXPECT_EQ(1U, info.piece_size(info.piece_count() - 1));
    EXPECT_EQ!(1, info.piece_size__2(info.piece_count().wrapping_sub(1)));
//|     EXPECT_EQ(PieceCount, info.piece_count());
    EXPECT_EQ!(PieceCount, info.piece_count() as u64);
//|     EXPECT_EQ(PieceSize, info.piece_size());
    EXPECT_EQ!(PieceSize, info.piece_size() as u64);
//|     EXPECT_EQ(TotalSize, info.total_size());
    EXPECT_EQ!(TotalSize, info.total_size());
//| }
});
//|
//| TEST_F(BlockInfoTest, pieceSize)
//| {
TEST_F!(BlockInfoTest, pieceSize, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1U)) + 1U;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto const info = tr_block_info{ TotalSize, PieceSize };
    let info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     EXPECT_EQ(PieceSize, info.piece_size(info.piece_count() - 2));
    EXPECT_EQ!(PieceSize, info.piece_size__2(info.piece_count().wrapping_sub(2)) as u64);
//|     EXPECT_EQ(1U, info.piece_size(info.piece_count() - 1));
    EXPECT_EQ!(1, info.piece_size__2(info.piece_count().wrapping_sub(1)));
//| }
});
//|
//| TEST_F(BlockInfoTest, blockSize)
//| {
TEST_F!(BlockInfoTest, blockSize, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1)) + 1;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto const info = tr_block_info{ TotalSize, PieceSize };
    let info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     EXPECT_EQ(ExpectedBlockSize, info.block_size(info.block_count() - 2));
    EXPECT_EQ!(ExpectedBlockSize, info.block_size(info.block_count().wrapping_sub(2)) as u64);
//|     EXPECT_EQ(1U, info.block_size(info.block_count() - 1));
    EXPECT_EQ!(1, info.block_size(info.block_count().wrapping_sub(1)));
//| }
});
//|
//| TEST_F(BlockInfoTest, blockSpanForPiece)
//| {
TEST_F!(BlockInfoTest, blockSpanForPiece, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1U)) + 1U;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto info = tr_block_info{ TotalSize, PieceSize };
    let mut info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     EXPECT_EQ(0U, info.block_span_for_piece(0).begin);
    EXPECT_EQ!(0, info.block_span_for_piece(0).begin);
//|     EXPECT_EQ(4U, info.block_span_for_piece(0).end);
    EXPECT_EQ!(4, info.block_span_for_piece(0).end);
//|     EXPECT_EQ(12U, info.block_span_for_piece(3).begin);
    EXPECT_EQ!(12, info.block_span_for_piece(3).begin);
//|     EXPECT_EQ(16U, info.block_span_for_piece(3).end);
    EXPECT_EQ!(16, info.block_span_for_piece(3).end);
//|     EXPECT_EQ(16U, info.block_span_for_piece(4).begin);
    EXPECT_EQ!(16, info.block_span_for_piece(4).begin);
//|     EXPECT_EQ(17U, info.block_span_for_piece(4).end);
    EXPECT_EQ!(17, info.block_span_for_piece(4).end);
//|
//|     // test that uninitialized block_info returns an invalid span
//|     info = tr_block_info{};
    info = tr_block_info::new();
//|     EXPECT_EQ(0U, info.block_span_for_piece(0).begin);
    EXPECT_EQ!(0, info.block_span_for_piece(0).begin);
//|     EXPECT_EQ(0U, info.block_span_for_piece(0).end);
    EXPECT_EQ!(0, info.block_span_for_piece(0).end);
//| }
});
//|
//| TEST_F(BlockInfoTest, blockLoc)
//| {
TEST_F!(BlockInfoTest, blockLoc, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1U)) + 1U;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto const info = tr_block_info{ TotalSize, PieceSize };
    let info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // begin
//|     auto loc = info.block_loc(0);
    let mut loc = info.block_loc(0);
//|     EXPECT_EQ(tr_block_info::Location{}, loc);
    EXPECT_EQ!(tr_block_info__Location::new(), loc);
//|
//|     // third block is halfway through the first piece
//|     loc = info.block_loc(2);
    loc = info.block_loc(2);
//|     EXPECT_EQ(ExpectedBlockSize * 2U, loc.byte);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_mul(2), loc.byte);
//|     EXPECT_EQ(2U, loc.block);
    EXPECT_EQ!(2, loc.block);
//|     EXPECT_EQ(0U, loc.block_offset);
    EXPECT_EQ!(0, loc.block_offset);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(ExpectedBlockSize * 2U, loc.piece_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_mul(2), loc.piece_offset as u64);
//|
//|     // second piece aligns with fifth block
//|     loc = info.block_loc(4);
    loc = info.block_loc(4);
//|     EXPECT_EQ(PieceSize, loc.byte);
    EXPECT_EQ!(PieceSize, loc.byte);
//|     EXPECT_EQ(4U, loc.block);
    EXPECT_EQ!(4, loc.block);
//|     EXPECT_EQ(0U, loc.block_offset);
    EXPECT_EQ!(0, loc.block_offset);
//|     EXPECT_EQ(1U, loc.piece);
    EXPECT_EQ!(1, loc.piece);
//|     EXPECT_EQ(0U, loc.piece_offset);
    EXPECT_EQ!(0, loc.piece_offset);
//| }
});
//|
//| TEST_F(BlockInfoTest, blockLastLoc)
//| {
TEST_F!(BlockInfoTest, blockLastLoc, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1U)) + 1U;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto const info = tr_block_info{ TotalSize, PieceSize };
    let info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // begin
//|     auto loc = info.block_last_loc(0);
    let mut loc = info.block_last_loc(0);
//|     EXPECT_EQ(ExpectedBlockSize - 1U, loc.byte);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.byte);
//|     EXPECT_EQ(0U, loc.block);
    EXPECT_EQ!(0, loc.block);
//|     EXPECT_EQ(ExpectedBlockSize - 1U, loc.block_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.block_offset as u64);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(ExpectedBlockSize - 1U, loc.piece_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.piece_offset as u64);
//|
//|     // third block is halfway through the first piece
//|     loc = info.block_last_loc(2);
    loc = info.block_last_loc(2);
//|     EXPECT_EQ((ExpectedBlockSize * 3U) - 1U, loc.byte);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_mul(3).wrapping_sub(1), loc.byte);
//|     EXPECT_EQ(2U, loc.block);
    EXPECT_EQ!(2, loc.block);
//|     EXPECT_EQ(ExpectedBlockSize - 1U, loc.block_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.block_offset as u64);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ((ExpectedBlockSize * 3U) - 1U, loc.piece_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_mul(3).wrapping_sub(1), loc.piece_offset as u64);
//|
//|     // second piece aligns with fifth block
//|     loc = info.block_last_loc(4);
    loc = info.block_last_loc(4);
//|     EXPECT_EQ(PieceSize + ExpectedBlockSize - 1U, loc.byte);
    EXPECT_EQ!(PieceSize.wrapping_add(ExpectedBlockSize).wrapping_sub(1), loc.byte);
//|     EXPECT_EQ(4U, loc.block);
    EXPECT_EQ!(4, loc.block);
//|     EXPECT_EQ(ExpectedBlockSize - 1U, loc.block_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.block_offset as u64);
//|     EXPECT_EQ(1U, loc.piece);
    EXPECT_EQ!(1, loc.piece);
//|     EXPECT_EQ(ExpectedBlockSize - 1U, loc.piece_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.piece_offset as u64);
//| }
});
//|
//| TEST_F(BlockInfoTest, pieceLoc)
//| {
TEST_F!(BlockInfoTest, pieceLoc, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1U)) + 1U;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto const info = tr_block_info{ TotalSize, PieceSize };
    let info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     // begin
//|     auto loc = info.piece_loc(0);
    let mut loc = info.piece_loc(0, 0, 0);
//|     EXPECT_EQ(tr_block_info::Location{}, loc);
    EXPECT_EQ!(tr_block_info__Location::new(), loc);
//|
//|     for (uint64_t i = 0; i < PieceCount; ++i)
//|     {
    { let mut i: u64 = 0; while i < PieceCount {
//|         loc = info.piece_loc(i);
        loc = info.piece_loc(i as u32, 0, 0);
//|         EXPECT_EQ(info.block_loc(i * ExpectedBlocksPerPiece), loc);
        EXPECT_EQ!(info.block_loc(i.wrapping_mul(ExpectedBlocksPerPiece) as u32), loc);
//|         EXPECT_EQ(PieceSize * i, loc.byte);
        EXPECT_EQ!(PieceSize.wrapping_mul(i), loc.byte);
//|         EXPECT_EQ(ExpectedBlocksPerPiece * i, loc.block);
        EXPECT_EQ!(ExpectedBlocksPerPiece.wrapping_mul(i), loc.block as u64);
//|         EXPECT_EQ(0U, loc.block_offset);
        EXPECT_EQ!(0, loc.block_offset);
//|         EXPECT_EQ(i, loc.piece);
        EXPECT_EQ!(i, loc.piece as u64);
//|         EXPECT_EQ(0U, loc.piece_offset);
        EXPECT_EQ!(0, loc.piece_offset);
//|     }
        i = i.wrapping_add(1); } }
//|
//|     loc = info.piece_loc(0, PieceSize - 1);
    loc = info.piece_loc(0, PieceSize.wrapping_sub(1) as u32, 0);
//|     EXPECT_EQ(PieceSize - 1, loc.byte);
    EXPECT_EQ!(PieceSize.wrapping_sub(1), loc.byte);
//|     EXPECT_EQ(ExpectedBlocksPerPiece - 1, loc.block);
    EXPECT_EQ!(ExpectedBlocksPerPiece.wrapping_sub(1), loc.block as u64);
//|     EXPECT_EQ(ExpectedBlockSize - 1, loc.block_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.block_offset as u64);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(PieceSize - 1, loc.piece_offset);
    EXPECT_EQ!(PieceSize.wrapping_sub(1), loc.piece_offset as u64);
//|
//|     loc = info.piece_loc(0, PieceSize);
    loc = info.piece_loc(0, PieceSize as u32, 0);
//|     EXPECT_EQ(PieceSize, loc.byte);
    EXPECT_EQ!(PieceSize, loc.byte);
//|     EXPECT_EQ(ExpectedBlocksPerPiece, loc.block);
    EXPECT_EQ!(ExpectedBlocksPerPiece, loc.block as u64);
//|     EXPECT_EQ(0U, loc.block_offset);
    EXPECT_EQ!(0, loc.block_offset);
//|     EXPECT_EQ(1U, loc.piece);
    EXPECT_EQ!(1, loc.piece);
//|     EXPECT_EQ(0U, loc.piece_offset);
    EXPECT_EQ!(0, loc.piece_offset);
//|
//|     loc = info.piece_loc(0, PieceSize + 1);
    loc = info.piece_loc(0, PieceSize.wrapping_add(1) as u32, 0);
//|     EXPECT_EQ(PieceSize + 1, loc.byte);
    EXPECT_EQ!(PieceSize.wrapping_add(1), loc.byte);
//|     EXPECT_EQ(ExpectedBlocksPerPiece, loc.block);
    EXPECT_EQ!(ExpectedBlocksPerPiece, loc.block as u64);
//|     EXPECT_EQ(1U, loc.block_offset);
    EXPECT_EQ!(1, loc.block_offset);
//|     EXPECT_EQ(1U, loc.piece);
    EXPECT_EQ!(1, loc.piece);
//|     EXPECT_EQ(1U, loc.piece_offset);
    EXPECT_EQ!(1, loc.piece_offset);
//| }
});
//|
//| TEST_F(BlockInfoTest, byteLoc)
//| {
TEST_F!(BlockInfoTest, byteLoc, |this| {
//|     static auto constexpr ExpectedBlockSize = uint64_t{ 1024U } * 16U;
    const ExpectedBlockSize: u64 = 1024 * 16;
//|     static auto constexpr ExpectedBlocksPerPiece = uint64_t{ 4U };
    const ExpectedBlocksPerPiece: u64 = 4;
//|     static auto constexpr PieceSize = ExpectedBlockSize * ExpectedBlocksPerPiece;
    const PieceSize: u64 = ExpectedBlockSize.wrapping_mul(ExpectedBlocksPerPiece);
//|     static auto constexpr PieceCount = uint64_t{ 5U };
    const PieceCount: u64 = 5;
//|     static auto constexpr TotalSize = (PieceSize * (PieceCount - 1U)) + 1U;
    const TotalSize: u64 = PieceSize.wrapping_mul(PieceCount.wrapping_sub(1)).wrapping_add(1);
//|
//|     auto const info = tr_block_info{ TotalSize, PieceSize };
    let info = tr_block_info::new__2(TotalSize, PieceSize as u32);
//|
//|     auto loc = info.byte_loc(0);
    let mut loc = info.byte_loc(0);
//|     EXPECT_EQ(tr_block_info::Location{}, loc);
    EXPECT_EQ!(tr_block_info__Location::new(), loc);
//|
//|     loc = info.byte_loc(1);
    loc = info.byte_loc(1);
//|     EXPECT_EQ(1U, loc.byte);
    EXPECT_EQ!(1, loc.byte);
//|     EXPECT_EQ(0U, loc.block);
    EXPECT_EQ!(0, loc.block);
//|     EXPECT_EQ(1U, loc.block_offset);
    EXPECT_EQ!(1, loc.block_offset);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(1U, loc.piece_offset);
    EXPECT_EQ!(1, loc.piece_offset);
//|
//|     auto n = ExpectedBlockSize - 1;
    let mut n: u64 = ExpectedBlockSize.wrapping_sub(1);
//|     loc = info.byte_loc(n);
    loc = info.byte_loc(n);
//|     EXPECT_EQ(n, loc.byte);
    EXPECT_EQ!(n, loc.byte);
//|     EXPECT_EQ(0U, loc.block);
    EXPECT_EQ!(0, loc.block);
//|     EXPECT_EQ(n, loc.block_offset);
    EXPECT_EQ!(n, loc.block_offset as u64);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(n, loc.piece_offset);
    EXPECT_EQ!(n, loc.piece_offset as u64);
//|
//|     n = ExpectedBlockSize;
    n = ExpectedBlockSize;
//|     loc = info.byte_loc(n);
    loc = info.byte_loc(n);
//|     EXPECT_EQ(n, loc.byte);
    EXPECT_EQ!(n, loc.byte);
//|     EXPECT_EQ(1U, loc.block);
    EXPECT_EQ!(1, loc.block);
//|     EXPECT_EQ(0U, loc.block_offset);
    EXPECT_EQ!(0, loc.block_offset);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(n, loc.piece_offset);
    EXPECT_EQ!(n, loc.piece_offset as u64);
//|
//|     n = ExpectedBlockSize + 1;
    n = ExpectedBlockSize.wrapping_add(1);
//|     loc = info.byte_loc(n);
    loc = info.byte_loc(n);
//|     EXPECT_EQ(n, loc.byte);
    EXPECT_EQ!(n, loc.byte);
//|     EXPECT_EQ(1U, loc.block);
    EXPECT_EQ!(1, loc.block);
//|     EXPECT_EQ(1U, loc.block_offset);
    EXPECT_EQ!(1, loc.block_offset);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(n, loc.piece_offset);
    EXPECT_EQ!(n, loc.piece_offset as u64);
//|
//|     n = PieceSize - 1;
    n = PieceSize.wrapping_sub(1);
//|     loc = info.byte_loc(n);
    loc = info.byte_loc(n);
//|     EXPECT_EQ(n, loc.byte);
    EXPECT_EQ!(n, loc.byte);
//|     EXPECT_EQ(ExpectedBlocksPerPiece - 1, loc.block);
    EXPECT_EQ!(ExpectedBlocksPerPiece.wrapping_sub(1), loc.block as u64);
//|     EXPECT_EQ(ExpectedBlockSize - 1, loc.block_offset);
    EXPECT_EQ!(ExpectedBlockSize.wrapping_sub(1), loc.block_offset as u64);
//|     EXPECT_EQ(0U, loc.piece);
    EXPECT_EQ!(0, loc.piece);
//|     EXPECT_EQ(n, loc.piece_offset);
    EXPECT_EQ!(n, loc.piece_offset as u64);
//|
//|     n = PieceSize;
    n = PieceSize;
//|     loc = info.byte_loc(n);
    loc = info.byte_loc(n);
//|     EXPECT_EQ(n, loc.byte);
    EXPECT_EQ!(n, loc.byte);
//|     EXPECT_EQ(ExpectedBlocksPerPiece, loc.block);
    EXPECT_EQ!(ExpectedBlocksPerPiece, loc.block as u64);
//|     EXPECT_EQ(0U, loc.block_offset);
    EXPECT_EQ!(0, loc.block_offset);
//|     EXPECT_EQ(1U, loc.piece);
    EXPECT_EQ!(1, loc.piece);
//|     EXPECT_EQ(0U, loc.piece_offset);
    EXPECT_EQ!(0, loc.piece_offset);
//| }
});
