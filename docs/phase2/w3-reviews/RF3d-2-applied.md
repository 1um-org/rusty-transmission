# RF3d-2 applied: review-fix for tr_lpd, tr_utp

Scope (own files only): `crates/libtransmission/src/tr_lpd.rs`, `tr_utp.rs`, plus my lines in `DEVIATIONS.md` (whole file, D-066). Findings: R15 (tr_lpd, all 13), R05 (tr_utp part only), BFD open items for these two files, rulebook 1.4 output-changing items 1, 2, 17, 23, 32, 36, 38, Not-rulebook A, B, C, D, G, K. No UPSTREAM_BUGS.md change: R15 and R05 found no new upstream bug (the `sendAnnounce` quirk in R15 is optional logging, not recorded).

## R15 (tr_lpd.rs)

1. `use std::ffi::{c_short, c_void};` (rule-violation) → already conforming: line 191 (DEV tr_lpd.010).
2. Missing SAFETY above `return unsafe { Box::from_raw }` in the constructor, with the statements split into six `unsafe` blocks (findings 2 and 12, Not-rulebook B) → applied: the constructor's `(*this_ptr)` statements and the `init` check are one `unsafe` group with one SAFETY note above it. The return now sits inside the group. The closures keep their inner `unsafe` (SAFETY notes unchanged). The final `Box::from_raw` keeps its own SAFETY line.
3. `shim::transform` called outside `unsafe` (E0133) → already conforming (wrapped by BFD, DEV tr_lpd.016). Tag order fixed: the `// [deviation: tr_lpd.016]` anchor now sits above the SAFETY line (D-068(a), item 36). Same fix at tr_lpd.011 (line 866) and tr_lpd.015 (line 991).
4. `size_with_one - baseline_size` → `wrapping_sub` (R4.18.3, Not-rulebook D) → applied.
5. `(MaxDatagramLength - baseline_size)` → `wrapping_sub` → applied.
6. `pos + key.len()` (x4) and `end + CrLf.len()` → `wrapping_add` → applied.
7. Local `torrent_comparator` renamed to the C++ spelling `TorrentComparator` (names.md, locals keep the C++ spelling; `nonstandard_style` is allowed at the crate root) → applied.
8. Gap tag on `remove_if` + `erase` (`retain` written) → applied: tag removed (rulebook 1.4 item 17, Not-rulebook F).
9. `if constexpr (ip_protocol == …)` at 751 and 784 with gap tags → not applied. R4.6 (classes-ctors.md:182) asks for a glue trait with one impl per instantiation, and `initImpl<ip_protocol>` has a closed set of two. Turning a 120-line function into a trait is a restructure beyond a minimal review-fix. The gap tag stays, now as a rulebook question for the COORD: either the rule should allow a plain `if` on a closed-set const generic, or the glue trait must be written.
10. `duration_cast` gap for `MaxIncomingPerUpkeep` (R4.19/R4.20) → not applied, blocked. The fix needs `shim::duration_cast` to be `const fn` (shim/time.rs:91), which is not in my files. The gap tag and the written-out `5 *` stay until the shim owner adds it. Blocker for the shim owner.
11. `ParsedAnnounce` without `#[repr(C)]` → applied (R4.2.1).
12. See 2.
13. `events_[ip].reset(…)` written as assignment (cosmetic) → not applied: the two forms are equivalent (both drop the old value), and the rule has no row for `reset` with a value. Left as is.

## R05 (tr_utp.rs, tr_utp part)

1. `} }` on one line (cosmetic) → applied (closers on separate lines).
Other R05 notes (the `unsafe fn` shape, the gap tags for `duration<double>`) were accepted by R05 and are unchanged.

## Own finding (Not-rulebook A, aliasing)

- `tr_utp_packet`, `tr_utp_issue_deferred_acks` and `tr_utp_close` took `&mut tr_session` while libutp re-enters `utp_callback`, which builds another `&mut *session` from the userdata pointer. Two live `&mut` to one object across a callback. → applied: the three functions take `*mut tr_session` (`tr_utp_close` becomes `pub unsafe fn`), and the field reads go through the raw pointer. DEV tr_utp.008. No callers exist yet (W4).

## BFD open items for these files

- `utp_callback` has no `UTP_LOG` arm: the trace path is inactive (no `TR_UTP_TRACE`). No change.
- Mediator lifetime erasure (tr_lpd.013, port_forwarding.004): unchanged; W4 to confirm the owner's lifetime.
- Stub members (session.002, peer_io.002): not my files; behaviour unverified until W4/W5 (as BFD states).

## Rulebook 1.4 items checked on these files

- 1 (`mutable`, `&self` → `*mut`): none in these files.
- 2 (`thread_local`): none.
- 17 (gap tags to mapped forms): `remove_if` tag removed; the chrono `duration<double>` tags in tr_utp kept (R05 accepted them).
- 23 (reference fields `*mut`): `mediator_` is already raw.
- 32, 38: none.
- 36 (order): three tag-order sites fixed.

## Counts

- R15: 13 findings. Applied 8 (2, 4, 5, 6, 7, 8, 11, 12). Already conforming 2 (1, 3). Not applied 3 (9 and 10 blocked by rule and shim, 13 cosmetic), each with reasons above.
- R05 tr_utp: 1 finding, applied.
- Own: 1 (tr_utp.008).
- DEVIATIONS.md: line fields of 24 tr_lpd and tr_utp rows updated to the current anchors; tr_lpd.015 and .016 site lists updated; tr_utp.008 added.
- Unsafe count for the crate changed from 1472/1459 (BFD) to 1467/1454 (the constructor group and the removed unsafe blocks), CI count-unsafe MISSING 0.

## Results

- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-RF3d-2.log`): CI PASSED, rc=0. The `error:` line is the line-check self-test's expected sample.
- `scripts/dev.sh cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-RF3d-2.log`): 402 passed, 0 failed, 9 ignored (same as BFD). Host `cargo test` fails for lack of cmake; the dev container is used.
- pass-compare (`ci-logs/pass-compare-p2w3-RF3d-2.txt`, the same 31 upstream files as BFD): 274 expected, 274 passed, 0 failed, 0 missing; 7 extra.
