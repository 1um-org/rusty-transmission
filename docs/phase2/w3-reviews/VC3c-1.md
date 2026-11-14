# VC3c-1: verification of RF3c-1 (7c5b4aa) and sub-wave 3c evidence

Reviewer: VC3c-1 (role R). Scope: `crates/libtransmission/src/bandwidth.rs`, `peer_common.rs`, `peer_socket.rs` (tree at 2eba781; HEAD 04f84e1 changes only `handover/`). Read-only except this report and the logs. Upstream: `upstream/libtransmission/bandwidth.{h,cc}`, `peer-common.h`, `peer-socket.{h,cc}`.

## Part 1: verdicts

| file | verdict | residual |
|---|---|---|
| `crates/libtransmission/src/bandwidth.rs` | **sign-off** | 1 minor (below) |
| `crates/libtransmission/src/peer_common.rs` | **sign-off** | 1 minor |
| `crates/libtransmission/src/peer_socket.rs` | **sign-off** | 1 minor |

No blocking, major or wrong-behaviour residual.

### Findings resolved (checked in code)

- R01 F1 (process-wide `shim::Global` for `thread_local` urbg): resolved. `bandwidth.rs:848-855` uses `thread_local!` with `RefCell` and `URBG.with`, DEV bandwidth.003, rulebook 1.4 item 2. Per-thread semantics match upstream; no reentrant borrow.
- R01 F2 (`&mut` from `&self` through `*const`/`*mut` for `band_`): resolved. `bandwidth.rs:502-503` is `RefCell<[tr_bandwidth__Band; 2]>`; const getters use `borrow_mut()`/`borrow()` (`:237`, `:252`, `:289`, `:345`, `:379`), `&mut` methods use `get_mut()` (`:268`, `:325`, `:362`). No `as *mut` cast remains. DEV bandwidth.002 anchors on all 14 sites.
- R01 F3 (`std::find` gap tags): resolved. Both tags gone; `position`/`contains` forms at `:703`, `:767`.
- R01 F4 (fmt use sites without DEV): resolved. DEV bandwidth.004 (`:843-845`) and .005 (`:874-876`), rulebook item 13.
- R01 F5 (two suspected UBs): resolved. `UB-bandwidth-001` (`:586-588`, wrapping cutoff, behaviour kept) and `UB-bandwidth-002` (`:760-761`) exist in UPSTREAM_BUGS.md with anchors directly above the code.
- R01 F6 (`use crate::peer_io::*` position): resolved (`:40-41`, below the forward-declaration tag).
- R01 F7, F8, F9 (not applied): reasons sound. `let this` immutable would give `unused_mut` under `-D warnings` (the constructor does not mutate it); `fmt` uses resolve via `bformat!`/`shim::B`; `Vec::swap` is the faithful form for two indices of one Vec.
- R01 F10: already conforming. The alias tags at `:913`, `:915` name the split borrow.
- R03 peer_common findings: resolved. Ctor tag `:447` is `[no-equivalent: member; definition in peer-mgr.cc]` (item 8). Pure virtual tags `:452`, `:486-504` use the rulebook form (item 7, format-files.md:120); trait-member tag `:499`. `BlockEvent` is `fn`, not `pub fn` (`:63`). `use std::ffi::c_void;` moved below the `transmission` include (`:29`).
- R13 peer_socket findings: resolved. `use libc;` at `:260` after the `<cerrno>` tag (finding 4). Union gap tag removed; `pub union tr_peer_socket__handle` with field `handle` (`:202`, item 32). The two trace-argument `unsafe` blocks hoisted to `let tcp`/`let utp` with SAFETY directly above (`:328-329`, `:354-355`). DEV peer_socket.002 line 352 is the `//|` fmt line, as the RF3c-1 note says. Findings 5 (u8 arithmetic, item 14) and the deliberate non-application are consistent with rulebook 1.4 item 14.

### BFC changes in these files

- All BFC edits (`git show 9ca4898`, 85 diff lines) are minimal and anchored: DEV bandwidth.001, peer_common.001, peer_socket.003 (tags present). No upstream `//|` line added, removed or changed.
- `//|` integrity: 0 removed and 0 added `//|` lines in `git diff 8e02853 HEAD` (translation to HEAD) for the three files, and in each of the 9ca4898, 7c5b4aa and 2eba781 diffs.

### Global checks on the three files

- Every `unsafe` has a `// SAFETY:` line directly above (or above its deviation tag, per item 36), except the one below. Checked with a script over all lines containing `unsafe`.
- DEV ids used: bandwidth.001-005, peer_common.001, peer_socket.001-003. All defined once in DEVIATIONS.md. UB ids used: UB-bandwidth-001, UB-bandwidth-002, defined once in UPSTREAM_BUGS.md.
- Gap tags in the three files: bandwidth.rs 1 (`[gap: stl shuffle]`, `:854`), peer_common.rs 0, peer_socket.rs 0.

