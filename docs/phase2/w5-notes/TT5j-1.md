# TT5j-1 notes (Phase 2 Wave 5, sub-wave 5j, test translator)

Files:
- `crates/libtransmission/parts/resume_test.cc.01.rs.part`: upstream `tests/libtransmission/resume-test.cc` lines 1-297 (starts with `use crate::*;`, then the `//@` line; includes, anonymous-namespace helpers, `ResumeTest : SessionTest` with its fixture struct, TEST_F savedFilenamesFullLengthList .. savedFilenamesListLongerThanFileCount). Part .02 (298-472) is TT5j-2.

Verification: 297 `//|` lines (= range length, last one is the blank line 297), 1 `//@` line. Assembled with `line-check scaffold --upstream upstream tests/libtransmission/resume-test.cc` lines 299-473 (scratch `TT5j-1/assembled.rs`): `line-check --upstream upstream` prints `OK (1 sections, 472 lines)`. No cargo run. No `lib.rs`, `tests/mod.rs` or module edits.

Part .01 is the first part of the file, so its line numbers are the reassembled file's line numbers (DEV locators use them).

## Counts vs upstream (1-297)

| Item | Upstream | Rust part |
|---|---|---|
| TEST_F | 5 | 5 (`ResumeTest_savedFilenamesFullLengthList`, `..ListWrittenWithoutZeroLengthFiles`, `..ShortListWithoutZeroLengthFiles`, `..ListOfUnusableLength`, `..ListLongerThanFileCount`) |
| EXPECT_*/ASSERT_* total | 12 | 12 |
| ASSERT_EQ | 3 | 3 |
| EXPECT_EQ | 3 | 3 |
| EXPECT_TRUE | 4 | 4 |
| EXPECT_FALSE | 1 | 1 (`EXPECT_FALSE!(error.operator_bool(); error)`) |
| EXPECT_NE | 1 | 1 |
| `<<` streamed messages | 6 | 6 (after `;`) |
| SCOPED_TRACE | 1 | 1 (`let _trace = SCOPED_TRACE!(shim::B(name));`) |

Gaps (`[gap:`): none. Test deviations (`[deviation: test]`): none. DEV ids used: `resume_test.001` .. `.005` (5 rows appended to DEVIATIONS.md, all `replaced-library`, fmt sites at upstream 42, 47, 58 (two calls), 65). Range 006-049 unused. UB ids: none.

## Non-rule forms (no tag)

