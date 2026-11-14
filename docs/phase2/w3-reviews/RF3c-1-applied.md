# RF3c-1 applied: review-fix for bandwidth, peer_common, peer_socket

Scope (own files only): `crates/libtransmission/src/bandwidth.rs`, `peer_common.rs`, `peer_socket.rs`, plus my lines in `DEVIATIONS.md` and `UPSTREAM_BUGS.md`. Findings: R01 (bandwidth), R03 (peer_common part only; verify.rs is another worker's), R13 (peer_socket part only), BFC open items for these files, rulebook 1.4 output-changing items 1, 2, 8, 17, 32, Not-rulebook A, B, G, K and the 1.4 rulings 7, 8, 36 where they apply.

## R01 (bandwidth.rs)

- F1 (`static thread_local urbg` shared as one process-wide `shim::Global`, unsound `&mut`) → applied (rulebook item 2): `thread_local! { static URBG: RefCell<tr_urbg<usize>> }` accessed with `URBG.with(...)`; the gap tag and the unsafe block are gone. DEV bandwidth.003.
- F2 (`&mut` built from `&self` through `*const`/`*mut` for `band_` in `get_raw_speed`/`get_piece_speed`) → applied (item 1): `band_` is `RefCell<[tr_bandwidth__Band; 2]>`; const getters use `borrow_mut()`/`borrow()`, `&mut` methods use `get_mut()`. The two `unsafe` blocks are gone. DEV bandwidth.002 (anchors on every changed site).
- F3 (`std::find` gap tags at the two sites) → applied (strings-containers.md:58, item 17): both tags removed; the `position`/`contains` forms stay. The second site was the `TR_ASSERT` at the `set_parent` debug check.
- F4 (`fmt::format` → `bformat!` use sites without DEV entry) → applied (item 13, §5): DEV bandwidth.004 (round-robin trace) and bandwidth.005 (per-peer trace), anchors above each `tr_logAddTrace!` line.
- F5 (two unlogged suspected upstream bugs) → applied (K): `UB-bandwidth-001` (cutoff wrap, bandwidth.cc:40) and `UB-bandwidth-002` (parent cycle check depth, bandwidth.cc:134), anchors `// [upstream-bug: ...]` above the code.
- F6 (`use crate::peer_io::*;` between two includes) → applied: moved below the `class tr_peerIo;` forward-declaration tag.
- F7 (`let this` vs `let mut this`) → not applied: `this` is not mutated; `let mut` would be an `unused_mut` warning, which `-D warnings` rejects. The D-046 form keeps it immutable.
- F8 (`<fmt/format.h>` without a `use`) → not applied: the fmt uses are the `bformat!`/`sv!` macros and `shim::B`, which resolve through the crate-root glob `use crate::*;`. An added `use` would be unused and fail `-D warnings`.
- F9 (`std::swap` written as `Vec::swap`) → not applied: `v.swap(i, j)` is the faithful form for two indices of one Vec; `mem::swap` cannot borrow two elements at once.
- F10 (alias tags `high`/`normal`/`low`) → already conforming: the tag text already names the split borrow on the next line.

## R03 (peer_common.rs; verify.rs not mine)

- peer_common.rs:445 (`tr_peer` constructor tag; R03 suggested a gap tag) → applied as rulebook item 8, which supersedes R03: `[no-equivalent: member; definition in peer-mgr.cc]`. The definition is not in this module, so no gap form is needed.
- :449, 452, 486, 489, 493, 496, 504 (pure virtual tag wording) → applied (item 7): `[no-equivalent: pure virtual; implemented in tr_peerMsgs]` (upstream `class tr_peerMsgs : public tr_peer`, peer-msgs.h:35).
- :499 (virtual member with body) → applied (item 7): `[no-equivalent: trait member; body in trait tr_peer__virtual at class end]`. This also settles the consistency point on the head-line tag (cosmetic, :496).
- :58 (`BlockEvent` emitted as `pub fn` for a private static member) → applied (E): `pub` removed; all callers are in this module.
- :2 (`use std::ffi::c_void;` before the first `//@` marker) → applied: moved below `use crate::transmission::*;`.

## R13 (peer_socket.rs; open_files.rs not mine)

- finding 4 (`<cerrno>` needs `use libc;` per preprocessor.md) → applied: `use libc;` after the `<cerrno>` tag. Build check: see Results (unused-import warning would fail CI).
- finding 6 (tag, SAFETY, code order) → already conforming (item 36 order). The two `unsafe` blocks inside `tr_logAddTraceIo!` arguments are hoisted to `let tcp = unsafe {...};` and `let utp = unsafe {...};` with SAFETY above (item 36 hoisting rule).
- finding 7 (DEV peer_socket.002 line) → already conforming after the `use libc;` insertion: the entry cites line 352, the `//|` fmt line; the file is now at that line.
- finding 5 (`u8` enumerator arithmetic, R4.18 vs R4.23) → not applied: item 14 rules that the R4.23 form stands (operators-macros-enums.md:66); no change.
- item 32 (anonymous union with a declarator, gap at the union) → applied: the gap tag is removed. The union is already `#[repr(C)] pub union tr_peer_socket__handle` with field `handle`, which is the item 32 form; no DEV entry (rule-mapped form).

## Counts

- Applied: 19 (bandwidth F1, F2, F3, F4, F5, F6; peer_common 445, the pure-virtual group, 499, :58, :2; peer_socket finding 4, the union gap (item 32), the unsafe hoisting (item 36)). The peer_common :496 cosmetic is settled by the item 7 wording.
- Not applied: 4 (bandwidth F7, F8, F9 with reasons; peer_socket finding 5, item 14).
- Already conforming: 2 (bandwidth F10; peer_socket finding 6 order) and 1 (peer_socket finding 7: DEV line 352 is the fmt line in the current file).

## Results

- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-RF3c-1.log`): CI PASSED, rc=0 (fmt, build, clippy -D warnings, workspace tests, line-check, count-unsafe). The `error:` line in the log is the line-check self-test's expected sample.
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-RF3c-1.log`): 402 passed, 0 failed, 9 ignored (same as BFC).
- pass-compare (`ci-logs/pass-compare-p2w3-RF3c-1.txt`): 274 expected, 274 passed, 0 failed, 0 missing; 7 extra (timer-test 4, watchdir-test 2, ip-cache-test 1).

## DEV and UB entries (new or changed)

- New: DEV bandwidth.002 (RefCell band_, rulebook item 1), bandwidth.003 (thread_local! RefCell, item 2), bandwidth.004 and bandwidth.005 (fmt replaced-library use sites).
- New: UB-bandwidth-001 (bandwidth.cc:40), UB-bandwidth-002 (bandwidth.cc:134).
- Unchanged: peer_socket.001/002/003, peer_common.001, bandwidth.001.
- DEVIATIONS.md and UPSTREAM_BUGS.md are committed whole (D-066) with other workers' lines.
