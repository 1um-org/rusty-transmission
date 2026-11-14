# VR3: verification of the review-fix pass (R10, R11, R12, RFC) and RULEBOOK 1.3 items 7, 9, 18

Verifier VR3 (role R, verification) at HEAD 75586ad. Scope: the seven Wave 2 test files, `torrent_metainfo.rs` enumerator consts (item 18 / R4.23). No source file edited. Cargo not run. `target/host/debug/line-check --upstream upstream` prints `OK` for all seven files.

## Verdicts

| File | Verdict | Remaining findings (wrong-behaviour / rule-violation / cosmetic) |
|---|---|---|
| `crates/libtransmission/src/tests/announce_list_test.rs` | **reject** | 0 / 1 / 0 |
| `crates/libtransmission/src/tests/clients_test.rs` | **sign-off** | 0 / 0 / 0 |
| `crates/libtransmission/src/tests/json_test.rs` | **sign-off** | 0 / 0 / 2 |
| `crates/libtransmission/src/tests/magnet_metainfo_test.rs` | **sign-off** | 0 / 0 / 0 |
| `crates/libtransmission/src/tests/web_utils_test.rs` | **sign-off** | 0 / 0 / 0 |
| `crates/libtransmission/src/tests/remove_test.rs` | **reject** | 0 / 1 / 0 |
| `crates/libtransmission/src/tests/torrent_files_test.rs` | **sign-off** | 0 / 0 / 0 |

Item 18 (`torrent_metainfo.rs`): conforms to R4.23 and 1.3 item 18 (verdict: accept). `tr_torrent_metainfo__BasenameFormat` (`Hash`, `NameAndPartialHash`) and `MetainfoHandler__State` (`UsePath`, `FileTree`, `Files`, `FilesIgnored`, `PieceLayers`): each enumerator const sits after its own `//|` line in its own `impl E { … }` block, and each newtype follows its `//| };`.

## Counts (upstream / Rust, both sides equal; no assertion dropped or weakened)

| File | TEST / TEST_F / TEST_P | EXPECT / ASSERT (by macro) | assert / debug_assert |
|---|---|---|---|
| announce-list-test.cc / announce_list_test.rs | 33 TEST_F / 33 | 199 / 199 (EQ 151, FALSE 14, NE 1, TRUE 33) | 0 / 0 |
| clients-test.cc / clients_test.rs | 3 TEST / 3 | 1 / 1 (EQ 1) | 0 / 0 |
| json-test.cc / json_test.rs | 7 TEST_P + 1 INSTANTIATE / 7 + 1 | 61 / 61 (EQ 22, FALSE 4, TRUE 2, ASSERT_NE 14 = `ASSERT_TRUE!(p.is_some())`, ASSERT_TRUE 19; GTEST_SKIP 1 / 1) | 0 / 0 |
| magnet-metainfo-test.cc / magnet_metainfo_test.rs | 3 TEST_F / 3 | 17 / 17 (EQ 14, FALSE 1, TRUE 2) | 0 / 0 |
| web-utils-test.cc / web_utils_test.rs | 5 TEST_F / 5 | 110 / 110 (EQ 79, FALSE 13, NE 7, TRUE 11) | 0 / 0 |
| remove-test.cc / remove_test.rs | 6 TEST_F / 6 | 24 / 24 (EQ 23, GT 1) | 0 / 0 |
| torrent-files-test.cc / torrent_files_test.rs | 8 TEST_F / 8 | 34 / 34 (EQ 19, TRUE 11, FALSE 4) | 4 `assert(` / 4 `debug_assert!` |

Counts were taken on non-`//|` lines for Rust and on the `.cc` for upstream, with `//` comments stripped.

## Literal check (every string literal, byte-compared in file order)

Each file's literals were extracted from both sides (C escapes and raw strings decoded, `//|` lines and `#include` lines excluded, adjacent literals merged) and compared as ordered byte lists.
- web_utils_test.rs: 121 / 121 literals, identical. The three `http://` literals (`:289`, `:309`, `:329`) now match upstream `web-utils-test.cc:144, 153, 162`.
- clients, json, magnet, remove, torrent_files: identical.
- announce_list_test.rs: identical except the expected differences: `{:s}\n` to `{}\n` (libraries.md spec map) and the asset path via `format!` (§9.6).

## unsafe / SAFETY

Each `unsafe` (non-`//|` line) was checked for a `// SAFETY:` line directly above it.
- web 54/54, json 2/2, magnet 1/1, clients 1/1, remove 2/2, torrent_files 1/1: all covered.
- announce_list_test.rs: 26 `unsafe` lines, 18 covered, **8 not covered** (finding 1). R10 reported "all 18" and did not count the other eight.

## Findings

