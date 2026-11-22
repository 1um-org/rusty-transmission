# BUG-108 run plan (worker 109-C108; nothing here has been run)

Branch A106-D108: test commit cf27c03d (tests/mod.rs line + bug108_regress.rs), fix commit e21699f7 (shim/conc.rs), records commit after it.
All commands run from the worktree root `/Users/amartins/Desktop/1um/rusty-transmission/target/wt/A106-D108` with a heavy slot taken (`mkdir` of the slot, `rmdir` after) and at least 20 GiB free. Foreground only. Logs go to `docs/audit/batches/A106/` and are committed.

## 0. Miri sysroot and native library (once)
`scripts/miri.sh` builds the Miri sysroot and `libtrnative.so` under `target/linux-nightly` on its first run and exports its own MIRIFLAGS, so the many-seeds fallback below calls cargo miri directly (inside `scripts/dev.sh`, same env as miri.sh). If the sysroot already exists in the worktree's target dir, skip this; otherwise any `scripts/miri.sh bug108_regress` run (step 1) creates it.

## 1. Base failure (test commit with the fix reverted)
Make the base: `git checkout cf27c03d` (detached, test commit only; conc.rs still the old `&mut self`). Then:
- SB: `scripts/miri.sh bug108_regress 2>&1 | tee docs/audit/batches/A106/BUG-108-miri-sb-base.log`
- TB: `MIRI_TREE=1 scripts/miri.sh bug108_regress 2>&1 | tee docs/audit/batches/A106/BUG-108-miri-tb-base.log`

Expected: T1 and/or T2 classified `UB: ... protected ...` (SB: "not granting access ... strongly protected" at `Promise::drop` or the dealloc; TB: protected deallocation). The per-test output is in `target/linux-nightly/miri-out/tests__bug108_regress__*.txt`; copy the failing ones next to the logs.

If a test is `clean` on the default seed (miri.sh does not set a seed), run the fallback, still on cf27c03d. Inside the container, the `NIGHTLY`, sysroot and native lib are those of miri.sh:
```
scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly bash -c '
  export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
  nat=/w/target/linux-nightly/native
  for f in "" "-Zmiri-tree-borrows"; do
    MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat/libtrnative.so $f -Zmiri-many-seeds=0..64" \
      cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact tests::bug108_regress::bug108_stack_promise_freed_after_get tests::bug108_regress::bug108_stack_promise_freed_after_poll
  done' 2>&1 | tee docs/audit/batches/A106/BUG-108-miri-many-seeds-base.log
```
(`NIGHTLY` is defined in the dev image env, as miri.sh relies on; the `for` runs inside the container, not on the host. If `-many-seeds` and `-preemption-rate` together are refused, run once with each.) Expected: at least one seed fails with the protector error. If none fails over 64 seeds at the default rate, try `-Zmiri-many-seeds=0..64 -Zmiri-preemption-rate=0.005` once, then raise `ROUNDS` in bug108_regress.rs (a test change, own commit) and report; do not edit scripts/miri.sh (Track B).

## 2. Head pass (fix commit and records commit)
`git checkout A106-D108`, then the same two miri.sh runs, logs `BUG-108-miri-sb-after.log` and `BUG-108-miri-tb-after.log`, plus the same many-seeds command (default rate) (log `BUG-108-miri-many-seeds-after.log`; every seed must pass). Expected: both tests `clean`, `failing rows=0`.

## 3. Native run
`scripts/dev.sh cargo test -p libtransmission --lib tests::bug108_regress` (both tests pass natively, base and head; they are not ASan tests). Log `BUG-108-native.log`.

## 4. Module tests (head), native in the container
Conc shim and the callers of `Promise`/`Future` (8 users, design sec. 3):
```
scripts/dev.sh cargo test -p libtransmission --lib shim::conc
scripts/dev.sh cargo test -p libtransmission --lib tests::b67_sh_golden     # golden hash unchanged (user 8)
scripts/dev.sh cargo test -p libtransmission --lib tests::web_test          # user 7
scripts/dev.sh cargo test -p libtransmission --lib port_forwarding_upnp     # users 3, 4 (module and its tests)
scripts/dev.sh cargo test -p libtransmission --lib session                  # users 1, 2 (session, session_thread, tests::session_test, tests::bug100/101/102*)
scripts/dev.sh cargo test -p libtransmission --lib verify                   # shim Condvar user (part 2), unchanged code
```
Also `tests::bug102_regress` and `tests::bug102b_regress` (the close paths): they are inside the `session` filter only by name prefix; run them by name too. Log each to `BUG-108-mod-<name>.log`. All must pass with counts equal to the base.