### Residuals

| # | location | rule | what | severity |
|---|---|---|---|---|
| 1 | `crates/libtransmission/src/peer_socket.rs:434-436` | §7 / item 36 / D-068(a) | Order is SAFETY (`:434`), then deviation tag (`:435`), then the `unsafe` line (`:436`). Item 36 requires tag, then SAFETY, then code, so SAFETY must sit directly above the `unsafe` line. Fix: move the `[deviation: peer_socket.003]` line above the SAFETY line. | minor |
| 2 | `crates/libtransmission/src/bandwidth.rs:957` | §8 / item 36 (BFC-added) | `// [deviation: bandwidth.001]` is trailing on the `if __c <= 3 { ... }` line, not directly above the code it marks (`TR_ASSERT_MSG!` at `:958`). DEV bandwidth.001 cites line 948 (the upstream `//|` lines), which does not match the tag line 957. Fix: put the tag on its own line above `TR_ASSERT_MSG!`, and update the DEV line. | minor |
| 3 | `crates/libtransmission/src/peer_common.rs:616` | item 8 / RULEBOOK.md:272 ("no `pub use`") | `pub use crate::peer_mgr::tr_swarmGetStats;` re-exports a header free function whose definition is in `peer-mgr.cc`. The rule form is the `impl` in the defining module plus a `[no-equivalent: ...]` tag, with no `pub use`. Pre-existing from T06 (8e02853), not flagged by R03. Compiles; no behaviour effect. | minor |

## Part 2: evidence (sub-wave 3c)

All cargo runs under the cargo lock (`scratchpad/cargo.lock`, D-064), foreground.

- `scripts/ci.sh` → `ci-logs/ci-run-p2w3-3c.log`. Final line: `CI PASSED` (exit 0).
- `scripts/dev.sh cargo test --workspace -- --test-threads=1` → `ci-logs/cargo-test-p2w3-3c.log`. 47 test binaries: **451 passed, 0 failed, 9 ignored**. Same as 3b (451/0/9).
- pass-compare (`tools/pass-compare/pass_compare.py`, the same 31 upstream files as BFC, file list from `ci-logs/pass-compare-p2w3-BFC.txt`) → `ci-logs/pass-compare-p2w3-3c.txt`: **274 expected, 274 passed, 0 failed, 0 missing**, 7 extra (timer-test 4, ip-cache-test 1, watchdir-test 2). Exit 0.
- `scripts/count-stubs.sh` → `ci-logs/count-stubs-p2w3-3c.txt`: 8 stub files, **254 forward-stub items** (3a: 218; grew with the LC stubs of BFC).
- `scripts/count-unsafe.sh` → `ci-logs/count-unsafe-p2w3-3c.txt`: **total unsafe 1444, SAFETY 1435, MISSING 0**, exit 0.
- Gap tags: **166** `[gap:` tags in `crates/*/src` (stubs and shim included).
- DEV entries: **444** (`^DEV ` in DEVIATIONS.md); UB entries: **52** (`^## UB-` in UPSTREAM_BUGS.md). Source anchors: 546 `deviation:` and 60 `upstream-bug:` tags in `crates/*/src`.
- Duplicate ids: none (DEV and UB).
- `unimplemented!`/`todo!` outside `src/stubs/`: none.

### Why total unsafe (1444) exceeds SAFETY (1435) while MISSING is 0

From `scripts/count-unsafe.sh`:

- `unsafe` is counted per token in comment- and string-stripped code. `SAFETY` is counted per line matching `^\s*//\s*SAFETY:`, wherever it sits.
- MISSING checks coverage, not a 1:1 count. For each `unsafe` token it walks up from the line above, skipping `#[` attribute lines and `//` comment lines, and accepts the first SAFETY line it reaches. One SAFETY note therefore covers every `unsafe` token on the line directly below it. The line can hold several `unsafe` blocks. Checked with a per-site script: e.g. `file_posix.rs:335` (`if unsafe {..} != -1 && unsafe {..} != -1`), `web.rs:1534`, `web.rs:1629`, `net.rs:2482`, `utils.rs:867` (3 sites), `test_fixtures.rs:822` (3 sites). Those explain the excess unsafe.
- The reverse (SAFETY > unsafe) occurs where a note sits above a safe setup line whose `unsafe` use is a few lines later, for example `inout.rs:381`, `ip_cache.rs:508`, `lru_cache.rs:123`, `verify.rs:564`, `tests/web_test.rs:77`. These are counted as SAFETY and do not fail the check. Not stale, but not 1:1.

Both directions are consistent with MISSING 0: each `unsafe` token has a SAFETY note directly above its line, and the counts are not required to match.

## Notes for the coordinator

- The three reviewed files are clean apart from the three minor residuals. None blocks sub-wave 3c.
- Residual 1 and 2 are small tag-order fixes and can go with the next own-file pass.
