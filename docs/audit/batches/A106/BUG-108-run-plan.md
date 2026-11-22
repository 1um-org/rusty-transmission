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
    MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat/libtrnative.so $f -Zmiri-many-seeds=0..32 -Zmiri-preemption-rate=0.1" \
      cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact tests::bug108_regress::bug108_stack_promise_freed_after_get tests::bug108_regress::bug108_stack_promise_freed_after_poll
  done' 2>&1 | tee docs/audit/batches/A106/BUG-108-miri-many-seeds-base.log
```
(`NIGHTLY` is defined in the dev image env, as miri.sh relies on; the `for` runs inside the container, not on the host. If `-many-seeds` and `-preemption-rate` together are refused, run once with each.) Expected: at least one seed fails with the protector error. If none fails at rate 0.1, raise `ROUNDS` in bug108_regress.rs (a test change, own commit) and report; do not edit scripts/miri.sh (Track B).

## 2. Head pass (fix commit and records commit)
`git checkout A106-D108`, then the same two miri.sh runs, logs `BUG-108-miri-sb-after.log` and `BUG-108-miri-tb-after.log`, plus the same many-seeds command (log `BUG-108-miri-many-seeds-after.log`; every seed must pass). Expected: both tests `clean`, `failing rows=0`.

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
