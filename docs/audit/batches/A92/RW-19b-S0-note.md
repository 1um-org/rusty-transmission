# RW-19b S0 goldens (A92, coder 92-C0)

Design: `RW-19b-design.md` r3 (f61a16e7), sec. 4, 5, 6, 10; stage S0 only. Base f61a16e7 (= f3c2ce21 + UNS-07b + design
docs). Files, inside the S0 ranges of sec. 6: `tests/rw18_regress.rs` (appended after :1187, additions only; no line
above changed) and `session_alt_speeds.rs` (5 lines after `scheduler_change`, :661-665, `#[cfg(test)]` hook only).
No production code changed; no existing test line changed (D-697 list: empty).

## Goldens (all appended to tests/rw18_regress.rs; filter `rw19b`)
Each test builds its own state; all steps run in one `rw19_on_session` closure that ends with a snapshot
(`if let Ok(v) = rec.lock() { v.clone() }`, no unwrap) and returns it; asserts run on the test thread (C9, F4).
Alt recorder `rw19b_alt_cb` records (is_active, by_user, `tr_sessionUsesAltSpeed`), installed and removed inside the
closure.

| golden | line | steps | snapshot on base |
|---|---|---|---|
| G32a `rw19b_alt_setter_applies_schedule_inline` | 1266 | Day(0), Begin(0), End(0), UseAltSpeedTime(true), Day(ALL) | [(t,f,t)] |
| G32b `rw19b_alt_use_alt_speed_user_inline` | 1291 | G32a, UseAltSpeed(false) | [(t,f,t),(f,t,f)] |
| G32c `rw19b_now_timer_applies_scheduler_change` | 1319 | G32a, UseAltSpeed(false), `rw19b_forget_scheduler_record()`, `on_now_timer`, UseAltSpeed(false), `on_now_timer` | [R1..R4] |
| G32d `rw19b_session_set_alt_schedule_order` | 1356 | `next` from `edited` (time-enabled, day ALL, begin 0, end 0, alt off); `tr_session::setSettings(s, &next, false)` | [(t,f,t),(t,f,t)] |
| G35a `rw19b_reload_blocklists_observer` | 1421 | fixture level1 = 192.0.2.0/24; SetEnabled(true), Reload, observer, level1 := 10.5.6.7/8 (in the closure, `is_ok()`), Reload | (true, [(t,t)]) |
| G35b `rw19b_set_content_observer` | 1451 | same fixture; SetEnabled(true), Reload, observer, SetContent(file with 10.5.6.7/8), SetContent(missing) | (1, [(t,t)], 0, [(t,t)]) |
| G26b `rw19b_peer_read_flushes_overlapping_cache` | 1486 | `rw19_torrent`, wait for the verify on add; `tr_ioWrite` block 1 = 0x5A, `write_block_in` block 0 = 0xA5, `read_block_slice` at BlockSize-8 len 16 | (0, 0, rc 0, [A5 x8, 5A x8], len 0) |

Implementation notes (design intent kept, details chosen here):
- G35b: the design says "same fixture"; the closure repeats G35a's SetEnabled(true) + Reload before registering the
  observer, so `blocklist_enabled()` is true and the old lists (192.0.2.0/24, no A) are loaded when M35b emits early.
- G26b: the closure returns (tr_ioWrite rc, write_block_in rc, read rc, bytes, `len()`); before it, the test polls
  until the verify on add has finished (as G5b/G6), so no verify read touches the files during the steps.
