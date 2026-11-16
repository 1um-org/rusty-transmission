# A03 torrent: area review

Modules: `torrent.rs` (7962 lines), `torrent_ctor.rs` (992), `torrent_queue.rs` (420), `torrents.rs` (478), `completion.rs` (1113), and the tests `tests/torrent_test.rs`, `tests/torrent_queue_test.rs`, `tests/torrents_test.rs`, `tests/completion_test.rs`. Paths below are relative to `crates/libtransmission/src/`.

## Summary

- **Confirmed bugs: 12.** 3 medium (B1, B2, B11) and 9 low (B3-B10, B12). 8 are inherited from upstream. B1, B2, B3, B4 and B11 are Rust-only aliasing or soundness problems.
- **Bugs cited, not repeated:** two ledger rows already in `docs/audit/review/ledger-bugs.md` (A16):
  - TORRENT-XTHREAD (medium): the verify worker writes torrent fields with no lock (`torrent.rs:6008-6049`, `:6088-6090`).
  - X-DEBUG-ASSERTS (medium): `torrent.rs:1703`, `:1789`.
- **Rejected haiku claims: 41.** Each is listed, with its reason, under "Rejected haiku claims". The remaining 15 bullets in that section point to the confirmed bug that absorbed them.
- **Unsafe in the area today: 383 `unsafe` tokens**, comment lines excluded:

  | File | `unsafe` tokens |
  |---|---|
  | torrent.rs | 318 |
  | torrent_ctor.rs | 5 |
  | torrent_queue.rs | 4 |
  | torrents.rs | 5 |
  | completion.rs | 3 |
  | tests/torrent_test.rs | 18 |
  | tests/torrent_queue_test.rs | 3 |
  | tests/torrents_test.rs | 17 |
  | tests/completion_test.rs | 10 |

  How the 318 in `torrent.rs` split by section:

  | Lines | Section | `unsafe` tokens |
  |---|---|---|
  | 1-2566 | class body | 28 |
  | 2567-3990 | C-API and helpers | 62 |
  | 3991-5308 | start, stop, init, location | 111 |
  | 5309-5989 | stats and C-API | 23 |
  | 5990-6170 | VerifyMediator | 24 |
  | 6171-7700 | completeness, rename, C-API | 51 |
  | 7700-7962 | ResumeHelper | 19 |

  Of these, 72 lines dereference the raw `session` back-pointer. 70 safe `pub fn tr_torrent*` functions take a raw `tor` pointer.
- **Estimated removable: about 340 of 383.**

  | File | Removable |
  |---|---|
  | torrent.rs | about 280 |
  | torrent_ctor.rs | 5 |
  | torrent_queue.rs | 4 |
  | torrents.rs | 3 |
  | completion.rs | 3 |
  | tests | about 45 |

  No item in this area is truly FFI-bound: the crate has no `extern "C"` and no `#[no_mangle]`. The "C API" is a set of Rust `pub fn`s that take raw pointers. What stays: the session-thread and verify-thread hand-offs until session (A04) gives a safe by-id accessor, and the torrent raw pointers that `tr_torrents` must still hand to peer_mgr and announcer (A01, A06).
- **Rewrite candidates: 2.** R1 is the `tr_torrent` object model (interior back-pointers, signals, session-thread captures). R2 is the raw-pointer "C-API" layer.

## Confirmed bugs