- `ResumeTest : SessionTest` is `struct ResumeTest { pub base: SessionTest }` (private, anonymous namespace; `#[repr(C)]`) + `impl Fixture` (glue: `SetUpTestSuite` -> `SessionTest::SetUpTestSuite()`, `SetUp`/`TearDown` -> `self.base.SetUp()` / `self.base.TearDown()`). Upstream overrides none of them.
- Fixture fields are reached through the chain: `session_` is `self.base.session_` (test_fixtures.rs:1101, `pub(crate)`). In the TEST_F bodies of .02, write `this.base.session_` (not `this.session_`).
- `protected:` methods are `pub(crate)`. The two `static` members (`expectSubpaths`, `expectWantedAndPriorities`) are associated fns without receiver; call them as `ResumeTest::expectSubpaths(...)`.
- `tor->...` on `tr_torrent const*` parameters: the helpers take `tor: &tr_torrent` (R4.13 row 3: only dereferenced/forwarded). Callers pass the raw pointer from `torrentInit` through `unsafe { &*ptr }` with a SAFETY line (not inside a macro argument, so no further hoisting). `tr_torrentFile(tor as *const tr_torrent, i)` in `expectWantedAndPriorities`.
- `unsafe` inside macro arguments is hoisted to a `let` line with its own SAFETY (§7, D-097(d)): e.g. `let set = tr_ctorSetMetainfo(unsafe { &mut *ctor }, ...); EXPECT_TRUE!(set);`, `let saved = unsafe { (*ctor).save(...) }; EXPECT_TRUE!(saved);`.
- `serde.error_` is streamed (tr_error Display, test_fixtures.rs:68).
- `path.c_str()` in a message is `shim::B(path.sv())` (the byte content, as gtest prints it).
- `for (auto const& [name, file_sizes] : layouts())` is `for Layout { name, file_sizes } in layouts().iter()` (name is `&&[u8]`, so `shim::B(name)` for the trace).
- `for (size_t i = ...; ...; ++i)` is `{ let mut i: usize = ...; while i < n { ... i = i.wrapping_add(1); } }` (R4.10, R4.18). `--i` is `i = i.wrapping_sub(1)`.
- Unsigned `- 1U` / `i - 1U` are `wrapping_sub`; `+ PieceSize` / `* Sha1Len` are `wrapping_add` / `wrapping_mul` with `as u64` casts (R4.18).
- `std::vector::back()` is `last_mut().unwrap()` (strings-containers.md:42).
- `ret.emplace_back(x)` is `push(...)`; `tr_variant` from `std::string` is `tr_variant::new__2(v.clone())` (owned Vec<u8> Val impl, variant.rs:628).
- `for (auto const flag : dnd)` is `for flag in dnd.iter().copied()`.
- `info ? info->last_modified_at : 0` is `if info.is_some() { info.as_ref().unwrap().last_modified_at } else { 0 }` (R4.10 ternary, R4.11).
- `return { {...}, ... };` (multi-line statement) is `return vec![Layout { ... }, ...];` after all `//|` lines (R4.8 aggregate literal).
- Upstream `namespace libtransmission::test` and the two `namespace` / `{` lines use the flattened-namespace tags; `using namespace std::literals;` is `[no-equivalent: using-directive]`.
- `auto constexpr PieceSize = uint32_t{ 32768U };` is `const PieceSize: u32 = 32768;`, `Sha1Len` is `const Sha1Len: usize = 20;` (module-level, private).
- `#include <cstddef>`, `<cstdint>`, `<ctime>`, `<string>`, `<string_view>`, `<vector>` are `[no-equivalent: #include of C/C++ standard library]`; no `use libc;` (no libc name used in 1-297).
- `#include <fmt/format.h>` is `[no-equivalent: replaced library fmt]`; `<gtest/gtest.h>` is `[no-equivalent: replaced library googletest]`.
- `#include <libtransmission/torrent-ctor.h>` is followed by `use std::ffi::c_char;` (the `*const c_char` of `tr_ctorSetMetainfo`, D-044).
- `EXPECT_TRUE(ctor->save(...))`: `(*ctor).save(&filename, None)` (torrent_ctor.rs:643, upstream default `error = nullptr`).

## Helpers and names written in part .01 (for .02)

Module-level, private (anonymous namespace). Names and signatures as written:

| Upstream | Rust (part .01) |
|---|---|
| `auto constexpr PieceSize = uint32_t{ 32768U }` | `const PieceSize: u32 = 32768;` |
| `auto constexpr Sha1Len = size_t{ 20U }` | `const Sha1Len: usize = 20;` |
| `std::string bencStr(std::string_view)` | `fn bencStr(sv: &[u8]) -> Vec<u8>` |
| `std::string subpath(size_t)` | `fn subpath(i: usize) -> Vec<u8>` |
| `std::string makeTorrentBenc(std::vector<uint64_t> const&)` | `fn makeTorrentBenc(file_sizes: &Vec<u64>) -> Vec<u8>` |
| `std::vector<std::string> canonicalSubpaths(size_t)` | `fn canonicalSubpaths(n_files: usize) -> Vec<Vec<u8>>` |
| `std::vector<std::string> legacySubpaths(std::vector<uint64_t> const&)` | `fn legacySubpaths(file_sizes: &Vec<u64>) -> Vec<Vec<u8>>` |
| `tr_variant::Map savedFilenames(std::vector<std::string> const&)` | `fn savedFilenames(subpaths: &Vec<Vec<u8>>) -> tr_variant__Map` |
| `tr_variant::Vector dndList(std::vector<bool> const&)` | `fn dndList(dnd: &Vec<bool>) -> tr_variant__Vector` |
| `tr_variant::Vector priorityList(std::vector<tr_priority_t> const&)` | `fn priorityList(priorities: &Vec<tr_priority_t>) -> tr_variant__Vector` |
| `struct Layout { std::string_view name; std::vector<uint64_t> file_sizes; }` | `#[derive(Clone, Debug)] struct Layout { name: &'static [u8], file_sizes: Vec<u64> }` (private) |
| `std::vector<Layout> layouts()` | `fn layouts() -> Vec<Layout>` (five entries, same order) |
| `class ResumeTest : public SessionTest` | `struct ResumeTest { pub base: SessionTest }` + `impl Fixture for ResumeTest` (private struct) |

