use crate::*;
//@ upstream: tests/libtransmission/resume-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // int64_t, uint32_t, uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <gtest/gtest.h>
// [no-equivalent: replaced library googletest]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/session.h>
use crate::session::*;
//| #include <libtransmission/torrent-ctor.h>
use crate::torrent_ctor::*;
use std::ffi::c_char;
//| #include <libtransmission/torrent-metainfo.h>
use crate::torrent_metainfo::*;
//| #include <libtransmission/torrent.h>
use crate::torrent::*;
use crate::resume;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| auto constexpr PieceSize = uint32_t{ 32768U };
const PieceSize: u32 = 32768;
//| auto constexpr Sha1Len = size_t{ 20U };
const Sha1Len: usize = 20;
//|
//| [[nodiscard]] std::string bencStr(std::string_view const sv)
//| {
fn bencStr(sv: &[u8]) -> Vec<u8> {
//|     return fmt::format("{:d}:{:s}", std::size(sv), sv);
// [deviation: resume_test.001]
        return bformat!("{}:{}", sv.len(), shim::B(sv));
//| }
}
//|
//| [[nodiscard]] std::string subpath(size_t const i)
//| {
fn subpath(i: usize) -> Vec<u8> {
//|     return fmt::format("root/f{:d}", i);
// [deviation: resume_test.002]
        return bformat!("root/f{}", i);
//| }
}
//|
//| // A torrent named "root" whose files are "root/f0", "root/f1", ... with the
//| // given sizes. Nothing here hashes the payload, so the piece hashes are filler.
//| [[nodiscard]] std::string makeTorrentBenc(std::vector<uint64_t> const& file_sizes)
//| {
fn makeTorrentBenc(file_sizes: &Vec<u64>) -> Vec<u8> {
//|     auto files = std::string{};
    let mut files: Vec<u8> = Vec::new();
//|     auto total_size = uint64_t{};
    let mut total_size: u64 = 0;
//|     for (size_t i = 0, n = std::size(file_sizes); i < n; ++i)
//|     {
    { let mut i: usize = 0; let n: usize = file_sizes.len(); while i < n {
//|         files += fmt::format("d6:lengthi{:d}e4:pathl{:s}ee", file_sizes[i], bencStr(fmt::format("f{:d}", i)));
// [deviation: resume_test.003]
// [deviation: resume_test.004]
        files.extend_from_slice(&bformat!("d6:lengthi{}e4:pathl{}ee", file_sizes[i], shim::B(&bencStr(&bformat!("f{}", i)))));
//|         total_size += file_sizes[i];
        total_size = total_size.wrapping_add(file_sizes[i]);
//|     }
        i = i.wrapping_add(1); } }
//|
//|     auto const n_pieces = (total_size + PieceSize - 1U) / PieceSize;
    let n_pieces: u64 = total_size.wrapping_add(PieceSize as u64).wrapping_sub(1) / (PieceSize as u64);
//|     auto const pieces = std::string(n_pieces * Sha1Len, 'A');
    let pieces: Vec<u8> = vec![b'A'; n_pieces.wrapping_mul(Sha1Len as u64) as usize];
//|
//|     return fmt::format(
//|         "d4:infod5:filesl{:s}e4:name4:root12:piece lengthi{:d}e6:pieces{:s}ee",
//|         files,
//|         PieceSize,
//|         bencStr(pieces));
// [deviation: resume_test.005]
    return bformat!("d4:infod5:filesl{}e4:name4:root12:piece lengthi{}e6:pieces{}ee", shim::B(&files), PieceSize, shim::B(&bencStr(&pieces)));
//| }
}
//|
//| [[nodiscard]] std::vector<std::string> canonicalSubpaths(size_t const n_files)
//| {
fn canonicalSubpaths(n_files: usize) -> Vec<Vec<u8>> {
//|     auto ret = std::vector<std::string>{};
    let mut ret: Vec<Vec<u8>> = Vec::new();
//|     ret.reserve(n_files);
    ret.reserve(n_files);
//|     for (size_t i = 0; i < n_files; ++i)
//|     {
    { let mut i: usize = 0; while i < n_files {
//|         ret.emplace_back(subpath(i));
        ret.push(subpath(i));
//|     }
        i = i.wrapping_add(1); } }
//|     return ret;
    return ret;
//| }
}
//|
//| // The filename list saved by a Transmission that left zero-length files out of
//| // a torrent's file list.
//| [[nodiscard]] std::vector<std::string> legacySubpaths(std::vector<uint64_t> const& file_sizes)
//| {
fn legacySubpaths(file_sizes: &Vec<u64>) -> Vec<Vec<u8>> {
//|     auto ret = std::vector<std::string>{};
    let mut ret: Vec<Vec<u8>> = Vec::new();
//|     for (size_t i = 0, n = std::size(file_sizes); i < n; ++i)
//|     {
    { let mut i: usize = 0; let n: usize = file_sizes.len(); while i < n {
//|         if (file_sizes[i] != 0U)
//|         {
        if file_sizes[i] != 0 {
//|             ret.emplace_back(subpath(i));
            ret.push(subpath(i));
//|         }
        }
//|     }
        i = i.wrapping_add(1); } }
//|     return ret;
    return ret;
//| }
}
//|
//| [[nodiscard]] tr_variant::Map savedFilenames(std::vector<std::string> const& subpaths)
//| {
fn savedFilenames(subpaths: &Vec<Vec<u8>>) -> tr_variant__Map {
//|     auto list = tr_variant::Vector{};
    let mut list: tr_variant__Vector = Vec::new();
//|     list.reserve(std::size(subpaths));
    list.reserve(subpaths.len());
//|     for (auto const& subpath : subpaths)
//|     {
    for subpath in subpaths.iter() {
//|         list.emplace_back(subpath);
        list.push(tr_variant::new__2(subpath.clone()));
//|     }
    }
//|
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1);
//|     map.try_emplace(TR_KEY_files, std::move(list));
    map.try_emplace(TR_KEY_files, list);
//|     return map;
    return map;
//| }
}
//|
//| [[nodiscard]] tr_variant::Vector dndList(std::vector<bool> const& dnd)
//| {
fn dndList(dnd: &Vec<bool>) -> tr_variant__Vector {
//|     auto ret = tr_variant::Vector{};
    let mut ret: tr_variant__Vector = Vec::new();
//|     ret.reserve(std::size(dnd));
    ret.reserve(dnd.len());
//|     for (auto const flag : dnd)
//|     {
    for flag in dnd.iter().copied() {
//|         ret.emplace_back(flag);
        ret.push(tr_variant::new__2(flag));
//|     }
    }
//|     return ret;
    return ret;
//| }
}
//|
//| struct Layout
//| {
//|     std::string_view name;
// [no-equivalent: field; see struct Layout below]
//|     std::vector<uint64_t> file_sizes;
// [no-equivalent: field; see struct Layout below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
struct Layout {
    name: &'static [u8],
    file_sizes: Vec<u64>,
}
//|
//| // The ways a torrent's zero-length files can sit among its other files.
//| [[nodiscard]] std::vector<Layout> layouts()
//| {
fn layouts() -> Vec<Layout> {
//|     return {
//|         { "zero-length file first"sv, { 0U, 1U, 1U, 1U } },
//|         { "zero-length file in the middle"sv, { 1U, 0U, 1U, 1U } },
//|         { "zero-length file last, so nothing shifts"sv, { 1U, 1U, 1U, 0U } },
//|         { "two adjacent zero-length files"sv, { 1U, 0U, 0U, 1U } },
//|         { "two zero-length files apart"sv, { 0U, 1U, 0U, 1U } },
//|     };
    return vec![
        Layout { name: sv!("zero-length file first"), file_sizes: vec![0, 1, 1, 1] },
        Layout { name: sv!("zero-length file in the middle"), file_sizes: vec![1, 0, 1, 1] },
        Layout { name: sv!("zero-length file last, so nothing shifts"), file_sizes: vec![1, 1, 1, 0] },
        Layout { name: sv!("two adjacent zero-length files"), file_sizes: vec![1, 0, 0, 1] },
        Layout { name: sv!("two zero-length files apart"), file_sizes: vec![0, 1, 0, 1] },
    ];
//| }
}
//|
//| [[nodiscard]] tr_variant::Vector priorityList(std::vector<tr_priority_t> const& priorities)
//| {
fn priorityList(priorities: &Vec<tr_priority_t>) -> tr_variant__Vector {
//|     auto ret = tr_variant::Vector{};
    let mut ret: tr_variant__Vector = Vec::new();
//|     ret.reserve(std::size(priorities));
    ret.reserve(priorities.len());
//|     for (auto const priority : priorities)
//|     {
    for priority in priorities.iter().copied() {
//|         ret.emplace_back(static_cast<int64_t>(priority));
        ret.push(tr_variant::new__2(priority.0 as i64));
//|     }
    }
//|     return ret;
    return ret;
//| }
}
//|
//| class ResumeTest : public SessionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     // Add a torrent with the given file sizes, having first written `resume`
//|     // as its .resume file.
//|     [[nodiscard]] tr_torrent* torrentInit(std::vector<uint64_t> const& file_sizes, tr_variant::Map&& resume) const
//|     {
impl ResumeTest {
    pub(crate) fn torrentInit(&self, file_sizes: &Vec<u64>, resume: tr_variant__Map) -> &tr_torrent {
        // SAFETY: torrentInitPtr returns the torrent it just added (non-null, checked there); the session of this fixture keeps it alive until the test ends.
        unsafe { &*self.torrentInitPtr(file_sizes, resume) }
    }