| id | sev | where | what | fix sketch | regression test | upstream-inherited |
|---|---|---|---|---|---|---|
| A03-B1 | medium | `torrent.rs:1544-1546, 1578-1580, 2465, 4035, 4242, 4298, 4916, 6397, 6633, 6808, 6990, 7048` (the 12 DEV torrent.552 emit sites); `torrent.rs:3349-3569, 6412, 6518, 6541` (C-API wrappers that keep a `let tor = &mut *tor` live) | Each signal is emitted through a raw `this` while the `&mut self` receiver, and the `&mut` to the signal field, stay live. An observer that re-enters the torrent then aliases a live `&mut`. Under Stacked Borrows and Tree Borrows this is UB in form. DECISIONS D-111(a) and D-112 W2 accepted it. It is on the Phase 4 Miri list (M-17, M-19) but cannot run under Miri because these tests need a session. ASan is clean, but ASan cannot see aliasing. | Emit only after the borrow ends. Collect the pending events, end the `&mut` scope, then call `signal.emit(tor_id, ...)`. Observers take the torrent id, or a raw pointer with no outer borrow live. Part of R1. | Build a `tr_torrent` without a session (possible after R1). Attach an observer that re-enters through the passed pointer. Run under Miri with SB and TB. | n |
| A03-B2 | medium | `torrent.rs:435-439` (constructor), `:4561-4567` (`on_metainfo_updated`); `completion.rs:475-482` (closure over `*const tr_torrent`), `:432-435` (`block_info_` points into `metainfo_`); `file_piece_map.rs` `tr_files_wanted`/`tr_file_priorities` hold `*const fpm_` | `tr_torrent` points into itself. `completion_` holds a raw pointer to the whole torrent, taken from one `&mut self`. It dereferences that pointer (in `piece_is_wanted`) inside later `&mut self` methods, e.g. `stats(&mut self)` → `completion_.size_when_done()` → closure → `(*tor).piece_is_wanted()`. That foreign read invalidates the live `&mut self` (SB) or freezes it (TB), so the next write through `self` is UB. `files_wanted_` and `file_priorities_` read `fpm_` through stale raw pointers the same way. | Remove the interior pointers. `tr_completion` gets `block_info` by value (a small Copy struct), and its wanted predicate becomes a per-call argument, e.g. `size_when_done(&self, wanted: impl Fn(piece) -> bool)`. `tr_files_wanted` and `tr_file_priorities` take `&tr_file_piece_map` per call, or own their per-piece counts. This also removes the placeholder fields (`placeholder_fpm_`, the `new__2(null, &temp)` call at `torrent.rs:393`). Part of R1. | A Miri unit test over a session-less `tr_torrent` that calls `stats()` and `set_files_wanted()` alternately. Existing `completion_test`, `torrents_test` and `file_piece_map_test` must stay green. | n |
| A03-B3 | low | `torrent.rs:3294-3296` (`(*tor.cast_mut()).size_when_done()`), `:669-683` (`left_until_done`/`size_when_done(&mut self)`, DEV torrent.010); also `peer_mgr.rs` DEV peer_mgr.656 | The pointer passed in is `self as *const tr_torrent` (`:4144`, `:5443`). It is cast to `*mut` and reborrowed `&mut`: a Unique retag from a SharedReadOnly-derived pointer, which is UB under SB. The premise of DEV torrent.010 is now stale: `completion.rs:155` and `:599` already take `&self`. | Make `tr_torrent::left_until_done` and `size_when_done` take `&self`. Drop the `cast_mut`. Withdraw torrent.010 and torrent.202, and peer_mgr.656. `stats()` can then take `&self` too (torrent.350). | Miri on a unit test of `tr_torrentGetSeedRatioBytes` once R1 allows a session-less torrent. Compile check: no `cast_mut` left in the area. | n |
| A03-B4 | low | `torrent_queue.rs:52-58` (transmute to a `'static` raw pointer), `:363-380` (dereferenced in safe `to_file`/`from_file`); `session.rs:8033, 8112-8113` | The mediator pointer comes from `&(*this).torrent_queue_mediator_`, a SharedReadOnly tag. Every later `&mut tr_session` reborrow pops that tag under SB, so the next `to_file`/`from_file` reads through an invalid tag. A safe fn also dereferences a pointer whose validity no type expresses. (Under TB it is benign. A use-after-free is impossible today because the session owns both and never moves them.) | Pass the mediator per call: `to_file(&self, m: &dyn Mediator)`, `from_file(&mut self, m: &dyn Mediator)`. The session hands in its field, with no stored pointer and no transmute. Withdraw DEV torrent_queue.001. Coordinate with A04. | `torrent_queue_test` under Miri, which becomes possible because the queue no longer needs the session. | n |
| A03-B5 | low | `torrent.rs:4158-4164` (start), `:4408-4414` (stop), `:4434-4440` (remove), `:5134-5141` (set_location), `:7588-7600` (rename_path) | The session-thread closures capture the raw `tr_torrent*`. `tr_session_thread::run` (`session_thread.rs:567-572`) runs inline when the caller is on the session thread, and queues otherwise. If a closure is queued from another thread and a remove then runs inline on the session thread, the queued closure dereferences a freed torrent (use-after-free). The verify path (`:6101-6117`) already avoids this, as the upstream comment says. The daemon today calls these on the session thread, so the bug is latent. | Capture `(tor_id, session)` and re-resolve with `session.torrents().get(id)`. Return early if the torrent is gone or `is_deleting_`, as `on_verify_done` does. For remove, re-resolve too, so a double remove is a no-op. Record as a deviation from upstream. | A test that queues `tr_torrentRenamePath` from a non-session thread, then calls `tr_torrentRemove` on the session thread before the queue drains. Under ASan there is no use-after-free and the callback is not called, or reports an error. | y |
| A03-B6 | low | `torrent.rs:6064-6082` (`on_verify_done` debug log) | `duration_secs = tr_time() - start` uses the wall-clock `tr_time()` (`utils.rs:398`). `total_size / ((1 + duration_secs) as u64)` divides by zero and panics on the worker when the clock steps back by exactly 1 s. If it steps back further, the result wraps to garbage. Upstream does the same unsigned division (UB). It only happens with debug logging on (`log.rs:152-156` is lazy). | `let secs = duration_secs.max(0) as u64; total_size / (1 + secs)`. | A unit test of the formula with `duration_secs` equal to -1, -5 and 0: no panic. | y |
| A03-B7 | low | `torrent.rs:3617-3639` (`buildTrackersString`; upstream `torrent.cc:385-392`) | `if i < n` is always true, so the `TR_TORRENT_TRACKERS` script env var ends with a stray `,`. Compare `build_labels_string` (`:3600-3606`), which is correct. | Use `if i + 1 < n`, or `join(b",")` over an iterator. Record as a deviation from upstream. | Script-env test: a torrent with 2 trackers gives `TR_TORRENT_TRACKERS=a:80,b:80` with no trailing comma. | y |
| A03-B8 | low | `torrent.rs:4783` (`idleLimitMinutes() as u16`); `torrent_ctor.rs:602` (`peerLimitPerTorrent() as u16`); getters at `session.rs:2324, 2895` return `usize` | A settings.json value of `idle-seeding-limit` or `peer-limit-per-torrent` above 65535 wraps silently when copied into a new torrent. For example, 70000 becomes 4464. | `u16::try_from(v).unwrap_or(u16::MAX)` (clamp). Better, clamp once in the session settings loader (A04). Record as a deviation from upstream. | Session with `idle-seeding-limit` = 70000: a new torrent gets 65535, not 4464. | y |
| A03-B9 | low | `completion.rs:624-650` (`amount_done`); `torrent.rs:832-834` (`n_tabs as usize`), `:5773-5779` (`tr_torrentAmountFinished`) | A negative `n_tabs` (C `int`) wraps to a huge `usize`. It passes the `< 1` check, and the loop writes far past `tab`: an out-of-bounds write. When `n_tabs` exceeds the block count, `blocks_per_tab` is 0 and every tab is `0/0` = NaN. The remainder blocks are never counted. The only caller today is a null-torrent test (TEST-ONLY), so the bug is latent. | Take `&mut [f32]`. Use `begin = i*n/len` and `end = (i+1)*n/len`; when `begin == end`, use `has_block(begin)` as 0 or 1. | A unit test with `tab.len()` greater than the block count gives no NaN and values in [0,1]. The bins cover all blocks: the sum of `bin * width` equals the count. | y |
| A03-B10 | low | `completion.rs:204-222` (`status()`) | `has_all()`, `has_total()` and `size_when_done()` each take the state lock separately. A concurrent `set_has_piece` from the verify worker (unlocked, TORRENT-XTHREAD) can make `recheck_completeness` (`torrent.rs:6329`) see a state that never existed. That causes a spurious completeness transition and a duplicate done or script event. | Compute the status from one `self.state()` guard. Add `size_when_done__st(&st)` in the style of `count_has_bytes_in_span__st`. | Extend `p6_completion_state_tests` with a thread that flips pieces while another calls `status()`. Every result must match `status_of(snapshot)`. | y |
| A03-B11 | medium | `torrent.rs`: 70 `pub fn tr_torrent*(tor: *mut/*const tr_torrent, ..)` plus 27 other safe fns with raw parameters. Examples: `freeTorrent` `:4018-4057` (`Box::from_raw`), `tr_torrentStop` `:4388`, `CompareQueuePosition::operator_call` `:1997-2000`, `set_files_wanted__2` `:2453`, `buildSearchPathArray` `:5082`, `load_checked_pieces` `:7741-7769`. `torrent_ctor.rs`: 11, including `tr_ctorFree` `:717-722` and `tr_ctor::new` `:597`. `torrents.rs`: 6 (`operator_call__2/3/4` `:332-355`, `remove` `:431-435`). `completion.rs`: 3. | Safe functions dereference, free or slice caller-supplied raw pointers. Any safe caller can trigger UB (null, dangling, double free) without writing `unsafe`, so the soundness boundary is fiction. Nothing needs this shape: no `extern "C"` exists, and every caller is Rust (rpcimpl, daemon, utils, tests). | R2: take `&tr_torrent` / `&mut tr_torrent` / `&[T]` / `Option<&mut T>`, and return `Option<&mut tr_torrent>` instead of a null pointer. The 3 functions that must take raw pointers (`freeTorrent`, `tr_ctorFree`, the queue-move helpers if kept raw) become `unsafe fn`, or take `Box<T>`. | Compile-time: `cargo clippy -D clippy::not_unsafe_ptr_arg_deref` on the five modules, a lint that is off today. The existing C-API tests in `torrents_test` (null-torrent probes `:60-311`) are kept, ported to `Option`. | n |
| A03-B12 | low | `torrent.rs:6262-6306` (`create_empty_files`) | The results of `tr_sys_dir_create__2` and `tr_sys_file_open`/`close` are discarded. When the download dir is not writable, zero-length files are silently never created: the torrent reports 100% and the file is missing on disk, with no log line. | Pass a `tr_error`. On failure, log a warning naming the path, as other file errors do. | Read-only download dir with a torrent that contains a 0-byte file: a warning is logged. | y |

