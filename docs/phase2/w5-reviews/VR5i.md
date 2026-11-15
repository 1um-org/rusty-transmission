# VR5i: verification of RF5i-1 (5e27166) against D-130, with evidence

Role verifier (R). Base for the diff: 8ad7f5c (the commit before RF5i-1). The commit touches rpc_test.rs, session_test.rs, RF5i-1-applied.md and ci-logs only; DEVIATIONS.md and serializer_tests.rs are unchanged in it. Evidence under the D-064 lock (scratchpad/cargo.lock), foreground, released after each container run; test commands under `timeout 1500` in the container. Files edited: this report and ci-logs/*-p2w5-5i-final.log only. No sub-agent. Line numbers are in the 5e27166 tree.

## Verdicts

| Item | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| D-130(a) non-const `get_if` sites (rpc_test.rs 117, 180, 250, 332, 427, 495, 804, 868, 980, 1203, 1432, 1450, 1506, 1524; session_test.rs 579, 617, 670) | SIGN-OFF | 0 | 0 | 0 |
| D-130(a) const `get_if__2` sites kept (rpc_test.rs 573, 675, 990, 1009, 1028, 1057, 1096, 1127; serializer_tests.rs 103, 309, 339, 389, 396, 407) | SIGN-OFF | 0 | 0 | 0 |
| D-130(a) consequence: `unwrap()` after ASSERT_TRUE!(is_some), `response_map.` receivers | SIGN-OFF | 0 | 0 | 0 |
| D-130(b) RPC_NON_EXISTENT_PATH: folded literal with 4 `[deviation: test]` tags (1656, 1675, 1707, 1725) | SIGN-OFF | 0 | 0 | 0 |
| D-130(c) four SAFETY notes (975, 1198, 1427, 1501) state the synchronous-callback reason | SIGN-OFF | 0 | 0 | 0 |
| D-130(c) F3 `let x = x.unwrap();` accepted as is | SIGN-OFF | 0 | 0 | 0 |
| D-130(d)1 BF5i `use` lines after their include lines (session_test.rs 37, 44, 47, 58) | SIGN-OFF | 0 | 0 | 0 |
| D-130(d)2 redundant `use crate::shim;` removed (session_test.rs 1-2) | SIGN-OFF | 0 | 0 | 0 |
| D-130(d)3 `torrent_dir` hoist removed, `unsafe` inside the `if` condition (session_test.rs 706-709) | SIGN-OFF | 0 | 0 | 0 |
| D-130(d)4 nine TEST_F bodies re-indented (whitespace-only) | SIGN-OFF | 0 | 0 | 0 |
| D-130(d)5 session_test.050 locator update in place (DEVIATIONS.md:1190, BF5i 56b63c0), CORRECTION row kept (:1191) | SIGN-OFF | 0 | 0 | 0 |
| D-130 C1 `// [gap: ...]` on `current_time_mock` (session_test.rs:432) | SIGN-OFF | 0 | 0 | 0 |
| `//|` and `//@` stream unchanged (both files) | SIGN-OFF | 0 | 0 | 0 |
| No assertion changed, weakened, removed or reordered | SIGN-OFF | 0 | 0 | 0 |
| DEVIATIONS.md unchanged by 5e27166 | SIGN-OFF | 0 | 0 | 0 |

Verdict for RF5i-1: **SIGN-OFF**, 0 wrong-behaviour, 0 rule-violation, 0 cosmetic. Five open items below; none blocks sub-wave 5i.

## Item 1: per-item checks

**(a) every `get_if` site (rpc_test.rs, session_test.rs, serializer_tests.rs).** Every `get_if`/`get_if__2` site in the three files was matched to its C++ receiver (OVERLOADS.tsv:284-285: `get_if()` ordinal 1 = non-const, `get_if() const` ordinal 2; variant.rs:665 `&mut self`, variant.rs:729 `&self`).

- Non-const receivers, `get_if` (correct after RF5i-1):
  - rpc_test.rs:117, 180, 250, 332, 427, 495, 804, 868: `response` is `auto response = tr_variant{}` (upstream rpc-test.cc 59, 92, 128, 171, 219, 254, 421, 454; 634, 801 for 804/868). Changed from `get_if__2` by RF5i-1.
  - rpc_test.rs:980: `response_vec_ptr` from `auto response` (upstream 515, 521). Changed by RF5i-1 (outside the R5i-1 range).
  - rpc_test.rs:1203 (upstream 640), 1432 (766): `auto* response_map` on non-const `response`.
  - rpc_test.rs:1450, 1524: `(*torrents)[0]` where `torrents` is non-const (upstream 775, 816; sources at 771 and 812 are non-const `find_if` results).
  - rpc_test.rs:1506 (upstream 807), session_test.rs:579, 617, 670 (upstream 291, 314, 343): `auto settings` (non-const) for the session settings. `auto*` alone would not prove constness in C++ (a const pointer also deduces), so the receiver declarations were checked.
- Const receivers, `get_if__2` (correct, kept):
  - rpc_test.rs:573, 675: `auto const response = future.get()` (upstream 300, 353).
  - rpc_test.rs:990, 1009, 1028, 1057, 1096, 1127: `response_vec[k]` where `auto const& response_vec = *response_vec_ptr` (upstream 523, 527-598).
  - serializer_tests.rs:103 (upstream 46: `tr_variant const& src`), 309 (162), 339 (179), 389 (208: `auto const var`), 396 (212) and 407 (218: `(*outer)[k]` through `auto const* const outer`). serializer_tests.rs is unchanged by 5e27166 (`git diff --stat` empty). R5i-1 C1 is closed: every serializer receiver is const.
- No site needed a `[deviation: test]` tag for a borrow conflict: all 17 non-const sites (14 in rpc_test.rs, 3 in session_test.rs) compile with `get_if`.
- `unwrap()` consequence: `Option<&mut _>` is not Copy, so `let response_map = response_map.unwrap();` follows each ASSERT_TRUE!(is_some) (rpc_test.rs 118, 181, 251, 333, 428, 496, 805, 869; the batch block keeps its own unwraps). Compile is clean (build rc=0).

**(b) RPC_NON_EXISTENT_PATH.** rpc_test.rs:1644 is `pub const RPC_NON_EXISTENT_PATH: &[u8]`, not a `macro_rules!`, so the second branch of D-130(b) applies: the folded literal is kept with `// [deviation: test]` tags. Upstream rpc-test.cc has 4 uses (890, 898, 914, 922) and the 4 tags sit above the 4 consts (rpc_test.rs:1656 above 1657, 1675 above 1676, 1707 above 1708, 1725 above 1726). The folded value `/this/path/does/not/exist` is at rpc_test.rs:1662, 1680, 1710, 1728 (the Linux branch of the upstream `#define` at 882). The earlier plain `//` comments are replaced, so no tag is lost.

**(c) SAFETY notes.** The four named notes are rpc_test.rs:975, 1198, 1427, 1501 and each now states: `tr_rpc_request_exec` calls the callback synchronously, so the write through `response__p` finishes before `response` is read again. I checked the claim in rpcimpl.rs: `tr_rpc_request_exec` (5294) calls `tr_rpc_request_exec_impl` or `tr_rpc_request_exec_batch` inline (5300-5330); the callbacks run inline at 5066, 5086 and 5112; the idle path completes through `tr_rpc_idle_done` (443), which invokes the callback in the same call. The claim is true for this code. F3 (`let x = x.unwrap();` after `ASSERT_TRUE!(x.is_some())`) is accepted as the R4.10 consequence, as D-130 says.

Open (not a D-130 finding): ten SAFETY notes in rpc_test.rs outside the four named sites still read `response outlives every call of the closure, as in upstream` (rpc_test.rs 87, 112, 175, 245, 327, 422, 490, 717, 799, 863). They are unchanged, which D-130(c) allows, but they state the upstream reason rather than the Rust-side reason. See open item 1.

**(d) session_test.rs (R5i-3 F1-F5, C1).**

1. `use` placement (§1.3, R4.26, D-044): `use crate::error::tr_error;` at session_test.rs:37 after `//| #include <libtransmission/file.h>` (35-36); `use crate::config_dir_lock::tr_config_dir_lock__Status;` at :44 after session.h (42-43); `use crate::tr_strbuf::tr_pathbuf;` at :47 after utils.h (45-46); `use crate::shim::strings::{B, c_str, cstr_to_sv};` at :58 after test-fixtures.h (55-57). The `//@` marker is line 2. Compile clean.
2. `use crate::shim;` removed: session_test.rs line 2 is now the `//@` marker, and only `use crate::*;` (line 1) remains. Compile clean.
3. `torrent_dir` hoist removed: the `if` at session_test.rs:707 and :709 holds `unsafe { (*this.session_).torrentDir() }` in its condition; SAFETY notes at :706 (above the `if`) and :708 (above the `||` line). Count of unsafe lines in the file moved 62 to 63; `count-unsafe` reports 63 unsafe / 63 SAFETY.
4. Indentation: `git diff -w 8ad7f5c 5e27166` shows only the hunks in 1-3 and the gap tag, so the nine TEST_F bodies changed by whitespace only. No raw string literal exists in session_test.rs (`grep -c 'r#"'` = 0). The normalized assertion lines are identical (see Item 1, Other checks).
5. session_test.050: DEVIATIONS.md:1190 locator 140 to 711 is the in-place update made by BF5i (56b63c0), not by 5e27166. The tag is at session_test.rs:711; devcheck reports the row as matched. CORRECTION row at :1191 stays (append-only). Accepted per D-130(d)5.
- C1 gap tag: session_test.rs:432 `// [gap: anonymous namespace nested in a named namespace; ...]` directly above `pub mod current_time_mock {` (433), as D-130 requires.

**Other checks.**
- `//|`/`//@` stream: the marker lines (`grep -E '^\s*//[|@]'`) hash identically before and after: rpc_test.rs 942 lines (md5 539cebc2...), session_test.rs 485 lines (md5 1b561e22...).
- Assertions: EXPECT/ASSERT line counts are 162 (rpc_test.rs) and 98 (session_test.rs) before and after. With receiver-only normalization (`response_map.unwrap().` to `response_map.`, `get_if__2` to `get_if`) and all whitespace removed (POSIX `tr -d ' \t'`), the sorted assertion lines hash identically (rpc_test.rs d5c7ab47..., session_test.rs 47c40b50... in both trees). No assertion was changed, weakened, removed or reordered.
- DEVIATIONS.md: `git diff --stat 8ad7f5c 5e27166 -- DEVIATIONS.md` empty. serializer_tests.rs: empty.