    pub(crate) fn torrentInitPtr(&self, file_sizes: &Vec<u64>, resume: tr_variant__Map) -> *mut tr_torrent {
//|         auto const benc = makeTorrentBenc(file_sizes);
        let benc = makeTorrentBenc(file_sizes);
//|         auto* const ctor = tr_ctorNew(session_);
        let mut ctor = tr_ctorNew(self.base.session());
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         EXPECT_TRUE(tr_ctorSetMetainfo(ctor, std::data(benc), std::size(benc), &error));
        let set = tr_ctorSetMetainfo(&mut ctor, benc.as_ptr() as *const c_char, benc.len(), Some(&mut error));
        EXPECT_TRUE!(set);
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         tr_ctorSetPaused(ctor, TR_FORCE, true);
        tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
//|         auto const* const metainfo = tr_ctorGetMetainfo(ctor);
        let metainfo_ptr: *const tr_torrent_metainfo = tr_ctorGetMetainfo(&ctor);
        let metainfo: &tr_torrent_metainfo = ctor.metainfo();
        assert!(!metainfo_ptr.is_null());
//|
//|         // Model an existing torrent with resume data. Save the metainfo first
//|         // so tr_torrentNew() does not start background verification.
//|         EXPECT_TRUE(ctor->save(metainfo->torrent_file(session_->torrentDir())));
        let torrent_dir = self.base.session().torrentDir();
        let saved = ctor.save(&metainfo.torrent_file(torrent_dir), None);
        EXPECT_TRUE!(saved);
//|
//|         auto serde = tr_variant_serde::benc();
        let mut serde = tr_variant_serde::benc();
//|         auto const filename = metainfo->resume_file(session_->resumeDir());
        let filename = metainfo.resume_file(self.base.session().resumeDir());
//|         EXPECT_TRUE(serde.to_file(tr_variant{ std::move(resume) }, filename)) << serde.error_;
        EXPECT_TRUE!(serde.to_file(&tr_variant::new__2(resume), &filename); serde.error_);
//|
//|         auto* const tor = tr_torrentNew(ctor, nullptr);
        let tor: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
//|         EXPECT_NE(nullptr, tor);
        EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);
//|         tr_ctorFree(ctor);
        tr_ctorFree(ctor);
//|         return tor;
        return tor;
//|     }
    }
}
//|
//|     static void expectSubpaths(tr_torrent const* tor, std::vector<std::string> const& expected)
//|     {
impl ResumeTest {
    pub(crate) fn expectSubpaths(tor: &tr_torrent, expected: &Vec<Vec<u8>>) {
//|         ASSERT_EQ(std::size(expected), tor->file_count());
        ASSERT_EQ!(expected.len(), tor.file_count());
//|         for (tr_file_index_t i = 0, n = tor->file_count(); i < n; ++i)
//|         {
        { let mut i: tr_file_index_t = 0; let n: tr_file_index_t = tor.file_count(); while i < n {
//|             EXPECT_EQ(expected[i], tor->file_subpath(i)) << " at file " << i;
            EXPECT_EQ!(expected[i], *tor.file_subpath(i); " at file ", i);
//|         }
            i = i.wrapping_add(1); } }
//|     }
    }
}
//|
//|     static void expectWantedAndPriorities(
//|         tr_torrent const* tor,
//|         std::vector<bool> const& wanted,
//|         std::vector<tr_priority_t> const& priorities)
//|     {
impl ResumeTest {
    pub(crate) fn expectWantedAndPriorities(tor: &tr_torrent, wanted: &Vec<bool>, priorities: &Vec<tr_priority_t>) {
//|         ASSERT_EQ(std::size(wanted), tor->file_count());
        ASSERT_EQ!(wanted.len(), tor.file_count());
//|         ASSERT_EQ(std::size(priorities), tor->file_count());
        ASSERT_EQ!(priorities.len(), tor.file_count());
//|         for (tr_file_index_t i = 0, n = tor->file_count(); i < n; ++i)
//|         {
        { let mut i: tr_file_index_t = 0; let n: tr_file_index_t = tor.file_count(); while i < n {
//|             auto const file = tr_torrentFile(tor, i);
            let file = tr_torrentFile(torr(tor), i);
//|             EXPECT_EQ(wanted[i], file.wanted) << " at file " << i;
            EXPECT_EQ!(wanted[i], file.wanted; " at file ", i);
//|             EXPECT_EQ(priorities[i], file.priority) << " at file " << i;
            EXPECT_EQ!(priorities[i], file.priority; " at file ", i);
//|         }
            i = i.wrapping_add(1); } }
//|     }
    }
}
//|
//|     // Write each file to the download dir and return its mtime, so that a
//|     // resume file can name the mtimes the files on disk actually have.
//|     [[nodiscard]] std::vector<time_t> createFiles(std::vector<uint64_t> const& file_sizes) const
//|     {
impl ResumeTest {
    pub(crate) fn createFiles(&self, file_sizes: &Vec<u64>) -> Vec<i64> {
//|         auto ret = std::vector<time_t>{};
        let mut ret: Vec<i64> = Vec::new();
//|         ret.reserve(std::size(file_sizes));
        ret.reserve(file_sizes.len());
//|
//|         for (size_t i = 0, n = std::size(file_sizes); i < n; ++i)
//|         {
        { let mut i: usize = 0; let n: usize = file_sizes.len(); while i < n {
//|             auto const path = tr_pathbuf{ session_->downloadDir(), '/', subpath(i) };
            // SAFETY: session_ is set by SessionTest::SetUp and stays valid for the whole test body.
            let path = tr_pathbuf::from_parts(&[self.base.session().downloadDir(), b"/", &subpath(i)]);
//|             createFileWithContents(path, std::string(static_cast<size_t>(file_sizes[i]), 'x'));
            SandboxedTest::createFileWithContents__2(path.sv(), &vec![b'x'; file_sizes[i] as usize]);
//|             auto const info = tr_sys_path_get_info(path);
            let info = tr_sys_path_get_info(path.sv(), 0, None);
//|             EXPECT_TRUE(info) << path.c_str();
            EXPECT_TRUE!(info.is_some(); shim::B(path.sv()));
//|             ret.push_back(info ? info->last_modified_at : 0);
            ret.push(if info.is_some() { info.as_ref().unwrap().last_modified_at } else { 0 });
//|         }
            i = i.wrapping_add(1); } }
//|
//|         return ret;
        return ret;
//|     }
    }
}
//| };
#[repr(C)]
struct ResumeTest {
    pub base: SessionTest,
}
impl Fixture for ResumeTest {
    fn __new() -> Self {
        ResumeTest { base: SessionTest::__new() }
    }
    fn SetUpTestSuite() { SessionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // A full-length list is the ordinary case: apply it verbatim. This is also
//| // what we save for a torrent that has zero-length files, so the zero-length
//| // files here must not send it down the realigning path below.
//| TEST_F(ResumeTest, savedFilenamesFullLengthList)
//| {
TEST_F!(ResumeTest, savedFilenamesFullLengthList, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1, 1];
//|     auto saved = canonicalSubpaths(std::size(file_sizes));
    let mut saved: Vec<Vec<u8>> = canonicalSubpaths(file_sizes.len());
//|     saved[2] = "root/renamed";
    saved[2] = b"root/renamed".to_vec();
//|
//|     expectSubpaths(torrentInit(file_sizes, savedFilenames(saved)), saved);
    ResumeTest::expectSubpaths(this.torrentInit(&file_sizes, savedFilenames(&saved)), &saved);
//| }
});
//|
//| // Transmission 4.0.x omitted zero-length files from a torrent's file list, so
//| // the list it saved is short by exactly those files and every pathname after
//| // an omitted one sits at a lower position than its file index. Applying such a
//| // list by position shifts the names onto the wrong files and leaves the last
//| // name assigned to two file indices.
//| TEST_F(ResumeTest, savedFilenamesListWrittenWithoutZeroLengthFiles)
//| {
TEST_F!(ResumeTest, savedFilenamesListWrittenWithoutZeroLengthFiles, |this| {
//|     for (auto const& [name, file_sizes] : layouts())
//|     {
    for Layout { name, file_sizes } in layouts().iter() {
//|         SCOPED_TRACE(name);
        let _trace = SCOPED_TRACE!(shim::B(name));
//|
//|         // Rename the list's last entry. It belongs to the last non-empty
//|         // file, which is the one a positional application of a short list
//|         // would leave duplicated onto an earlier file.
//|         auto saved = legacySubpaths(file_sizes);
        let mut saved: Vec<Vec<u8>> = legacySubpaths(file_sizes);
//|         saved.back() = "root/renamed";
        *saved.last_mut().unwrap() = b"root/renamed".to_vec();
//|
//|         auto expected = canonicalSubpaths(std::size(file_sizes));
        let mut expected: Vec<Vec<u8>> = canonicalSubpaths(file_sizes.len());
//|         for (size_t i = std::size(file_sizes); i > 0U; --i)
//|         {
        { let mut i: usize = file_sizes.len(); while i > 0 {
//|             if (file_sizes[i - 1U] != 0U)
//|             {
            if file_sizes[i.wrapping_sub(1)] != 0 {
//|                 expected[i - 1U] = "root/renamed";
                expected[i.wrapping_sub(1)] = b"root/renamed".to_vec();
//|                 break;
                break;
//|             }
            }
//|         }
            i = i.wrapping_sub(1); } }
//|
//|         expectSubpaths(torrentInit(file_sizes, savedFilenames(saved)), expected);
        ResumeTest::expectSubpaths(this.torrentInit(file_sizes, savedFilenames(&saved)), &expected);
//|     }
    }
//| }
});
//|
//| // Without zero-length files to account for, a short list has no reading that
//| // pairs it up with the files, so none of it is applied.
//| TEST_F(ResumeTest, savedFilenamesShortListWithoutZeroLengthFiles)
//| {
TEST_F!(ResumeTest, savedFilenamesShortListWithoutZeroLengthFiles, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 1U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 1, 1, 1];
//|     auto const saved = std::vector<std::string>{ "root/renamed", "root/also-renamed", "root/f2" };
    let saved: Vec<Vec<u8>> = vec![b"root/renamed".to_vec(), b"root/also-renamed".to_vec(), b"root/f2".to_vec()];
