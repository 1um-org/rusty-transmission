# P2W2 build-fix layer LB (BFB)

Worker BFB (role B, build-fix). Layer LB per D-053: modules `announce_list`, `magnet_metainfo`, `torrent_metainfo`, `makemeta`, `api_compat`; tests `announce_list_test`, `magnet_metainfo_test`, `torrent_files_test`. `tests/api_compat_test` is not present (W5, D-052). The LB exclusions are gone: `lib.rs` and `tests/mod.rs` are regenerated with no `GEN_MODS_EXCLUDE` (`gen_mods.py --check` passes).

## Result

- `scripts/ci.sh > ci-logs/ci-run-p2w2-LB.log`: CI PASSED (fmt, build, clippy `-D warnings`, workspace tests, line-check of 74 translated files; the `altered.rs` self-test error line in the log is the expected negative case).
- `cargo test --workspace`: `ci-logs/cargo-test-p2w2-LB.log`, every binary `ok`. `cargo test -p libtransmission` lib: 333 passed, 0 failed, 5 ignored (the 5 are upstream `DISABLED_` cases, D-038).
- `ci-logs/pass-compare-p2w2-LB.txt`: 225 expected, 225 passed, 0 failed, 0 missing, 4 extra (the same 4 extra `timer-test` names as in the W1 final report, `DISABLED_` cases).

### Per suite (pass-compare)

| Suite (upstream file) | expected | passed | failed | missing |
|---|---|---|---|---|
| announce-list-test.cc (AnnounceListTest) | 33 | 33 | 0 | 0 |
| magnet-metainfo-test.cc | 3 | 3 | 0 | 0 |
| torrent-files-test.cc | 8 | 8 | 0 | 0 |
| **LB total** | **44** | **44** | **0** | **0** |
| LA (clients 3, json 28, remove 6, web-utils 5) | 42 | 42 | 0 | 0 |
| W1 and phase 1 files (16 files, as in `pass-compare-p2w1-final.txt`) | 139 | 139 | 0 | 0 |
| **Total** | **225** | **225** | **0** | **0** |

## Build-fix steps

1. `git status --short` at the start: `M docs/phase2-effort.csv` and `M handover/phase-2-wave-2-wip.md`. Not mine, not code, not built on. Both are gone from the dirty list later (another actor committed them in `d519c44` "P2W2 WIP update"). I did not touch them. The tree was otherwise clean.
2. Deleted `crates/libtransmission/src/stubs/torrent_metainfo.rs` and `stubs/api_compat.rs` (superseded). Regenerated `lib.rs` and `tests/mod.rs` with `tools/gen-mods/gen_mods.py`, no exclusions. The real `torrent_metainfo`, `api_compat`, `announce_list`, `magnet_metainfo`, `makemeta` modules and the three LB tests are now in the build. `file_piece_map.rs` and `transmission.rs` needed no change: the real `tr_torrent_metainfo` signatures already match their callers. `variant.rs:1384` (`use crate::api_compat::*;`) also compiles unchanged.
3. Built in the dev container with `scripts/dev.sh cargo check` / `cargo test`, one build at a time, `CARGO_BUILD_JOBS=4`.

## Stubs

Added:
- NEW `stubs/rpcimpl.rs` (wave 5, D-022/D-030): `pub const Version: &[u8]` and `pub mod Error { pub struct Code(pub i16); ... enumerator consts ...; pub fn to_string(code: Code) -> &'static [u8] }`. The `JsonRpc` namespace is flattened per RULEBOOK 1.3 item 11 (§2.3), with the enum as a newtype per R4.23. Only `to_string` is `unimplemented!`; it is reached only by the W5 `api_compat_test`, which is not scheduled.
- EXTENDED `stubs/session.rs`: `pub const TR_NAME: &[u8] = b"Transmission";` (`session.h:12`, RULEBOOK 1.3 item 15). Named by `makemeta.rs` (`created_by`). Not a function item.

Removed: `stubs/torrent_metainfo.rs` (5 items), `stubs/api_compat.rs` (0 items).

`scripts/count-stubs.sh`: 8 stub files, 217 forward-stub items (`session.rs` 125, `torrent.rs` 67, `torrent_ctor.rs` 21, `torrent_magnet.rs` 2, `peer_socket.rs` 1, `rpcimpl.rs` 1, `open_files.rs` 0, `peer_io.rs` 0). Before this layer: 9 files, 223 items in `ci-logs/count-stubs-p2w1.txt`.

## Failures and classification

Build (lib, first `cargo check`, 5 errors; then 3 more in the test build of the same change):

