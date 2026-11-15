# RF4f-2 applied (review-fix for R4f-1 rule/cosmetic findings and R4f-4 R1-R13, C1-C4)

Files: crates/libtransmission/src/peer_mgr.rs (source section), crates/libtransmission/src/tests/net_test.rs, crates/libtransmission/src/stubs/torrent.rs, DEVIATIONS.md.
Result: CI PASSED (ci-logs/ci-run-p2w4-RF4f-2.log, `scripts/ci-inner.sh` under /w/target/linux2, count-unsafe 0 MISSING); cargo test --workspace 544 passed / 0 failed / 9 ignored (ci-logs/cargo-test-p2w4-RF4f-2.log); pass-compare 367 expected / 367 passed / 0 failed / 0 missing, 7 extra as before (ci-logs/pass-compare-p2w4-RF4f-2.log); line-check OK on peer_mgr.rs (2 sections, 3579 lines), net_test.rs (977 lines). No `//|`/`//@` line edited; no test or assertion changed.

## R4f-1 (review of net_test.rs and the peer_mgr.rs header)
1. F1 `out` after the `}` line in `tr_pex::to_compact__2`: applied; `out` moved to directly after `//|         return out;`, `} }` after `//|     }`.
2. F2 DEV peer_mgr.001 (stub deleted): applied; `WITHDRAWN peer_mgr.001` added. DEV 002 locator updated to the current file and the line of `tr_peerMgrGetNextRequests` (3941 at the time of the sweep). Its reason text still names the removed stub; the reviewer asked for the locator only.
3. Cosmetic: DEV locator for peer_mgr.050 (stale part file): applied (DEV sweep, below).
4. Cosmetic: `use std::ffi::c_void;` before `//@`: NOT applied. D-044 fixes the position directly after `use crate::*;`, and every other translated file in the crate uses that position (`grep -l '^use std::ffi'`).
5. Cosmetic: `[no-equivalent: #include of C/C++ standard library]` on the `<netinet/in.h>` line followed by `use libc;`: applied (tag removed, R4.26).
6. Cosmetic: `//| enum : uint8_t` untagged while `TR_PEERS_*` is tagged: NOT applied; §1.1 allows both forms for a head line whose Rust is placed later.