//|
//|     expectSubpaths(torrentInit(file_sizes, savedFilenames(saved)), canonicalSubpaths(std::size(file_sizes)));
    ResumeTest::expectSubpaths(this.torrentInit(&file_sizes, savedFilenames(&saved)), &canonicalSubpaths(file_sizes.len()));
//| }
});
//|
//| // Nor is a list applied when it's short by more than the zero-length files: a
//| // partial mapping would point file indices at other files' data.
//| TEST_F(ResumeTest, savedFilenamesListOfUnusableLength)
//| {
TEST_F!(ResumeTest, savedFilenamesListOfUnusableLength, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1, 1];
//|     auto const saved = std::vector<std::string>{ "root/renamed", "root/also-renamed" };
    let saved: Vec<Vec<u8>> = vec![b"root/renamed".to_vec(), b"root/also-renamed".to_vec()];
//|
//|     expectSubpaths(torrentInit(file_sizes, savedFilenames(saved)), canonicalSubpaths(std::size(file_sizes)));
    ResumeTest::expectSubpaths(this.torrentInit(&file_sizes, savedFilenames(&saved)), &canonicalSubpaths(file_sizes.len()));
//| }
});
//|
//| // A list longer than the file count is unusable too.
//| TEST_F(ResumeTest, savedFilenamesListLongerThanFileCount)
//| {
TEST_F!(ResumeTest, savedFilenamesListLongerThanFileCount, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1];
//|     auto const saved = std::vector<std::string>{ "root/renamed", "root/f1", "root/f2", "root/f3" };
    let saved: Vec<Vec<u8>> = vec![b"root/renamed".to_vec(), b"root/f1".to_vec(), b"root/f2".to_vec(), b"root/f3".to_vec()];
//|
//|     expectSubpaths(torrentInit(file_sizes, savedFilenames(saved)), canonicalSubpaths(std::size(file_sizes)));
    ResumeTest::expectSubpaths(this.torrentInit(&file_sizes, savedFilenames(&saved)), &canonicalSubpaths(file_sizes.len()));
//| }
});
//|
//| // A client that applied a legacy-length list by position saved the result back
//| // at full length, so the last pathname went to two files. Its length says
//| // nothing; the duplicate is what gives it away. None of the list is applied,
//| // not even the entries ahead of the duplicate: whatever produced one wrong
//| // pathname leaves no reason to trust the others.
//| TEST_F(ResumeTest, savedFilenamesFullLengthListWithDuplicate)
//| {
TEST_F!(ResumeTest, savedFilenamesFullLengthListWithDuplicate, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1, 1];
//|     auto const saved = std::vector<std::string>{ "root/renamed", "root/f2", "root/f3", "root/f3" };
    let saved: Vec<Vec<u8>> = vec![b"root/renamed".to_vec(), b"root/f2".to_vec(), b"root/f3".to_vec(), b"root/f3".to_vec()];
//|
//|     expectSubpaths(torrentInit(file_sizes, savedFilenames(saved)), canonicalSubpaths(std::size(file_sizes)));
    ResumeTest::expectSubpaths(this.torrentInit(&file_sizes, savedFilenames(&saved)), &canonicalSubpaths(file_sizes.len()));
//| }
});
//|
//| // A file with no entry of its own still holds the pathname its metainfo gave
//| // it, so an entry that names that pathname collides with it.
//| TEST_F(ResumeTest, savedFilenamesEntryCollidingWithUnlistedFile)
//| {
TEST_F!(ResumeTest, savedFilenamesEntryCollidingWithUnlistedFile, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1, 1];
//|     auto const saved = std::vector<std::string>{ "root/f1", "root/f2", "root/f3" };
    let saved: Vec<Vec<u8>> = vec![b"root/f1".to_vec(), b"root/f2".to_vec(), b"root/f3".to_vec()];
//|
//|     expectSubpaths(torrentInit(file_sizes, savedFilenames(saved)), canonicalSubpaths(std::size(file_sizes)));
    ResumeTest::expectSubpaths(this.torrentInit(&file_sizes, savedFilenames(&saved)), &canonicalSubpaths(file_sizes.len()));
//| }
});
//|
//| // An entry that isn't a usable pathname leaves that one file alone. It still
//| // holds a position, so the entries after it keep their alignment.
//| TEST_F(ResumeTest, savedFilenamesUnusableEntry)
//| {
TEST_F!(ResumeTest, savedFilenamesUnusableEntry, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1, 1];
//|
//|     auto list = tr_variant::Vector{};
    let mut list: tr_variant__Vector = Vec::new();
//|     list.emplace_back("root/renamed"); // -> f0
    list.push(tr_variant::new__2(b"root/renamed".to_vec()));
//|     list.emplace_back(int64_t{ 0 }); // not a pathname; f2 keeps its own
    list.push(tr_variant::new__2(0i64));
//|     list.emplace_back("root/also-renamed"); // -> f3
    list.push(tr_variant::new__2(b"root/also-renamed".to_vec()));