## Unsafe removal

Order of choice for each replacement: (1) std, (2) an established crate, (3) port to safe Rust or adopt a less-established crate.

1. **Raw-pointer "C-API" layer to references (R2)**
   - Where: `torrent.rs` 2840-3990, 5150-5830, 6860-7670 (the 70 `tr_torrent*` fns and their wrapper derefs); `torrent_ctor.rs:558-564, 597, 722`; `torrents.rs:332-355, 398, 435`.
   - Removable: about 120 in torrent.rs, 4 in torrent_ctor.rs, 4 in torrents.rs.
   - Enabling refactor: change the signatures. Keep the names, for traceability to upstream.
   - Dependencies: callers in `rpcimpl.rs` (A05), `crates/daemon`, `crates/utils` (A14), `session.rs` (A04), and tests (A13 fixtures).
   - Choice: (1) std. References and `Option` only; no crate needed.
2. **Session back-pointer (72 deref lines)**
   - Where: `torrent.rs` throughout, e.g. `:471, 1194-1226, 1363-1385, 1537, 4004-5015, 6775, 6967-7159`.
   - Removable: about 60.
   - Enabling refactor: one private `fn session(&self) -> &tr_session` and `fn session_mut(&mut self)` accessor. It still needs 1 unsafe, but that concentrates the invariant in one place instead of 72 SAFETY notes. Do not call this "removal": it is a funnel. Real removal needs either (a) session methods that take `&mut tr_torrent` and receive the session as a parameter, or (b) an owned handle.
   - Recommendation: (a) for hot paths (`start`, `stop`, `init`, `set_location`) where the session already holds the torrent table.
   - Dependency: A04 (session) must expose `with_torrent(id, |sess, tor| ...)`.
   - Choice: (1) std.
3. **Interior self-pointers (B2)**
   - Where: `torrent.rs:353-355, 402-403, 431-442, 4561-4567`; `completion.rs:432-435, 475-482`.
   - Removable: 5 in torrent.rs, 2 in completion.rs, plus the file_piece_map pointers (A07).
   - Enabling refactor: per-call parameters (see B2).
   - Choice:
     - (1) std: no self-reference at all. Chosen.
     - (2) Crates considered and rejected:
       - `ouroboros` has RUSTSEC-2023-0042, an unsoundness advisory.
       - `self_cell` is small and audited, but a self-referential crate is unnecessary once the pointers are gone.
   - Dependency: A07 (`file_piece_map.rs` `tr_files_wanted` API).
4. **Signal emit through raw `this` (B1)**
   - Where: the 12 emit sites plus `set_queue_position` `:1972-1983`, `stop_if_seed_limit_reached` `:3771-3824`, `start_in_session_thread`/`stop_now` `:4176-4319`, `rename_path_in_session_thread` `:7483-7553` (the torrent.557 raw receivers).
   - Removable: about 45.
   - Enabling refactor: emit after the borrow ends. Observers get `tr_torrent_id_t` and re-resolve via the session. The raw-receiver `pub unsafe fn`s become `&mut self`, with re-entrant calls moved after the borrow (deferred-event list).
   - Dependency: `observable.rs` (A12) for the observer signature; subscribers in peer_mgr (A01) and session (A04).
   - Choice: (1) std (`Vec` of pending events).
5. **Session-thread closures (B5)**
   - Where: `torrent.rs:4158-4164, 4408-4440, 5134-5141, 5827-5832, 6108-6164, 7588-7600` (`AssertSend` around raw pointers).
   - Removable: about 25.
   - Enabling refactor: one helper, `run_for_torrent(session, id, FnOnce(&mut tr_torrent))`, that captures the id and resolves the torrent on the session thread. `AssertSend` is then needed only for the session pointer, inside that single helper.
   - Dependency: A04 (`run_in_session_thread`).
   - Choice: (1) std.
