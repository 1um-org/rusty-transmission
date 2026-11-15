# TT5a notes (Phase 2 Wave 5, sub-wave 5a, test translator)

Files: `crates/libtransmission/src/tests/announcer_test.rs` (upstream `tests/libtransmission/announcer-test.cc`, 309 lines), `crates/libtransmission/src/tests/makemeta_test.rs` (upstream `tests/libtransmission/makemeta-test.cc`, 294 lines). `target/host/debug/line-check --upstream upstream <file>` prints OK for both. No cargo run. No `lib.rs`, `tests/mod.rs` or module edits. No DEV, UB or gap rows added.

## Counts vs upstream

| File | TEST_F upstream / Rust | EXPECT+ASSERT upstream / Rust |
|---|---|---|
| announcer-test.cc | 7 / 7 | 67 / 67 |
| makemeta-test.cc | 13 / 13 | 39 / 39 |

Counts use grep over the upstream file (`EXPECT_*(`/`ASSERT_*(`) and the Rust file (`EXPECT_*!(`/`ASSERT_*!(`). Gaps (`[gap:`): 0. DEV ids: none. The `EXPECT_TRUE(...) << x` streams are the `;` message form, counted in the totals above.

## Dependencies the build-fix must satisfy

- **`TR_NAME` (makemeta-test.cc:20, used at :179).** Upstream `session.h:12` `#define TR_NAME "Transmission"`. The test has `use crate::session::*;` and uses `TR_NAME` as `&[u8]` in `tr_strv_contains`. No Rust `TR_NAME` exists yet. session.rs is 5d, so until then the build-fix must add `pub const TR_NAME: &[u8] = sv!("Transmission");` to the `session` forward stub (stubs/session.rs). The 5d translation of session.h must define it the same way.
- **`tr_announcerParseHttpAnnounceResponse` / `tr_announcerParseHttpScrapeResponse`.** Named as in announcer_common.rs:61/64 (re-exports of announcer_http). Signatures used: `(&mut tr_announce_response, &[u8], &[u8])` and `(&mut tr_scrape_response, &[u8], &[u8])`, as in the stub. The test imports them via `use crate::announcer_common::*;`.
- **`tr_metainfo_builder` (makemeta.rs).** Used: `new(&[u8])`, `make_checksums(&mut self) -> AsyncFuture<tr_error>`, `benc(&self, None) -> Vec<u8>`, `set_*`, accessors. `benc` takes the default `tr_error*` argument, passed as `None`.
- **Inherited members of tr_torrent_metainfo.** The Rust struct has `base: tr_magnet_metainfo` (torrent_metainfo.rs:448). The test calls `info_hash`, `name`, `webseed_count`, `webseed`, `announce_list` through `.base.` (R4.2.8). `comment`, `creator`, `date_created`, `is_private`, `files`, `file_count` and `parse_benc` are direct members.
- **Variant names.** `tr_variant::Map` is `tr_variant__Map`, `tr_variant::Vector` is `tr_variant__Vector` (variant.rs:82, :419). `get_if`, `find_if`, `value_if` and `find` (position; `end` is `size()`) follow variant.rs.
- **`tr_announce_list::add(sv, tier)`** is `add__2` (OVERLOADS.tsv:4; announce_list.rs:436).
- **`SandboxedTest::createTmpfileWithContents`** (test_fixtures.rs:491) is called as an associated fn, as upstream calls the static base member.

## Translation decisions (names and forms assumed)

1. **Optional compared with a value.** Upstream `EXPECT_EQ(3, response.seeders)` (`std::optional<int64_t>`) becomes `EXPECT_EQ!(Some(3), response.seeders)`. `EXPECT_EQ(std::nullopt, ...)` becomes `None::<i64>`. `EXPECT_EQ(*addr, response.external_ip)` becomes `EXPECT_EQ!(addr, response.external_ip)` (Option against Option). It is the same comparison as C++ `value == optional` once `addr` holds a value; the preceding `debug_assert!(addr.is_some())` keeps the `*addr` precondition.
2. **`ASSERT_TRUE(opt)` / `ASSERT_NE(p, nullptr)`** become `ASSERT_TRUE!(x.is_some())` (R4.10, R4.11).
3. **`get_if` in a test, `auto* map = top->get_if<Map>()`.** Written `top.as_mut().unwrap().get_if::<tr_variant__Map>().unwrap()` (R4.11 `opt->m` form). Upstream dereferences a null pointer here if the variant is not a map; the Rust panics instead. A test-only difference on a path the test never takes when it passes.
4. **Default arguments (R4.12).** `makeRandomFiles(top, n_files = ..., max_size = DefaultMaxFileSize)`: the Rust signature keeps both parameters; every call passes `n_files` explicitly and `MakemetaTest::DefaultMaxFileSize` for `max_size`. The `n_files` default is never evaluated upstream either.
5. **Static constexpr members (R4.17).** `DefaultMaxFileCount` and `DefaultMaxFileSize` are associated consts in their own `impl` blocks. `protected` members are `pub(crate)`.
6. **`static char const* const LogName`** (announcer-test.cc:24) becomes `const LogName: &[u8] = sv!("LogName");`, because the callee takes `&[u8]` (R4.13, callee signature authoritative).
7. **`std::fill_n(std::data(a), std::size(a), std::byte{'a'})` on an array** becomes `a.fill(b'a')` (array row of strings-containers.md; `std::byte` is `u8`).
8. **Range-for over a braced list.** `for (bool const x : {true, false})` is `for x in [true, false].iter().copied()` (R4.10). `for (auto const& url : {...sv...})` is `for url in [...].iter()`.
9. **Adjacent literals (R4.15).** Each `auto constexpr X = "..." "..."sv;` is one literal: `sv!("...")` when every byte is below 0x80, `b"..."` otherwise (PexCompact, `\xfc`). The constants were checked byte for byte against a script that concatenates the upstream literal pieces (7 of 7 match).
10. **`std::min` on sizes** is `std::cmp::min`. `time(nullptr)` is `shim::time_now()` (R4.19). `time_t{}` is `0i64`. `tr_announce_list{}` is `::new()`.
11. **`tr_pathbuf{ top, '/', "test.XXXXXX" }`** (tr_strbuf variadic, tuple form) is `tr_pathbuf::new__2((top, &b'/', b"test.XXXXXX"))`, with the `&T` argument form of copy_test.rs. `std::data(filename)` is `filename.data()`.
12. **Structured binding of `files.front()`** is `let (filename, payload) = files.first().unwrap();` (strings-containers.md front/first row).
13. **Fixture.** `class MakemetaTest : public SandboxedTest` is `struct MakemetaTest { pub base: SandboxedTest }` with the glue `Fixture` impl, as copy_test.rs. The file-level `namespace libtransmission::test` is flattened and tagged.
14. **Two-phase borrows.** `trackers.add__2(url, trackers.nextTier())`: the `&self` argument is allowed next to the `&mut self` receiver.

## Rulebook problems

rulebook: none.