## Item 2: evidence

All logs are in ci-logs/ with the `-p2w5-5i-final` suffix.

| Step | Command | Result | Log |
|---|---|---|---|
| fmt | `scripts/dev.sh timeout 1500 cargo fmt --all --check` | rc=0 | fmt-p2w5-5i-final.log |
| build | `scripts/dev.sh timeout 1500 cargo build --workspace --all-targets` | rc=0, Finished | build-p2w5-5i-final.log |
| clippy | `scripts/dev.sh timeout 1500 cargo clippy --workspace --all-targets -- -D warnings` | rc=0, Finished | clippy-p2w5-5i-final.log |
| cargo test | `scripts/dev.sh timeout 1500 cargo test --workspace` | rc=0; **667 passed / 0 failed / 11 ignored** | cargo-test-p2w5-5i-final.log |
| line-check | `target/host/debug/line-check --upstream upstream` over the 144 translated .rs files (grep rule of ci-inner.sh [e]) | 144 OK, 0 non-OK; self-test good.rs rc 0, altered.rs rc 1 | line-check-p2w5-5i-final.log |
| pass-compare | `tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w5-5i-final.log --upstream upstream` over 47 translated test .cc | **TOTAL 491 expected / 490 passed / 0 failed / 1 missing / 9 extra**; rc=1 only from the missing case below | pass-compare-p2w5-5i-final.log |
| count-unsafe | `scripts/count-unsafe.sh .` | **MISSING 0**; unsafe 3725 / SAFETY 3718 | count-unsafe-p2w5-5i-final.log |
| count-stubs | `scripts/count-stubs.sh .` | 0 stub files, 0 forward-stub items | count-stubs-p2w5-5i-final.log |
| devcheck | `python3 -I .../scratchpad/tools/devcheck.py . rpc_test session_test rpcimpl rpc_server session` | checked 120, bad 1 = `session_id.005` (withdrawn row, expected) | devcheck-p2w5-5i-final.log |

