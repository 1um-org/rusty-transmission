# RS-05 code review (worker 101-R2, independent)

Scope: `git diff 6b950002 2ea427c5 -- crates/` on B101-g1 (G1 cded9d90, G5 4313c989, G2 ef4ccd50, G3 5dd9cb26, G4 53ff5c9d, G4b 2ea427c5). Review only: I ran no cargo and no Docker. Line numbers are at 2ea427c5 unless marked "old" (old = 6b950002, which has the same session.rs as A98-RW 520bd0f3).

## Verdict: ACCEPT WITH CHANGES

G1, G2, G3 and G5 are behaviour-preserving and in order. G4/G4b (the `Rc<dyn Fn>` callback slots) are correct on a single thread, but they turn an existing cross-thread race on the callback slots into a refcount race that can cause a use-after-free (MF-1). Fix MF-1 before landing.

## Must fix

**MF-1: `Rc` callback slots are written off the session thread, so the refcount can race.**
- Evidence: the six slots are `Option<Rc<dyn Fn..>>` (session.rs:2122-2125, 3351, 3355-3359). Writes happen in the setters (session.rs:2132, 2143, 2172, 2201, 2230, 6140). Reads and clones happen on the session thread (session.rs:2158, 2187, 2216, 2245, 4819, 5875).
- The setters are plain `pub fn` (`tr_sessionSet*Callback` session.rs:7825-7858, `tr_sessionSetAltSpeedFunc` :6139) and do not go through `run_in_session_thread`, as in upstream (session.cc:1355-1361, 2190-2213).
- At least one existing caller writes a slot from the test thread while the session thread runs: `move_test.rs:172` and `:289` (`tr_sessionSetCompletenessCallback(&mut *this.base.session_, ..)` in the test body; the completeness callback fires on the session thread).
- The project already treats these setters as callable from any thread. `rpc_func_` is a `Mutex` for exactly this reason (session.rs:3352-3353, BUG-89 / DEV session.613), and review session.md SESSION-B4 records caller-thread writes to session state.
- Before G4 the race was a word-sized write of a `fn` pointer against a read. That is UB in Rust too, but it cannot free memory, and upstream has the same race. Now the setter drops the old `Rc` (a non-atomic decrement, which can deallocate) while the session thread may be inside `.clone()` (a non-atomic increment). Interleaved, both read count 1, the setter frees the closure, and the session thread then calls freed memory.
- The G4 note's justification ("Rc is not Send/Sync, which compiles because tr_session is only used on its session thread") does not hold. `tr_session` was already `!Send`/`!Sync` before G4 (raw `*mut c_void` fields, and `rpc_func_` still holds one), so the compiler proves nothing here. The session is reached from other threads through raw pointers (`SendPtr`/`SessionPtr`, shim/ptr.rs:428-433). No `unsafe impl Send/Sync` covers `tr_session` itself. The only related impls are `SessionWeak` in rpc_server.rs:578-580 and `MediatorRef` in web.rs:214-216, and neither carries the slots.
- The `// SAFETY:` comments at 2157, 2186, 2215, 2244 and 4818 ("as above") do not state, and cannot claim, the absence of a concurrent writer.
- Fix (preferred): keep a `Copy` slot, `Option<(fn(..), *mut c_void)>`, one tuple per callback. Each invoke site does a single `if let Some((cb, ud)) = unsafe { (*this).slot }` read. This keeps the 268 -> 258 unsafe reduction (one read per site instead of three), keeps exact fn-pointer re-entry semantics, and frees nothing on a racing write. Alternative: guard each slot like `rpc_func_` (a `Mutex`, clone out under the lock, call after unlock); that adds a lock, which is not an observable effect, but it is more change. If the closure form is kept, `Arc` alone is not enough, because the two-word `Option<Arc<dyn Fn>>` slot write is still a torn, racing write.

## Should fix

**SF-1: edits outside the published grant.** None of them touch the track C ranges (A98 session.rs 1941-1973, 2019-2027, 3800, 4525-4591, 6867-6871, 8494) or the WebMediator area (~4404), and none conflict with another track. Old line numbers:
- 1256 and 1678-1682: the first and last marker items. The G1 grant 1257-1677 was off by a few lines against the real block 1256-1682.
- 3681-3694: `ScriptSlot` inserted before `pub struct tr_session`. The G2 grant was 3167-3220 and 3736-3743.
- 3735: the `queue_start_callback_` field. G4 was granted 3721-3734.
- 3885-3888: the `read_limit` helper inserted above `bandwidthGroupRead`. G3 starts at 3887.
- 5117: `is_some_and` in `count_queue_free_slots`. G3 grants only 5084 and 5150-5197 there.
- 6268: the last line of the AltSpeedMediator hunk. G4 was granted 6262-6267.

The COORD should ratify these lines or have them reverted.

