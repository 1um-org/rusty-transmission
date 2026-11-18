use crate::*;
//@ upstream: tests/libtransmission/file-piece-map-test.cc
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
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <numeric>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/bitfield.h>
use crate::bitfield::*;
//| #include <libtransmission/block-info.h>
use crate::block_info::*;
//| #include <libtransmission/file-piece-map.h>
use crate::file_piece_map::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| class FilePieceMapTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     static constexpr size_t PieceSize{ tr_block_info::BlockSize };
impl FilePieceMapTest {
    pub const PieceSize: usize = tr_block_info::BlockSize as usize;
}
//|     static constexpr size_t TotalSize{ 10 * PieceSize };
impl FilePieceMapTest {
    pub const TotalSize: usize = 10 * Self::PieceSize;
}
//|     tr_block_info const block_info_{ TotalSize, PieceSize };
// [no-equivalent: field; see struct FilePieceMapTest below]
//|     tr_block_info const magnet_block_info_{ 0, 0 };
// [no-equivalent: field; see struct FilePieceMapTest below]
//|
//|     static constexpr std::array<uint64_t, 17> FileSizes{
//|         5U * PieceSize, // [offset 0] begins and ends on a piece boundary
//|         0U, // [offset 5 P] zero-sized files
//|         0U,
//|         0U,
//|         0U,
//|         PieceSize / 2U, // [offset 5 P] begins on a piece boundary
//|         PieceSize, // [offset 5.5 P] neither begins nor ends on a piece boundary, spans >1 piece
//|         10U, // [offset 6.5 P] small files all contained in a single piece
//|         9U,
//|         8U,
//|         7U,
//|         6U,
//|         ((3U * PieceSize) + (PieceSize / 2U) - 10U - 9U - 8U - 7U - 6U), // [offset 5.75P +10+9+8+7+6] ends end-of-torrent
//|         0U, // [offset 10P+1] zero-sized files at the end-of-torrent
//|         0U,
//|         0U,
//|         0U,
//|         // sum is 10P == TotalSize
//|     };
impl FilePieceMapTest {
    pub const FileSizes: [u64; 17] = [
        (5 * Self::PieceSize) as u64,
        0,
        0,
        0,
        0,
        (Self::PieceSize / 2) as u64,
        Self::PieceSize as u64,
        10,
        9,
        8,
        7,
        6,
        Self::PieceSize.wrapping_mul(3).wrapping_add(Self::PieceSize / 2).wrapping_sub(10).wrapping_sub(9).wrapping_sub(8).wrapping_sub(7).wrapping_sub(6) as u64,
        0,
        0,
        0,
        0,
    ];
}
//|
//|     void SetUp() override
//|     {
impl FilePieceMapTest {
    pub fn SetUp(&mut self) {
//|         static_assert(
//|             FileSizes[0] + FileSizes[1] + FileSizes[2] + FileSizes[3] + FileSizes[4] + FileSizes[5] + FileSizes[6] +
//|                 FileSizes[7] + FileSizes[8] + FileSizes[9] + FileSizes[10] + FileSizes[11] + FileSizes[12] + FileSizes[13] +
//|                 FileSizes[14] + FileSizes[15] + FileSizes[16] ==
//|             TotalSize);
        const _: () = assert!(
            FilePieceMapTest::FileSizes[0].wrapping_add(FilePieceMapTest::FileSizes[1]).wrapping_add(FilePieceMapTest::FileSizes[2]).wrapping_add(FilePieceMapTest::FileSizes[3]).wrapping_add(FilePieceMapTest::FileSizes[4]).wrapping_add(FilePieceMapTest::FileSizes[5]).wrapping_add(FilePieceMapTest::FileSizes[6]).wrapping_add(FilePieceMapTest::FileSizes[7]).wrapping_add(FilePieceMapTest::FileSizes[8]).wrapping_add(FilePieceMapTest::FileSizes[9]).wrapping_add(FilePieceMapTest::FileSizes[10]).wrapping_add(FilePieceMapTest::FileSizes[11]).wrapping_add(FilePieceMapTest::FileSizes[12]).wrapping_add(FilePieceMapTest::FileSizes[13]).wrapping_add(FilePieceMapTest::FileSizes[14]).wrapping_add(FilePieceMapTest::FileSizes[15]).wrapping_add(FilePieceMapTest::FileSizes[16]) == FilePieceMapTest::TotalSize as u64
        );
//|
//|         EXPECT_EQ(10U, block_info_.piece_count());
        EXPECT_EQ!(10, self.block_info_.piece_count());
//|         EXPECT_EQ(PieceSize, block_info_.piece_size());
        EXPECT_EQ!(Self::PieceSize as u32, self.block_info_.piece_size());
//|         EXPECT_EQ(TotalSize, block_info_.total_size());
        EXPECT_EQ!(Self::TotalSize as u64, self.block_info_.total_size());
//|         EXPECT_EQ(TotalSize, std::accumulate(std::begin(FileSizes), std::end(FileSizes), uint64_t{ 0 }));
        EXPECT_EQ!(Self::TotalSize as u64, Self::FileSizes.iter().fold(0u64, |a, b| a.wrapping_add(*b)));
//|     }
    }
}
//| };
#[repr(C)]
pub struct FilePieceMapTest {
    pub base: TransmissionTest,
    pub(crate) block_info_: tr_block_info,
    pub(crate) magnet_block_info_: tr_block_info,
}
impl Fixture for FilePieceMapTest {
    fn __new() -> Self {
        FilePieceMapTest {
            base: TransmissionTest::__new(),
            block_info_: tr_block_info::new__2(FilePieceMapTest::TotalSize as u64, FilePieceMapTest::PieceSize as u32),
            magnet_block_info_: tr_block_info::new__2(0, 0),
        }
    }
    fn SetUpTestSuite() { TransmissionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { FilePieceMapTest::SetUp(self) }
}
//|
//| TEST_F(FilePieceMapTest, fileOffset)
//| {
TEST_F!(FilePieceMapTest, fileOffset, |this| {
//|     auto const fpm = tr_file_piece_map{ block_info_, std::data(FileSizes), std::size(FileSizes) };
    let fpm = tr_file_piece_map::new__2(&this.block_info_, &FilePieceMapTest::FileSizes);
//|
//|     // first byte of the first file
//|     auto file_offset = fpm.file_offset(0U);
    let mut file_offset = fpm.file_offset(0);
//|     EXPECT_EQ(0U, file_offset.index);
    EXPECT_EQ!(0, file_offset.index);
//|     EXPECT_EQ(0U, file_offset.offset);
    EXPECT_EQ!(0, file_offset.offset);
//|
//|     // final byte of the first file
//|     file_offset = fpm.file_offset(FileSizes[0] - 1);
    file_offset = fpm.file_offset(FilePieceMapTest::FileSizes[0].wrapping_sub(1));
//|     EXPECT_EQ(0U, file_offset.index);
    EXPECT_EQ!(0, file_offset.index);
//|     EXPECT_EQ(FileSizes[0] - 1, file_offset.offset);
    EXPECT_EQ!(FilePieceMapTest::FileSizes[0].wrapping_sub(1), file_offset.offset);
//|
//|     // first byte of the second file
//|     // NB: this is an edge case, second file is 0 bytes.
//|     // The second nonzero file is file #5
//|     file_offset = fpm.file_offset(FileSizes[0]);
    file_offset = fpm.file_offset(FilePieceMapTest::FileSizes[0]);
//|     EXPECT_EQ(5U, file_offset.index);
    EXPECT_EQ!(5, file_offset.index);
//|     EXPECT_EQ(0U, file_offset.offset);
    EXPECT_EQ!(0, file_offset.offset);
//|
//|     // the last byte of in the torrent.
//|     // NB: reverse of previous edge case, since
//|     // the final 4 files in the torrent are all 0 bytes
//|     file_offset = fpm.file_offset(TotalSize - 1);
    file_offset = fpm.file_offset((FilePieceMapTest::TotalSize as u64).wrapping_sub(1));
//|     EXPECT_EQ(12U, file_offset.index);
    EXPECT_EQ!(12, file_offset.index);
//|     EXPECT_EQ(FileSizes[12] - 1, file_offset.offset);
    EXPECT_EQ!(FilePieceMapTest::FileSizes[12].wrapping_sub(1), file_offset.offset);
//| }
});
//|
//| TEST_F(FilePieceMapTest, pieceSpan)
//| {
TEST_F!(FilePieceMapTest, pieceSpan, |this| {
//|     // Note to reviewers: it's easy to see a nonexistent fencepost error here.
//|     // Remember everything is zero-indexed, so the 9 valid pieces are [0..10).
//|     // Piece #10 is the 'end' iterator position.
//|     auto constexpr ExpectedPieceSpans = std::array<tr_file_piece_map::piece_span_t, 17>{ {
//|         { 0U, 5U },
//|         { 5U, 6U },
//|         { 5U, 6U },
//|         { 5U, 6U },
//|         { 5U, 6U },
//|         { 5U, 6U },
//|         { 5U, 7U },
//|         { 6U, 7U },
//|         { 6U, 7U },
//|         { 6U, 7U },
//|         { 6U, 7U },
//|         { 6U, 7U },
//|         { 6U, 10U },
//|         { 9U, 10U },
//|         { 9U, 10U },
//|         { 9U, 10U },
//|         { 9U, 10U },
//|     } };
    let ExpectedPieceSpans: [tr_file_piece_map__piece_span_t; 17] = [
        tr_file_piece_map__piece_span_t { begin: 0, end: 5 },
        tr_file_piece_map__piece_span_t { begin: 5, end: 6 },
        tr_file_piece_map__piece_span_t { begin: 5, end: 6 },
        tr_file_piece_map__piece_span_t { begin: 5, end: 6 },
        tr_file_piece_map__piece_span_t { begin: 5, end: 6 },
        tr_file_piece_map__piece_span_t { begin: 5, end: 6 },
        tr_file_piece_map__piece_span_t { begin: 5, end: 7 },
        tr_file_piece_map__piece_span_t { begin: 6, end: 7 },
        tr_file_piece_map__piece_span_t { begin: 6, end: 7 },
        tr_file_piece_map__piece_span_t { begin: 6, end: 7 },
        tr_file_piece_map__piece_span_t { begin: 6, end: 7 },
        tr_file_piece_map__piece_span_t { begin: 6, end: 7 },
        tr_file_piece_map__piece_span_t { begin: 6, end: 10 },
        tr_file_piece_map__piece_span_t { begin: 9, end: 10 },
        tr_file_piece_map__piece_span_t { begin: 9, end: 10 },
        tr_file_piece_map__piece_span_t { begin: 9, end: 10 },
        tr_file_piece_map__piece_span_t { begin: 9, end: 10 },
    ];
//|     EXPECT_EQ(std::size(FileSizes), std::size(ExpectedPieceSpans));
    EXPECT_EQ!(FilePieceMapTest::FileSizes.len(), ExpectedPieceSpans.len());
//|
//|     auto const fpm = tr_file_piece_map{ block_info_, std::data(FileSizes), std::size(FileSizes) };
    let fpm = tr_file_piece_map::new__2(&this.block_info_, &FilePieceMapTest::FileSizes);
//|     auto const n_files = fpm.file_count();
    let n_files = fpm.file_count();
//|     EXPECT_EQ(std::size(FileSizes), n_files);
    EXPECT_EQ!(FilePieceMapTest::FileSizes.len(), n_files);
//|     uint64_t offset = 0U;
    let mut offset: u64 = 0;
//|     for (tr_file_index_t file = 0U; file < n_files; ++file)
//|     {
    { let mut file: tr_file_index_t = 0; while (file as usize) < n_files {
//|         EXPECT_EQ(ExpectedPieceSpans[file].begin, fpm.piece_span_for_file(file).begin);
        EXPECT_EQ!(ExpectedPieceSpans[file as usize].begin, fpm.piece_span_for_file(file).begin);
//|         EXPECT_EQ(ExpectedPieceSpans[file].end, fpm.piece_span_for_file(file).end);
        EXPECT_EQ!(ExpectedPieceSpans[file as usize].end, fpm.piece_span_for_file(file).end);
//|         offset += FileSizes[file];
        offset = offset.wrapping_add(FilePieceMapTest::FileSizes[file as usize]);
//|     }
        file = file.wrapping_add(1); } }
//|     EXPECT_EQ(TotalSize, offset);
    EXPECT_EQ!(FilePieceMapTest::TotalSize as u64, offset);
//|     EXPECT_EQ(block_info_.piece_count(), fpm.piece_span_for_file(std::size(FileSizes) - 1U).end);
    EXPECT_EQ!(this.block_info_.piece_count(), fpm.piece_span_for_file((FilePieceMapTest::FileSizes.len().wrapping_sub(1)) as tr_file_index_t).end);
//| }
});
//|
//| TEST_F(FilePieceMapTest, priorities)
//| {
TEST_F!(FilePieceMapTest, priorities, |this| {
//|     auto const fpm = tr_file_piece_map{ block_info_, std::data(FileSizes), std::size(FileSizes) };
    let fpm = tr_file_piece_map::new__2(&this.block_info_, &FilePieceMapTest::FileSizes);
//|     auto file_priorities = tr_file_priorities(&fpm);
    let mut file_priorities = tr_file_priorities::new(&fpm);
//|     tr_file_index_t const n_files = std::size(FileSizes);
    let n_files: tr_file_index_t = FilePieceMapTest::FileSizes.len() as tr_file_index_t;
//|
//|     // make a helper to compare file & piece priorities
//|     auto expected_file_priorities = std::vector<tr_priority_t>(n_files, TR_PRI_NORMAL);
    let mut expected_file_priorities = vec![TR_PRI_NORMAL; n_files as usize];
//|     auto expected_piece_priorities = std::vector<tr_priority_t>(block_info_.piece_count(), TR_PRI_NORMAL);
    let mut expected_piece_priorities = vec![TR_PRI_NORMAL; this.block_info_.piece_count() as usize];
//|     auto const compare_to_expected = [&, this]()
//|     {
    // [deviation: file_piece_map_test.001]
    let compare_to_expected = |file_priorities: &tr_file_priorities, expected_file_priorities: &Vec<tr_priority_t>, expected_piece_priorities: &Vec<tr_priority_t>, this: &FilePieceMapTest| {
//|         for (tr_file_index_t i = 0U; i < n_files; ++i)
//|         {
        { let mut i: tr_file_index_t = 0; while i < n_files {
//|             auto const expected = expected_file_priorities[i];
            let expected = expected_file_priorities[i as usize];
//|             auto const actual = file_priorities.file_priority(i);
            let actual = file_priorities.file_priority(i);
//|             EXPECT_EQ(expected, actual) << "idx[" << i << "] expected [" << expected << "] actual [" << actual << ']';
            EXPECT_EQ!(expected, actual; "idx[", i, "] expected [", expected, "] actual [", actual, ']');
//|         }
            i = i.wrapping_add(1); } }
//|         for (tr_piece_index_t i = 0U; i < block_info_.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < this.block_info_.piece_count() {
//|             auto const expected = expected_piece_priorities[i];
            let expected = expected_piece_priorities[i as usize];
//|             auto const actual = file_priorities.piece_priority(i);
            let actual = file_priorities.piece_priority(&fpm, i);
//|             EXPECT_EQ(expected, actual) << "idx[" << i << "] expected [" << expected << "] actual [" << actual << ']';
            EXPECT_EQ!(expected, actual; "idx[", i, "] expected [", expected, "] actual [", actual, ']');
//|         }
            i = i.wrapping_add(1); } }
//|     };
    };
//|
//|     auto const mark_file_endpoints_as_high_priority = [&]()
//|     {
    let mark_file_endpoints_as_high_priority = |expected_piece_priorities: &mut Vec<tr_priority_t>| {
//|         for (tr_file_index_t file = 0U; file < n_files; ++file)
//|         {
        { let mut file: tr_file_index_t = 0; while file < n_files {
//|             auto const [begin_piece, end_piece] = fpm.piece_span_for_file(file);
            let tr_file_piece_map__piece_span_t { begin: begin_piece, end: end_piece } = fpm.piece_span_for_file(file);
//|             expected_piece_priorities[begin_piece] = TR_PRI_HIGH;
            expected_piece_priorities[begin_piece as usize] = TR_PRI_HIGH;
//|             if (end_piece > begin_piece)
//|             {
            if end_piece > begin_piece {
//|                 expected_piece_priorities[end_piece - 1U] = TR_PRI_HIGH;
                expected_piece_priorities[end_piece.wrapping_sub(1) as usize] = TR_PRI_HIGH;
//|             }
            }
//|         }
            file = file.wrapping_add(1); } }
//|     };
    };
//|
//|     // check default priority is normal
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|
//|     // set the first file as high priority.
//|     // since this begins and ends on a piece boundary,
//|     // this shouldn't affect any other files' pieces
//|     auto pri = TR_PRI_HIGH;
    let mut pri = TR_PRI_HIGH;
//|     EXPECT_TRUE(file_priorities.set(0U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 0, pri));
//|     expected_file_priorities[0] = pri;
    expected_file_priorities[0] = pri;
//|     for (size_t i = 0U; i < 5U; ++i)
//|     {
    { let mut i: usize = 0; while i < 5 {
//|         expected_piece_priorities[i] = pri;
        expected_piece_priorities[i] = pri;
//|     }
        i = i.wrapping_add(1); } }
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|
//|     // This file shares a piece with another file.
//|     // If _either_ is set to high, the piece's priority should be high.
//|     // file #5: byte [5P, 5.5P) piece [5, 6)
//|     // file #6: byte [5.5P, 6.5P) piece [5, 7)
//|     //
//|     // first test setting file #5...
//|     pri = TR_PRI_HIGH;
    pri = TR_PRI_HIGH;
//|     EXPECT_TRUE(file_priorities.set(5U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 5, pri));
//|     expected_file_priorities[5] = pri;
    expected_file_priorities[5] = pri;
//|     expected_piece_priorities[5] = pri;
    expected_piece_priorities[5] = pri;
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|     // ...and that shared piece should still be the same when both are high...
//|     EXPECT_TRUE(file_priorities.set(6U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 6, pri));
//|     expected_file_priorities[6] = pri;
    expected_file_priorities[6] = pri;
//|     expected_piece_priorities[5] = pri;
    expected_piece_priorities[5] = pri;
//|     expected_piece_priorities[6] = pri;
    expected_piece_priorities[6] = pri;
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|     // ...and that shared piece should still be the same when only 6 is high...
//|     pri = TR_PRI_NORMAL;
    pri = TR_PRI_NORMAL;
//|     EXPECT_TRUE(file_priorities.set(5U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 5, pri));
//|     expected_file_priorities[5] = pri;
    expected_file_priorities[5] = pri;
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|
//|     // setup for the next test: set all files to low priority
//|     pri = TR_PRI_LOW;
    pri = TR_PRI_LOW;
//|     for (tr_file_index_t i = 0U; i < n_files; ++i)
//|     {
    { let mut i: tr_file_index_t = 0; while i < n_files {
//|         EXPECT_TRUE(file_priorities.set(i, pri));
        EXPECT_TRUE!(file_priorities.set(&fpm, i, pri));
//|     }
        i = i.wrapping_add(1); } }
//|     std::fill(std::begin(expected_file_priorities), std::end(expected_file_priorities), pri);
    expected_file_priorities.fill(pri);
//|     std::fill(std::begin(expected_piece_priorities), std::end(expected_piece_priorities), pri);
    expected_piece_priorities.fill(pri);
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|
//|     // Raise the priority of a small 1-piece file.
//|     // Since it's the highest priority in the piece, piecePriority() should return its value.
//|     // file #8: byte [6.5P+10, 6.5P+19) piece [6, 7)
//|     pri = TR_PRI_NORMAL;
    pri = TR_PRI_NORMAL;
//|     EXPECT_TRUE(file_priorities.set(8U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 8, pri));
//|     expected_file_priorities[8] = pri;
    expected_file_priorities[8] = pri;
//|     expected_piece_priorities[6] = pri;
    expected_piece_priorities[6] = pri;
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|     // Raise the priority of another small 1-piece file in the same piece.
//|     // Since _it_ now has the highest priority in the piece, piecePriority should return _its_ value.
//|     // file #9: byte [6.5P+19, 6.5P+27) piece [6, 7)
//|     pri = TR_PRI_HIGH;
    pri = TR_PRI_HIGH;
//|     EXPECT_TRUE(file_priorities.set(9U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 9, pri));
//|     expected_file_priorities[9] = pri;
    expected_file_priorities[9] = pri;
//|     expected_piece_priorities[6] = pri;
    expected_piece_priorities[6] = pri;
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|
//|     // Prep for the next test: set all files to normal priority
//|     pri = TR_PRI_NORMAL;
    pri = TR_PRI_NORMAL;
//|     for (tr_file_index_t i = 0U; i < n_files; ++i)
//|     {
    { let mut i: tr_file_index_t = 0; while i < n_files {
//|         EXPECT_EQ(expected_file_priorities[i] != pri, file_priorities.set(i, pri));
        EXPECT_EQ!(expected_file_priorities[i as usize] != pri, file_priorities.set(&fpm, i, pri));
//|     }
        i = i.wrapping_add(1); } }
//|     std::fill(std::begin(expected_file_priorities), std::end(expected_file_priorities), pri);
    expected_file_priorities.fill(pri);
//|     std::fill(std::begin(expected_piece_priorities), std::end(expected_piece_priorities), pri);
    expected_piece_priorities.fill(pri);
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|
//|     // *Sigh* OK what happens to piece priorities if you set the priority
//|     // of a zero-byte file. Arguably nothing should happen since you can't
//|     // download an empty file. But that would complicate the code for a
//|     // pretty stupid use case, and treating 0-sized files the same as any
//|     // other does no real harm. Let's KISS.
//|     //
//|     // Check that even zero-sized files can change a piece's priority
//|     // file #1: byte [5P, 5P) piece [5, 6)
//|     pri = TR_PRI_HIGH;
    pri = TR_PRI_HIGH;
//|     EXPECT_TRUE(file_priorities.set(1U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 1, pri));
//|     expected_file_priorities[1] = pri;
    expected_file_priorities[1] = pri;
//|     expected_piece_priorities[5] = pri;
    expected_piece_priorities[5] = pri;
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|     // Check that zero-sized files at the end of a torrent change the last piece's priority.
//|     // file #16 byte [10P, 10P) piece [9, 10)
//|     EXPECT_TRUE(file_priorities.set(16U, pri));
    EXPECT_TRUE!(file_priorities.set(&fpm, 16, pri));
//|     expected_file_priorities[16] = pri;
    expected_file_priorities[16] = pri;
//|     expected_piece_priorities[9] = pri;
    expected_piece_priorities[9] = pri;
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|
//|     // test the batch API
//|     auto file_indices = std::vector<tr_file_index_t>(n_files);
    let mut file_indices: Vec<tr_file_index_t> = vec![0; n_files as usize];
//|     std::iota(std::begin(file_indices), std::end(file_indices), 0U);
    for (i, x) in file_indices.iter_mut().enumerate() { *x = i as tr_file_index_t; }
//|     pri = TR_PRI_HIGH;
    pri = TR_PRI_HIGH;
//|     EXPECT_TRUE(file_priorities.set(std::data(file_indices), std::size(file_indices), pri));
    EXPECT_TRUE!(file_priorities.set__2(&fpm, file_indices.as_ptr(), file_indices.len(), pri));
//|     std::fill(std::begin(expected_file_priorities), std::end(expected_file_priorities), pri);
    expected_file_priorities.fill(pri);
//|     std::fill(std::begin(expected_piece_priorities), std::end(expected_piece_priorities), pri);
    expected_piece_priorities.fill(pri);
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//|     pri = TR_PRI_LOW;
    pri = TR_PRI_LOW;
//|     EXPECT_TRUE(file_priorities.set(std::data(file_indices), std::size(file_indices), pri));
    EXPECT_TRUE!(file_priorities.set__2(&fpm, file_indices.as_ptr(), file_indices.len(), pri));
//|     std::fill(std::begin(expected_file_priorities), std::end(expected_file_priorities), pri);
    expected_file_priorities.fill(pri);
//|     std::fill(std::begin(expected_piece_priorities), std::end(expected_piece_priorities), pri);
    expected_piece_priorities.fill(pri);
//|     mark_file_endpoints_as_high_priority();
    mark_file_endpoints_as_high_priority(&mut expected_piece_priorities);
//|     compare_to_expected();
    compare_to_expected(&file_priorities, &expected_file_priorities, &expected_piece_priorities, this);
//| }
});
//|
//| TEST_F(FilePieceMapTest, priorityBounds)
//| {
TEST_F!(FilePieceMapTest, priorityBounds, |this| {
//|     // A torrent with no files yet -- a magnet before its metadata arrives --
//|     // must reject every index rather than index an empty vector.
//|     auto const empty_fpm = tr_file_piece_map{ magnet_block_info_, nullptr, 0U };
    let empty_fpm = tr_file_piece_map::new__2(&this.magnet_block_info_, &[]);
//|     auto empty_priorities = tr_file_priorities(&empty_fpm);
    let mut empty_priorities = tr_file_priorities::new(&empty_fpm);
//|     EXPECT_FALSE(empty_priorities.set(0U, TR_PRI_HIGH));
    EXPECT_FALSE!(empty_priorities.set(&empty_fpm, 0, TR_PRI_HIGH));
//|     EXPECT_EQ(TR_PRI_NORMAL, empty_priorities.file_priority(0U));
    EXPECT_EQ!(TR_PRI_NORMAL, empty_priorities.file_priority(0));
//|
//|     auto const fpm = tr_file_piece_map{ block_info_, std::data(FileSizes), std::size(FileSizes) };
    let fpm = tr_file_piece_map::new__2(&this.block_info_, &FilePieceMapTest::FileSizes);
//|     auto file_priorities = tr_file_priorities(&fpm);
    let mut file_priorities = tr_file_priorities::new(&fpm);
//|     tr_file_index_t const n_files = fpm.file_count();
    let n_files: tr_file_index_t = fpm.file_count() as tr_file_index_t;
//|
//|     EXPECT_EQ(TR_PRI_NORMAL, file_priorities.file_priority(n_files));
    EXPECT_EQ!(TR_PRI_NORMAL, file_priorities.file_priority(n_files));
//|
//|     EXPECT_TRUE(file_priorities.set(0U, TR_PRI_HIGH));
    EXPECT_TRUE!(file_priorities.set(&fpm, 0, TR_PRI_HIGH));
//|     EXPECT_FALSE(file_priorities.set(0U, TR_PRI_HIGH));
    EXPECT_FALSE!(file_priorities.set(&fpm, 0, TR_PRI_HIGH));
//|     EXPECT_FALSE(file_priorities.set(n_files, TR_PRI_LOW));
    EXPECT_FALSE!(file_priorities.set(&fpm, n_files, TR_PRI_LOW));
//|     EXPECT_EQ(TR_PRI_HIGH, file_priorities.file_priority(0U));
    EXPECT_EQ!(TR_PRI_HIGH, file_priorities.file_priority(0));
//|     EXPECT_EQ(TR_PRI_NORMAL, file_priorities.file_priority(n_files));
    EXPECT_EQ!(TR_PRI_NORMAL, file_priorities.file_priority(n_files));
//|
//|     auto const invalid_files = std::array<tr_file_index_t, 2>{ 1U, n_files };
    let invalid_files: [tr_file_index_t; 2] = [1, n_files];
//|     EXPECT_FALSE(file_priorities.set(std::data(invalid_files), std::size(invalid_files), TR_PRI_LOW));
    EXPECT_FALSE!(file_priorities.set__2(&fpm, invalid_files.as_ptr(), invalid_files.len(), TR_PRI_LOW));
//|     EXPECT_EQ(TR_PRI_NORMAL, file_priorities.file_priority(1U));
    EXPECT_EQ!(TR_PRI_NORMAL, file_priorities.file_priority(1));
//|
//|     constexpr auto Files = std::array<tr_file_index_t, 2>{ 1U, 2U };
    const Files: [tr_file_index_t; 2] = [1, 2];
//|     EXPECT_TRUE(file_priorities.set(std::data(Files), std::size(Files), TR_PRI_LOW));
    EXPECT_TRUE!(file_priorities.set__2(&fpm, Files.as_ptr(), Files.len(), TR_PRI_LOW));
//|     EXPECT_FALSE(file_priorities.set(std::data(Files), std::size(Files), TR_PRI_LOW));
    EXPECT_FALSE!(file_priorities.set__2(&fpm, Files.as_ptr(), Files.len(), TR_PRI_LOW));
//|     EXPECT_EQ(TR_PRI_LOW, file_priorities.file_priority(1U));
    EXPECT_EQ!(TR_PRI_LOW, file_priorities.file_priority(1));
//|     EXPECT_EQ(TR_PRI_LOW, file_priorities.file_priority(2U));
    EXPECT_EQ!(TR_PRI_LOW, file_priorities.file_priority(2));
//| }
});
//|
//| TEST_F(FilePieceMapTest, wanted)
//| {
TEST_F!(FilePieceMapTest, wanted, |this| {
//|     auto const fpm = tr_file_piece_map{ block_info_, std::data(FileSizes), std::size(FileSizes) };
    let fpm = tr_file_piece_map::new__2(&this.block_info_, &FilePieceMapTest::FileSizes);
//|     auto files_wanted = tr_files_wanted(&fpm);
    let mut files_wanted = tr_files_wanted::new(&fpm);
//|     tr_file_index_t const n_files = std::size(FileSizes);
    let n_files: tr_file_index_t = FilePieceMapTest::FileSizes.len() as tr_file_index_t;
//|
//|     // make a helper to compare file & piece wanted bitfields
//|     auto expected_files_wanted = tr_bitfield(n_files);
    let mut expected_files_wanted = tr_bitfield::new(n_files as usize);
//|     auto expected_pieces_wanted = tr_bitfield(block_info_.piece_count());
    let mut expected_pieces_wanted = tr_bitfield::new(this.block_info_.piece_count() as usize);
//|     auto const compare_to_expected = [&, this]()
//|     {
    // [deviation: file_piece_map_test.001]
    let compare_to_expected = |files_wanted: &tr_files_wanted, expected_files_wanted: &tr_bitfield, expected_pieces_wanted: &tr_bitfield, this: &FilePieceMapTest| {
//|         for (tr_file_index_t i = 0U; i < n_files; ++i)
//|         {
        { let mut i: tr_file_index_t = 0; while i < n_files {
//|             auto const expected = expected_files_wanted.test(i);
            let expected = expected_files_wanted.test(i as usize);
//|             auto const actual = files_wanted.file_wanted(i);
            let actual = files_wanted.file_wanted(i);
//|             EXPECT_EQ(expected, actual) << "idx[" << i << "] expected [" << expected << "] actual [" << actual << ']';
            EXPECT_EQ!(expected, actual; "idx[", i, "] expected [", expected, "] actual [", actual, ']');
//|         }
            i = i.wrapping_add(1); } }
//|         for (tr_piece_index_t i = 0U; i < block_info_.piece_count(); ++i)
//|         {
        { let mut i: tr_piece_index_t = 0; while i < this.block_info_.piece_count() {
//|             auto const expected = expected_pieces_wanted.test(i);
            let expected = expected_pieces_wanted.test(i as usize);
//|             auto const actual = files_wanted.piece_wanted(i);
            let actual = files_wanted.piece_wanted(&fpm, i);
//|             EXPECT_EQ(expected, actual) << "idx[" << i << "] expected [" << expected << "] actual [" << actual << ']';
            EXPECT_EQ!(expected, actual; "idx[", i, "] expected [", expected, "] actual [", actual, ']');
//|         }
            i = i.wrapping_add(1); } }
//|     };
    };
//|
//|     // check everything is wanted by default
//|     expected_files_wanted.set_has_all();
    expected_files_wanted.set_has_all();
//|     expected_pieces_wanted.set_has_all();
    expected_pieces_wanted.set_has_all();
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|
//|     // set the first file as not wanted.
//|     // since this begins and ends on a piece boundary,
//|     // this shouldn't affect any other files' pieces
//|     bool const wanted = false;
    let wanted: bool = false;
//|     files_wanted.set(0U, wanted);
    files_wanted.set(0, wanted);
//|     expected_files_wanted.set(0U, wanted);
    expected_files_wanted.set(0, wanted);
//|     expected_pieces_wanted.set_span(0U, 5U, wanted);
    expected_pieces_wanted.set_span(0, 5, wanted);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|
//|     // now test when a piece has >1 file.
//|     // if *any* file in that piece is wanted, then we want the piece too.
//|     // file #1: byte [5P, 5P) piece [5, 6) (zero-byte file)
//|     // file #2: byte [5P, 5P) piece [5, 6) (zero-byte file)
//|     // file #3: byte [5P, 5P) piece [5, 6) (zero-byte file)
//|     // file #4: byte [5P, 5P) piece [5, 6) (zero-byte file)
//|     // file #5: byte [5P, 5.5P) piece [5, 6)
//|     // file #6: byte [5.5P, 6.5P) piece [5, 7)
//|     //
//|     // first test setting file #5...
//|     files_wanted.set(5U, false);
    files_wanted.set(5, false);
//|     expected_files_wanted.unset(5U);
    expected_files_wanted.unset(5);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|     // marking all the files in the piece as unwanted
//|     // should cause the piece to become unwanted
//|     files_wanted.set(1U, false);
    files_wanted.set(1, false);
//|     files_wanted.set(2U, false);
    files_wanted.set(2, false);
//|     files_wanted.set(3U, false);
    files_wanted.set(3, false);
//|     files_wanted.set(4U, false);
    files_wanted.set(4, false);
//|     files_wanted.set(5U, false);
    files_wanted.set(5, false);
//|     files_wanted.set(6U, false);
    files_wanted.set(6, false);
//|     expected_files_wanted.set_span(1U, 7U, false);
    expected_files_wanted.set_span(1, 7, false);
//|     expected_pieces_wanted.unset(5U);
    expected_pieces_wanted.unset(5);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|     // but as soon as any of them is turned back to wanted,
//|     // the piece should pop back.
//|     files_wanted.set(6U, true);
    files_wanted.set(6, true);
//|     expected_files_wanted.set(6U, true);
    expected_files_wanted.set(6, true);
//|     expected_pieces_wanted.set(5U);
    expected_pieces_wanted.set(5, true);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|     files_wanted.set(5U, true);
    files_wanted.set(5, true);
//|     files_wanted.set(6U, false);
    files_wanted.set(6, false);
//|     expected_files_wanted.set(5U);
    expected_files_wanted.set(5, true);
//|     expected_files_wanted.unset(6U);
    expected_files_wanted.unset(6);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|     files_wanted.set(4U, true);
    files_wanted.set(4, true);
//|     files_wanted.set(5U, false);
    files_wanted.set(5, false);
//|     expected_files_wanted.set(4U);
    expected_files_wanted.set(4, true);
//|     expected_files_wanted.unset(5U);
    expected_files_wanted.unset(5);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|
//|     // Prep for the next test: set all files to unwanted
//|     for (tr_file_index_t i = 0U; i < n_files; ++i)
//|     {
    { let mut i: tr_file_index_t = 0; while i < n_files {
//|         files_wanted.set(i, false);
        files_wanted.set(i, false);
//|     }
        i = i.wrapping_add(1); } }
//|     expected_files_wanted.set_has_none();
    expected_files_wanted.set_has_none();
//|     expected_pieces_wanted.set_has_none();
    expected_pieces_wanted.set_has_none();
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|
//|     // *Sigh* OK what happens to files_wanted if you say the only
//|     // file you want is a zero-byte file? Arguably nothing should happen
//|     // since you can't download a zero-byte file. But that would complicate
//|     // the code for a stupid use case, so let's KISS.
//|     //
//|     // Check that even zero-sized files can change a file's 'wanted' state
//|     // file #1: byte [5P, 5P) piece [5, 6)
//|     files_wanted.set(1U, true);
    files_wanted.set(1, true);
//|     expected_files_wanted.set(1U);
    expected_files_wanted.set(1, true);
//|     expected_pieces_wanted.set(5U);
    expected_pieces_wanted.set(5, true);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|     // Check that zero-sized files at the end of a torrent change the last piece's state.
//|     // file #16 byte [10P, 10P) piece [9, 10)
//|     files_wanted.set(16U, true);
    files_wanted.set(16, true);
//|     expected_files_wanted.set(16U);
    expected_files_wanted.set(16, true);
//|     expected_pieces_wanted.set(9U);
    expected_pieces_wanted.set(9, true);
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|
//|     // test the batch API
//|     auto file_indices = std::vector<tr_file_index_t>(n_files);
    let mut file_indices: Vec<tr_file_index_t> = vec![0; n_files as usize];
//|     std::iota(std::begin(file_indices), std::end(file_indices), 0);
    for (i, x) in file_indices.iter_mut().enumerate() { *x = i as tr_file_index_t; }
//|     files_wanted.set(std::data(file_indices), std::size(file_indices), true);
    files_wanted.set__2(file_indices.as_ptr(), file_indices.len(), true);
//|     expected_files_wanted.set_has_all();
    expected_files_wanted.set_has_all();
//|     expected_pieces_wanted.set_has_all();
    expected_pieces_wanted.set_has_all();
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//|     files_wanted.set(std::data(file_indices), std::size(file_indices), false);
    files_wanted.set__2(file_indices.as_ptr(), file_indices.len(), false);
//|     expected_files_wanted.set_has_none();
    expected_files_wanted.set_has_none();
//|     expected_pieces_wanted.set_has_none();
    expected_pieces_wanted.set_has_none();
//|     compare_to_expected();
    compare_to_expected(&files_wanted, &expected_files_wanted, &expected_pieces_wanted, this);
//| }
});

// BUG-30 regression (UB-file_piece_map-001): file_offset at or past the total size must not panic.
#[test]
fn bug30_file_offset_past_end_does_not_panic() {
    let bi = tr_block_info::new__2(FilePieceMapTest::TotalSize as u64, FilePieceMapTest::PieceSize as u32);
    let fpm = tr_file_piece_map::new__2(&bi, &FilePieceMapTest::FileSizes);
    let total = FilePieceMapTest::TotalSize as u64;
    let last = FilePieceMapTest::FileSizes.len() as tr_file_index_t - 1;
    let at_end = fpm.file_offset(total);
    assert_eq!(last, at_end.index);
    let past = fpm.file_offset(total + 7);
    assert_eq!(last, past.index);
    assert_eq!(at_end.offset + 7, past.offset);
}