6. **VerifyMediator**
   - Where: `torrent.rs:5907-5919, 5996-6099`.
   - Removable: about 20.
   - Enabling refactor: split the verify-written state out (TORRENT-XTHREAD fix).
     - The `checked_pieces_` and progress bits move to an `Arc<VerifyState>` with atomics plus a `Mutex<tr_bitfield>`.
     - The worker gets the metainfo piece hashes and file list by value or `Arc`.
     - Everything else is posted to the session thread through item 5.
   - Dependency: `verify.rs` (A07).
   - Choice: (1) std (`AtomicU32`/`AtomicBool`/`Mutex`/`Arc`).
   - Crate considered: (2) `crossbeam-channel`, widely used and with no open advisories. It is not needed, because `run_in_session_thread` is already the channel.
7. **ResumeHelper**
   - Where: `torrent.rs:189, 295, 7734-7959` (19).
   - Removable: 19.
   - Enabling refactor: `struct ResumeHelper<'a> { tor: &'a mut tr_torrent }`. `resume::save` (`torrent.rs:6193-6195`) takes the helper only, not a second raw pointer.
   - Dependency: `resume.rs` (A07).
   - Choice: (1) std.
8. **Torrent ownership**
   - Where: `torrent.rs:4057` (`Box::from_raw` in `freeTorrent`), `:4980` (`Box::into_raw` in `tr_torrentNew`).
   - Removable: 2.
   - Enabling refactor: `tr_torrents` owns `Vec<Option<Box<tr_torrent>>>`. `remove` returns the `Box`, which is dropped after the doomed signal. Raw `*mut tr_torrent` handles remain for peer_mgr and announcer until their own reviews (A01, A06).
   - Choice: (1) std.
9. **Volatile and C-string out-params**
   - Where: `torrent.rs:5006, 5067, 5128` (`write_volatile` on `setme_state`), `:5154-5159`, `:7625-7628` (`CStr::from_ptr`).
   - Removable: 6.
   - Enabling refactor: `setme_state: Option<Arc<AtomicI32>>`. A volatile store is not a synchronisation primitive, so the current form is also a data race (D-111(e)). Take `&[u8]` locations and names.
   - Dependency: A05 rpcimpl (`torrent-set-location`).
   - Choice: (1) std `AtomicI32`.
10. **torrent_queue mediator (B4)**
    - Where: `torrent_queue.rs:58, 363-380`.
    - Removable: 4.
    - Enabling refactor: pass the mediator per call.
    - Choice: (1) std.
11. **completion `amount_done`**
    - Where: `completion.rs:649`.
    - Removable: 1.
    - Enabling refactor: take `&mut [f32]`.
    - Choice: (1) std.