## R4f-4 (peer_mgr.rs source section, stubs/torrent.rs)
- R1 placement (~47 sites, rechoke/disconnect/reconnect/peer_info/bandwidth/connect/make_new_peer_connections, and ChokeData and get_rate in the same range): applied by a review-fix sub-agent (haiku/low) under the lead's check, then re-checked by line-check (OK). Head and `{` after the C++ `{` line, bodies after their `//|` lines, `}` after `//| }`, `else {` after its `//| {`. The sub-agent also found and fixed a parse break in the ChokeData area: an unclosed `impl ChokeData` introduced by the lead's own E2 edit in this pass; the file parses under cargo.
- R2 ChokeData field tags: applied (`[no-equivalent: field; see struct ChokeData below]`).
- R3: `using namespace update_interest_helpers;` tagged `[no-equivalent: using-directive]`; `} ComparePeerByMostActive{};` tagged (struct instance closing line).
- R4 `#[repr(C)]` and `#[derive(Clone, Copy)]`: applied for ChokeData (struct at class end, after `//| };`; `Speed` is `Copy`), ComparePeerInfo and peer_candidate (sub-agent).
- R5 member default `now_ = tr_time()`: applied as `[gap: default member initialiser]`; the value stays in the caller's struct literal `ComparePeerInfo { now_: tr_time() }`.
- R6 (unsafe inside macro arguments): already done by RF4f-1 (D-097(d)); not re-touched.
- R7 small::vector replaced by Vec: applied. `// [deviation: peer_mgr.650]` above `bad_peers_t` (small::vector<shared_ptr<tr_peerMsgs>, 512>), `// [deviation: peer_mgr.651]` above the pumpAllPeers peer buffer (small::vector<tr_peerMsgs*, TrDefaultPeerLimitGlobal>). DEV rows added, category replaced-library.
- R8 (DEV 350/351 category `logic`): already withdrawn by RF4f-1 (D-097(e)); not re-touched.
- R9 Msec: applied per D-072(2): `static Msec: shim::Global<i64> = shim::Global::new(|| …duration_cast…)` with `[gap: chrono duration_cast in static constexpr; D-072(2)]`, read through `Msec.get()` with a SAFETY line.
- R10 unsigned arithmetic: applied (`wrapping_add` for `checked_choke_count`, `unchoked_interested`, the rand_pool index; `wrapping_sub` for `n - max`, `len() - n_this_pass`; `wrapping_mul(3)` for `peer_limit() as usize * 3`). The `optimistic_unchoke_time_scaler` decrement was already `wrapping_sub`.
- R11 STL forms: applied. `std::transform` into back_inserter as `shim::transform(…, shim::back_inserter(…), …)` (pumpAllPeers and peer_info_pulse; peer_info_pulse collects the pool values first because `shim::transform` takes a slice); `insert(end, b, e)` as `extend` tagged `[gap: stl insert]`; `try_emplace` as `if !contains_key { insert }` (R4.15 emplace rule); `std::shuffle` tagged `[deviation: shim.random.001]` (existing row at DEVIATIONS.md:571).
- R12: applied. The `if (auto const idle_secs = …)` is a block with `let` and `if`; the two-variable for-loop is `{ let mut i = …; let n = …; while i < n { …; i = i.wrapping_add(1); } }`.
- R13 lambda `ComparePeerByLeastActive` became a fn: NOT applied; kept as a fn item with `[gap: lambda as fn item]`. It is a namespace-scope item used by enforceSwarmPeerLimit; a closure would move the definition site.
- C1 orphan SAFETY above a line with no unsafe: applied (removed).
- C2 `if (init; cond)` not in a block: applied (ComparePeerByMostActive::compare, rechoke n-check, rechoke_pulse swarm, get_peer_candidates max_candidates).
- C3 stubs/torrent.rs CumulativeCount body: APPLIED WITH AN EXCEPTION. The `+=` body is kept, not `unimplemented!`, because peer_mgr.rs calls `operator_add_assign` at run time (`bytes_uploaded_`, `bytes_downloaded_`); `unimplemented!` would fail the peer paths and change behaviour. The u64 `+=` became `wrapping_add` (R4.18.3). Recorded as DEV peer_mgr.652 (compile, stub item with real body).
- C4 DEVIATIONS locators naming deleted part files: applied (sweep below).

## D-097 (j) DEVIATIONS locator sweep
All active DEV rows for peer_mgr.*, tr_peer_info_test.* now point at the current file and the first code line below their `[deviation: <id>]` tag (or the `SAFETY`/`unsafe` line when a SAFETY line sits between tag and code). Rows that pointed at deleted `parts/*.rs.part` files (peer_mgr.050, .100-.104, .150-.153, .155, .200-.203, .400, .404) and the RF4f-1 rows whose locators were off by one were corrected. The locators were recomputed after the placement pass, and three rows moved (400, 404, 605). Withdrawn rows are not re-keyed.

## DEV ids
New: peer_mgr.650, .651 (replaced-library, small::vector), peer_mgr.652 (compile, stub body kept). WITHDRAWN: peer_mgr.001. Locators: peer_mgr.002, .050, .100-.104, .150-.153, .155, .200-.203, .400, .404, .500-.503, .600-.605, tr_peer_info_test.300-.302.

## Counts
R4f-1: applied 4 (1, 2, 3, 5), not applied 2 (4: D-044 convention; 6: both forms allowed).
R4f-4: applied 13 (R1, R2, R3, R4, R5, R7, R9, R10, R11, R12, C1, C2, C4) plus C3 with an exception; not applied 1 (R13); already done by RF4f-1 2 (R6, R8).
