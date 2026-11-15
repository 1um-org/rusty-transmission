# BF5m build-fix report (utils: create, edit, show + run_transmission_show)

Method: wired the crate, `cargo build -p utils --bins` (container, D-064 lock, `timeout`), fixed errors in rounds, then clippy `-D warnings`, fmt, the 6 transmission-show tests, the workspace tests (`--test-threads=1`), pass-compare, `ci-inner.sh`, smoke. Lock released after each run.

## Changes
- crates/utils/src/lib.rs (wiring): `#[macro_use] extern crate libtransmission;`, `pub mod create/edit/show;` each `#[cfg_attr(rustfmt, rustfmt::skip)]`. Crate attributes unchanged.
- crates/utils/Cargo.toml: deps `libc`, `tr-libevent-sys`; `[[bin]]` transmission-create/-edit/-show; `[[test]] run_transmission_show` (path src/tests/run_transmission_show.rs, D-143); `[lints.cargo] unused_dependencies = "allow"`. Cargo.lock updated.
- crates/utils/src/bin/transmission-{create,edit,show}.rs: thin shims (DEV create.250, edit.250, show.250; text as daemon.250).
- show.rs (translation-error fixes, D-093(a), no DEV): `metainfo.name()/info_hash_string()/info_hash2_string()/announce_list__2()/webseed_count()/webseed()/info_hash()/magnet()` -> `metainfo.base.<m>()` (inherited from tr_magnet_metainfo); `piece_size() as u64` (Memory::new__2 takes u64); `app_opts::new()` -> `app_opts::default()`; `&opts.filename` (a `*const [u8]`) -> `unsafe { &*opts.filename }` with SAFETY (3 sites). DEV show.251: `stdout` extern static (libc crate has none; same form as create.001/daemon.251), replacing `libc::stdout` (3 uses).
- edit.rs (translation error): `c if c == b'r'` arm -> `_ if c == b'r'` so the arm's `c = tr_getopt(..)` assigns the outer `c` (the guard binding was immutable).
- create.rs (translation error): `(*options.infile).is_empty()` etc. -> `options.infile.is_empty()` (raw `*const [u8]`, no autoref of a deref; 3 sites).
- run_transmission_show.rs (test translation error): line 1 `use crate::*;` (cannot glob-import a module into itself in an integration-test crate) replaced by `#![cfg_attr(rustfmt, rustfmt::skip)]`. No `//|`/`//@` line touched.
- SAFETY comments added (count-unsafe): 26 sites (create 4, edit 9, show 10 plus the 3 above), true reasons (live argv strings, live variant nodes owned by metainfo, C stdout, pointers kept alive by the blocking main thread).
- D-127(a)/libraries.md 5: edit.rs had one umbrella row; added own-line tags and rows edit.251-267 (one per remaining bprint!/beprint! site; edit.004 kept, locator = first site line 223). create and show already had per-site tags. Check script: all create/edit/show sites tagged.
- DEVIATIONS.md: rows added edit.250-267, create.250, show.250, show.251; locators of all create/edit/show/run_transmission_show rows re-pointed in place to the real tag lines (show rows from the deleted parts files to crates/utils/src/show.rs); ids/text untouched. run_transmission_show.001 has no `[deviation:` tag line; locator left as is (devcheck reports 0).
- UPSTREAM_BUGS.md: UB-utils-003 rust locator -> crates/utils/src/show.rs (anchor line 719 area).
- tools/pass-compare/pass_compare.py: `--ctest` option (D-143): each `ctest-script:<name>` key needs a passing test fn `<name>` with `-` and `.` -> `_` in the log; own `ctest-script (TOTAL)` line; exit 1 if any fails/missing; without `--ctest` behaviour unchanged; `--self-test` extended (missing, ok, FAILED, name mapping).
- No libtransmission change.

## Failures and fixes
Line-check (first ci-inner): my `metainfo.base.` rewrite also hit `//|` lines of show.rs; reverted on those lines, verified `//|`/`//@` lines identical to HEAD in all files, re-run CI PASSED.
Line-check (first ci-inner): my `metainfo.base.` rewrite also hit `//|` lines of show.rs; reverted on those lines, `//|`/`//@` lines verified identical to HEAD in all files, CI re-run PASSED.
Compile round 1: 17 errors (stdout, base-class methods, u32/u64, app_opts::new, `&*const [u8]`, immutable c); round 2: 3 lint errors (implicit autoref); round 3 clean. Test target: 1 error (`use crate::*`), fixed; then 6/6 transmission-show tests pass, byte-identical to the .show references (reference untouched, comparison unchanged). First count-unsafe: 26 MISSING, fixed. No replaced-library or environment failure.

## DEV ids
create.001-027, 250; edit.001-004, 250-267; show.100-101, 150-189, 250, 251; run_transmission_show.001-006. devcheck (create edit show run_transmission_show): 0 mismatches.

## Evidence
- ci-logs/ci-run-p2w5-BF5m.log: `CI PASSED` (final run, after the line-check fix).
- ci-logs/cargo-test-p2w5-BF5m.log: workspace 741 passed / 0 failed / 14 ignored (lib 686/14; transmission-show 6).
- ci-logs/pass-compare-p2w5-BF5m.log: TOTAL 558/558/0/0/12 extra + ctest-script 6/6/0/0 (564/564).
- count-unsafe MISSING 0; count-stubs 0 files, 0 items.
- ci-logs/smoke-p2w5-BF5m.log: Docker smoke transmission-create -t tracker1 made a .torrent from a 100 kB file under /tmp, transmission-edit -a added tracker2 (tier #2), transmission-show listed both trackers; -V of each prints `<prog> 4.1.4 (0)`; all exit 0.

## rs line map of crates/utils/src/show.rs (943 lines)
upstream show.cc line 1 -> rs 4; line 192 (`void showInfo`) -> rs 395; line 479 (end) -> rs 933; end of file 943.