**SF-2: deviation tags not in the registry form, and stale DEVIATIONS rows.**
- New tags that use no registered id: `[deviation: RS-05 G4]` (session.rs:2122), `[deviation: RS-05 G3]` (:3509, :4675), `[deviation: B101 RS-05]` (stats.rs:156), `[deviation: transmission.rs RS-05]` (transmission.rs:1007). tools/devcheck/devcheck.py checks deviation tags, so these should get proper `DEV <file>.<nnn>` rows.
- DEV session.353 still describes a "merge loop", but session.rs:6548 is now a `filter` + `binary_search`.
- DEV session.401 says the copy is "refreshed by setScript and ..." and still lists line numbers from before the edits; tr_sessionSetScript no longer refreshes it a second time.
- These are records-file edits for the COORD.

**SF-3: `make_subdir` comment says "The four make*Dir functions"** (session.rs:7913), but three call it (Resume, Torrents, blocklists). makeConfigDirLock is deliberately not converted. Correct the comment to three.

**SF-4: the `ScriptSlot` newtype adds nothing.** `pub struct ScriptSlot(pub CStrTemp)` (session.rs:3298) has no invariant and no methods besides `from_settings`, so `[CStrTemp; 3]` plus a free `fn script_c_from_settings` would do. This is optional; the PLAN entry names `[ScriptSlot; 3]`, so it may stay.

## Items checked and found correct

- **G1 macro.** A script extracted (marker, Owner, field, T) from every old `impl Field__MemberPtr` in session.rs (61) and stats.rs (5) and compared them with the `field_member_ptr!` calls: identical and in the same order. I checked session_alt_speeds.rs (7, multi-line form) by eye: identical. `tr_session_stats::default()` (ratio 0.0, all zero) equals the three replaced literals (stats.rs:296, 303, 392); `Zero` (TR_RATIO_NA) is untouched.
- **G2 `TrScript` enum.** No `extern "C"` or FFI entry takes a `TrScript`, so no invalid discriminant can arrive. All users compile through the consts (torrent.rs:3997, 4079, 4914, 6912; session_test.rs:171, 1141). `Default`/`Ord` are unchanged.
- **G2 matches.** The four matches (session.rs:1872, 1899, 2806, 2830) select the same field as the old chains; the old `else` arm was SEEDING, and the match is exhaustive.
- **G2 `TR_SCRIPT_N_TYPES`.** The `TR_SCRIPT_N_TYPES` asserts stay in their upstream place. Only `Debug`/`Hash` output differs, and nothing uses either.
- **Removed refresh in tr_sessionSetScript (7462-7469).** setScript (1884-1889) already stores `c_str(path)`, and `script(type_)` equals `path`, so the bytes are the same. Any pointer taken before the call was already invalidated by setScript's own replacement. Pointers from `tr_sessionGetScript` (7482) stay valid until the next setScript or setSettings refresh (4995), as before.
- **G3 direction matches.** The `tr_direction` matches are a derived-`PartialEq` newtype with a const pattern, which matches exactly like `==`. `_ =>` covers the old `else`, including TR_UP and any other value.
- **G3 queue comparator.** `op(b,a).cmp(&op(a,b))` gives (T,F) -> Less, (F,T) -> Greater, (F,F) -> Equal. That matches the old chain call for call, so `sort_unstable_by` produces the same output, ties included. Not switching to `select_nth_unstable_by` is right: queue positions can tie, and the selected prefix at a tie boundary could change.
- **G3 get_remaining_files.** `files` comes from `tr_sys_dir_get_files`, whose names are unique, so `filter(binary_search(..).is_err())` gives the same result and order as the set_difference merge. Duplicates in `queue_order` give the same result either way.
- **G3 session_load_torrents.** The `path()` closure builds the same bytes at the same point. The short-circuit order is kept: set_metainfo, then tr_torrentNew; read, then magnet, then tr_torrentNew. `n_torrents` is incremented exactly when the old code did. Non-matching names still do nothing.
- **G3 `read_limit` and `is_some_and`.** `read_limit` is the same expression for both keys, and `is_some_and` is identical.
- **G4 on a single thread.** Clone-then-call holds no borrow of the field, and the running closure is kept alive by its own clone. A callback that sets or unsets its own slot, or nested events, behave as with fn pointers. The user_data captured at set time equals the old separately stored field, since both were always written together.
- **Unsafe count.** session.rs `\bunsafe\b` went from 268 to 258. 16 removed lines contain unsafe: 3 per callback site × 5 sites, plus the session_load_torrents `if unsafe` that became `(unsafe {..}) &&`. 6 added: 5 `.clone()` reads and that one re-shaped line. The net -10 is the five `user_data` reads and five `unwrap` reads merged into the one slot read. Nothing moved into a helper, macro or closure (`field_member_ptr!` and `make_subdir` contain no unsafe). The other changed files are 8/8 (session_alt_speeds.rs) and 0/0 (stats.rs, transmission.rs).
- **Tests.** No test is removed or weakened, and the session_test.rs changes match the G5 note line for line: `for _ in` (the counter was unused), `SUBMODULE_KEYS` (same three keys in the same order), `&[u8]`, `!contains_key`, and the snake_case locals. No other test file changed.
- **`//|` lines.** No `//|` line moved; the diff contains no `^[-+]//\|` lines.
