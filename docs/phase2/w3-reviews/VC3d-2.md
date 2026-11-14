# VC3d-2: verification of tr_lpd.rs and tr_utp.rs after RF3d-2

Verifier: VC3d-2 (role R, read-only except this report). HEAD 669f8cf; RF3d-2 = commit 1a40be0. cargo not run.
Read: RF3d-2-applied.md, R15.md, R05.md (tr_utp part), D-064..D-071, RULEBOOK.md 1.4 and docs/rulebook/classes-ctors.md, integers-concurrency.md, control-types.md, preprocessor.md, operators-macros-enums.md (grepped; no `if constexpr` row in the last two), BFD.md, DEVIATIONS.md rows tr_lpd.001-016, tr_utp.001-008, the full RF3d-2 diff, and the two files around the changed sites.
Not read: OPERATING_RULES.md and the w3-briefs/briefs role text (not needed for the rulings below; treat this as a gap if the process requires it).

## Verdicts

- `crates/libtransmission/src/tr_utp.rs`: **pass with residuals** (1 minor). The DEV tr_utp.008 fix is sound for tr_utp_packet, tr_utp_issue_deferred_acks and tr_utp_close; one path still holds a whole-object `&mut` across a libutp re-entry point (residual 1).
- `crates/libtransmission/src/tr_lpd.rs`: **pass with residuals** (1 major rule, 1 minor). Behaviour and the RF3d-2 changes are sound; the `if constexpr` handling does not follow the rulebook (residual 2, answer 1); the duration_cast gap needs a recorded follow-up (residual 3, answer 2).

Checks that passed (both files):
- Every non-comment `unsafe` line has a `// SAFETY:` line directly above it (contiguous comment block); checked by script.
- Every `// [deviation: ...]` tag at a unsafe site sits above its `// SAFETY:` line (D-068(a)); no tag is below a SAFETY line.
- The diff removes no `//|` original line (the only removed `//` lines are two Rust `// SAFETY:` lines in tr_utp.rs, which were rewritten).
- DEV anchors: tr_utp.008 at 378, tr_lpd.015/.016 and .011 at the current sites; DEV entries exist for every RF3d-2 change.
- `ci-logs/ci-run-p2w3-RF3d-2.log` ends with `CI PASSED`; both files `OK (2 sections)` in the line check.
- No `&mut` to the whole `tr_session` is created across utp_process_udp, utp_issue_deferred_acks or utp_destroy call sites in tr_utp.rs (the three functions take `*mut`). The `utp_callback` `&mut *session` (233) is created from the callback entry, not while another `&mut` is live.
- tr_lpd constructor (535-570): the `unsafe` group covers `init` and the timer starts; `init` and the closures reach the object only through `this_ptr`; no synchronous re-entry into `this_ptr` from `init`/`announceUpkeep`/`dosUpkeep`.
- BFD changes in both files are DEV-logged with anchors (tr_lpd.010-016, tr_utp.001-007); no unlogged change.

## Residuals (file:line — rule — what — severity)

1. `crates/libtransmission/src/tr_utp.rs:148` (`utp_on_accept(session: &mut tr_session, …)`, called at 233 with `&mut *session`) — Not-rulebook A / DEV tr_utp.008 rule (no whole-object `&mut` across libutp re-entry) — the `&mut` is live across `utp_close(utp_sock)` at 160 and 186, and libutp can re-enter `utp_callback`, which builds a second `&mut *session`. No later use of the outer `&mut` on those paths, so no observed UB, but the rule applied to the other three functions is not applied here. Fix: take `*mut tr_session` and read through it, as in tr_utp.008. — minor

2. `crates/libtransmission/src/tr_lpd.rs:746-748` and `779-781` (`if constexpr (ip_protocol == TR_AF_INET6/INET)`, in `fn initImpl<const ip_protocol: u8>` at 687) — classes-ctors.md:182 and :185 (`if constexpr` that depends on a template parameter becomes a glue trait with one impl per instantiation actually used; the gap tag only when the instantiation set is open) — the translation uses a plain `if` with the tag `[gap: if constexpr on value; …]`. The instantiation set is closed (two, used at 625 and 649), so the gap tag does not apply, and "restructure is larger than a minimal review-fix" is not a rulebook exception. Behaviour is equivalent (both branches compile for both values). Needed: either the glue-trait form, or a rulebook question to COORD that changes the rule. Not closed by RF3d-2 as recorded. — major (rule; no behaviour impact)

3. `crates/libtransmission/src/tr_lpd.rs:1341-1343` (`const MaxIncomingPerUpkeep: i64 = 5 * (Self::MaxIncomingPerSecond as i64);`, gap tag at 1341) — integers-concurrency.md:92 and R4.19/R4.20 — see answer (2). The gap is accepted, but the value is copied from DosInterval by hand, and no follow-up is recorded outside the RF3d-2 note (the note says "blocker for the shim owner"). Record the follow-up in the handover/ledger, or add a non-generic const helper for the pair. — minor

4. (Carried, not new) `ci-logs/ci-run-p2w3-RF3d-2.log`: per-file count `tr_lpd.rs 49 unsafe / 47 SAFETY`, `TOTAL unsafe=1467 SAFETY=1454`; the CI gate is MISSING 0 and my script found no unsafe without a SAFETY line above. The unsafe > SAFETY difference is still unexplained in the evidence (D-069 asks for it). — minor

## Answer (1): `if constexpr` that "needs a glue trait"

The rulebook prescribes the glue trait. classes-ctors.md:182 says an `if constexpr` whose condition depends on a template parameter becomes a trait with one `impl` per instantiation actually used (search the repo for call sites), and the gap tag `[gap: if constexpr on type]` only when the instantiation set is open. classes-ctors.md:185 gives the same form for a type. Here the parameter is a value (`const ip_protocol: u8`), which is still a template parameter, and the set is closed (two). preprocessor.md and operators-macros-enums.md have no `if constexpr` row, so there is no other rule to apply. Ruling: glue trait (one impl for AF_INET, one for AF_INET6, each holding its branch); no gap tag. The plain-`if` + gap tag from RF3d-2 is not the rulebook form. If COORD wants a plain `if` for closed value sets, that must be a rulebook change (1.4), not a tag.

## Answer (2): `shim::duration_cast` not `const fn`

A gap tag is the right class here, with conditions. integers-concurrency.md:92 makes `const fn` rule-mandated only "when Rust accepts it". The generic `shim::duration_cast::<To>` calls the trait method `To::from_count`, which stable Rust does not allow in a `const fn`, so the generic shim cannot become const; this matches the D-068(d) precedent (gap tag stays, follow-up recorded, no rule break). Conditions: (a) keep the gap tag and say why (generic trait call; not const-callable on stable), (b) record the follow-up (non-generic `const fn` for `seconds` from `seconds`/`milliseconds`, or the shim owner's ruling) in the handover or ledger, (c) the hand-written `5 *` is a copy of DosInterval's value, so it must be re-derived if DosInterval changes. Not a rule violation as residual 3.

## Commit

Commit: "P2W3 VC3d-2: verify tr_lpd, tr_utp" (pathspec: this file only).