## 5. Format, line check, unsafe count
- fmt (container; no rustfmt on the host): `scripts/dev.sh cargo fmt --all --check` (expected rc 0; the files were hand-formatted). If it shows a diff in conc.rs or bug108_regress.rs, apply `scripts/dev.sh rustfmt --edition 2021 <file>` and amend into the matching commit.
- line-check: `scripts/ci-inner.sh` step [e] builds `tools/line-check` and checks translated files. conc.rs and bug108_regress.rs carry no `//|` lines (conc.rs is a shim, the test is not translated), so the expected result is no change. Run it in the container: `scripts/dev.sh bash -c 'cargo build -p line-check && <the step [e] find/line-check invocation of scripts/ci-inner.sh lines 27-52>'`.
- count-unsafe: `scripts/count-unsafe.sh` (host, python). It skips `crates/*/src/shim/**` (script header and `rel[3] == "shim"`), so the two new shim unsafes (the `&*self.cell.get()` block and `unsafe impl Sync for Promise`) are not in the script total; they are booked only in DEV shim.conc.002 ("Unsafe in shim +2"). The test file adds one counted `unsafe` block (the `(*p.get()).set_value(42)` in bug108_regress.rs, with its `// SAFETY:` above), so the script total is +1 against the base `c637cc2f` (compare with a run of the script on that commit) and the script's missing-SAFETY check must stay clean (rc 0). Log `BUG-108-count-unsafe.log`.

## 6. Devcheck (already done on the host for the records commit)
`docs/audit/batches/A106/C108-devcheck.log`.

## 7. Parts 2 and 3 (Condvar::notify_all, Mutex::release; added by worker 109-C108b; nothing here has been run)
Commits on A106-D108: part 2 test 5d1bf609 (tests/bug108_condvar_regress.rs), fix b9b80d84 (Condvar); part 3 test 60924a3a (tests/bug108_mutex_regress.rs), fix 04451801 (Mutex::release); records commit after them. Same conditions as above (heavy slot, 20 GiB, foreground). Bases are detached checkouts of the test commit with the fix reverted: part 2 base = `git checkout 5d1bf609`; part 3 base = `git checkout 60924a3a` (conc.rs there already has part 2's fix, which is the intended state: part 3's test needs only the Mutex unfixed). Head = `git checkout A106-D108`.
- Default seed, SB and TB, per part: `scripts/miri.sh bug108_condvar_regress` and `MIRI_TREE=1 scripts/miri.sh bug108_condvar_regress`; same with `bug108_mutex_regress`. Logs `BUG-108-miri-{sb,tb}-{base,after}-{condvar,mutex}.log`.
- Rates (review M2; a high rate makes a hit almost impossible, because the waiter must then run unpreempted to the free: per round P is about k*p*(1-p)^N, best near p = 1/N). Part 1 (section 1): default rate (0.01), many seeds, expected to hit at some seeds (N a few hundred terminators; S2 halved it); never 0.1. Part 2 (T1, T2): two preemptions (waiter between its user unlock and the internal lock, notifier between the internal unlock and the `self.cv` read) then N about 100 to the free, so P is about p^2*(1-p)^100, best near p = 0.02 (about 0.01 to 0.03); expected to hit at some of 64 seeds at 0.02, doubtful at the default rate; 0.1 would give (0.9)^100, about 3e-5, so not used. Part 3 (T1): one preemption (releaser between the internal unlock and the `self.cv` read, a few terminators) while the main thread, woken by that unlock, runs lock, unlock and the free (N about 60), best near p = 0.015 to 0.02: expected to hit at some of 64 seeds at 0.02, possible at the default rate. Where a test never hits, report it; do not raise the rate above 0.05.
- Fallback (cargo miri directly, as section 1; parts 2 and 3 at rate 0.02, part 1 at the default rate; run on each base and on head, the `for` inside the container):
```
scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly bash -c '
  export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
  nat=/w/target/linux-nightly/native
  for f in "" "-Zmiri-tree-borrows"; do
    MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat/libtrnative.so $f -Zmiri-many-seeds=0..64 -Zmiri-preemption-rate=0.02" \
      cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact tests::bug108_condvar_regress::bug108_condvar_freed_after_wait tests::bug108_condvar_regress::bug108_condvar_freed_after_wait_any tests::bug108_mutex_regress::bug108_mutex_freed_after_release
  done' 2>&1 | tee docs/audit/batches/A106/BUG-108-miri-many-seeds-p23-<base|after>.log
```
Expected: on a base at least one seed fails (UB on the freed Box, or the deallocation under the `&self` protector); on head every seed passes. If the part 3 test still fails on head only with a protector report on `release`'s `&Mutex`, report it: the Mutex then needs part 2's one-UnsafeCell form (not applied; owner ruled 0 unsafe).
- Native, head: `scripts/dev.sh cargo test -p libtransmission --lib tests::bug108_condvar_regress tests::bug108_mutex_regress` (pass on base and head); modules: `shim::conc`, `tests::b67_sh_golden` (golden hash unchanged), `verify`, `session_thread`, `session`. Log `BUG-108-p23-native.log`.
- fmt and count-unsafe as section 5: conc.rs is a shim (+2 uncounted for part 2, 0 for part 3); bug108_condvar_regress.rs adds 1 counted block (notify_through) and bug108_mutex_regress.rs 1 (the `lock` through the raw pointer), so +2 counted on top of part 1's +1 against `c637cc2f`; the SAFETY check must stay clean.

