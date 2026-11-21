# RW-19b S3b code review (A92, reviewer 92-R4 opus)

Commit under review: fdf73b83 "A92: RW-19b S3b blocklist load emit (35b)" (parent 7e170c39). Design: `RW-19b-design.md`
r3 sec. 3.2 (35b), sec. 4 (G35a/G35b, Miri blocklists), sec. 5 row 3b, sec. 6 S3b ranges. Note: `RW-19b-S3b-note.md`,
logs `ci-logs/A92-S3b-*`. Review logs: `ci-logs/A92-S3b-review-unsafe-base.log` (7e170c39),
`ci-logs/A92-S3b-review-unsafe-head.log` (fdf73b83).

## Verdict: ACCEPT

No finding needs a change. Notes N1-N3 are informational (no action in S3b).

## Checks

1. **Form = design sec. 3.2.** blocklist.rs:1254 `load_quiet(&mut self, folder, is_enabled)`, :1337
   `update_primary_blocklist_quiet(..) -> Option<usize>` (`None` only at upstream's early `return 0U`, :1350;
   `Some(n_rules)` at :1385 after the push/replace). Neither emits; both `//| changed_.emit();` lines stay in place
   (:1259-1260, :1380-1381) with a `[deviation: blocklist.108]` comment under them. `emit_changed(&self)` (:1241, A88)
   reused, unchanged. `Some(0)` (a list saved with zero rules) emits and returns 0, as upstream (emit precedes
   `return n_rules` there); only the `!added` path is silent. Correct.
2. **Callers.** `grep load_quiet|update_primary_blocklist` over crates/ and tools/: only session.rs (:4947, :7509,
   :7584) and the Miri test (rw18_regress.rs:1690). No other caller of the old names remains (daemon reaches
   `tr_sessionReloadBlocklists`, RPC reaches `tr_blocklistSetContent`; both unchanged signatures).
3. **No `&mut` live across the emit, per caller path.**
   - Session init (session.rs:4947-4948): inside the S3a closure on the `Box::into_raw` root; `initImpl_head`'s `&mut`
     ended with its statement; `load_quiet`'s `&mut Blocklists` (plus disjoint `&blocklist_dir_`) ends with its
     statement; `emit_changed` takes `&(*session).blocklists_` only. The only live guard is `lock` (mutex address).
   - Daemon reload (daemon.rs:68-70 -> session.rs:7509-7510): `SessionRef` passes the raw pointer, no reference held;
     same two-statement form.
   - RPC blocklist-update (rpcimpl.rs:1379 `onBlocklistFetched_owned` -> session.rs:7584-7590): the caller holds only
     the raw `session`, the owned `filename`/`data` (the `configDir()` borrow ends before the call, NLL); in
     tr_blocklistSetContent the `_lock` guard holds only the mutex address (D-081), the quiet call's `&mut Blocklists`
     ends with the `let n_rules` statement, the emit runs on `&Blocklists`.
   - Setters (tr_blocklistSetEnabled :7549-7551, setSettings__2 :5556, RPC `blocklist_enabled` row rpcimpl.rs:1818-1819)
     already quiet + emit since A88 (blocklist.107, session.609); not touched by S3b.
   The observer (peer_mgr.rs:3697 -> `on_blocklists_changed(&self)` :3808) reads `*self.blocklists_` through the stored
   raw pointer: a read compatible with the caller's shared reborrow. Sound.
4. **Order of effects.** Load (folder_, blocklists_), emit, observers, then the caller's next step: identical to
   upstream blocklist.cc:515-521 and :559-588 (emit right after the store, before `return n_rules`). The set-content
   emit stays under the session lock, as upstream. RPC reply: `tr_blocklistSetContent` returns the same `usize`
   (0 on `None`, n on `Some(n)`), `blocklist-size` bytes unchanged; GRPC is the COORD's batch gate (sec. 5).
5. **Unsafe.** `scripts/count-unsafe.sh` at 7e170c39 (from `git archive`) and at fdf73b83: outputs byte-identical
   (TOTAL unsafe 1804, SAFETY 1862; session.rs 269/277, rw18_regress.rs 69/69, blocklist.rs none); rc 0 both. Δp 0,
   Δt 0 as booked. New statements sit in the existing blocks (tr_sessionReloadBlocklists and tr_blocklistSetContent
   keep one block each, init closure unchanged); `load_quiet`, `update_primary_blocklist_quiet`, `emit_changed` are safe
   fns with no unsafe: nothing moved into a helper. Each `unsafe {` has its `// SAFETY:` directly above (:7506, :7581).
