# BUG-109 run plan (worker 109-C109; nothing here has been run)

Branch A106-C109 (base fdbc0fde; spec commit 4758aa63, design r4 in `BUG-109-design.md`):
- T1 `496e6e18` tests: `tests/bug109_regress.rs` (A1-A4, B1, N1, D1, G0, G1, S1), the `tests/mod.rs` line, the `cfg(test)` flag `SESSION_THREAD_PANIC_ABORTS` + `session_thread_panic_aborts()`, `pub(crate) struct ClosePromiseGuard` + `new_for_test`.
- F2 `c0d9e604` fix: spawn closure (mark, hook, backstop), `install_session_thread_panic_hook`, `session_thread_panicked`, `resume_unwind_or_abort`, `shim/conc.rs` `AsyncFuture::get`, guard no-set, `run_in_session_thread_r`, `tr_sessionClose` refused post + `# Safety`.
- T3 `3fe41677` tests: `session::init_hooks` (H2, cfg(test)) and T1, I1.
- F4 `45ec0e59` fix: `tr_sessionInit` / `tr_sessionSet` notice a dropped done Sender.
- then the records commit (DEV session_thread.018, session.629, session.630, session.618 sentence, PLAN BUG-109) and this plan.

All commands run from the worktree root `/Users/amartins/Desktop/1um/rusty-transmission/target/wt/A106-C109` (after `git checkout` of the commit named), with a heavy slot (`mkdir` of the slot, `rmdir` after), at least 20 GiB free, foreground only. Container runs go through `scripts/dev.sh` (mounts the worktree at `/w`). No shell loops on the host; a repeat is an in-container script. Logs go to `docs/audit/batches/A106/` (prefix `C109-`) and are committed. The child cases are Linux-only: they run only in the container, never on the macOS host (a child dies of SIGABRT; the parent asserts it).

`<T>` below is `tests::bug109_regress`. Helper for a mutation (one literal old/new text, must occur once; revert with `git checkout -- <file>`):
`python3 -I -c "import sys;p,a,b=sys.argv[1:];s=open(p).read();assert s.count(a)==1,s.count(a);open(p,'w').write(s.replace(a,b))" <file> '<old>' '<new>'`
(the multi-line texts are given with `\n`; use `$'...'` quoting).