| # | Where | Error | Class | Fix |
|---|---|---|---|---|
| B1 | `api_compat.rs:71` | unresolved `crate::rpcimpl` | forward stub (D-022) | `stubs/rpcimpl.rs` (above). |
| B2 | `api_compat.rs` (22 Rust lines) | `JsonRpc::Error::…` / `JsonRpc::Version` unresolved | code translation under RULEBOOK 1.2 naming | RULEBOOK 1.3 item 11: `JsonRpc::` dropped on Rust lines (`//\|` lines untouched). Rule-mandated, not a deviation. |
| B3 | `api_compat.rs:1539`, `:1564` | `torrents` / `row` not declared `mut` for `as_mut()` (E0596) | compile | `let mut`; `api_compat.004`. |
| B4 | `makemeta.rs:727`, `:934`, `:1122` | `error: Option<&mut tr_error>` used through `as_deref_mut()` (more than once, or passed on) not declared `mut` (E0596) | compile | `mut error`; `makemeta.002` (blocking_make_checksums), `.004` (benc), `.003` (save). |
| B5 | `magnet_metainfo.rs:261` | `c_void` not found inside `mod bitzi` (E0412). A nested module does not inherit the file's `use` | compile | `use std::ffi::c_void;` inside `mod bitzi`; `magnet_metainfo.003`. |

Tests (`cargo test`, after the lib built):

| # | Suite | Failure | Class | Fix |
|---|---|---|---|---|
| T1 | `announce_list_test.rs` 72, 74, 120–136 (8 sites) | `EXPECT_EQ!` compares `&[u8]` with the raw-pointer fields `announce_parsed.host` / `.authority` (`*const [u8]`); no `PartialEq` (E0277). A literal `b"…"` also appeared at 72 | **test translation error** (TT) | Read the field through `unsafe { &*… }` and compare with `sv!(…)`, the same form `web_utils_test.rs` uses (R4.13, §7). The asserted values are unchanged. Rule-mandated, not a deviation. |
| — | `torrent_files_test.rs` (4 `[gap: tr_strbuf has no PartialEq glue]` tags, BFA) | Not a failure: the tags are resolved now. | — | `EXPECT_EQ!(filename, *found.as_ref().unwrap().filename())` (and `partial_filename`) compares the whole `tr_pathbuf` values, as upstream `EXPECT_EQ(filename, found->filename())` does, through the `PartialEq for tr_strbuf<u8, N>` glue (R4.21, `tr_strbuf.rs`, added in BFA). Tags removed. Rule-mandated. |

No replaced-library difference appeared in LB tests. No test was weakened, skipped or deleted.

## Deviations added (DEVIATIONS.md)

- `api_compat.004`: `compile`, `let mut` on the `torrents` and `row` bindings.
- `makemeta.002`, `makemeta.003`, `makemeta.004`: `compile`, `mut error` parameters of `blocking_make_checksums`, `save`, `benc`.
- `magnet_metainfo.003`: `compile`, `use std::ffi::c_void;` repeated in the nested module `mod bitzi`.

Not deviations (rule-mandated, or the rule's own glue): the `JsonRpc` flattening (B2), `stubs/rpcimpl.rs` and `TR_NAME` (forward stubs, D-022/D-030), the `PartialEq for tr_strbuf<u8, N>` glue (R4.21), the `unsafe { &*… }` reads in `announce_list_test` (T1) and the removal of the resolved gap tags.

## Gap tags left in LB sources

Not resolved here (translation gaps for the review-fix pass, not build errors): `announce_list.rs` 2, `magnet_metainfo.rs` 3, `torrent_metainfo.rs` 4, `makemeta.rs` 4, `api_compat.rs` 9, `torrent_files.rs` 2.

## Rulebook problems

- R4.26 / §2.3 (magnet-metainfo.cc:35): a nested module (the anonymous-namespace `namespace bitzi`) does not inherit its parent's `use` imports; the rule does not say to re-emit them. Seen as `magnet_metainfo.003` and `net.021` (`use super::*;`, BFA). Suggest: the nested module carries the `use` lines it needs.
- R4.13 / §2.2 (recurring): a `&mut` parameter that is used as `Option<&mut T>` through `as_deref_mut()` more than once, or passed on, must be declared `mut`. Seen in `torrent_files.005/.006` (BFA), `makemeta.002/.003/.004` and `api_compat.004`. The rule should state it.
- §9.2 (announce-list-test.cc:71–136): the rule does not say that a `std::string_view` struct field (lowered to `*const [u8]`) is read as `unsafe { &*field }` in an assertion; the TT output compared the raw pointer directly (T1). The web-utils test shows the right form.
- RULEBOOK 1.3 item 11 applies to translated files only after a rewrite: `api_compat.rs` was translated under the 1.2 name form. Build-fix rewrote 22 Rust lines (rule-mandated). The review-fix pass should see this change.
- No rule for the one-liner `{ let x = …; if … {` form that the api_compat translation used; it worked, but it makes the per-line `mut` fixes hard to read.

## Commit

Commit: see the `git log` entry `P2W2 BFB: build-fix layer LB` (hash in the final report).