6. **Ranges.** blocklist.rs hunks at :1249-1262 and :1330-1385 (design 1240-1262, 1325-1385); session.rs hunks are the
   S3a init line (design 4930-4945, located by content) and tr_sessionReloadBlocklists / tr_blocklistSetContent (design
   7452-7535 of f3c2ce21, shifted by S1/S2/S3a, located by content); rw18_regress.rs only the S0 Miri call line. No
   `//|` line moved or changed (diff touches Rust lines only). Records: DEVIATIONS.md one appended row.
7. **Miri call line.** rw18_regress.rs:1689-1692: `(*bl).load(..)` -> `(*bl).load_quiet(..); (*bl).emit_changed();`,
   the line sec. 4 names for S3b, forced by the rename; assert unchanged; listed per D-697 in the note. The base hazard
   is still detected: the S0 run (`ci-logs/A92-S0-miri.log` :111, :222) shows the Stacked Borrows error "strongly
   protected" Unique of `load(&mut self)` popped by the observer read at the test's :1664; a regression that puts the
   emit back into `load_quiet` restores that exact body and that error, while the S3b form runs clean
   (`ci-logs/A92-S3b-miri.log`: clean, failing rows 0). Not re-run here (no build: the reasoning is by identity of the
   mutated body with the S0 base body).
8. **Mutations killed for the right reason** (`ci-logs/A92-S3b-mutations.log`): M35c (reload emit removed) G35a
   rw18_regress.rs:1439 `left: Some((true, []))` = design "M35c: []"; M35d (Some-arm emit removed) G35b :1473
   `(1, [], 0, [])` = design "[]"; M35e (emit unconditional) G35b :1473 `(1, [(t,t)], 0, [(t,t),(t,t)])` = design
   "a 2nd record on the failing call". Each rc 101, 14 passed / 1 failed; each diff shows only the one mutated line.
9. **Tests.** before/after (`A92-S3b-before.log`, `-after.log`): 363 passed, 2 ignored, 0 failed both; G35a, G35b,
   `rw19b_init_loads_blocklist` pass in both.
10. **DEV row** blocklist.108: locators blocklist.rs:1252 and :1335 are the two `[deviation: blocklist.108]` header
    comments; upstream blocklist.cc:515 (`void Blocklists::load`) and :559 (`size_t Blocklists::update_primary_blocklist`)
    verified in upstream/; text matches the code (None/Some semantics, callers, lock, `//|` lines in place); category
    p6-refactor as blocklist.107. devcheck rc 0 (`A92-S3b-checks.log`).
11. **L2.** No assert, unwrap or RefCell borrow added on the session thread (the `added.unwrap()` at blocklist.rs:1353
    is pre-existing, after the `is_none()` return). The only assert touched is the Miri test's, on the test thread.
12. **Rebase onto B89** (`git diff 1c022e10 fdf73b83 -- crates`): 20 files; `git log 1c022e10..fdf73b83` is linear (0
    merges), every commit subject starts "A92:" (UNS-07b x3, RW-19b design r1-r3/reviews, S0, S1, S2, S3a, reviews,
    S3b); no co-authored-by line; outside crates/ci-logs/docs only DEVIATIONS.md (+11). Lines the range removes that
    B89's range added are all A88 lines (e.g. torrent.557 `stop_mut`, session.610 head comments, alt-speed `&mut self`)
    rewritten by the A92 stages that own them (S1, S2, S3a, UNS-07b): no B89 hunk reverted, nothing foreign.

## Notes (informational, no change in S3b)

- N1. The init emit (session.rs:4948) is an equivalent mutant for the tests: its only observer is the peer manager's,
  and the torrent table is empty at init, so removing it changes no output (as in upstream). The design lists no
  mutation for it; none needed.
- N2. An ordering mutation (emit moved above `load_quiet` / above the quiet update in the session callers) is not in the
  design list; by the same snapshot as base M35a/M35b it would give `[(true,false)]` and be killed by G35a/G35b. Not run.
- N3. Out of S3b scope: `DEV session.253` still gives session.rs line 5154 (the marker is at :4943; it was already at
  :5252 on 1c022e10, so the locator predates S3a), and `CORRECTION session.610` quotes the pre-S3b call
  `blocklists_.load(..)` (historical; blocklist.108 records the new form). Home: the wave-1 records sweep, if devcheck
  is to enforce locators.
