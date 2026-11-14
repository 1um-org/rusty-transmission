# RF3b-1 applied: review-fix for tr_dht.rs and tests/dht_test.rs

Scope: `crates/libtransmission/src/tr_dht.rs` (R08), `crates/libtransmission/src/tests/dht_test.rs` (R18), plus BFB open items for these files. Rulebook: RULEBOOK 1.4 items 12, 13, 36 and "Not rulebook" A–K.

## Result
- `scripts/ci.sh` → `CI PASSED` (ci-logs/ci-run-p2w3-RF3b-1.log). The first run failed count-unsafe on `dht_test.rs:435` (SAFETY line not directly above); fixed. A later run was blocked by `session_thread.rs:648` (another worker's file); a rerun passed.
- `cargo test -p libtransmission -- --test-threads=1`: 402 passed, 0 failed, 9 ignored (ci-logs/cargo-test-p2w3-RF3b-1.log).
- pass-compare (ci-logs/pass-compare-p2w3-RF3b-1.txt): 274 expected, 274 passed, 0 failed, 0 missing; dht-test 12/12.

## R08 (tr_dht.rs)
- 1 (swarm_status tail missing) → already conforming (BFB tr_dht.012). Note: the Rust tail sits above its `//|` lines rather than after them; layout only, line-check OK, not moved.
- 2 (getline does not clear line) → applied: `line.clear()` each iteration (DEV tr_dht.019).
- 3 (port parse failure treated as bad) → applied: only an empty address drops the line; port stays 0 (DEV tr_dht.020, UB-tr_dht-002).
- 4 (non-UTF-8 path skipped) → applied: path passed as raw bytes via `OsStr::from_bytes` (DEV tr_dht.018).
- 5 (state path NUL) → already conforming (BFB tr_dht.017).
- 6 (dht_blacklisted placement) → applied.
- 7 (SAFETY on pointer-arithmetic unsafe) → already conforming (BFB).
- 8 (cstr_to_sv outside unsafe) → already conforming: inside `unsafe` with SAFETY.
- 9 (tr_socket_address::new ordinal) → already conforming: struct literal (BFB tr_dht.016).
- 10 (UB-tr_dht-001 panicking form) → not applied: the upstream check reads msg[msglen], which cannot be expressed as a safe assert without changing the checked condition; kept as faithful behaviour with its UB entry.
- 11 (drop order) → applied: fields reversed; `// [gap: drop order]`.
- 12 (AnnounceInfo derives) → applied: `Clone, Copy, Debug`.
- 13 (bad() vs fail()) → applied: UB-tr_dht-002 logged, anchor above the check.
- 14 (clone and unwrap_or DEV) → applied: DEV tr_dht.021 for the clone; unwrap_or removed by finding 4.
- 15 (tr_pathbuf tuple form) → not applied: the glue traits accept the current forms (CI compiles); the rulebook example uses `&`, but no change was needed to compile. Flagged for COORD.
- 16 (duplicate namespace tag) → applied.
- 17 (block tag order) → applied.
- 18 (use placement) → applied: moved after `use crate::utils::*`.
- 19 (`#[repr(C)]` on Mediator) → applied.
- 20 (static constexpr closure) → applied as honest gap tag (`let` kept).
- 21 (T12.md reference) → not applied: not a file I own (docs/phase2/w3-notes/T12.md).

## R18 (dht_test.rs)
- 1 (tr_dht__Mediator::new missing) → already conforming: BFB added `impl tr_dht__Mediator { new }`. The stale gap tag is replaced by `[deviation: dht_test.009]`.
- 2, 3 (copy_n false gap) → applied: `unsafe { shim::copy_n(...) }` with SAFETY; gap tags removed.
- 4, 5 (ArbitraryPeerPort, BootstrapNodePort as Global) → not applied: `tr_port::from_host` is not `const fn` in net.rs (not my file), so the constexpr statics cannot be `const`. Gap tags added; SAFETY text now says why the read is sound. Follow-up: make `from_host` const in net.rs.
- 6, 7 (ofstream gap, from_utf8 unwrap) → applied: DEV dht_test.008; raw path bytes via `OsStr::from_bytes`.
- 8 (sys/socket.h tag) → applied.
- 9 (indentation of the if-let block and the ofstream block) → applied in both places.
- 10 (SAFETY wording) → partly applied: the static-access notes now say why; other notes left as written (they already state the reason).

## Gap / ledger
- tr_dht.rs `[gap: stl ifstream | getline | istringstream]` replaced by DEV tr_dht.018–020 (rulebook 1.4 item 12).
- DEV entries dht_test.008/009, tr_dht.018–021 and UB-tr_dht-002 are written to DEVIATIONS.md and UPSTREAM_BUGS.md.

## Commit status (blocker)
- DEVIATIONS.md and UPSTREAM_BUGS.md contain uncommitted lines from other 3b workers (watchdir, blocklist, session_thread, UB-blocklist-002). D-061 forbids partial staging, so my ledger lines were NOT committed. They must be committed once the owning workers commit, or by COORD.
- Committed: tr_dht.rs, dht_test.rs, this report (pathspec).

## Counts
- Applied: 16 (R08 11, R18 8 incl. partial 10) — see sections above.
- Not applied: 5 (R08 10, 15, 21; R18 4, 5).
- Already conforming: 5 (R08 1, 5, 7, 8, 9).