## 1. Base failures (test commits on the base code)
- T1 at `496e6e18`: `scripts/dev.sh cargo test -p libtransmission --lib <T>` -> `C109-base-bug109.log`. Expected: A1-A4, B1, N1, D1 fail (child exit 101: the child's `drop(st)` re-raises, or A4 hangs and is killed at 60 s "hung"); G1 fails (promise set during the unwind); S1 debug hangs, killed at 60 s; G0 passes.
- T3 at `3fe41677` (F4 absent): same command, filter `<T>::t1_ <T>::i1_` (two runs, or `<T>`) -> `C109-base-t1i1.log`. Expected in debug: T1 and I1 fail (exit 0, no SIGABRT); everything else as at head of F2.

## 2. Head, debug and release (the new module)
At `A106-C109` head:
- `scripts/dev.sh cargo test -p libtransmission --lib <T> -- --list` -> every case listed (`C109-list.log`); the run log shows `test tests::bug109_regress::i1_session_init_dropped_closure ... ok` and every other case `ok`.
- debug: `scripts/dev.sh cargo test -p libtransmission --lib <T>` -> `C109-head-debug.log`.
- release (review M3: the release forms of S1, T1, I1 and mutation M5): `scripts/dev.sh cargo test -p libtransmission --release --lib <T>` -> `C109-head-release.log`. In release S1 expects success and `bug109-S1: second close returned`, T1 `bug109-T1: returned`, I1 exit 0 and `bug109-I1: returned`; the abort cases A1-A4, B1, N1, D1 still die of SIGABRT.
- repeat (flake check): the debug command twice more, each its own foreground command (`C109-head-debug-r2.log`, `C109-head-debug-r3.log`).
- ASan: `scripts/asan.sh test <T>` is the cell gate's job; the child is the same ASan binary (no `handle_abort`, so SIGABRT).

## 3. Mutations (container; debug unless stated; each: apply, run, record the failing test names in `C109-M<k>.log`, `git checkout -- <file>`)
Run line for each: `scripts/dev.sh cargo test -p libtransmission --lib <T>` (add `--release` for M5).
- M1 hook never installed. File `crates/libtransmission/src/session_thread.rs`. Old `    static HOOK: std::sync::Once = std::sync::Once::new();\n    if !session_thread_panic_aborts() {`, new `    static HOOK: std::sync::Once = std::sync::Once::new();\n    if true {`. Must fail: A1, A2, A3 (`-unwound` appears; still SIGABRT via the backstop). (M11 also.)
- M2 backstop returns. Same file. Old `                std::mem::forget(payload);\n                session_thread_panicked();\n            }\n        }));`, new `                std::mem::forget(payload);\n            }\n        }));`. Must fail: B1.
- M3 hook aborts on every thread. Same file. Old `if SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {\n                session_thread_panicked();`, new `if true {\n                session_thread_panicked();`. Must fail: N1 (BUG-109 line before `4 caught`).
- M4 guard without the check. `crates/libtransmission/src/session.rs`. Old `        if std::thread::panicking() && crate::session_thread::session_thread_panic_aborts() {`, new `        if false {`. Must fail: G1. **M4b** new `        if std::thread::panicking() {`: must fail G0 (and `tests::bug102_regress::bug102_panicking_late_done_still_releases_close` hangs: run it too, bound 60 s).
- **M5 (release)** `tr_sessionClose` without the early return. `session.rs`. Old `    if !posted {\n        return;\n    }\n    closed_future.wait();`, new `    closed_future.wait();`. Run with `--release`. Must fail: S1 release form (the nested close waits on a promise nobody sets: "hung" after 60 s). No debug killer exists (`TR_ASSERT_MSG` aborts first in debug).
- M6 `tr_sessionSet` ignores the Err again. `session.rs`. Old `    let done = done_rx.recv().is_ok();\n    TR_ASSERT_MSG!(done, b"tr_sessionSet: the settings closure was dropped without running");`, new `    let _ = done_rx.recv();`. Debug. Must fail: T1 (exit 0, no SIGABRT).
- M7 same in `tr_sessionInit`. Old `    let done = done_rx.recv().is_ok();\n    TR_ASSERT_MSG!(done, b"tr_sessionInit: initImpl's closure was dropped without running to its end");`, new `    let _ = done_rx.recv();`. Debug. Must fail: I1.
- M8 `crates/libtransmission/src/shim/conc.rs`. Old `.unwrap_or_else(|payload| crate::session_thread::resume_unwind_or_abort(payload))`, new `.unwrap_or_else(|payload| std::panic::resume_unwind(payload))`. Must fail: D1 (`bug109-D1-unwound` appears).
- M9 `resume_unwind_or_abort` without the mark check. `session_thread.rs`. Old `    if session_thread_panic_aborts() && SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {`, new `    if session_thread_panic_aborts() {`. Must fail: N1 (abort at the 4th case, before `4 caught`).
- M10 hook calls `previous` after the abort. `session_thread.rs`. Old `            previous(info);\n            // try_with: false while the thread's locals are being destroyed (a panic there aborts in std anyway)\n            if SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {\n                session_thread_panicked();\n            }`, new `            if SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {\n                session_thread_panicked();\n            }\n            previous(info);`. Must fail: A1 (no panic message in stderr), also A2, A3, D1.
- M11 mark not set. `session_thread.rs`. Old `            SESSION_THREAD_MARK.with(|m| m.set(true));`, new `            let _ = &SESSION_THREAD_MARK;`. Must fail: A1, A2, A3 (the hook does not abort; the backstop does: `-unwound` appears).

## 4. Record steps (output into `BUG-109-note.md`, commit it)
- `grep -rn "SESSION_THREAD_PANIC_ABORTS\|init_hooks\|new_for_test" crates/`: every definition under `#[cfg(test)]`; the only non-test-file read is inside the `#[cfg(test)]` arm of `session_thread_panic_aborts()`; the only store is in `bug109_regress.rs`.
- `grep -rn "TR_BUG109_CHILD" crates/`: only `src/tests/bug109_regress.rs`.
- `grep -n "process::abort" crates/libtransmission/src/session_thread.rs`: one hit (in `session_thread_panicked`).
- nm, in the container, on a release build (`scripts/dev.sh cargo build --release -p transmission-daemon`, then):
  `scripts/dev.sh bash -c 'nm -C target/release/transmission-daemon | grep -c "SESSION_THREAD_PANIC_ABORTS\|init_hooks\|new_for_test"'` -> 0;
  `scripts/dev.sh bash -c 'nm -A target/release/deps/liblibtransmission-*.rlib 2>/dev/null | grep -c "SESSION_THREAD_PANIC_ABORTS\|init_hooks\|new_for_test"'` -> 0;
  positive control on the same two inputs: `grep -c "session_thread_panicked\|install_session_thread_panic_hook"` must print at least 1 (a stripped binary or an nm error would print 0 for both greps). If the symbols are inlined away in the binary, the rlib control decides; the compile is the real proof (a non-test build fails on any reference to a `#[cfg(test)]` item).
- `git grep -n -E 'resume_unwind|catch_unwind|AssertUnwindSafe' HEAD -- crates tools`: every production hit is P1-P8 of design r3.3, plus the backstop's `#[cfg(test)]` re-raise and the `resume_unwind` inside `resume_unwind_or_abort`; no new re-raise on the session thread.

## 5. Module tests (head; debug, container; counts equal to the base)
`scripts/dev.sh cargo test -p libtransmission --lib <filter>` for each filter, one log each (`C109-mod-<name>.log`): `session_thread::` (T9, T10, R1, RV9), `session::` (session.rs tests; they call tr_sessionInit/tr_sessionSet), `timer`, `ev_loop`, `announcer_udp`, `shim::conc` (r3: `AsyncFuture::get`), `tests::bug100_regress`, `tests::bug102_regress`, `tests::bug102b_regress`, `tests::bug98_panic_regress` (P98a/P98b), `tests::bug97_regress`, `tests::bug99_regress`, `tests::rw31f_ev_loop_unit`, `tests::handshake_test`. The daemon's close loops (production form, hook installed): `scripts/dev.sh cargo test -p daemon --test rw31e_daemon --test rw25_daemon`.
Miri (`scripts/miri.sh` is locked; direct form, the sysroot and native lib of `target/linux-nightly` as in the BUG-108 plan): G0 and P98a/b, Stacked Borrows and Tree Borrows: `scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly bash -c 'export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot; nat=/w/target/linux-nightly/native; MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat/libtrnative.so" cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact tests::bug109_regress::g0_guard_sets_during_an_unwind_in_default_mode tests::bug98_panic_regress::p98a_drop_of_a_timer_whose_callback_panicked tests::bug98_panic_regress::p98b_handle_drop_after_a_panicking_callback'` and the same with `-Zmiri-tree-borrows` added to MIRIFLAGS; logs `C109-miri-sb.log`, `C109-miri-tb.log`. (The child cases are `not(miri)`.)

## 6. Format, line check, devcheck, unsafe count
- fmt: `scripts/dev.sh cargo fmt --all --check` (rc 0 expected; `bug109_regress.rs` was run through rustfmt, the other files are hand-formatted; a diff in a touched file is applied with `scripts/dev.sh rustfmt --edition 2021 <file>` and amended into the matching commit). Log `C109-fmt.log`.
- line-check: `scripts/ci-inner.sh` step [e] (`line-check` over the translated files): session.rs and session_thread.rs keep every `//|` line (none touched); `bug109_regress.rs` has none. Expected no change. Run in the container: `scripts/dev.sh bash -c 'cargo build -p line-check && <step [e] invocation of scripts/ci-inner.sh>'`. Log `C109-line-check.log`.
- devcheck (host, already run for the records commit): `rsync -a --exclude=.git /Users/amartins/Desktop/1um/rusty-transmission/upstream/ /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A106-C109/upstream/` then `python3 tools/devcheck/devcheck.py /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A106-C109` -> `docs/audit/batches/A106/C109-devcheck.log`.
- count-unsafe (host): `scripts/count-unsafe.sh` after rustfmt -> `C109-count-unsafe.log`. Production: -1 against the base (tr_sessionClose's outer block removed; no new `unsafe` in session_thread.rs, session.rs or conc.rs); the test file adds counted blocks (tr_sessionClose x4, tr_sessionSet, `run_in_session_thread`, `EvLoop::run`), each with a `// SAFETY:` line directly above; the missing-SAFETY check must stay clean (rc 0). Compare with the script run on `fdbc0fde`.
- Gate (COORD): full `scripts/asan.sh test`, G0 and the difftest-peer gate (the hook chains after difftest's `install_panic_hook`; `PANICMSG` records must be unchanged).