1. `crates/libtransmission/src/tests/announce_list_test.rs:72, :74, :120, :122, :124, :132, :134, :136` — §7 (every `unsafe` preceded by one `// SAFETY:` line) — `EXPECT_EQ!(sv!(...), unsafe { &*…announce_parsed.host / .authority })`: the line above each is the `//|` line, with no SAFETY line. Add `// SAFETY: …` (why, one sentence) between the `//|` line and the Rust line. — rule-violation
2. `crates/libtransmission/src/tests/remove_test.rs:353` — §8 (non-rule change needs a DEV entry and `// [deviation: id]`) and R4.21 (rule-mandated glue) — `tr_pathbuf::new__2((&(parent as *const u8), …))`: the `tr_strbuf` tuple argument has no glue for `*const c_char`, so the C string is cast to `*const u8`. No DEV entry, no tag. The same pattern is in `copy_test.rs:50, :63`, `test_fixtures.rs:832` and `strbuf_test.rs:82` (outside this file set). Fix: add the `*const c_char` glue in `tr_strbuf.rs` and drop the casts, or record a DEV entry with the tag. The RFC deferral ("belongs in glue, outside this pass's file list") is not accepted: the glue is rule-mandated. — rule-violation
3. `crates/libtransmission/src/tests/json_test.rs:58, :88` — §1.1 / RULEBOOK audience note (an uncovered construct is tagged `[gap: …]`) — the dropped base-class calls `::testing::TestWithParam<char const*>::SetUp/TearDown` are tagged `[no-equivalent: gtest base … is empty]`. The not-applied reason ("no rule covers it") is itself the case for `[gap: …]`. Behaviour is unchanged (gtest's `Test::SetUp` is empty). — cosmetic
4. `crates/libtransmission/src/tests/json_test.rs:101` — R4.15 (`std::locale` → `shim::locale`) — `Option<std_locale>`. The shim re-exports `std_locale` (`shim/mod.rs:42`), and `utils.rs` uses the same name, so the crate is consistent. The rule row names the module path. Accepted as an open naming question for the orchestrator (RB-2). — cosmetic

## Review-fix record: judgement per finding

Verified fixed at HEAD:
- R10 A-2 `announce_list_test.rs:743`: `.iter().eq(…iter())` (1.3 item 7). Fixed.
- R10 A-3: `CORRECTION announce_list_test.001` (DEVIATIONS.md:323), upstream line 444. Fixed.
- R10 C-1: `clients.rs:1170` takes `*mut c_char`; the call sites use `buf.as_mut_ptr() as *mut c_char` (pointer cast, R4.13). Consistent. Fixed.
- R10 C-2: `clients_test.rs:13–14`: `<cstddef>` is tagged `C/C++ standard library`; `<string_view>` (`:15–16`) is tagged `C++ standard library`. Fixed.
- R11 J-1: `json_test.rs:293, 320, 346` `parse__2(&json)`. Correct: upstream `variant.h:526–531` and `OVERLOADS.tsv` (`parse 2 = parse(CharSpan const&)`), with `variant.rs:1236` the template. Fixed.
- R11 J-5: `json_test.rs` `buf.resize(…, Default::default())` (1.3 strings row). Fixed.
- R11 M-1 (`magnet_metainfo_test.rs:48, 58, 71, 80`) and W-5 (`web_utils_test.rs:194, 219`): one literal per site (1.3 item 9). Fixed.
- R11 W-1..3 (`http://`): fixed (literal check). Fixed.
- R11 W-4: `unsafe` removed from 14 `keyvals[it]` sites in `web_utils_test.rs` (`query_entries` returns `&[u8]`). Fixed.
- R12 remove 361 / 622: no gap tags; C++ resolution verified against `file.h:173, 203–208, 257–262, 276–281`: `char const*` first argument removes the `decltype(&T::c_str)` template, so the non-template is chosen. Fixed.
- R12 remove 397: `test_fixtures.rs:88` is `pub fn depthFirstWalk`. Fixed.
- R12 torrent_files 181, 194, 211, 224: direct `EXPECT_EQ!`; `impl PartialEq for tr_strbuf<u8, N>` at `tr_strbuf.rs:730` (R4.21 glue). Fixed, no DEV needed.
- R12 torrent_files:2: `use std::ffi::c_void;`, `c_char` no longer used. Fixed.
- Item 18 in `torrent_metainfo.rs`: conforms (see above).

Not applied, judged:
- R10 A-1 (`auto constexpr` local as `let`): accept. R4.20 maps a local `constexpr` to "const item or `let`". RB-1 (rule wording) stays open for the orchestrator.
- R10 C-3, R11 J-4, R11 W-6 (`b"…"` for `"…"sv` with bytes ≥ 0x80): accept. 1.3 item 9 and R4.15 name this form.
- R11 J-2: reject the reason, see finding 3 (cosmetic).
- R11 J-3: accept as an open question, see finding 4 (cosmetic).
- R12 remove 353: reject the reason, see finding 2 (rule-violation).

## Rulebook problems (for the orchestrator; not findings against the files)

- RB-1 (R4.10 vs R4.20): the `auto constexpr` choice between `const` and `let` is open (R10).
- RB-2 (R4.15): the `locale` row (`shim::locale`) vs the shim's `std_locale` (R11 J-3, finding 4).
- RB-3: no rule row for a `tr_strbuf` argument with a C string pointer (`*const c_char`). That is why the cast in finding 2 appeared. Add a row or glue note to R4.21 / R4.6.

## Commit

`docs/phase2/w2-reviews/VR3.md` only.