//|     auto map = tr_variant::Map{ 1U };
    let mut map = tr_variant__Map::new__2(1);
//|     map.try_emplace(TR_KEY_files, std::move(list));
    map.try_emplace(TR_KEY_files, list);
//|
//|     auto expected = canonicalSubpaths(std::size(file_sizes));
    let mut expected: Vec<Vec<u8>> = canonicalSubpaths(file_sizes.len());
//|     expected[0] = "root/renamed";
    expected[0] = b"root/renamed".to_vec();
//|     expected[3] = "root/also-renamed";
    expected[3] = b"root/also-renamed".to_vec();
//|
//|     expectSubpaths(torrentInit(file_sizes, std::move(map)), expected);
    ResumeTest::expectSubpaths(this.torrentInit(&file_sizes, map), &expected);
//| }
});
//|
//| // Full-length dnd and priority lists are the ordinary case: apply them
//| // verbatim. The zero-length file here must not send them down the realigning
//| // path, so it gets back the settings saved for it.
//| TEST_F(ResumeTest, savedDndAndPrioritiesFullLengthLists)
//| {
TEST_F!(ResumeTest, savedDndAndPrioritiesFullLengthLists, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1, 1];
//|
//|     auto map = savedFilenames(canonicalSubpaths(std::size(file_sizes)));
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
//|     map.try_emplace(TR_KEY_dnd, dndList({ false, true, false, true }));
    map.try_emplace(TR_KEY_dnd, dndList(&vec![false, true, false, true]));
//|     map.try_emplace(TR_KEY_priority, priorityList({ TR_PRI_NORMAL, TR_PRI_HIGH, TR_PRI_LOW, TR_PRI_NORMAL }));
    map.try_emplace(TR_KEY_priority, priorityList(&vec![TR_PRI_NORMAL, TR_PRI_HIGH, TR_PRI_LOW, TR_PRI_NORMAL]));
//|
//|     expectWantedAndPriorities(
//|         torrentInit(file_sizes, std::move(map)),
//|         { true, false, true, false },
//|         { TR_PRI_NORMAL, TR_PRI_HIGH, TR_PRI_LOW, TR_PRI_NORMAL });
    ResumeTest::expectWantedAndPriorities(
        this.torrentInit(&file_sizes, map),
        &vec![true, false, true, false],
        &vec![TR_PRI_NORMAL, TR_PRI_HIGH, TR_PRI_LOW, TR_PRI_NORMAL]);
//| }
});
//|
//| // The dnd and priority lists in a 4.0.x resume file are short by the same
//| // zero-length files as its filename list, and realign the same way. A file
//| // with no entry keeps what a fresh torrent gives it: wanted, normal priority.
//| TEST_F(ResumeTest, savedDndAndPrioritiesListsWrittenWithoutZeroLengthFiles)
//| {
TEST_F!(ResumeTest, savedDndAndPrioritiesListsWrittenWithoutZeroLengthFiles, |this| {
//|     for (auto const& [name, file_sizes] : layouts())
//|     {
    for Layout { name, file_sizes } in layouts().iter() {
//|         SCOPED_TRACE(name);
        let _trace = SCOPED_TRACE!(shim::B(name));
//|
//|         // "don't download the last file, and give it high priority", as 4.0.x
//|         // would have saved it: one entry per nonempty file. Those settings
//|         // belong to the last nonempty file, which is the one a positional
//|         // application of a short list would leave on an earlier file.
//|         auto dnd = std::vector<bool>{};
        let mut dnd: Vec<bool> = Vec::new();
//|         auto priorities = std::vector<tr_priority_t>{};
        let mut priorities: Vec<tr_priority_t> = Vec::new();
//|         for (auto const file_size : file_sizes)
//|         {
        for file_size in file_sizes.iter().copied() {
//|             if (file_size != 0U)
//|             {
            if file_size != 0 {
//|                 dnd.push_back(false);
                dnd.push(false);
//|                 priorities.push_back(TR_PRI_NORMAL);
                priorities.push(TR_PRI_NORMAL);
//|             }
            }
//|         }
        }
//|         dnd.back() = true;
        *dnd.last_mut().unwrap() = true;
//|         priorities.back() = TR_PRI_HIGH;
        *priorities.last_mut().unwrap() = TR_PRI_HIGH;
//|
//|         auto expected_wanted = std::vector<bool>(std::size(file_sizes), true);
        let mut expected_wanted: Vec<bool> = vec![true; file_sizes.len()];
//|         auto expected_priorities = std::vector<tr_priority_t>(std::size(file_sizes), TR_PRI_NORMAL);
        let mut expected_priorities: Vec<tr_priority_t> = vec![TR_PRI_NORMAL; file_sizes.len()];
//|         for (size_t i = std::size(file_sizes); i > 0U; --i)
//|         {
        { let mut i: usize = file_sizes.len(); while i > 0 {
//|             if (file_sizes[i - 1U] != 0U)
//|             {
            if file_sizes[i.wrapping_sub(1)] != 0 {
//|                 expected_wanted[i - 1U] = false;
                expected_wanted[i.wrapping_sub(1)] = false;
//|                 expected_priorities[i - 1U] = TR_PRI_HIGH;
                expected_priorities[i.wrapping_sub(1)] = TR_PRI_HIGH;
//|                 break;
                break;
//|             }
            }
//|         }
            i = i.wrapping_sub(1); } }
//|
//|         auto map = savedFilenames(legacySubpaths(file_sizes));
        let mut map = savedFilenames(&legacySubpaths(file_sizes));
//|         map.try_emplace(TR_KEY_dnd, dndList(dnd));
        map.try_emplace(TR_KEY_dnd, dndList(&dnd));
//|         map.try_emplace(TR_KEY_priority, priorityList(priorities));
        map.try_emplace(TR_KEY_priority, priorityList(&priorities));
//|
//|         expectWantedAndPriorities(torrentInit(file_sizes, std::move(map)), expected_wanted, expected_priorities);
        ResumeTest::expectWantedAndPriorities(this.torrentInit(file_sizes, map), &expected_wanted, &expected_priorities);
//|     }
    }
//| }
});
//|
//| // Without zero-length files to account for, short dnd and priority lists have
//| // no reading that pairs them up with the files, so none of them is applied.
//| TEST_F(ResumeTest, savedDndAndPrioritiesShortListsWithoutZeroLengthFiles)
//| {
TEST_F!(ResumeTest, savedDndAndPrioritiesShortListsWithoutZeroLengthFiles, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 1U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 1, 1, 1];
//|
//|     auto map = savedFilenames(canonicalSubpaths(std::size(file_sizes)));
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
//|     map.try_emplace(TR_KEY_dnd, dndList({ false, true, false }));
    map.try_emplace(TR_KEY_dnd, dndList(&vec![false, true, false]));
//|     map.try_emplace(TR_KEY_priority, priorityList({ TR_PRI_HIGH, TR_PRI_HIGH, TR_PRI_HIGH }));
    map.try_emplace(TR_KEY_priority, priorityList(&vec![TR_PRI_HIGH, TR_PRI_HIGH, TR_PRI_HIGH]));
//|
//|     expectWantedAndPriorities(
//|         torrentInit(file_sizes, std::move(map)),
//|         { true, true, true, true },
//|         { TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL });
    ResumeTest::expectWantedAndPriorities(
        this.torrentInit(&file_sizes, map),
        &vec![true, true, true, true],
        &vec![TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL]);
