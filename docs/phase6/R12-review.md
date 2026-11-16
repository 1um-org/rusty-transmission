# R12: review of U15 (shim::Global statics to safe std types)

Diff reviewed: `git merge-base port p6-u15`..`p6-u15`. Read-only; no builds re-run (CI log ci-p6-u15.log: 832/0/14 per the unit doc; `count-unsafe.sh` on the branch gives TOTAL unsafe=3829 SAFETY=3819, matching the doc).

## Checked, no problem
- Initialisation: every `Global::new(|| ...)` became `LazyLock::new(|| ...)` with the same closure, so values are computed at the same first-use time. Eager atomics (`current_time`=0, `next_key`=0, `id`=0, `tr_optind`=1, rescan interval 1000 ms, flags false) equal the old initial values. Nested lazies (`use_curl_workaround`/`in_range` call `get_curl_version`, which reads `ver`) use different LazyLocks, so no self-deadlock.
- Orderings: all Relaxed. Each is a standalone counter/flag/config word with no data published through it; the old code had no synchronisation at all, so this is strictly stronger. `fetch_add` wraps like the old `wrapping_add`. `strings_loaded`/`buf_logged`/`sigchld_handler_set`: a lost update only repeats an idempotent action (as upstream).
- Mutexes: only two (`quark my_runtime`, `handshake dh_pool`), both leaf. quark: guard is a temporary, `&'static [u8]` copied out before drop, nothing called while held (`cstr_to_sv` is evaluated before the lock). handshake: pop/push do only Vec ops under the guard; no logging or callback. Neither is touched from the SIGCHLD handler (which only calls waitpid). No lock-order pair exists, so no inversion. No `RefCell`. Poison is ignored (matches C++ std::mutex having no poison).
- `UnsafeGlobal` users (peer_mgr 2 statics, rpcimpl 3) changed on declaration lines only; `get` still `unsafe` with the existing SAFETY comments; `get_ptr` had no remaining caller. No new `unsafe impl Sync`.
- Remaining `unsafe` in the diff: one in quark with a true SAFETY. SAFETY count 3819 vs unsafe 3829 (the gap pre-exists, rows in other modules).
- G5: only Rust lines changed; `//|` upstream lines and `[upstream-bug]` markers are in order. The handshake `dh_pool_mutex` line is replaced by a `[no-equivalent]` note in the same position.
- Test isolation: the migrated test statics (`value` mock clock, dht ports, `tr_optind` reset in getopt_test) behave as before; nothing reset a migrated static between tests that now cannot be reset (`tr_net_init_mgr__instance` was set-once under call_once and is still set-once).
- D-608: the claim is genuine. The ~60 removals are individual `unsafe { X.get() }` derefs (counted per site in the doc; sums to ~60), no block was merged and no funnel accessor added. Keyword drop (-55) is consistent.

## Findings

### HIGH
None.

### MEDIUM
None.

### LOW
1. `quark.rs` ~3053-3070 (`tr_quark_new`): the doc says the latent race "is fixed". Only memory safety is. `lookup`, `len()` (computing `ret`) and `push` take the lock separately, so two threads creating the same new string can still register it twice or hand out an id that does not match the push position (same as upstream). Fix: either hold one guard across lookup+push (still leaf, no callbacks) or soften the doc/UPSTREAM_BUGS wording to "no data race, TOCTOU remains".
2. `tests/dht_test.rs` (BootstrapNodePort write_all line): indentation changed to deeper than neighbours after the edit; cosmetic, fix with a line-preserving reindent.
3. `utils.rs` ~1675: `let _ = tr_net_init_mgr__instance.set(...)` silently discards a second set; harmless under `call_once`, but a `debug_assert!` on the result would document the invariant.
4. `u15.md` rows for the integrator: `Config__*`, `tr_time::current_time`, `tr_optind` and `Generator`/`Prime` are `pub static`s with changed types (public API of the crate); doc already lists the deviation rows. Make sure DEVIATIONS rows `utils.018`, `web.021`, `handshake.001`, `global.001` are actually updated by I4, since they are stale on this branch.

## Verdict
PASS. No behaviour change found; locking is leaf-only; unsafe reduction is real per D-608. Only LOW polish and doc-accuracy items.