Notes on the evidence:
- cargo test: the sum of the `test result` lines is 667. One binary's result line (tr-libdeflate-sys, 1 passed) is split by interleaved output, so a naive awk sum reads 666; the line continues on the next line.
- pass-compare: the missing case is `TorrentsPieceSpanTest_exposesFilePieceSpan` (torrents-test.cc, D-110). The 47 files are the 46 test .cc named by `//@ upstream:` markers in .rs files plus torrents-test.cc, whose marker is in `crates/libtransmission/parts/torrents_test.cc.01.rs.part`. Per file of note: rpc-test.cc 18/18 (2 extra), session-test.cc 12/12, serializer-tests.cc 15/15, file-test.cc 19/19.
- unsafe: per file rpc_test.rs 17/17, session_test.rs 63/63, rpcimpl.rs 117 unsafe / 118 SAFETY. The 7-line surplus of unsafe over SAFETY is the same offset as in 5h (3645/3638) and is not a MISSING line.
- line-check (CI [e]) checks `.rs` only, so the torrents_test part file is not in that set.
- The host has no `timeout` binary; only the container commands use it. Host-side line-check, count and devcheck commands run without it.

## Open items

1. **Ten generic SAFETY notes in rpc_test.rs** (87, 112, 175, 245, 327, 422, 490, 717, 799, 863) still read `response outlives every call of the closure, as in upstream`. D-130(c) names only the four sites; these notes are true but state the upstream reason. For COORD: decide whether D-130(c) extends to them (RF5i-1 C-c). Non-blocking.
2. **devcheck form and serializer.001.** The `WITHDRAWN id | text` form is not parsed by devcheck.py (RF5i-1 C-a). RF5i-1 reported `MISMATCH serializer.001 serializer.rs 383`, which this run does not cover (serializer.rs is outside the argument set). Still open: checker or row-form decision. Not re-run here.
3. **RPC fold tags have no DEV row** (rpc_test.rs 1656, 1675, 1707, 1725). Accepted per D-130(b) (test-tag form, as announcer_udp_test.rs:371). RULEBOOK 1.5 candidate (R4.22 const form) remains open.
4. **torrents-test.cc is outside CI's line-check set** (part file, `.rs` only). Its reassembly and line-check are COORD items (D-051). Not a 5i finding.
5. **Trailer.** Commit trailer is `Co-Authored-By: Claude <noreply@anthropic.com>` per the brief and D-096 (as R5i-1 C3, R5i-2 C3, R5i-3 C2). The session attribution reminder asks for a different model line; the brief governs. COORD to confirm.

## Summary

RF5i-1 applies D-130 (a)-(d) item by item: every `get_if` receiver matches its C++ constness (17 non-const sites: 8 changed plus 1 in rpc_test.rs:980 changed, the rest already `get_if`; 14 const sites kept: 8 in rpc_test.rs, 6 in serializer_tests.rs), the RPC fold has its 4 `[deviation: test]` tags matching upstream's 4 uses, the four SAFETY notes state a true reason (checked against rpcimpl.rs), the session_test.rs items 1-4 and the C1 gap tag are in place, and the `//|`/`//@` streams and all assertion lines are unchanged. DEVIATIONS.md and serializer_tests.rs are unchanged by the commit. Evidence: fmt, build and clippy clean; cargo test 667/0/11; line-check 144 OK; pass-compare 490/491 (1 missing per D-110); unsafe MISSING 0 (3725 unsafe / 3718 SAFETY); stubs 0/0; devcheck 1 expected withdrawn-row mismatch.