//| }
});
//|
//| // Nor are they applied when they're short by more than the zero-length files.
//| TEST_F(ResumeTest, savedDndAndPrioritiesListsOfUnusableLength)
//| {
TEST_F!(ResumeTest, savedDndAndPrioritiesListsOfUnusableLength, |this| {
//|     auto const file_sizes = std::vector<uint64_t>{ 1U, 0U, 1U, 1U };
    let file_sizes: Vec<u64> = vec![1, 0, 1, 1];
//|
//|     auto map = savedFilenames(canonicalSubpaths(std::size(file_sizes)));
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
//|     map.try_emplace(TR_KEY_dnd, dndList({ false, true }));
    map.try_emplace(TR_KEY_dnd, dndList(&vec![false, true]));
//|     map.try_emplace(TR_KEY_priority, priorityList({ TR_PRI_HIGH, TR_PRI_HIGH }));
    map.try_emplace(TR_KEY_priority, priorityList(&vec![TR_PRI_HIGH, TR_PRI_HIGH]));
//|
//|     expectWantedAndPriorities(
//|         torrentInit(file_sizes, std::move(map)),
//|         { true, true, true, true },
//|         { TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL });
    ResumeTest::expectWantedAndPriorities(
        this.torrentInit(&file_sizes, map),
        &vec![true, true, true, true],
        &vec![TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL, TR_PRI_NORMAL]);
//| }
});
//|
//| // The mtimes list in a resume file written without zero-length files realigns
//| // like the others. A file checked against another file's mtime looks changed,
//| // so applying such a list by position throws away the checked state of every
//| // piece after the torrent's first zero-length file and rehashes it.
//| TEST_F(ResumeTest, savedMtimesListWrittenWithoutZeroLengthFiles)
//| {
TEST_F!(ResumeTest, savedMtimesListWrittenWithoutZeroLengthFiles, |this| {
//|     // One piece per nonempty file, so that each file's mtime decides one
//|     // piece. The zero-length file has no piece of its own; it shares the one
//|     // that begins where it does, which is f2's.
//|     auto const file_sizes = std::vector<uint64_t>{ PieceSize, 0U, PieceSize, PieceSize, PieceSize };
    let file_sizes: Vec<u64> = vec![PieceSize as u64, 0, PieceSize as u64, PieceSize as u64, PieceSize as u64];
//|     auto const mtimes = createFiles(file_sizes);
    let mtimes: Vec<i64> = this.createFiles(&file_sizes);
//|
//|     // Save f4's real mtime and nobody else's: a file whose saved mtime is 0
//|     // counts as untested, so f4's piece is the only one that can stay checked,
//|     // and only if f4's entry lands back on f4.
//|     auto mtime_list = tr_variant::Vector{};
    let mut mtime_list: tr_variant__Vector = Vec::new();
//|     mtime_list.emplace_back(int64_t{ 0 }); // f0
    mtime_list.push(tr_variant::new__2(0i64));
//|     mtime_list.emplace_back(int64_t{ 0 }); // f2
    mtime_list.push(tr_variant::new__2(0i64));
//|     mtime_list.emplace_back(int64_t{ 0 }); // f3
    mtime_list.push(tr_variant::new__2(0i64));
//|     mtime_list.emplace_back(int64_t{ mtimes.back() }); // f4
    mtime_list.push(tr_variant::new__2(*mtimes.last().unwrap()));
//|
//|     auto progress = tr_variant::Map{ 3U };
    let mut progress = tr_variant__Map::new__2(3);
//|     progress.try_emplace(TR_KEY_mtimes, std::move(mtime_list));
    progress.try_emplace(TR_KEY_mtimes, mtime_list);
//|     progress.try_emplace(TR_KEY_pieces, tr_variant::unmanaged_string("all"sv));
    progress.try_emplace(TR_KEY_pieces, tr_variant::unmanaged_string(sv!("all")));
//|     progress.try_emplace(TR_KEY_blocks, tr_variant::unmanaged_string("all"sv));
    progress.try_emplace(TR_KEY_blocks, tr_variant::unmanaged_string(sv!("all")));
//|
//|     auto map = savedFilenames(legacySubpaths(file_sizes));
    let mut map = savedFilenames(&legacySubpaths(&file_sizes));
//|     map.try_emplace(TR_KEY_progress, std::move(progress));
    map.try_emplace(TR_KEY_progress, progress);
//|
//|     auto const* const tor = torrentInit(file_sizes, std::move(map));
    let tor: &tr_torrent = this.torrentInit(&file_sizes, map);
//|
//|     EXPECT_FALSE(tor->is_piece_checked(0)); // f0
    let checked = tor.is_piece_checked(0);
    EXPECT_FALSE!(checked);
//|     EXPECT_FALSE(tor->is_piece_checked(1)); // f1 and f2
    let checked = tor.is_piece_checked(1);
    EXPECT_FALSE!(checked);
//|     EXPECT_FALSE(tor->is_piece_checked(2)); // f3
    let checked = tor.is_piece_checked(2);
    EXPECT_FALSE!(checked);
//|     EXPECT_TRUE(tor->is_piece_checked(3)); // f4
    let checked = tor.is_piece_checked(3);
    EXPECT_TRUE!(checked);
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// [p6-fix: UB-resume-150] Phase 6 regression test (not translated from upstream): a `progress.time_checked` entry
// that is an empty list used to panic on `ll[0]` while the .resume file was loaded; the base is now 0 and the
// torrent loads.
TEST_F!(ResumeTest, p6TimeCheckedEmptyListLoads, |this| {
    let file_sizes: Vec<u64> = vec![1, 1];
    let mut time_checked: tr_variant__Vector = Vec::new();
    time_checked.push(tr_variant::new__2(tr_variant__Vector::new()));
    time_checked.push(tr_variant::new__2(tr_variant__Vector::new()));
    let mut progress = tr_variant__Map::new__2(1);
    progress.try_emplace(TR_KEY_time_checked, time_checked);
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
    map.try_emplace(TR_KEY_progress, progress);
    let tor: &tr_torrent = this.torrentInit(&file_sizes, map);
    EXPECT_NE!(std::ptr::null::<tr_torrent>(), tor as *const tr_torrent);
});

// [p6-fix: BUG-28] Audit regression test (not translated from upstream): a legacy time_checked list that covers
// only some pieces leaves the uncovered pieces unchecked, whatever the file mtimes are.
TEST_F!(ResumeTest, legacyTimeCheckedShortListUnchecked, |this| {
    let file_sizes: Vec<u64> = vec![PieceSize as u64 * 3];
    let mtimes: Vec<i64> = this.createFiles(&file_sizes);
    // one per-file list: base = mtime - 5 and offset 5, so the saved file time equals the real mtime before the fix;
    // list index 1 covers piece 1 (offset 5), but piece 2 has no entry, so the file-level time drops to 0 (resume.rs
    // zeroes the whole file's time when the list is shorter than the piece count); both pieces must load unchecked
    let mut ll: tr_variant__Vector = Vec::new();
    ll.push(tr_variant::new__2(mtimes[0] - 5));
    ll.push(tr_variant::new__2(5i64));
    let mut time_checked: tr_variant__Vector = Vec::new();
    time_checked.push(tr_variant::new__2(ll));
    let mut progress = tr_variant__Map::new__2(1);
    progress.try_emplace(TR_KEY_time_checked, time_checked);
    progress.try_emplace(TR_KEY_pieces, tr_variant::unmanaged_string(sv!("all")));
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
    map.try_emplace(TR_KEY_progress, progress);
    let tor: &tr_torrent = this.torrentInit(&file_sizes, map);
    EXPECT_NE!(std::ptr::null::<tr_torrent>(), tor as *const tr_torrent);
    EXPECT_FALSE!(tor.is_piece_checked(1));
    EXPECT_FALSE!(tor.is_piece_checked(2));
});

// [p6-fix: BUG-28] Audit regression test (not translated from upstream): base + offset must not overflow.
TEST_F!(ResumeTest, legacyTimeCheckedBaseOverflowUnchecked, |this| {
    let file_sizes: Vec<u64> = vec![PieceSize as u64 * 2];
    let _mtimes: Vec<i64> = this.createFiles(&file_sizes);
    let mut ll: tr_variant__Vector = Vec::new();
    ll.push(tr_variant::new__2(i64::MAX));
    ll.push(tr_variant::new__2(1i64));
    let mut time_checked: tr_variant__Vector = Vec::new();
    time_checked.push(tr_variant::new__2(ll));
    let mut progress = tr_variant__Map::new__2(1);
    progress.try_emplace(TR_KEY_time_checked, time_checked);
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
    map.try_emplace(TR_KEY_progress, progress);
    let tor: &tr_torrent = this.torrentInit(&file_sizes, map);
    EXPECT_NE!(std::ptr::null::<tr_torrent>(), tor as *const tr_torrent);
    EXPECT_FALSE!(tor.is_piece_checked(0));
    EXPECT_FALSE!(tor.is_piece_checked(1));
});

// [p6-fix: BUG-28] Audit regression test (not translated from upstream): out-of-range resume values are skipped
// instead of wrapping into a valid-looking value (or aborting on a torrent assert).
TEST_F!(ResumeTest, outOfRangeNarrowingFieldsSkipped, |this| {
    let file_sizes: Vec<u64> = vec![PieceSize as u64];
    let mut prio: tr_variant__Vector = Vec::new();
    prio.push(tr_variant::new__2(257i64));
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
    map.try_emplace(TR_KEY_priority, prio);
    let mut ratio = tr_variant__Map::new__2(1);
    ratio.try_emplace(TR_KEY_ratio_mode, tr_variant::new__2(257i64));
    map.try_emplace(TR_KEY_ratio_limit, ratio);
    let mut idle = tr_variant__Map::new__2(2);
    idle.try_emplace(TR_KEY_idle_limit, tr_variant::new__2(65537i64));
    idle.try_emplace(TR_KEY_idle_mode, tr_variant::new__2(257i64));
    map.try_emplace(TR_KEY_idle_limit, idle);
    map.try_emplace(TR_KEY_max_peers, tr_variant::new__2(65537i64));
    map.try_emplace(TR_KEY_uploaded, tr_variant::new__2(-1i64));
    let tor: &tr_torrent = this.torrentInit(&file_sizes, map);
    EXPECT_NE!(std::ptr::null::<tr_torrent>(), tor as *const tr_torrent);
    EXPECT_NE!(tr_priority_t(1), tr_torrentFile(torr(tor), 0).priority);
    EXPECT_NE!(tr_ratiolimit(1), tor.seed_ratio_mode());
    EXPECT_NE!(tr_idlelimit(1), tor.idle_limit_mode());
    EXPECT_NE!(1u16, tor.peer_limit());
    EXPECT_NE!(u64::MAX, tor.bytes_uploaded_.ever());
});

// [p6-fix: BUG-28] Audit regression test (not translated from upstream): a progress blob whose length is not
// (blocks + 7) / 8 is not trusted; the torrent is not marked complete and is sent to verify instead.
TEST_F!(ResumeTest, oversizedBlocksBlobNeedsVerify, |this| {
    let file_sizes: Vec<u64> = vec![PieceSize as u64];
    let _mtimes: Vec<i64> = this.createFiles(&file_sizes);
    // 2 blocks need 1 byte; send 2 bytes of 0xFF
    const BLOB: [u8; 2] = [0xFF; 2];
    let blob: &'static [u8] = &BLOB;
    let mut progress = tr_variant__Map::new__2(1);
    progress.try_emplace(TR_KEY_bitfield, tr_variant::unmanaged_string(blob));
    let mut map = savedFilenames(&canonicalSubpaths(file_sizes.len()));
    map.try_emplace(TR_KEY_progress, progress);
    let tor: &tr_torrent = this.torrentInit(&file_sizes, map);
    EXPECT_NE!(std::ptr::null::<tr_torrent>(), tor as *const tr_torrent);
    EXPECT_FALSE!(tor.has_all());
});
// Safe ResumeHelper path (UNS-07): the helper borrows the torrent exclusively and resume::save/load take the helper only.
TEST_F!(ResumeTest, resumeHelperSafePathRoundTrip, |this| {
    let file_sizes: Vec<u64> = vec![1, 1];
    let tor = this.torrentInitPtr(&file_sizes, savedFilenames(&canonicalSubpaths(file_sizes.len())));
    // tor is the torrent torrentInit() just added, which the session keeps alive until the test ends; no other reference to it is used while the helper lives
    // SAFETY: as the line above (the session keeps the torrent alive; no other reference to it is used while the helper lives)
    let mut helper = tr_torrent__ResumeHelper::new(unsafe { torrent_from_ptr_mut(tor) });
    helper.load_date_added(12345);
    EXPECT_EQ!(12345, helper.date_added());
    resume::save(&mut helper);
    helper.load_date_added(1);
    EXPECT_EQ!(1, helper.date_added());
    let ctor = tr_ctorNew(this.base.session());
    let loaded = resume::load(&mut helper, resume::All, &ctor);
    EXPECT_NE!(0, loaded);
    EXPECT_EQ!(12345, helper.date_added());
    tr_ctorFree(ctor);
});

// ---- RW-16 golden tests (A56; not translated from upstream) ------------------------------------------------
// They pin what `resume::load` does with fixed .resume inputs (resulting torrent state and returned fields mask)
// and the exact bytes `resume::save` writes, so the rewrite of resume.rs can be checked against the 1:1 code.

fn rw16_s(v: &[u8]) -> tr_variant {
    tr_variant::new__2(v.to_vec())
}

fn rw16_i(v: i64) -> tr_variant {
    tr_variant::new__2(v)
}

fn rw16_ints(v: &[i64]) -> tr_variant__Vector {
    v.iter().map(|x| rw16_i(*x)).collect()
}

fn rw16_bools(v: &[bool]) -> tr_variant__Vector {
    v.iter().map(|x| tr_variant::new__2(*x)).collect()
}

fn rw16_strs(v: &[&[u8]]) -> tr_variant__Vector {
    v.iter().map(|x| rw16_s(x)).collect()
}

// A readable dump of everything resume::load can touch.
fn rw16_dump(h: &mut tr_torrent__ResumeHelper) -> String {
    let mut o = String::new();
    {
        let t = h.tor();
        let n = t.file_count();
        o += &format!("corrupt={} down={} up={} maxpeers={} prio={} seq={} seqfrom={}\n", t.bytes_corrupt_.ever(), t.bytes_downloaded_.ever(), t.bytes_uploaded_.ever(), t.peer_limit(), t.get_priority().0, t.is_sequential_download(), t.sequential_download_from_piece());
        o += &format!("dir={} inc={} name={} group={} labels={:?}\n", String::from_utf8_lossy(t.download_dir().sv()), String::from_utf8_lossy(t.incomplete_dir().sv()), String::from_utf8_lossy(t.name()), String::from_utf8_lossy(t.bandwidth_group().sv()), t.labels().iter().map(|l| String::from_utf8_lossy(l.sv()).to_string()).collect::<Vec<_>>());
        for d in [TR_DOWN, TR_UP] {
            o += &format!("limit[{}]={} use={} ", d as u8, t.speed_limit(d).base_quantity(), t.uses_speed_limit(d));
        }
        o += &format!("global={}\n", t.uses_session_limits());
        o += &format!("ratio={} mode={} idle={} idlemode={}\n", t.seed_ratio(), t.seed_ratio_mode().0, t.idle_limit_minutes(), t.idle_limit_mode().0);
        for i in 0..n {
            let f = tr_torrentFile(t, i);
            o += &format!("file{} {} wanted={} prio={}\n", i, String::from_utf8_lossy(t.file_subpath(i)), f.wanted, f.priority.0);
        }
        o += &format!("checked={:?} all={}\n", (0..t.piece_count()).map(|p| t.is_piece_checked(p)).collect::<Vec<_>>(), t.has_all());
    }
    o += &format!("added={} done={} active={} seeding={} downloading={} start={}\n", if (h.date_added() - crate::utils::tr_time()).abs() < 3600 { -1 } else { h.date_added() }, h.date_done(), h.date_active(), h.seconds_seeding(0), h.seconds_downloading(0), h.start_when_stable());
    o += &format!("mtimes={:?}\n", h.file_mtimes());
    o
}

// Add a torrent (sizes), replace its .resume by `resume`, run resume::load on a fresh helper and return (mask, dump).
fn rw16_load(this: &ResumeTest, file_sizes: &Vec<u64>, resume: tr_variant__Map) -> (resume::fields_t, String) {
    let tor = this.torrentInitPtr(file_sizes, savedFilenames(&canonicalSubpaths(file_sizes.len())));
    // SAFETY: tor was just added by torrentInitPtr and the session keeps it alive; no other reference to it is used while the helper lives
    let mut helper = tr_torrent__ResumeHelper::new(unsafe { torrent_from_ptr_mut(tor) });
    let filename = helper.tor().resume_file();
    let mut serde = tr_variant_serde::benc();
    assert!(serde.to_file(&tr_variant::new__2(resume), &filename));
    let ctor = tr_ctorNew(this.base.session());
    let mask = resume::load(&mut helper, resume::All, &ctor);
    tr_ctorFree(ctor);
    let dl = String::from_utf8_lossy(this.base.session().downloadDir()).to_string();
    let dump = rw16_dump(&mut helper).replace(&dl, "<DL>");
    (mask, dump)
}

fn rw16_check(name: &str, got: (resume::fields_t, String)) {
    match rw16_expected(name) {
        Some((mask, dump)) => {
            assert_eq!(got.1, dump, "state dump of {}", name);
            assert_eq!(got.0, mask, "fields mask of {}", name);
        }
        None => panic!("RW16GOLDEN {} mask={}
{}RW16END", name, got.0, got.1),
    }
}

fn rw16_check_save(bytes: &str) {
    match rw16_expected("save") {
        Some((_, want)) => assert_eq!(bytes, want, "saved bytes"),
        None => panic!("RW16GOLDEN save
{}
RW16END", bytes),
    }
}

fn rw16_expected(name: &str) -> Option<(resume::fields_t, &'static str)> {
    match name {
        "badent" => Some((1054304, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=2 mode=0 idle=30 idlemode=0\nfile0 root/d0 wanted=false prio=0\nfile1 root/f1 wanted=false prio=2\nfile2 root/f2 wanted=true prio=-1\nchecked=[false, false] all=false\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "dup" => Some((5648, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=2 mode=0 idle=30 idlemode=0\nfile0 root/f0 wanted=true prio=0\nfile1 root/f1 wanted=true prio=0\nfile2 root/f2 wanted=true prio=0\nchecked=[false, false] all=true\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "empty" => Some((5632, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=2 mode=0 idle=30 idlemode=0\nfile0 root/f0 wanted=true prio=0\nfile1 root/f1 wanted=true prio=0\nfile2 root/f2 wanted=true prio=0\nchecked=[false, false] all=false\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "full" => Some((67108863, "corrupt=11 down=222 up=3333 maxpeers=17 prio=1 seq=true seqfrom=1\ndir=/golden/dl inc=/golden/inc name=golden name group=grp labels=[\"red\", \"blue\"]\nlimit[1]=1000 use=true limit[0]=7000 use=false global=false\nratio=2.5 mode=1 idle=99 idlemode=1\nfile0 root/a0 wanted=true prio=1\nfile1 root/a1 wanted=false prio=0\nfile2 root/a2 wanted=false prio=-1\nchecked=[false, false] all=false\nadded=1600000001 done=1600000002 active=1600000003 seeding=44 downloading=55 start=true\nmtimes=[0, 0, 0]\n")),
        "skip" => Some((1054304, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=2 mode=0 idle=30 idlemode=0\nfile0 root/b0 wanted=false prio=1\nfile1 root/f1 wanted=true prio=0\nfile2 root/b2 wanted=true prio=-1\nchecked=[false, false] all=false\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "range" => Some((202304, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=1.5 mode=0 idle=30 idlemode=0\nfile0 root/f0 wanted=true prio=0\nfile1 root/f1 wanted=true prio=0\nfile2 root/f2 wanted=true prio=0\nchecked=[false, false] all=false\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "badblk" => Some((5648, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=2 mode=0 idle=30 idlemode=0\nfile0 root/f0 wanted=true prio=0\nfile1 root/f1 wanted=true prio=0\nfile2 root/f2 wanted=true prio=0\nchecked=[false, false] all=false\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "bitf" => Some((5648, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=2 mode=0 idle=30 idlemode=0\nfile0 root/f0 wanted=true prio=0\nfile1 root/f1 wanted=true prio=0\nfile2 root/f2 wanted=true prio=0\nchecked=[false, false] all=false\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "unusable" => Some((5632, "corrupt=0 down=0 up=0 maxpeers=50 prio=0 seq=false seqfrom=0\ndir=<DL> inc= name=root group= labels=[]\nlimit[1]=100000 use=false limit[0]=100000 use=false global=true\nratio=2 mode=0 idle=30 idlemode=0\nfile0 root/f0 wanted=true prio=0\nfile1 root/f1 wanted=true prio=0\nfile2 root/f2 wanted=true prio=0\nchecked=[false, false] all=false\nadded=-1 done=0 active=0 seeding=0 downloading=0 start=true\nmtimes=[0, 0, 0]\n")),
        "save" => Some((0, "d13:activity-datei1600000003e10:added-datei1600000001e18:bandwidth-priorityi1e7:corrupti11e11:destination10:/golden/dl3:dndli0ei1ei1ee9:done-datei1600000002e10:downloadedi222e24:downloading-time-secondsi55e5:filesl7:root/a07:root/a17:root/a2e5:group3:grp10:idle-limitd10:idle-limiti99e9:idle-modei1ee14:incomplete-dir11:/golden/inc6:labelsl3:red4:bluee9:max-peersi17e4:name11:golden name6:pausedi0e8:priorityli1ei0ei-1ee8:progressd6:blocks4:none6:mtimesli0ei0ei0ee6:pieces4:nonee11:ratio-limitd11:ratio-limit8:2.50000010:ratio-modei1ee20:seeding-time-secondsi44e19:sequential_downloadi1e30:sequential_download_from_piecei1e16:speed-limit-downd9:speed-Bpsi1000e22:use-global-speed-limiti0e15:use-speed-limiti1ee14:speed-limit-upd9:speed-Bpsi7000e22:use-global-speed-limiti0e15:use-speed-limiti0ee8:uploadedi3333ee")),
        _ => None,
    }
}

fn rw16_full_map() -> tr_variant__Map {
    let mut m = tr_variant__Map::new__2(40);
    m.try_emplace(TR_KEY_corrupt, rw16_i(11));
    m.try_emplace(TR_KEY_downloaded, rw16_i(222));
    m.try_emplace(TR_KEY_uploaded, rw16_i(3333));
    m.try_emplace(TR_KEY_max_peers, rw16_i(17));
    m.try_emplace(TR_KEY_paused, tr_variant::new__2(false));
    m.try_emplace(TR_KEY_added_date, rw16_i(1_600_000_001));
    m.try_emplace(TR_KEY_done_date, rw16_i(1_600_000_002));
    m.try_emplace(TR_KEY_activity_date, rw16_i(1_600_000_003));
    m.try_emplace(TR_KEY_seeding_time_seconds, rw16_i(44));
    m.try_emplace(TR_KEY_downloading_time_seconds, rw16_i(55));
    m.try_emplace(TR_KEY_bandwidth_priority, rw16_i(1));
    m.try_emplace(TR_KEY_sequential_download, tr_variant::new__2(true));
    m.try_emplace(TR_KEY_sequential_download_from_piece, rw16_i(1));
    m.try_emplace(TR_KEY_destination, rw16_s(b"/golden/dl"));
    m.try_emplace(TR_KEY_incomplete_dir, rw16_s(b"/golden/inc"));
    m.try_emplace(TR_KEY_peers2, tr_variant__Vector::new());
    m.try_emplace(TR_KEY_files, rw16_strs(&[b"root/a0", b"root/a1", b"root/a2"]));
    m.try_emplace(TR_KEY_dnd, rw16_bools(&[false, true, true]));
    m.try_emplace(TR_KEY_priority, rw16_ints(&[1, 0, -1]));
    let mut down = tr_variant__Map::new__2(3);
    down.try_emplace(TR_KEY_speed_Bps, rw16_i(1000));
    down.try_emplace(TR_KEY_use_speed_limit, tr_variant::new__2(true));
    down.try_emplace(TR_KEY_use_global_speed_limit, tr_variant::new__2(false));
    m.try_emplace(TR_KEY_speed_limit_down, down);
    let mut up = tr_variant__Map::new__2(2);
    up.try_emplace(TR_KEY_speed, rw16_i(7));
    m.try_emplace(TR_KEY_speed_limit_up, up);
    let mut ratio = tr_variant__Map::new__2(2);
    ratio.try_emplace(TR_KEY_ratio_limit, tr_variant::new__2(2.5f64));
    ratio.try_emplace(TR_KEY_ratio_mode, rw16_i(1));
    m.try_emplace(TR_KEY_ratio_limit, ratio);
    let mut idle = tr_variant__Map::new__2(2);
    idle.try_emplace(TR_KEY_idle_limit, rw16_i(99));
    idle.try_emplace(TR_KEY_idle_mode, rw16_i(1));
    m.try_emplace(TR_KEY_idle_limit, idle);
    m.try_emplace(TR_KEY_name, rw16_s(b"  golden name  "));
    m.try_emplace(TR_KEY_labels, rw16_strs(&[b"red", b"", b"blue"]));
    m.try_emplace(TR_KEY_group, rw16_s(b"grp"));
    let mut prog = tr_variant__Map::new__2(3);
    prog.try_emplace(TR_KEY_mtimes, rw16_ints(&[0, 0, 0]));
    prog.try_emplace(TR_KEY_pieces, rw16_s(b"none"));
    prog.try_emplace(TR_KEY_blocks, rw16_s(b"none"));
    m.try_emplace(TR_KEY_progress, prog);
    m
}

const RW16_SIZES: [u64; 3] = [100, 0, 50000];

TEST_F!(ResumeTest, rw16LoadFullFile, |this| {
    let got = rw16_load(this, &RW16_SIZES.to_vec(), rw16_full_map());
    rw16_check("full", got);
});

TEST_F!(ResumeTest, rw16LoadEmptyAndMissingKeys, |this| {
    let got = rw16_load(this, &RW16_SIZES.to_vec(), tr_variant__Map::new__2(1));
    rw16_check("empty", got);
});

TEST_F!(ResumeTest, rw16LoadOutOfRange, |this| {
    let mut m = tr_variant__Map::new__2(30);
    m.try_emplace(TR_KEY_corrupt, rw16_i(-1));
    m.try_emplace(TR_KEY_downloaded, rw16_i(-5));
    m.try_emplace(TR_KEY_uploaded, rw16_i(-1));
    m.try_emplace(TR_KEY_max_peers, rw16_i(65536));
    m.try_emplace(TR_KEY_bandwidth_priority, rw16_i(5));
    m.try_emplace(TR_KEY_sequential_download_from_piece, rw16_i(4_294_967_296));
    let mut ratio = tr_variant__Map::new__2(2);
    ratio.try_emplace(TR_KEY_ratio_limit, tr_variant::new__2(1.5f64));
    ratio.try_emplace(TR_KEY_ratio_mode, rw16_i(256));
    m.try_emplace(TR_KEY_ratio_limit, ratio);
    let mut idle = tr_variant__Map::new__2(2);
    idle.try_emplace(TR_KEY_idle_limit, rw16_i(70000));
    idle.try_emplace(TR_KEY_idle_mode, rw16_i(-1));
    m.try_emplace(TR_KEY_idle_limit, idle);
    m.try_emplace(TR_KEY_priority, rw16_ints(&[200, 128, -129]));
    let got = rw16_load(this, &RW16_SIZES.to_vec(), m);
    rw16_check("range", got);
});

TEST_F!(ResumeTest, rw16LoadMisalignedLists, |this| {
    // zero-length file at index 1: lists of 2 entries are the legacy "skip empty files" form
    let mut m = tr_variant__Map::new__2(10);
    m.try_emplace(TR_KEY_files, rw16_strs(&[b"root/b0", b"root/b2"]));
    m.try_emplace(TR_KEY_dnd, rw16_bools(&[true, false]));
    m.try_emplace(TR_KEY_priority, rw16_ints(&[1, -1]));
    let got = rw16_load(this, &RW16_SIZES.to_vec(), m);
    rw16_check("skip", got);
});

TEST_F!(ResumeTest, rw16LoadUnusableLists, |this| {
    let mut m = tr_variant__Map::new__2(10);
    m.try_emplace(TR_KEY_files, rw16_strs(&[b"root/c0"]));
    m.try_emplace(TR_KEY_dnd, rw16_bools(&[true, true, true, true]));
    m.try_emplace(TR_KEY_priority, rw16_ints(&[1]));
    let got = rw16_load(this, &RW16_SIZES.to_vec(), m);
    rw16_check("unusable", got);
});

TEST_F!(ResumeTest, rw16LoadBadEntriesInLists, |this| {
    let mut m = tr_variant__Map::new__2(10);
    let mut files = rw16_strs(&[b"root/d0", b"", b"root/d0"]);
    files[2] = rw16_i(3);
    m.try_emplace(TR_KEY_files, files);
    let mut dnd = rw16_bools(&[true, false, false]);
    dnd[0] = rw16_i(1);
    dnd[1] = tr_variant::new__2(true);
    m.try_emplace(TR_KEY_dnd, dnd);
    let mut pr = rw16_ints(&[1, 2, 3]);
    pr[0] = rw16_s(b"x");
    pr[2] = rw16_i(-1);
    m.try_emplace(TR_KEY_priority, pr);
    let got = rw16_load(this, &RW16_SIZES.to_vec(), m);
    rw16_check("badent", got);
});

TEST_F!(ResumeTest, rw16LoadDuplicateAndProgress, |this| {
    let mut m = tr_variant__Map::new__2(10);
    m.try_emplace(TR_KEY_files, rw16_strs(&[b"root/e", b"root/e", b"root/x"]));
    let mut prog = tr_variant__Map::new__2(4);
    prog.try_emplace(TR_KEY_mtimes, rw16_ints(&[5, 6]));
    prog.try_emplace(TR_KEY_pieces, rw16_s(b"all"));
    prog.try_emplace(TR_KEY_blocks, rw16_s(b"all"));
    m.try_emplace(TR_KEY_progress, prog);
    let got = rw16_load(this, &RW16_SIZES.to_vec(), m);
    rw16_check("dup", got);
});

TEST_F!(ResumeTest, rw16LoadProgressBadBlocks, |this| {
    let mut m = tr_variant__Map::new__2(10);
    let mut prog = tr_variant__Map::new__2(4);
    prog.try_emplace(TR_KEY_pieces, rw16_s(b"all"));
    prog.try_emplace(TR_KEY_blocks, rw16_i(7));
    m.try_emplace(TR_KEY_progress, prog);
    let got = rw16_load(this, &RW16_SIZES.to_vec(), m);
    rw16_check("badblk", got);
});

TEST_F!(ResumeTest, rw16LoadProgressBitfieldKey, |this| {
    let mut m = tr_variant__Map::new__2(10);
    let mut prog = tr_variant__Map::new__2(4);
    prog.try_emplace(TR_KEY_bitfield, rw16_s(b"\x00\x00"));
    m.try_emplace(TR_KEY_progress, prog);
    let got = rw16_load(this, &RW16_SIZES.to_vec(), m);
    rw16_check("bitf", got);
});

TEST_F!(ResumeTest, rw16LoadNotADict, |this| {
    let tor = this.torrentInitPtr(&RW16_SIZES.to_vec(), savedFilenames(&canonicalSubpaths(3)));
    // SAFETY: tor was just added by torrentInitPtr and the session keeps it alive; no other reference to it is used while the helper lives
    let mut helper = tr_torrent__ResumeHelper::new(unsafe { torrent_from_ptr_mut(tor) });
    let filename = helper.tor().resume_file();
    let mut serde = tr_variant_serde::benc();
    assert!(serde.to_file(&rw16_s(b"hello"), &filename));
    let ctor = tr_ctorNew(this.base.session());
    let mask = resume::load(&mut helper, resume::All, &ctor);
    tr_ctorFree(ctor);
    assert_eq!(mask, 5632);
});

// After a full load, save() must write exactly these bytes (keys sorted by benc).
TEST_F!(ResumeTest, rw16SaveBytes, |this| {
    let tor = this.torrentInitPtr(&RW16_SIZES.to_vec(), savedFilenames(&canonicalSubpaths(3)));
    // SAFETY: tor was just added by torrentInitPtr and the session keeps it alive; no other reference to it is used while the helper lives
    let mut helper = tr_torrent__ResumeHelper::new(unsafe { torrent_from_ptr_mut(tor) });
    let filename = helper.tor().resume_file();
    let mut serde = tr_variant_serde::benc();
    assert!(serde.to_file(&tr_variant::new__2(rw16_full_map()), &filename));
    let ctor = tr_ctorNew(this.base.session());
    resume::load(&mut helper, resume::All, &ctor);
    tr_ctorFree(ctor);
    // overwrite with garbage so a failed save cannot pass by leaving the loaded file in place
    assert!(std::fs::write(String::from_utf8_lossy(&filename).as_ref(), b"junk").is_ok());
    resume::save(&mut helper);
    let bytes = std::fs::read(String::from_utf8_lossy(&filename).as_ref()).unwrap();
    rw16_check_save(&String::from_utf8_lossy(&bytes));
});