12. **Tests**
    - Where: `tests/torrent_test.rs` (18), `tests/torrents_test.rs` (16 of 17; `:325` walks the `tr_logGetQueue` list, which is A12's API), `tests/completion_test.rs` (10, `AtomicPtr` to a local; becomes `Arc<Mutex<BTreeSet>>`), `tests/torrent_queue_test.rs` (3, mock mediator back-pointer; becomes a borrowed map per call after item 10).
    - Removable: about 45, all once items 1 and 10 land.
    - Choice: (1) std.

## Rewrite candidates

### R1: the `tr_torrent` object model (torrent.rs core, plus completion.rs and the file_piece_map users)

**Why rewrite beats patching:** the same three anti-patterns (interior raw pointers, a `&mut self` live across a re-entrant emit, raw torrent pointers captured into deferred closures) recur at more than 40 sites. Each patch site needs its own SAFETY argument, and none can be checked by Miri today. Fixing them locally keeps the raw-receiver workarounds (D-081, D-111(a), torrent.552/.553/.557/.558) that exist only because of the model.

**Target design:**
1. `tr_torrent` holds no pointer into itself. `completion_` owns a `tr_block_info` copy. The wanted-predicate and the `fpm_` are passed per call.
2. State changes return events. A method that mutates the torrent pushes `(signal, tor_id, args)` onto a small pending list. The caller, holding no borrow, drains it and emits to observers that take an id.
3. Deferred work goes through `run_for_torrent(session, id, f)`. No closure captures `*mut tr_torrent`.
4. The verify-thread state is split into `Arc<VerifyShared>` (atomics plus a mutexed bitfield); the rest is posted to the session thread.
5. `ResumeHelper<'a>` borrows `&'a mut tr_torrent`.

**Risk:** medium-high. Observer ordering and re-entrancy timing could shift (e.g. `done_` relative to `set_dirty`). The magnet `set_metainfo` path rebuilds several caches. peer_mgr, announcer and session subscribe to these signals.

**What keeps behaviour identical:**
- The full `cargo test` suite, including `torrents_test`, `torrent_test`, `torrent_queue_test`, `completion_test`, `move_test`, `rename_test`, `resume_test` and `p6_*` regressions.
- `scripts/rpc-diff` and `difftest-*` against the C++ reference.
- The swarm, u8 move/rename/verify and docker-smoke scripts (`ci-logs/swarm-*`).
- New Miri unit tests on a session-less `tr_torrent`. R1 makes these possible and closes M-17..M-21.
- ASan and TSan runs of the verify path.

### R2: the "C-API" wrapper layer (`tr_torrent*` / `tr_ctor*` / `tr_torrents` raw-pointer API)

**Why rewrite beats patching:** about 120 near-identical wrappers each do `tr_return_if_fail(tr_isTorrent(tor))` and then `unsafe { &*tor }` (DRY item S1). They are unsound as safe fns (B11), and they emulate a C ABI that does not exist. A mechanical signature change removes the whole class at once; patching would add 120 `unsafe fn` markers.

**Target design:**
- `pub fn tr_torrentX(tor: &tr_torrent, ..)` / `&mut tr_torrent`. The upstream names are kept.
- Lookups return `Option<&mut tr_torrent>`.
- Out-params become return values: `(left, goal)`, `Result`, `Vec<tr_peer_stat>`, `&mut [f32]`.
- The `tr_file_view`/`tr_torrent_view` C-string fields become `&[u8]` borrowed from the torrent. This removes the six `CStrTemp` caches (`torrent.rs:2811-2817`, DEV torrent.352/.550) if A05 rpcimpl consumes bytes, which it does today after converting them back.

**Risk:** low-medium. It is a broad but mechanical change across rpcimpl, daemon and utils.

**What keeps behaviour identical:** the compiler, the existing tests (with the null-torrent probes in `torrents_test.rs:60-311` ported to `Option::None`), and `rpc-diff` byte equality.

## Rustification

- `tr_torrent__VerifyState` (`torrent.rs:2113-2117`), `tr_ctorMode` (`torrent_ctor.rs:237-427`, `mode.0 as usize` 12 times), `tr_priority_t` (`torrent_ctor.rs:170-194`), `tr_idlelimit`/`tr_ratiolimit` (`torrent.rs:1701, 1787`) and `tr_completeness` (`torrent.rs:6213-6234`): make them real enums with `matches!`. Keep the integer mapping only at RPC and resume boundaries.
- Sentinels become `Option`:
  - `tr_torrents::get`, `get__2`, `get__4`, `find_from_obfuscated_hash` (`torrents.rs:63-67, 369-407`).
  - `tr_torrent_queue::get_pos` returning `usize::MAX` (`torrent_queue.rs:252-253`).
  - Idle and ETA values -1 / `TR_ETA_*` (`torrent.rs:5355-5480`): convert only into `tr_stat`.
- Out-params become returns:
  - `tr_torrentGetSeedRatioBytes` (`torrent.rs:3279-3335`, `:5442-5443`): `Option<(u64,u64)>`.
  - `tr_error` out-params (`torrent.rs:3201-3207, 4360-4367, 4816-4837, 5018-5023, 5970-5983, 6689-6714, 7370-7371`): `Result`.
  - `renamePath` errno code (`torrent.rs:7324-7380`): `Result<(), io::Error>`.
  - `tr_torrentNew`'s `setme_duplicate_of` (`torrent.rs:4934-4969`): `Result<Box<_>, Duplicate>`.
  - `buildSearchPathArray` (`torrent.rs:5082-5110, 5171-5191`): return `[Option<&'static [u8]>; 2]`. `tr_interned_string::sv` can return `&'static [u8]`, which drops the lifetime laundering at `:5093, 5104`.
- Pointer-and-length pairs become slices:
  - `set_files_wanted`, `set_files_wanted__2`, `set_file_priorities` (`torrent.rs:886-923, 2453, 6429-6436, 6622`).
  - `load_checked_pieces(mtimes: *const i64)` (`torrent.rs:7741-7769`).
  - `tr_torrentAvailability`/`AmountFinished` (`torrent.rs:5756-5779`).
  - `completion.rs:624` and `:676-684`.
- The C++ functor emulation (`tr_torrent__CompareQueuePosition` `torrent.rs:1996-2010`; `CompareTorrentByHash` with `operator_call__N` `torrents.rs:318-361`) becomes a plain `fn` or `sort_by_key`. Queue move-top and move-down (`torrent.rs:3863-3972`) become `sort_by_key(|t| Reverse(pos))`.
- `get_matching(Box<dyn FnMut>)` (`torrents.rs:181-209`): use a generic `impl FnMut`. `get_all` becomes `get_matching(|_| true)`.
- Iterator-index stand-ins (`cbegin`/`begin`/`end`, returning `0`/`len()`, `torrents.rs:111-158`) and `begin == 0` arithmetic in `torrent_queue.rs:243-308`: remove them. Use `rotate_left`/`rotate_right` on the subslice in `set_pos`.
- `operator_add_assign` (`torrent.rs:228`) becomes `impl AddAssign<u64>`. The manual underflow guard at `:241` becomes `saturating_sub`. `Speed` `operator_mul/add/div` (`:2235`) become `ops` impls.
- `tr_fileFunc` plus `void*` user data (`torrent.rs:4010, 4326-4355`) and `callback_user_data: *mut c_void` through rename (`:7488-7618`): use closures. The `void*` stays only if R2 keeps a C-shaped signature.
- `is_none()`/`unwrap()` pairs become `let ... else`: `torrent.rs:2384-2403, 3242, 4519-4528, 5936-5944, 6061-6066`; `torrent_ctor.rs:853-914`; `torrent_queue.rs:380-405`.
- Swap-with-default (`torrent_ctor.rs:130-135, 370-375`) becomes `mem::take`/`mem::replace`. `completion.rs:171, 189` become `clamp`.
- Manual `while i < n` loops become `for`/iterators: `completion.rs:501, 567, 640, 676, 777, 825`; `torrent.rs:3587-3638, 4517-4557, 7272, 7304, 7756-7763`. Tests: `completion_test.rs` (11 loops), `torrent_test.rs` (8 loops).
- `create_empty_files` (`torrent.rs:6278-6306`): use `std::fs::create_dir_all` and `OpenOptions::create(true).write(true)`, which return `Result` (enables B12). This is the file-layer API of A09; coordinate.
- The `&Vec<u8>` returns and params (`torrent.rs:997, 1067, 1101, 1244, 1254, 1264, 3648`) become `&[u8]`.
- `lpdAnnounceAt` field naming (`torrent.rs:2789`), the `__2` overload suffixes (`error__2`, `set_files_wanted__2`, `get__2/3/4`) and needless `return`/`let mut this = ...; this` throughout: cosmetic. Do these with the R2 signature change.

## Simplification (DRY/YAGNI/KISS, complexity)

- S1: the `tr_return_if_fail!(tr_isTorrent(tor))` plus `unsafe { &*tor }` preamble appears in about 120 wrappers (`torrent.rs:3349-3569, 5536-5821, 6431-6579, 6862-7668`). R2 removes it.
- S2: `unsafe { (*self.session).X() }` with the same SAFETY text appears on 72 lines. Collapse it into one accessor (Unsafe removal item 2).
- S3: about 160 one-method `impl tr_torrent { }` blocks (`torrent.rs:349-2566`). Merge them per section.
- S4: setters of the form `if f != v { f = v; set_dirty() }`, 6 copies (`torrent.rs:1341, 1680, 1699, 1729, 1785, 1816`). Add one helper.
- S5: duplicate pairs to merge:
  - `tr_torrentStart` / `tr_torrentStartNow` (`torrent.rs:5787-5811`).
  - `set_tracker_warning` / `set_tracker_error` (`:3056-3080`).
  - `set_local_error` / `clear` (`:3085-3105`).
  - `load_download_dir` / `load_incomplete_dir` (`:7894-7930`).
  - The 8 ResumeHelper getter/setter pairs (`:7805-7888`).
  - `tr_ctorGetPeerLimit`/`GetPaused`/`GetDownloadDir` (`torrent_ctor.rs:853-914`).
  - `percent_complete`/`percent_done` and `has_valid`/`size_when_done` cache dance (`completion.rs:169-189, 524-599`).
  - The `size_when_done_.set(None); has_valid_.set(None)` pair, 3 copies (`completion.rs:715, 738, 809`).
- S6: queue-move prologue and comparator, 4 copies (`torrent.rs:3861-3972`). MoveUp and MoveDown loops are mirror images (`:3898-3948`). Use one helper with a direction parameter.
- S7: six `tr_logAdd*Tor!` macros (`torrent.rs:2864-2904`). Use one, parameterised by level.
- S8: YAGNI.
  - `placeholder_fpm_` and the triple `tr_file_piece_map` construction (`torrent.rs:353-355, 394, 402-403, 431, 2819`) go with B2.
  - The unused `tr_torrent__Speed` alias (`torrent.rs:118`, no references) is dead now and can go.
  - `OptionalArgs::new()` duplicates `Default` (`torrent_ctor.rs:458-475`).
  - `new()` duplicates `Default` (`torrent.rs:2196, 2268`).
  - `tr_torrents__Key` trait for two `contains` overloads (`torrents.rs:261-283`).
  - The no-op `drain(remove_it..)` after `retain` (`torrent_queue.rs:222-224`).
  - The always-false `< 0` on `u64` (`completion.rs:842-843`).
  - The redundant `len == 0 ||` (`torrent_ctor.rs:738`).
- S9: the `verify_done_callback_` take/restore dance (`torrent.rs:6142-6152`, DEV torrent.558) is needed only because a `&mut` would otherwise be live. After R1 it becomes a plain `if let Some(cb) = &mut tor.verify_done_callback_ { cb(id) }`, called with no outer borrow.
- S10: the remove-file triple (`torrent.rs:4487-4491`) becomes a loop over `(dir, suffix)`. The download-dir fallback branches are duplicated (`:4655-4667`). `base + '/' + subpath` is built 3 times (`:5957-5959, 6277-6282`).
- S11: tests.
  - Fixture setup is copy-pasted: `torrent_test.rs` 4×, `torrent_queue_test.rs:141-307` 3×, `torrents_test.rs:347-506` 3×, `completion_test.rs` 14×.
  - The `TorFilenames` list is duplicated (`torrent_test.rs:37`, `torrent_queue_test.rs:97`, `torrents_test.rs:405, 469`).
  - About 50 `expected_log_size += 1` lines (`torrents_test.rs:60-311`).
  - Extract helpers only. The assertions must stay intact (no test weakened).
- Complexity (functions to split when touched):

  | Function | Location | Branches | Notes |
  |---|---|---|---|
  | `tr_torrent::init` | `torrent.rs:4639-4890` | about 17 | 250 lines. Split into load-resume, dirs, announcer-register, start-decision. |
  | `stats` | `:5316-5525` | about 14 | |
  | `count_has_bytes_in_span__st` | `completion.rs:840` | about 11 | |
  | `start` | `:4070` | about 10 | |
  | `rename_path_in_session_thread` | `:7483` | about 9, depth 4 | |
  | `on_verify_done` | `:6058` | about 8, depth 5 | |
  | `activity` | `:1458` | about 8 | |
  | `renameTorrentFileString` | `:7392` | about 8 | |
  | `on_tracker_response` | `:6783` | about 8 | |
  | `recheck_completeness` | `:6316` | about 7 | |
  | `stop_if_seed_limit_reached` | `:3771` | about 7 | |
  | `set_location_in_session_thread` | `:4989` | about 7 | |
  | `set_download_dir` | `:7143` | about 7 | |

## TEST-ONLY candidates

Evidence: a scripted scan over `crates/**/*.rs` with `//` lines excluded. A function is listed when it has no reference outside its own definition line and test files (`*/tests/*`, `*_test.rs`, `test_fixtures.rs`). The re-export line in `transmission.rs` is not counted as a use. Every listed name is one of these:
- a `transmission.h` public API function re-exported from `transmission.rs`, or
- a test hook.

The final dead-code unit must first get a user ruling on whether the libtransmission public API counts as a feature. The daemon, utils and rpcimpl do not use these; the GTK, Qt and macOS clients upstream do. Listed for that unit only, never earlier.

**Referenced only from tests** (all in `torrent.rs` unless noted). The test that uses each one is in brackets.
- `tr_torrentAmountFinished` `:5773` and `tr_torrentAvailability` `:5756` [`torrents_test.rs:224-229`, null probes].
- `tr_torrentFileCount` [`move_test`, `torrents_test`].
- `tr_torrentFilenameToBuf`, `tr_torrentGetBytesLeftToAllocate` `:6898`, `tr_torrentGetTrackerListToBuf` `:6884` [`torrents_test`].
- `tr_torrentGetCurrentDir`, `tr_torrentGetDownloadDir`, `tr_torrentSetDownloadDir` [`torrents_test.rs:139-164`].
- `tr_torrentSetLocation` [`move_test.rs:357`, `torrents_test`].
- Torrent getters and setters probed by `torrents_test`:
  - `tr_torrentGetIdleLimit`, `tr_torrentGetIdleMode`, `tr_torrentSetIdleLimit`, `tr_torrentSetIdleMode`.
  - `tr_torrentGetPeerLimit`, `tr_torrentGetPriority`.
  - `tr_torrentGetRatioLimit`, `tr_torrentGetSeedRatio`, `tr_torrentSetRatioLimit`, `tr_torrentSetRatioMode`.
  - `tr_torrentSetFileDLs`, `tr_torrentSetFilePriorities` `:7638`, `tr_torrentSetTrackerList`.
  - `tr_torrentUseSpeedLimit`, `tr_torrentUsesSessionLimits`, `tr_torrentUsesSpeedLimit`.
  - `tr_torrentView`, `tr_torrentWebseed`, `tr_torrentWebseedCount`.
- `tr_torrentName` [`rename_test`].
- `tr_torrentRenamePath` [`rename_test`, `torrents_test`].
- `tr_torrentFindFile` `:7119`: the only non-`tests/` caller is `inout.rs:562`, inside `#[cfg(test)]` at `inout.rs:541`. Tests: `move_test`, `rename_test`, `torrents_test`.
- `tr_ctorGetMetainfo` (`torrent_ctor.rs`) [`resume_test`, `torrent_metainfo_test`, `test_fixtures`].
- `tr_ctor::set_verify_done_callback` (`torrent_ctor.rs:383`) [`test_fixtures.rs:706`]. The whole `verify_done_callback_` plumbing (`torrent.rs:2792, 4976, 6142-6152`; `torrent_ctor.rs:369-385, 521`) serves only this test hook. Keep it with the hook.

**No caller at all, not even tests** (dead):
- In `torrent.rs`: `tr_torrentFindFileToBuf` `:7133`, `tr_torrentFindFromMagnetLink`, `tr_torrentFindFromMetainfo`, `tr_torrentGetQueuePosition`, `tr_torrentGetRatioMode`, `tr_torrentSetMetainfoFromFile` `:3190`.
- In `torrent_ctor.rs`: `tr_ctorGetDownloadDir`, `tr_ctorGetPaused`, `tr_ctorGetPeerLimit`, `tr_ctorGetSourceFile`, `tr_ctorSetDeleteSource`, `tr_ctorSetPeerLimit`.
- These are public API too; the same ruling applies.
- Not public API: `tr_torrent__Speed` (`torrent.rs:118`). It can be removed at any time (S8).

## Rejected haiku claims

- torrent.rs.part1 `:834` negative `n_tabs`: not rejected. It is merged into B9 (the effect is an out-of-bounds write, not just a big count).
- part1 `:437-439` (move out of Box leaves dangling pointers): no code moves a `tr_torrent` out of its Box (`new` returns `Box`; `tr_torrentNew` `into_raw`s it). The real problem is aliasing, which is B2.
- part1 `:1194/1205/1226/471` (session null on an unattached torrent): `session` is set in `tr_torrentNew`/`init` before any caller reaches these. `store_filename` (used by the session-less queue test) does not touch the session (`:1178-1180`).
- part1 `:1021` (stale subpath cache): `file_subpath_c_` is rebuilt for every file whenever the metainfo changes (`torrent.rs:4909`). An out-of-range `i` cannot have a slot.
- part1 `:721` `wrapping_sub` on an inverted span: spans come from `tr_file_piece_map`, where `begin <= end` by construction. This mirrors the upstream unsigned arithmetic.
- part1 `:375-376, 401` (`Default` placeholders): `Default` equals value-init for these POD and `Option` fields.
- part2 `:2456-2461` (writes while the lock guard is live): the guard borrows only the session mutex, not the torrent, so there is no alias.
- part2 `:2453`, `:1891`, `:1997-2000` (safe fns with raw pointers): valid, merged into B11.
- part2 `:1546, 1580, 2465`: valid, merged into B1.
- part3 `:3296` `cast_mut`: valid, B3.
- part3 `:3632`: valid, B7.
- part3 `:3861/3884/3968` (null with count 0): `shim::slice_from_raw_parts` returns `&[]` for `len == 0` (`shim/slice.rs:20-23`).
- part3 `:3665` (`data()` write through a cast): `tr_pathbuf::data` takes `&mut self` (`tr_strbuf.rs:272`), and `tr_sys_path_native_separators` is a no-op on POSIX (`file_posix.rs:869-871`).
- part3 sort closures (`:3864-3972`) and `:3156`, `:3194` (missing null checks): the upstream contract with Rust-only callers. Merged into B11 (fixed by references), not separate bugs.
- part3 `:2799, 2807`: same as part1 `:437`; covered by B2.
- part3 `:3349-3555` (`&mut *tor` across setters): these setters (speed limit, ratio, idle) fire no observer and do not re-enter (`set_dirty` only). This is the M-19 "no path back" verdict, re-checked. Only `tr_torrentSetFileDLs` re-enters; it is in B1.
- part3 `:3490/3476` (f32 ratio): upstream stores `float seed_ratio_` (`torrent.h:1404`), and the RPC echo (`1.100000023841858`) is byte-identical to the C++ reference, which wire parity requires. The ratio-goal error is about 1e-7 relative (about 0.1 byte per MB). This is a precision property, not wrong logic (D-111(c)).
- part4 `:4783`: valid, B8.
- part4 `:4057` (Box freed under a live lock): the guard holds only the session's recursive mutex (`:468-471`), so freeing the torrent while it is held is what upstream does and is sound.
- part4 `:4916`: valid, B1.
- part4 `:4517`, part6 `:6911`, `:7758` (`file_count as u32`): `tr_file_index_t` (u32) is the metainfo's own file-index type. A torrent with more than 2^32 files cannot be parsed: each file entry costs bytes in a bounded `.torrent`. Unreachable.
- part4 `:5093, 5104` (`'static` laundering): interned strings live forever in the quark table, so the invariant is true. Moved to Rustification (`sv() -> &'static [u8]`).
- part4 `:4135/4144` (raw alias in `start`): two raw pointers and a later `self` use, with no interleaved use of the raw pointer after `self` resumes. No aliasing violation.
- part5 `:6146-6151` (callback resurrected): `verify_done_callback_` is set only by the test fixture (`test_fixtures.rs:706`), whose callback never clears itself. Every reachable run behaves as upstream. The design goes with S9 and R1.
- part5 `:6082`: valid, B6.
- part5 `:6143` (use after free if the callback frees the torrent): upstream reads `tor->start_when_stable_` after the callback too, and the only callback (the test fixture) does not free. Not reachable. S9 and R1 remove the pattern.
- part5 `:6029-6049` (unlocked verify writes): valid, but already ledger TORRENT-XTHREAD (A16). Not duplicated.
- part5 `:6193-6195` (ResumeHelper plus raw pointer): `ResumeHelper::new(*mut)` (`:295`) and the second `self as *mut` are sibling raw pointers. No reference is live. Unsafe-removal item 7 cleans this up.
- part5 `:5316` (`stats(&mut self)`): this is a receiver choice, not a bug. B3 makes it `&self`.
- part5 `:5894` (`verify_progress_ = 0.0`): upstream `verify_progress_ = {}` on a `float` is also 0.0 (`torrent.cc:1599`, `torrent.h:1403`).
- part5 `:5523` (`goal - left` underflow): `left` is clamped to `goal - uploaded` or 0 (`:3303-3305`), so `left <= goal` always.
- part5 `:5569-5591` (unchecked file index): Rust indexing panics, and there is no UB and no C ABI. All callers iterate `0..file_count`. An enum or `Option` API is a Rustification item.
- part5 `:6287/6304` (`let _`): valid, B12.
- part6 `:6775` (`unwrap` panic): the announcer is created in session init before any torrent and destroyed after all torrents are freed, so `None` is unreachable.
- part6 `:6927/6935` (checked vs wrapping add): the sum of wanted file sizes is at most the metainfo total size, which fits in u64. The checked add cannot overflow.
- part6 `:7588-7599`: valid, merged into B5.
- part6 `:7785` (blocks snapshot): this is the deliberate p6-fix DEV completion.006 (the state is behind a lock). Callers use it immediately.
- torrent_ctor `:237...907` (index panic): a Rust bounds-check panic, not UB, and all callers pass `TR_FALLBACK`/`TR_FORCE`. Moved to Rustification (enum).
- torrent_ctor `:602`: valid, B8. torrent_ctor `:722`: valid, merged into B11.
- torrent_queue `:58, :363-380`: refined into B4 (aliasing under SB, not use-after-free; the session keeps both alive).
- torrents `:332-352`: merged into B11.
- torrents `:431-435` (null in release): every caller passes a live registered torrent (`freeTorrent` `:4043`). The fix is B11's reference signature.
- torrents `:440-443` (all equal hashes removed): `tr_torrentNew` rejects duplicate info hashes (`:4945-4950`), so two live torrents never share one.
- torrents `:416` (id truncation): reaching it needs 2^31 adds in one process, with `by_id_` growing 8 bytes per add, i.e. 16 GiB. Unreachable.
- completion `:475` / `:480` (dangling temp / null tor): `new__2(null, &temp)` (`torrent.rs:393`) is overwritten at `:439` before any call, so nothing dereferences it. The placeholder goes with B2 (S8).
- completion `:215,223`: valid, B10. completion `:649`: valid, merged into B9.
- completion `:934, :985` (TEST-ONLY tags on `caches_are_sync`/`completion_is_sync`): these are compile-time Sync assertions in test code. They are tests, not dead production code, so they are not candidates.
- completion_test `:53` (`makeCompletion` safe fn with a raw pointer), `:647` (`set_raw` safe with a raw pointer): test helper, and the bitfield API (A12). The test-side fix is Unsafe removal item 12.
- completion_test `:122...` (`PieceSize as u32`): the constant is 1 MiB, fixed by the upstream test.
- completion_test `:283` (`piece_loc(1,0,0)`): the Rust signature has no default arguments (`block_info.rs:238`). Upstream's defaults are `offset = 0, length = 0`, so the call is identical.
- torrent_queue_test `:322` (`let _` read): a failed read surfaces as the content mismatch the test asserts next, so the test still fails.
- torrent_queue_test `:175` (drained torrents left in the map): latent and not exercised. The map is not consulted after `drain` in this test.
- torrent_queue_test `:54` (null `test_` if `mediator_init` is skipped): every test calls it (fixture `:113`). B4's per-call mediator removes the two-phase init.
- torrent_queue_test and torrent_test TEST-ONLY tags on fixtures (`TorrentQueueTest`, `MockMediator`, `mediator_init`, `TorFilenames`, `TorrentTest`): these are test code. Removing them would remove tests, so they are not candidates.
- torrent_test `:60` (no null check): this is the upstream test form, and `torrentInitFromFile` asserts internally (`test_fixtures.rs:922-925`).
- torrent_test `:88` (`i32` positions cast): the constants are non-negative literals. This is cosmetic.

## Coverage

Finding files read (all of the area):
- `docs/audit/files/crates/libtransmission/src/torrent.rs.part1.md`
- `docs/audit/files/crates/libtransmission/src/torrent.rs.part2.md`
- `docs/audit/files/crates/libtransmission/src/torrent.rs.part3.md`
- `docs/audit/files/crates/libtransmission/src/torrent.rs.part4.md`
- `docs/audit/files/crates/libtransmission/src/torrent.rs.part5.md`
- `docs/audit/files/crates/libtransmission/src/torrent.rs.part6.md`
- `docs/audit/files/crates/libtransmission/src/torrent_ctor.rs.md`
- `docs/audit/files/crates/libtransmission/src/torrent_queue.rs.md`
- `docs/audit/files/crates/libtransmission/src/torrents.rs.md`
- `docs/audit/files/crates/libtransmission/src/completion.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/torrent_test.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/torrent_queue_test.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/torrents_test.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/completion_test.rs.md`

Ledgers swept by grep:
- `UPSTREAM_BUGS.md`: only UB-completion-001, fixed.
- `DEVIATIONS.md`: torrent.010-012, .150-151, .200-202, .250-252, .300-301, .350-357, .400-407, .450-451, .500-503, .550-558; torrent_ctor.100-103; torrent_queue.001; torrents.002; completion.001-007.
- `DECISIONS.md`: D-081, D-111, D-112, D-113.
- `docs/phase4/miri-list.md`: M-17 to M-21.
- `docs/audit/review/ledger-bugs.md`: TORRENT-XTHREAD and X-DEBUG-ASSERTS cited, not duplicated.