- Helpers: `rw19b_alt_cb`, `rw19b_snapshot`, `rw19b_alt_install`/`_remove`, `rw19b_alt_schedule_all` (G32a's steps),
  `rw19b_blocklist_fixture_without_a`, `rw19b_bl_observe`. `unsafe fn` helpers carry `# Safety` and `// SAFETY:`.

S0 hook (session_alt_speeds.rs:661-665): `#[cfg(test)] pub(crate) fn rw19b_forget_scheduler_record(&mut self)` sets
`scheduler_set_is_active_to_ = None`; called as `(*s).alt_speeds_.rw19b_forget_scheduler_record()` in G32c.

## Base mutations (S0): killed 8/8
Applied by script (`mut.py`, exact-text edit), run with `scripts/dev.sh cargo test -p libtransmission --lib -- rw19b`
in the Linux dev container, then the file restored from its saved copy (the worktree's session_alt_speeds.rs carries
the uncommitted hook, so not `git checkout`); `git status` after each run shows only the two S0 files. Log:
`ci-logs/A92-S0-mutations.log` (diff of each mutation, failing tests, assert output, rc). Lines are of this commit.

| M | mutation | killed by (failing assert line) | snapshot under the mutation |
|---|---|---|---|
| M32a | `set_weekdays`: field write moved below `update_scheduler()` | G32a :1279 (also G32b :1305, G32c :1338, Miri setter :1573) | `Some([])` |
| M32c | `tr_sessionUseAltSpeed`: `set_active` queued via `queue_session_thread` | G32b :1305 (also G32c :1338) | `Some([(t,f,t)])` |
| M32e | `check_scheduler`: `scheduler_set_is_active_to_ = Some(active)` removed | G32c :1338 | 5 records, last (t,f,t) |
| M32f | `on_now_timer`: `alt_speeds_.check_scheduler()` removed | G32c :1338 | `[R1, R2]` |
| M32h | `load`: forced `set_active__2` moved above `update_scheduler` | G32d :1376 | `[(f,f,f),(t,f,t)]` |
| M35a | `Blocklists::load`: emit moved above `blocklists_ = load_folder(..)` | G35a :1439 | `(true, [(t,f)])` |
| M35b | `update_primary_blocklist`: emit moved above the push | G35b :1473 | `(1, [(t,f)], 0, [(t,f)])` |
| M26a | `Cache::read`: `flush_range` call removed | G26b :1527 | bytes [0 x8, 5A x8], `len()` 1 |

Every kill reason is the one the design states (sec. 4). No golden needed a fix. (The log's G26b line is 1522: it was
recorded before `cargo fmt` re-wrapped two statements above the assert; the assert is :1527 in this commit.) The M32a run's Miri-setter line 1567 is :1573 here (same fmt shift); its message is lost in interleaved output; that kill is supplementary, G32a :1279 is the design's.

## Miri (base)
`MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` (Linux dev container, nightly miri ac8310ba64 2026-11-09,
`-Zmiri-disable-isolation`); rows in `ci-logs/A92-S0-miri.log` (the run's lines of `ci-logs/miri-p4.log`, which was
restored to HEAD). Result on the base: **4 of 4 Stacked Borrows UB, each the one the design predicts** (script rc 1,
"failing rows=4 known=0"). Every error is "not granting access to tag .. because that would remove [Unique for ..]
which is strongly protected (i.e. it is in use as a function argument)":

| test (line) | stage | access | protected argument |
|---|---|---|---|
| `rw19b_miri_alt_setter_reads_owner` (1543) | S1 | stub read through the raw root, rw18_regress.rs:1156 (`Rw19AltStub`) via set_active__2 :686 <- set_active :459 <- check_scheduler :647 <- update_scheduler :618 <- set_weekdays :408 | `set_weekdays(&mut self)` session_alt_speeds.rs:404 |
| `rw19b_miri_alt_use_alt_speed_reads_owner` (1582) | S1 | the same read, via set_active__2 :686 <- set_active :459 | `set_active(&mut self)` :455 |
| `rw19b_miri_alt_mediator_reenters` (1633) | S1 (32c) | inner mediator call reborrows the stub from the Box, session_alt_speeds.rs:686 (inner set_active__2 <- stub's `(*owner).set_active` :1620 <- outer :686 <- `load` :567) | the outer stub `&mut self`, rw18_regress.rs:1611 |
| `rw19b_miri_blocklists_load_emit_reads_through_raw` (1656) | S3b | observer read through the raw root, rw18_regress.rs:1664, inside `changed_.emit` blocklist.rs:1259 | `Blocklists::load(&mut self)` blocklist.rs:1252 |

The setter test reaches `is_active_minute` (Miri's `localtime_r` shim works with isolation off), so all three alt tests
are kept. `rw19b_miri_alt_setter_reads_owner` sets begin 0 / end 0 besides "scheduler on, days 0": with the default
window (not every minute) the decision at time 0 would depend on the time zone and might not reach the mediator.
Stub: `Rw19bReenterStub.owner` is `Rc<Cell<*mut ..>>` (design: `Cell<*mut ..>`), because the stub is moved into the
object's Box before the object's address exists, so the test sets the owner afterwards through the shared `Rc` (the
A88 `Rw19AltStub` form); `done` is a plain `Cell<bool>` as designed. The outer call is `tr_session_alt_speeds::load(p,
Settings::default())` as r3 N1 requires. Under `cargo test` (no Miri) all four pass (`rw19b` run above).

## Tests
- Before (base, filters `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache inout move c37 tb17 rw19b`):
  `test result: ok. 295 passed; 0 failed; 0 ignored; 0 measured; 1393 filtered out` (`ci-logs/A92-S0-before.log`).
- After (same filters): `test result: ok. 306 passed; 0 failed; 0 ignored; 0 measured; 1393 filtered out` (295 + the 11 `rw19b`) (`ci-logs/A92-S0-after.log`).
- `rw19b` alone, after: `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1688 filtered out`
  (`ci-logs/A92-S0-rw19b.log`).
- `cargo fmt --all --check` rc 0 (after one `cargo fmt --all`, which only re-wrapped three new statements);
  `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0; `scripts/count-unsafe.sh` rc 0.

## Unsafe (scripts/count-unsafe.sh, base f61a16e7 -> this commit)
- tests/rw18_regress.rs 33 -> 66 (+33; SAFETY 33 -> 66). No other file changes; production 0 (session_alt_speeds.rs
  8 -> 8, the hook has no unsafe). TOTAL unsafe 1810 -> 1843, SAFETY 1868 -> 1901.
- Within the booked S0 range Δt +24..+34 (sec. 5, 8). Base measured at f61a16e7 with the same script: TOTAL 1810.