Methods of `ResumeTest` (protected, `pub(crate)`):

| Upstream | Rust (part .01) | Receiver |
|---|---|---|
| `torrentInit(std::vector<uint64_t> const&, tr_variant::Map&&) const` | `impl ResumeTest { pub(crate) fn torrentInit(&self, file_sizes: &Vec<u64>, resume: tr_variant__Map) -> *mut tr_torrent }` | `&self` (const) |
| `static expectSubpaths(tr_torrent const*, std::vector<std::string> const&)` | `pub(crate) fn expectSubpaths(tor: &tr_torrent, expected: &Vec<Vec<u8>>)` | none (static) |
| `static expectWantedAndPriorities(tr_torrent const*, std::vector<bool> const&, std::vector<tr_priority_t> const&)` | `pub(crate) fn expectWantedAndPriorities(tor: &tr_torrent, wanted: &Vec<bool>, priorities: &Vec<tr_priority_t>)` | none (static) |
| `std::vector<time_t> createFiles(std::vector<uint64_t> const&) const` | `pub(crate) fn createFiles(&self, file_sizes: &Vec<u64>) -> Vec<i64>` | `&self` (const) |

Call forms for .02 (the same as the TEST_F bodies in part .01):
- `ResumeTest::expectSubpaths(unsafe { &*this.torrentInit(&file_sizes, savedFilenames(&saved)) }, &expected);` with `// SAFETY: torrentInit() returns the torrent it just added, which the session keeps alive until the test ends.` above.
- `expectWantedAndPriorities(torrentInit(...), ...)` is the same with `ResumeTest::expectWantedAndPriorities(unsafe { &*this.torrentInit(...) }, &wanted, &priorities)`.
- A raw `auto const* const tor = torrentInit(...)` (upstream .02 line 464) is `let tor: *mut tr_torrent = this.torrentInit(...);` and is passed as `unsafe { &*tor }`.
- `std::move(map)` into `torrentInit` is `map` (by-value `tr_variant__Map`). `map.try_emplace(TR_KEY_dnd, dndList(...))` is `map.try_emplace(TR_KEY_dnd, dndList(...));` (`Val` for `tr_variant__Vector`, variant.rs:629).
- `savedFilenames(...)` returns `tr_variant__Map`; `map.try_emplace(...)` is `tr_variant__Map::try_emplace` (variant.rs:319).

## Signatures used (Rust definition file:line)