## 8. Part 3 root fix (OWNER ruling after R108b; written by worker 110-C108; nothing here has been run)
Part 3 head is now commit 579f9f8c (Mutex fields in one UnsafeCell as part 2, release under the internal guard), on top of 04451801; this section replaces the part 3 "Expected" and fallback sentences of section 7 (the "report it, needs the one-UnsafeCell form" clause is done). Part 2 record: base UB shown under SB (seed 84); under TB not shown by a run. Build recipe as in `handover/worker-109-R108b.md` (uncommitted `git apply` of docs/audit/batches/A106/BUG-95-locked-lines.patch and S4-locked-lines.patch, both needed for the test tree to compile; base = conc.rs from `git show <test commit>:crates/libtransmission/src/shim/conc.rs`: part 1 cf27c03d, part 2 5d1bf609, part 3 60924a3a; revert the patches and miri.sh's append to ci-logs/miri-p4.log before committing). The `for` runs inside the container only. Run, in order:
1. Part 3 head (A106-D108 at 579f9f8c), many seeds 0..63 at `-Zmiri-preemption-rate=0.02`, SB and TB, tests `bug108_mutex_freed_after_release` plus part 2's two tests: every seed clean, seed 55 included (the old failure). Logs `BUG-108-miri-many-seeds-p3-root-{sb,tb}-after.log`. A failure: stop, keep the log, report the FAILING SEED line.
2. Part 2 head: 64 seeds (0..63) at rate 0.02, SB and TB, the two condvar tests: clean. Logs `BUG-108-miri-many-seeds-p2-after-{sb,tb}.log`.
3. Part 3 base reference (test commit 60924a3a conc.rs, Mutex unfixed): same flags, SB and TB; record which seeds fail and which flavor (UB on SB and/or TB; if a flavor shows none, say "not shown by a run"). Log `BUG-108-miri-many-seeds-p3-base-{sb,tb}.log`.
4. Native, head: `scripts/dev.sh cargo test -p libtransmission --lib tests::bug108_regress`, `tests::bug108_condvar_regress`, `tests::bug108_mutex_regress` (each passes natively). Log `BUG-108-p3root-native.log`.
5. Module tests, head: `shim::conc`, `tests::b67_sh_golden`, `verify`, `session_thread`, `session`, `tests::web_test`, `port_forwarding_upnp`, `tests::bug102_regress`, `tests::bug102b_regress`: counts equal to the base. Logs `BUG-108-p3root-mod-<name>.log`.
6. `scripts/dev.sh cargo fmt --all --check` (rc 0); `cargo run -p line-check` (no change: conc.rs has no `//|` lines); `python3 tools/devcheck/devcheck.py .` (rc 0; host run at 579f9f8c: C108b-devcheck.log, findings 0); `scripts/count-unsafe.sh` (script total +3 counted against `c637cc2f`, one per test file; it skips shim/; missing-SAFETY check clean). Shim figure, by `grep -c unsafe crates/libtransmission/src/shim/conc.rs`: 11 at 04451801, 13 at 579f9f8c (the two new lines are `unsafe impl Sync for Mutex` and the `&*self.0.get()` read in `Mutex::inner`, each with its `// SAFETY:` line directly above).
Update PLAN BUG-108 and DEV shim.conc.002/.003/.004 from "written, not run" to the run results only after these pass.
