# VR5j-2: verification of RF5j-2 (3fa3499) against D-134

Role verifier (V). Diff base: 39b128b (the 5j wip commit before RF5j-2). 3fa3499 touches rename_test.rs, handshake_test.rs, UPSTREAM_BUGS.md (two rows appended), RF5j-2-applied.md and ci-logs/ci-run-p2w5-RF5j-2.log. Files written: this report only. No code or ledger edited. No cargo run; evidence is the existing CI log plus host-side tools. No sub-agent.

## Verdict

**REJECT**, 1 truth finding (HS-SAFE-1, six SAFETY notes in handshake_test.rs), 0 rule violations in (b), 0 cosmetic. Everything else in D-134 (a) and (b) is in order.

## Item (a): UB rows and SAFETY truth

| Item | Location (3fa3499) | Verdict | Note |
|---|---|---|---|
| UB-rename_test-200 row | UPSTREAM_BUGS.md:718-726 | SIGN-OFF | Same field form as the precedent UB-session-550 (upstream, rust, kind, what, why-bug, translated-as, status). Upstream rename-test.cc:122 is `auto test = [&error]()`, which matches the claim. The "wait not aborted on timeout" statement matches rename_test.rs:243 (`EXPECT_TRUE!`). |
| UB-handshake_test-250 row | UPSTREAM_BUGS.md:727-734 | SIGN-OFF | Same form. Upstream handshake-test.cc:217 is `[&result](auto const& resin)`, which matches. The rust anchor 444 is the tag line (handshake_test.rs:444). Id 250 is outside the D-134 range for rename_test (200-249); RF5j-2 already notes this. |
| Tag anchors | rename_test.rs:225, 247; handshake_test.rs:444 | SIGN-OFF | Each tag sits above its SAFETY note and the unsafe line, as the form requires. |
| rename callback write, SAFETY | rename_test.rs:226-227 | SIGN-OFF | The write is valid while the test function is alive, which is the wait. The timeout hazard is stated, not claimed away. True on both paths. |
| rename wait closure read, SAFETY | rename_test.rs:237-238 | SIGN-OFF | Unchanged. error_p points at the live local, and no plain access to `error` happens until the wait ends. |
| rename return read, SAFETY | rename_test.rs:248-249 | SIGN-OFF | Success path: callback finished (wait returned true, non-(-1) value). Timeout path: the failure is already recorded by `EXPECT_TRUE!` at 243, and the race with the late write is stated. True on both paths. This is the RN-1 fix; the 223/244 wording of 5j is gone. |
| startHandshake callback write, SAFETY | handshake_test.rs:445-446 | SIGN-OFF | result__p is valid while the test function runs. A callback after a failed ASSERT is the stated UB-handshake_test-250 hazard. True on both paths. |
| startHandshake pointer creation, SAFETY | handshake_test.rs:508 | SIGN-OFF | `handshake` (509) is declared after `res` (505), so it drops first and res outlives it. |
| handshake wait closures, SAFETY | handshake_test.rs:511, 569, 625, 724, 820, 973 | SIGN-OFF | Unchanged. The read through res_p is the only access, and the write comes from the session thread. |
| **handshake has_value read, SAFETY** | handshake_test.rs:516, 574, 630, 729, 825, 978 | **REJECT (HS-SAFE-1)** | The note says "on a timed-out wait the test has already failed". That is not true on the timeout path. The wait result is not checked (`waitFor__2` at 512, 570, 626, 725, 821, 974 has no assertion, as upstream). If the value appears after the wait times out but before the read at 517 (and so on), `has_value` is true, `ASSERT_TRUE!(has_value)` passes, and the test does not fail. If no value appeared, the test fails only at the ASSERT on the next line, not before the read. The note needs the true condition, e.g. "on a timed-out wait the read may race the callback; the ASSERT below fails the test unless the value arrived after the timeout (the wait result is not checked, as upstream)". |
| has_value ASSERT-follow-up, SAFETY | handshake_test.rs:519, 577, 633, 732, 828, 981 | SIGN-OFF | Only after `ASSERT_TRUE!(has_value)`, so a value exists and the callback has written it. True on both paths. |

