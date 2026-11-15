# TT5k-2 notes: lpd-test, open-files-test (test translator, sub-wave 5k)

Brief: docs/phase2/w5-notes/TT5k-common.md. Output: crates/libtransmission/src/tests/lpd_test.rs (221 lines), crates/libtransmission/src/tests/open_files_test.rs (207 lines). Both line-check OK (1 section each). No cargo run (per brief).

## Counts (upstream vs Rust)

| File | TEST/TEST_F | DISABLED_ (ignored) | EXPECT_ | ASSERT_ | assert -> debug_assert! |
|---|---|---|---|---|---|
| lpd-test.cc -> lpd_test.rs | 4 vs 4 (`LpdTest_HelloWorld`, `LpdTest_DISABLED_CanAnnounceAndRead`, `LpdTest_DISABLED_canMultiAnnounce`, `LpdTest_DISABLED_DoesNotReannounceTooSoon`) | 3 (`#[ignore]`) | 9 vs 9 | 0 | 0 |
| open-files-test.cc -> open_files_test.rs | 10 vs 10 | 0 | 38 vs 38 | 0 | 5 vs 5 |

## Test deviations
None. No `[deviation: test]` tag. Gaps: none.

## Replaced-library (fmt) sites
- open_files_test.001 (rs 362, tag 361; upstream :188) and open_files_test.002 (rs 387, tag 386; upstream :200): `fmt::format("/file-{:d}.txt"sv, i)` -> `bformat!` (D-127 (a)). lpd-test has no fmt site.

## Signatures used (Rust definition)
- `tr_lpd__Mediator` trait, `tr_lpd__Mediator__TorrentInfo` (Copy; `info_hash_str: *const [u8]`, crates/libtransmission/src/tr_lpd.rs:68 and :102; tr_lpd.018 is the module's own deviation). The test stores `as_slice() as *const [u8]` and dereferences under SAFETY.
- `<dyn tr_lpd>::create(&mut dyn tr_lpd__Mediator, *mut event_base)` (tr_lpd.rs:1415). Imported as `use crate::tr_lpd::tr_lpd;` plus `use crate::tr_lpd::*;`, so the trait name wins over the module name.
- `tr_session::event_base(&mut self)`, `timerMaker(&mut self)` (session.rs:1934, :1886); `SessionTest.session_: *mut tr_session` (test_fixtures.rs:1100).
- `tr_open_files::get` (3 args, open_files.rs:376) and `get__2` (6 args, open_files.rs:413), `close_file`, `close_torrent`, `openFiles(&mut self)` (session.rs:2381). `tr_open_files__Preallocation::Full` (open_files.rs:55).
- `tr_sys_file_read_at` / `tr_sys_file_write` (file_posix.rs:1058, :1119) are safe `pub fn` with `Option<&mut u64>` / `Option<&mut tr_error>`; no `unsafe` at the call. `tr_sys_path_exists__2` (file.rs:278) for `tr_pathbuf`.
- `SandboxedTest::createFileWithContents__2(&[u8], &[u8])` (test_fixtures.rs:561), `this.base.sandboxDir()` (test_fixtures.rs:383), `waitFor(&mut dyn FnMut() -> bool, milliseconds)` (test_fixtures.rs:143), `milliseconds::from(seconds(1))` for `1s`.
- `tr_sha1::digest((tr_rand_obj::<[u8; 256]>(),))` (tuple form, crypto_utils.rs:107, 148); `tr_sha1_to_string(&digest)`, `tr_strupper` (utils.rs:162); `shim::time_now()` for `time(nullptr)` (shim/time.rs:217).
- `tr_address::new()` (net.rs:844), `tr_port::from_host` (net.rs:133), `tr_torrent_id_t = i32`, `tr_file_index_t = usize` (transmission.rs:47, :61): `int i` indices cast with `as usize`.

## Rulebook choices to check in review
- `unsafe` inside macro arguments (Item 36): every `unsafe { (*this.session_).openFiles() }` / `event_base()` / `(*info.info_hash_str)` inside an `EXPECT_*!` is hoisted to a `let` above it with its own SAFETY line (open_files_test: 38 EXPECT lines, lpd: 9). Plain statements keep `unsafe` inline.
- `++i` on `size_t` -> `i = i.wrapping_add(1)` (R4.18 (3)); `int` loops -> `i += 1`.
- `std::count(…, true)` -> `.iter().filter(…).count()`; `std::sort` -> `sort_unstable_by(|a, b| a.cmp(b))`; `std::set::count` -> `BTreeSet::contains(&k) as usize`.
- `std::array<TorrentInfo, 2>{}` (no `Default` on the struct) -> `[literal; 2]` with a null slice pointer.
- Lambdas `[&m]{…}` -> `&mut || …` (closure passed as `&mut dyn FnMut`).
- `MyMediator` (anonymous namespace, private struct, pub fields) follows the handshake_test mock form: overrides are inherent `impl` methods, the `impl tr_lpd__Mediator for MyMediator` forwarding block sits after the struct.

## For the build-fix
- `[u8; Contents.len() + 1]` relies on `<[u8]>::len` being const in an array length (open_files_test.rs `getOpensIfNotCached`); if rejected, use the literal length 15 with a `[deviation: test]` tag.
- The three DISABLED_ tests are `#[ignore]` (D-038) and count as ignored, not passed.