- `tr_ctorNew(session: *mut tr_session) -> *mut tr_ctor` (torrent_ctor.rs:699); `tr_ctorFree(ctor: *mut tr_ctor)` (707); `tr_ctorSetMetainfo(ctor: &mut tr_ctor, metainfo: *const c_char, len: usize, error: Option<&mut tr_error>) -> bool` (728); `tr_ctorSetPaused(ctor: &mut tr_ctor, mode, paused)` (811); `tr_ctorGetMetainfo(ctor: &tr_ctor) -> *const tr_torrent_metainfo` (918); `tr_ctor::save(&self, filename: &[u8], error: Option<&mut tr_error>) -> bool` (torrent_ctor.rs:643).
- `tr_torrentNew(ctor: Option<&mut tr_ctor>, setme_duplicate_of: Option<&mut *mut tr_torrent>) -> *mut tr_torrent` (torrent.rs:4923).
- `tr_torrent::file_count(&self) -> usize` (torrent.rs:987); `file_subpath(&self, i: tr_file_index_t) -> &Vec<u8>` (torrent.rs:997); `tr_torrentFile(tor: *const tr_torrent, file) -> tr_file_view` (torrent.rs:5548); `tr_file_view { wanted: bool, priority: tr_priority_t, .. }` (transmission.rs:2026); `tr_file_index_t = usize` (transmission.rs:47); `tr_priority_t(pub i8)` (transmission.rs:163).
- `torrent_metainfo::torrent_file(&self, torrent_dir: &[u8]) -> Vec<u8>` (torrent_metainfo.rs:329); `resume_file(&self, resume_dir: &[u8]) -> Vec<u8>` (349).
- `session.torrentDir() / resumeDir() / downloadDir() -> &Vec<u8>` (session.rs:2054, 2064, 2074).
- `tr_variant_serde::benc() -> tr_variant_serde` (variant.rs:1181); `to_file(&mut self, var: &tr_variant, filename: &[u8]) -> bool` (variant.rs:2422); field `pub error_: tr_error` (variant.rs:1333).
- `tr_variant::new__2<Val: tr_variant__Val>(value: Val) -> tr_variant` (variant.rs:471); `tr_variant__Map::new__2(n_reserve: usize)` (variant.rs:103); `try_emplace<Val>(&mut self, key: tr_quark, val: Val) -> (&mut tr_variant, bool)` (variant.rs:319); `tr_variant__Vector = Vec<tr_variant>` (variant.rs:82); `tr_variant__Map` struct (variant.rs:419); `TR_KEY_files: tr_quark` (quark.rs:365).
- `tr_sys_path_get_info(path: &[u8], flags: i32, error: Option<&mut tr_error>) -> Option<tr_sys_path_info>` (file_posix.rs:230); `tr_sys_path_info.last_modified_at: i64` (file.rs:171-175).
- `tr_pathbuf::new__2<A: tr_strbuf__Args<N>>(args)` (tr_strbuf.rs:128): tuples `(&Vec<u8>, &u8, &Vec<u8>)` used; `sv(&self) -> &[Char]` (tr_strbuf.rs:290).
- `tr_error::new() -> Self` (error.rs:28); `operator_bool(&self)` (error.rs:81); `Display` (test_fixtures.rs:68).
- `SandboxedTest::createFileWithContents__2(path: &[u8], payload: &[u8])` (test_fixtures.rs:561, `pub(crate)`).
- `SessionTest` (test_fixtures.rs:1098), field `pub(crate) session_: *mut tr_session` (1101), `impl Fixture for SessionTest` (1106), `SetUp`/`TearDown` inherent (1060/1076); `TR_FORCE` (transmission.rs:1105).
- `shim::B<'a>(pub &'a [u8])` (shim/strings.rs:21); `sv!` (shim/strings.rs:9); `bformat!` (`Vec<u8>`); `SCOPED_TRACE!` (shim/gtest.rs:568); `EXPECT_*!`/`ASSERT_*!` (shim/gtest.rs:322-400); `TEST_F!`; `Fixture` trait (shim/gtest.rs).

## DEV rows (appended to DEVIATIONS.md)

| id | line (part = reassembled file) | upstream | site |
|---|---|---|---|
| resume_test.001 | 74 | resume-test.cc:42 | `bencStr`: `fmt::format("{:d}:{:s}", ...)` |
| resume_test.002 | 83 | resume-test.cc:47 | `subpath`: `fmt::format("root/f{:d}", i)` |
| resume_test.003 | 102 | resume-test.cc:58 | `makeTorrentBenc`: outer `fmt::format("d6:lengthi...")` |
| resume_test.004 | 102 | resume-test.cc:58 | `makeTorrentBenc`: inner `fmt::format("f{:d}", i)` |
| resume_test.005 | 119 | resume-test.cc:65 | `makeTorrentBenc`: return `fmt::format("d4:infod5:...")` |

Tags `// [deviation: resume_test.00N]` sit on their own line above the Rust line (lines 73, 82, 100, 101, 118).

## Build-fix reconcile points

- Glob imports (`use crate::transmission::*;`, `session::*`, `torrent::*`, `variant::*`, `file::*`) may collide; reconcile by name only if the build complains.
- `use std::ffi::c_char;` is placed after `use crate::torrent_ctor::*;` (line 40).
- `shim::B(...)` is written with the `shim::` path (as api_compat_test.rs does); `bformat!`, `sv!`, `SCOPED_TRACE!`, `TEST_F!` are used unqualified.
- The `SAFETY:` note on the `session_` deref helpers says "stays valid for the whole test body" (true for the fixture lifetime that covers helpers called from the body).
- `let mut` on values that are only read (e.g. `let mut error` is written, `let mut saved` in test 1 is written) and any unused-variable warnings are warnings only.
- `expectWantedAndPriorities` is not called in part .01's TEST_F bodies (only in .02 tests); it is written so that the .02 calls match the signature above.