Notes on (a): the rename-side notes are true on both paths. The handshake notes at 516 and the five siblings are the only false claims found on the timeout path. RN-1 (rename) is closed in substance; HS-SAFE-1 is the same kind of defect at the `res` sites that D-134(a) asks to be checked.

## Item (b): macro-argument unsafe (K1)

Scan: `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/vr5j2/scan.py` (comments and string literals masked, every `name!(`, `name![`, `name!{` call matched to its closing bracket, multi-line calls included). It was run on 39b128b and on 3fa3499.

| Tree | rename_test.rs (inline in macro args) | handshake_test.rs (inline) | let-form inside macro args | Total |
|---|---|---|---|---|
| 39b128b | 21 | 13 | 5 (handshake 698, 792, 872, 928, 935 in VR5j numbering) | 39 |
| 3fa3499 | **0** | **0** | 0 rename, 5 handshake (707, 803, 884, 940, 947) | 5 |

Account for 39 vs 34: RF5j-2 hoisted 34 (rename 21, handshake 13). The other 5 were already `let ret/hay = unsafe { ... }` statements inside `waitFor__2` closure bodies, which sit inside `ASSERT_TRUE!(waitFor__2(...))` (handshake_test.rs:700-711 and 936-958), each with its own SAFETY line above. VR5j's count of 39 included them. They match the closure-body form that VR5j asked for. Literal reading: the `unsafe` token still appears textually inside the macro call; this is the item-36 form, and I sign it off on that reading. Flag for COORD: a literal "no unsafe token inside any macro call" rule would need the closures restructured.

Other (b) checks:
- Every `let ... = unsafe` line (all 39 + the 5 existing) has a `// SAFETY:` line directly above. Scan result: none missing.
- `unsafe` inside TEST_F bodies at statement level (rename 33 lines, handshake 38 lines, e.g. rename 302, 309; handshake 509, 512): not macro arguments; no assertion contains an inline unsafe after the change.
- Marker streams: `grep -E '^\s*//[|@]'` identical between 39b128b and 3fa3499, rename 498/498 lines, handshake 524/524. No `//|` or `//@` line changed.
- Assertions: EXPECT/ASSERT line count unchanged (rename 118, handshake 51). The diff of assertion lines shows only operand rewrites (`unsafe {...}` replaced by a `let` name). No assertion removed, weakened or reordered.
- Evaluation order: every hoisted expression is a pure read or a pure call. Reordered pairs: rename 485, 596, 668 (`ExpectedFiles[i]` now after `tr_torrentFile(tor,i)`; i < 4 in every loop, so both in range); handshake 643, 740, 986 (`tr_sha1_to_string` argument moved after the `torrent_hash()` read; both pure). No side-effecting operand changed order.
- The hoisted `ctor_mut` (rename_test.rs:147) is the same borrow in the same call; no other borrow overlaps it.

## Item (c): evidence

| Check | Result | Source |
|---|---|---|
| CI log | ends with `CI PASSED` (line 1359) | ci-logs/ci-run-p2w5-RF5j-2.log |
| cargo test | 689 passed / 0 failed / 11 ignored (sum of the `test result` lines); no `panicked` or `FAILED` lines | same log |
| line-check rename_test.rs | `OK (1 sections, 497 lines)`, rc 0 | `target/host/debug/line-check --upstream upstream` |
| line-check handshake_test.rs | `OK (1 sections, 523 lines)`, rc 0 | same |
| count-unsafe | TOTAL unsafe 3849, SAFETY 3842; handshake_test.rs 56/56; rename_test.rs 44/44; MISSING 0 | `scripts/count-unsafe.sh .` |

The counts agree with RF5j-2-applied.md (3849/3842, MISSING 0).

## Required before sign-off

1. HS-SAFE-1: restate the SAFETY notes at handshake_test.rs:516, 574, 630, 729, 825, 978 so that the timeout path is true (the test is not always already failed when the read runs). No code behaviour change is needed.

## Attribution

This commit uses `Co-Authored-By: Claude <noreply@anthropic.com>` as the task requires (D-096, same as VR5j open item 7).
