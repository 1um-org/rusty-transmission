# VR5l: verification of RF5l-1 (15dccb3) against D-141 (a)-(e), with 5l evidence

Role verifier (V), brief docs/phase2/w5-briefs.md. Commit 15dccb3 touches crates/daemon/src/daemon.rs (+194/-, every changed line read via `git show 15dccb3`, none sampled), crates/daemon/src/daemon_posix.rs, DEVIATIONS.md, RF5l-1-applied.md and ci-logs/ci-run-p2w5-RF5l-1.log, smoke-p2w5-RF5l-1.log. Reviews read: R5l-1, R5l-2, R5l-3 (finding list checked against D-141). Evidence under the D-064 lock (scratchpad/cargo.lock, taken and released per block), foreground, cargo via `scripts/dev.sh timeout 1500`. No sub-agent. Files edited: this report and ci-logs/*-p2w5-5l-final.log only.

## Verdict

**REJECT** (0 wrong-behaviour, 1 rule-violation, 1 cosmetic). Code meets D-141 (a)-(e). Two text fixes remain, no code change.

| Item | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| (a) nine members take raw `this: *mut tr_daemon`: reopen_log_file daemon.rs:842, report_status :899, periodic_update :928, reconfigure :1583, stop :1661, start :1673; setup_signals daemon_posix.rs:116, cleanup_signals :209, spawn :243 | SIGN-OFF | 0 | 0 | 0 |
| (a) one raw pointer derived once: tr_main daemon.rs:2199 `let this = &mut daemon`, passed to init via `(*this)`, spawn :2214, handle_error :2220; callbacks daemon.rs:791, 803 and daemon_posix.rs handle_signals reconfigure/stop pass the same pointer from event_new/RPC arg | SIGN-OFF | 0 | 0 | 0 |
| (a) parse_args map: `map` re-derived per iteration (daemon.rs:1088), not used after the 'e' call at :1192, which passes `self` as raw | SIGN-OFF | 0 | 0 | 0 |
| (a) start: config_dir_/settings_ are no longer bound to locals; every use is a short place through `this` (e.g. :284, :295, :316, :321, :350, :355, :368); `settings_map` Option (:355) not used after :357 | SIGN-OFF | 0 | 0 | 0 |
| (a) watchdir `dir` (:1916-1919) borrows settings_ across Watchdir::create (:1921-1922); create does not take the receiver and handler captures only `session` | SIGN-OFF | 0 | 0 | 0 |
| (a) setup_signals stores caller's raw pointer: daemon_posix.rs event_new call passes `this as *mut c_void` (no cast from a temporary &mut) | SIGN-OFF | 0 | 0 | 0 |
| (a) SAFETY notes: receiver notes, setup_signals, periodic/stop/reconfigure callers match the real call graph (checked by grep: reopen_log_file only from parse_args and reconfigure; report_status only from periodic_update) | SIGN-OFF except daemon.rs:441 (below) | 0 | 0 | 0 |
| (a) signature changes are rule form: no DEV row needed | SIGN-OFF | 0 | 0 | 0 |
| (a) DEV daemon.156 row text (DEVIATIONS.md:1211) still says "map ... is kept as a raw *mut tr_variant__Map and re-borrowed per iteration" and that the map is held across reopen_log_file; the code no longer does this (daemon.rs:1088). The row is the ledger text for the deviation | **REJECT** | 0 | 1 | 0 |
| (a) SAFETY daemon.rs:441 says "Usage is a static"; Usage is `const Usage: &CStr` (daemon.rs:284). Same wording error R5l-1 F2 asked to fix; RF replaced it with another wrong kind | cosmetic (fix with the row above) | 0 | 0 | 1 |
| (b) block-form if-init: deadline block daemon.rs:1725-1729 (`{` at :1725/:1727 block), dir block :1904-1906, tr_main error block :2208-2210; grep of `if ...; ... {` in both files finds no other if-init. `while { c = ...; ... }` at :442 is a while-condition, not an if-init, outside D-141 (b) | SIGN-OFF | 0 | 0 | 0 |
| (b) stderr: extern decl daemon.rs:15-18; every use site tagged `[deviation: daemon.251]`: :771, :880, :2147 (grep); DEV daemon.251 locators `15, 771, 880, 2147` match | SIGN-OFF | 0 | 0 | 0 |
| (c) DEV daemon.250 locator `upstream/libtransmission/utils.h:83` (`#define tr_main main` at utils.h:83, verified); text unchanged | SIGN-OFF | 0 | 0 | 0 |
| (d) cosmetics R5l-1 F1 (tr_logGetQueue, daemon.rs:751/758 real call), F2 (Options const promotion; Usage wording see above), F3 (indent :445-452), R5l-3 F4 (:1925 default-arg comment), F5/F6 SAFETY texts | SIGN-OFF (F2 wording see above) | 0 | 0 | 0 |
| (e) `shim::strings::c_str(MyName)` unchanged, no DEV | SIGN-OFF | 0 | 0 | 0 |
| (f) trailer per D-096 | see commit below | | | |
| Nothing else changed behaviour: the 194 changed lines in daemon.rs and daemon_posix.rs read; parse_args null check (:1064) is the same test as the old match; settings_map unwrap removal is equivalent (every later use unwraps after the is_none return); the `if c == b'g'` and block re-indent are whitespace | SIGN-OFF | 0 | 0 | 0 |
| No `//|` or `//@` line changed: grep of the diff for `^[-+]//[|@]` gives 0 lines; line-check of both files OK | SIGN-OFF | 0 | 0 | 0 |
| R5l findings coverage: R5l-1 F1-F4 (D-141 (c)(d)), R5l-2 F1 (a), COORD 2 (e), R5l-3 F1 (a), F2/F7 (b), F3 (b), F4-F6 (d); no finding left open | SIGN-OFF | 0 | 0 | 0 |
| RF5l-1-applied.md locator `daemon.rs:762` for the tr_logGetQueue SAFETY: the text is at :758 | cosmetic, noted | 0 | 0 | 0 |

### Required fixes (for the next RF, text only)

1. DEVIATIONS.md:1211 (daemon.156): replace "map (a pointer into settings_) is kept as a raw *mut tr_variant__Map and re-borrowed per iteration, because reopen_log_file takes &mut self while map is live" with the current form: the map is re-derived from settings_ at the top of each iteration, and case 'e' passes the raw receiver to reopen_log_file with map not used after it. Locator stays 1086.
2. crates/daemon/src/daemon.rs:441: "Usage is a static and Options is a const ..." becomes "Usage is a const `&CStr` (:284) and Options is a const (:369) whose `Options.as_ptr()` is constant-promoted, so both pointers stay valid ...".

After these, re-run only the line-check of daemon.rs (text change in a comment) and the fmt check; no CI rerun is needed for comment and ledger text.

## Evidence (5l, D-104 lock, foreground)

| Step | Command | Result | Log |
|---|---|---|---|
| fmt | `scripts/dev.sh timeout 1500 cargo fmt --all --check` | rc=0 | ci-logs/fmt-p2w5-5l-final.log |
| build | `... cargo build --workspace --all-targets` | rc=0, Finished | ci-logs/build-p2w5-5l-final.log |
| build daemon bins | `... cargo build -p daemon --bins` | rc=0, Finished | ci-logs/build-daemon-bins-p2w5-5l-final.log |
| clippy | `... cargo clippy --workspace --all-targets -- -D warnings` | rc=0, Finished | ci-logs/clippy-p2w5-5l-final.log |
| line-check | host `target/host/debug/line-check --upstream upstream` over the **158** translated .rs files (ci-inner.sh [e] rule); self-test good.rs rc=0, altered.rs rc=1 | 158/158 OK (daemon.rs 2 sections 1206 lines; daemon_posix.rs 1 section 195 lines) | ci-logs/line-check-p2w5-5l-final.log |
| cargo test | `... cargo test --workspace` | rc=0; **735 passed / 0 failed / 14 ignored** (sum of `test result` lines) | ci-logs/cargo-test-p2w5-5l-final.log |
| pass-compare | `python3 -I tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w5-5l-final.log --upstream upstream` over the same 58-file list as BF5k (incl. serializer-tests.cc) | **TOTAL 558 expected / 558 passed / 0 failed / 0 missing / 12 extra**; per-file table identical to ci-logs/pass-compare-p2w5-BF5k.log | ci-logs/pass-compare-p2w5-5l-final.log |
| count-unsafe | `scripts/count-unsafe.sh .` | **MISSING 0**; TOTAL unsafe=4130 SAFETY=4113 | ci-logs/count-unsafe-p2w5-5l-final.log |
| count-stubs | `scripts/count-stubs.sh .` | **0 stub files, 0 forward-stub items** | ci-logs/count-stubs-p2w5-5l-final.log |

Note: the line-check set is 158 files (VR5k counted 156 at its commit); the list is in the run, not in the repo.

## Summary

RF5l-1 applies D-141 (a)-(e) correctly in code: all nine members take raw receivers, no live reference crosses a receiver call, the block-form if-init and stderr tags are in place, and the DEV locator moved in place. Reject for two text items only: the stale DEV daemon.156 row text (DEVIATIONS.md:1211) and the "Usage is a static" SAFETY wording (daemon.rs:441). Evidence is green: fmt, build, daemon bins, clippy -D warnings, line-check 158/158, cargo test 735/0/14, pass-compare 558/558/0/0, unsafe MISSING 0, stubs 0/0.
