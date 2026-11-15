# RF5m-1 applied (D-144 (a)-(e))

Files: crates/utils/src/create.rs, edit.rs, show.rs, tests/run_transmission_show.rs, crates/utils/Cargo.toml (+ Cargo.lock), DEVIATIONS.md, UPSTREAM_BUGS.md, docs/phase2/w5-notes/T5m-2.md (one sentence). No `//|`/`//@` line changed, no code dropped.

## (a) Upstream bugs (applied)
- R5m-2 F1: UB-edit-300 (edit.cc:159 use-after-erase), anchor above the SAFETY note at the announce_list access in removeURL (edit.rs ~328); SAFETY states the true condition; access form unchanged.
- R5m-2 F2: UB-edit-301, anchors above `changed = addURL` and `changed = setSource` in tr_main.
- R5m-3 F1: UB-show-300, anchor above the std::sort line (show.rs 588); mapping unchanged; DEV show.183 text corrected.
- COORD-b (addURL `announce` view across tr_variantDictAddList): no dangle. Strings are `Vec<u8>` (heap buffer) in the variant, and AddList adds the `announce_list` key, not `announce`, so a map reallocation moves the variant but not the string bytes. No UB-edit-302.

## (b) switch arms (applied)
- edit.rs: literal patterns `97 /* 'a' */`, `100`, `114`, `115`, `86`. create.rs/edit.rs/show.rs: TR_OPT_UNK is an `i8` const (cannot be a pattern against i32 `c`), so it stays a guard arm with an own-line comment saying why (create.rs, edit.rs; show.rs already has the show.100 note).

## (c) R5m-1 F1 (applied)
create.026: no `wait_for` on the Rust `AsyncFuture` (shim, outside scope), so the closest form: poll `is_ready` in 5 ms steps up to 500 ms, returning as soon as ready. DEV create.026 text made true.

## (d) R5m-1 F2-F5 (applied)
- F2: `pub fn main` comment now identical in form to daemon.rs (no tag).
- F3: `// [deviation: run_transmission_show.001]` at both gate lines (11, 14); DEV locator "11, 14".
- F4: direct form: `if let Ok(..)` on create/clone and `let _ =` on `status()`, so the compare step stays reachable. No DEV row needed.
- F5: `tr-libevent-sys` removed from utils Cargo.toml (builds and links without it; Cargo.lock updated).

## (e) Cosmetics (applied)
edit.001/002/003 upstream locators (57, 322, 380); edit.004 sentence replaced; T5m-2.md note likewise; SAFETY "two lines above"; show.184 text; show.251 locator (10; uses 341, 463, 477). All DEV rs locators of create/edit/show/run_transmission_show realigned to the tag lines (script check: 0 mismatches).

## New ids
UB-edit-300, UB-edit-301, UB-show-300. No new DEV rows.

## Evidence
fmt clean; clippy -D warnings clean; workspace tests 741 passed / 0 failed / 14 ignored (ci-logs/cargo-test-p2w5-RF5m-1.log); `CI PASSED` (ci-logs/ci-run-p2w5-RF5m-1.log); smoke (ci-logs/smoke-p2w5-RF5m-1.log): -V on three tools, create with a tracker, edit adds a second, show lists both, all exit 0; line-check OK on the four files; devcheck checked 98 bad 0.
