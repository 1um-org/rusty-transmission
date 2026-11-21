# RW-19b S0 code review (A92, reviewer 92-R0 opus)

Reviewed: commit 1e0db7e4 ("A92: RW-19b S0 goldens"), parent f61a16e7. Against `RW-19b-design.md` r3 (sec. 4, 5, 6,
10), `RW-19b-S0-note.md`, `RW-19b-design-review-r2.md` (N1-N12), logs `ci-logs/A92-S0-{before,after,rw19b,mutations,
miri}.log`. Read only; no build run (no `target/` created in the review worktree).
Lines are of 1e0db7e4, `crates/libtransmission/src/` unless named.

## Verdict: ACCEPT
Findings: 3, none blocking (1 LOW, 2 INFO). F1 may be folded into S1, which edits tests/rw18_regress.rs anyway.

## Checks

| check | result | evidence |
|---|---|---|
| Additions only; no existing test line changed | yes | `git diff f61a16e7 1e0db7e4 -- tests/rw18_regress.rs`: one hunk `@@ -1187,0 +1188,490 @@`; session_alt_speeds.rs one hunk `+5` at :662-666. D-697 list empty, as the note says |
| Hook test-only, no production change | yes | :662-666 `#[cfg(test)] pub(crate) fn rw19b_forget_scheduler_record(&mut self)` sets only `scheduler_set_is_active_to_ = None`, which is what `update_scheduler` does at :616. No `//|` line moved (inserted between `scheduler_change`'s `}` and the impl's `}`); no unsafe; inside the S0 range (655-665 of the base) |
| Goldens pin the design's ordering | yes, all 7 | G32a :1266 (empty schedule then Day(ALL): one scheduler emit), G32b :1291 (user emit inline, by_user true), G32c :1319 (R1..R4, F3 sequence exactly as sec. 4), G32d :1356 (scheduler apply before the forced LoadSettings set), G35a :1421 (emit after the lists are replaced; level1 rewrite inside the one closure, N10), G35b :1451 (emit after the push, none on the failing call), G26b :1486 (crossing read flushes block 0 first; bytes [A5 x8, 5A x8], len 0) |
| Mutation kills real, not timing | yes, 8/8 | Each failing value in `A92-S0-mutations.log` follows from the mutation by trace: M32a minutes built with days 0 -> decision false = current -> `[]`; M32c the queued user set runs after the closure -> 2nd record missing (G32c: the timer's Some(true) finds is_active already true, no emit -> `[R1]`); M32e record stays None -> last timer flips again, 5th record; M32f R3 missing and R4 a no-op -> `[R1,R2]`; M32h `[(f,f,f),(t,f,t)]`; M35a/M35b observer sees 192.0.2.0/24 only -> `(t,f)`; M26a block 0 stays cached over a hole -> `[0 x8, 5A x8]`, len 1. Every run returned `Some(..)` (no 30 s timeout), so no failure is a wait artefact |
| One session-thread closure per golden; real timer cannot interleave | yes | Every golden runs all steps inside one `rw19_on_session` closure and snapshots inside it (:1275, :1301, :1334, :1372, :1435, :1467/:1469, :1522). The real now timer runs on the same thread. The scheduler is off until the closure turns it on, and the recorder is removed before the closure returns (:1276, :1302, :1335, :1373) |
| No shared global state across parallel tests | yes | Session goldens take `global_state_lock` through `rw19_start` (:665-670) and each has its own `fresh_dir` label and session; records are per test (`Box::leak` / own `Arc`). The 4 Miri tests are lock-free like the A88 `rw19_miri_*` tests; their only global effect is `tr_logAddInfo` (setter test), which the upstream session_alt_speeds_test.rs:254-257 tests already do without the lock |
| L2 | yes | No assert/unwrap/expect in any closure, recorder or observer: `rw19b_alt_cb` :1201-1213 and the observer :1401-1413 use `if let Ok(..)`; G35a write `.is_ok()` :1433; G26b `match` on `cache.as_deref_mut()` :1504, :1515. All 13 assert/unwrap lines added are on the test thread (fixture writes :1388-1389, :1455; `from_string` :1424, :1457; asserts). `rw19b_alt_cb` is a Rust fn pointer, not `extern "C"` |
| SAFETY / unsafe count | yes | 33 `unsafe` added, 33 `SAFETY` lines added (diff count); `unsafe fn` helpers carry `# Safety`. Δt +33, inside the booked +24..+34; production 0 |
| Miri tests session-less, base UB = the design's hazard | yes, 4/4 | `A92-S0-miri.log` (lines match this commit: :1564, :1595, :1645, :1672). Setter: foreign read at :1156 (stub via raw root) under protected `set_weekdays(&mut self)` session_alt_speeds.rs:404. User set: same read under `set_active(&mut self)` :455. Re-entry: retag at session_alt_speeds.rs:686 (16-byte stub = Box contents) pops the outer stub `&mut self` :1611; the outer call is `load(p, Default)` (r3 N1). Blocklists: read :1664 under `Blocklists::load(&mut self)` blocklist.rs:1252. Each goes away only when its stage removes the protected `&mut` (S1: decide + raw `set_active__2`, `&self` mediator; S3b: `load_quiet` + `emit_changed(&self)`), so they fail until S1/S3b and pass after |
| Design r3 applied N1-N12 (S0-S4) | yes | N1 sec. 4 test 3 (and code :1645); N2 sec. 3.3 flush_torrent_in/flush_torrent_own; N3 write_span registry drop; N4 sec. 3.3 "Residual", 3.6, S8 row, sec. 0/4 narrowed; N5 session.453; N6 sec. 3.9 + S4 inflight 4264-4267, 5152-5155; N7 row Q place form, S4 m -1; N8 getter citations; N9 S2 filters `verify open_files`; N10 sec. 4 rule + G35a (code :1433); N11 one figure -3 / 1191 in sec. 0, 5, 8; N12 F18 reason in sec. 0, 2, 3.5, R1(b), R2, 9 |
| Commit hygiene | yes | no co-author/Anthropic line in the message; own paths only |

## Findings

**F1 (LOW, should-fix; may ride with S1).** tests/rw18_regress.rs:1366-1371, :1381 (G32d). The closure reads `next`
through a raw stack address (`np`). `rw19_on_session` gives up after 30 s (:650). On that path the test panics at the
assert (:1376), and the unwind drops `next` while the queued closure can still run on the session thread and read it
(use after free on a failing run; the SAFETY text at :1367, "`next` outlives the wait below", holds only when the closure
ran within the wait). Required change: leak it like `rec`: replace `let (sp, np) = (fx.session as usize, &next as
*const tr_variant as usize);` with `let sp = fx.session as usize; let np = Box::leak(Box::new(next)) as *const
tr_variant as usize;`, delete `drop(next);` at :1381, and change the SAFETY line to "`next` is leaked, so it outlives the
closure".

**F2 (INFO, note text).** RW-19b-S0-note.md "Base mutations": the note explains only G26b's line drift (log :1522 ->
:1527). The M32a run also lists `rw19b_miri_alt_setter_reads_owner` at log :1567, which is :1573 in this commit (+5
from G26b, +1 from the re-wrapped `speed_limit(..).count(..)` at :1569-1570), and its assert message is missing from the
log (the panics of the four failing tests interleave). Required change: one sentence: "the M32a run's Miri-setter line
1567 is :1573 here (same fmt shift); its message is lost in interleaved output; that kill is supplementary, G32a :1279
is the design's".

**F3 (INFO, hand-over).** From S0 until S1 lands, `MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` reports 4 failing
rows, and 1 (`rw19b_miri_blocklists_load_emit_reads_through_raw`) until S3b, which waits for B86. No gate breaks:
rw18_regress is not in miri.sh's DEFAULT_MODULES and no batch gate runs Miri. Required change: the COORD's handover
(or the S0 note) states these expected rows and their closing stages, so that a later Miri run of rw18_regress does
not read them as regressions. No `docs/audit/miri-allow.txt` entry is wanted (they must turn green at S1/S3b).

## Observations (no change)
- G26b (:1491-1496) waits for the verify on add with the G5b/G6 idiom (A88 review S01 LOW-1); same reliance, accepted.
- Mutations were reverted from a saved copy, not `git checkout` (sec. 4 wording), because the worktree carried the
  uncommitted hook; the note says so (and that `git status` showed only the two S0 files after each run; not
  re-checked here). Acceptable.
- The note's unsafe base 1810 at f61a16e7 vs the design's 1809 at f3c2ce21: the base moved (UNS-07b lies between them;
  the +1 was not re-measured here). S0's delta (+33 tests by diff count, 0 production) is what counts.
