# RW-19b S8 design addendum r1 (A98, designer 98-2 opus; no code, no build)

Base: 91609e5c (A95 gate tip, BUG-88 in). Rust lines are of that base, `crates/libtransmission/src/` unless named; the
coder re-locates by content. Inputs: `../A92/RW-19b-design.md` r3 (sec. 1 C1-C10, 3.3 "Residual", 3.6, 4, 5 row 8),
`../A95/RW-19b-S7-design.md` r3 and its three reviews, `../A95/RW-19b-S7e-note.md`, `../A95/RW-19b-code-review-S7e.md`
(F1), PLAN-units-rewrites.md "RW-19b", D-19038, D-19045, D-19050, D-10105. Upstream: `upstream/libtransmission/cache.cc`
(write_contiguous :65-113, write_block :131-158, read_block :176-185, flush_span :189-205, flush_biggest :225-239,
cache_trim :241-252), inout.cc tr_ioWrite (the `//|` text at inout.rs:551-570), torrent.cc on_file_completed /
on_piece_completed / on_block_received / stop_now (the `//|` text at torrent.rs:7387-7537, :4466-4530), session.h
flush_torrent_files / close_torrent_files / close_torrent_file (`//|` at session.rs:8110-8146).
Counting: D-685 (moved unsafe is not removed; "m" = measured where it differs); booking basis S7 F6 (every unsafe op
gets its own `// SAFETY:` block, also inside an `unsafe fn`; a raw fn is booked "fn + block").
Rulings applied: D-19045 (soundness before count), D-19050 (lowest count among sound forms that keep upstream's function
structure and order of effects; by-id where it changes no behaviour; a net raise above +6 goes to the OWNER costed).

## 0. Verdict
- Every S8 item is **unsound today** (sec. 1). One new finding is wider than the homed rest: the `init_files_wanted`
  drain is UB at **every tr_torrentNew** (sec. 2.7: the swarm observer forms `&*tor` through the table pointer even with
  no wishlist, then the drain pops the queue through the table pointer, under three protected `&mut tr_torrent`).
  Only `recalculate_hash`'s frame closes as sound (sec. 2.5: verify reads are whole blocks and never flush).
- Core form (S8a): **the Cache stops running tr_ioWrite's error step under its own borrow**. A failed write is returned
  as a value (`CacheFail::Write`), and a session-level executor `tr_session::cache_run` runs the error step (local error,
  `tr_torrentStop`) with no Cache, registry or torrent borrow live, then the Cache's own remaining steps (cache.009
  log/discard/continue-trim). Same calls, same order as upstream (sec. 3).
- The own-path frames above the flush (`on_block_received_queued` -> `on_piece_completed` -> `on_file_completed`,
  `set_sequential_download_queued`) hold a protected `&mut self` across an inline stop: by-id (S8b) and raw (S8c).
- Read path: the inline stop on a read-flush failure is a port-only path (upstream's read_block never writes) and it runs
  under peer frames (`add_next_block(&mut self)`, the bandwidth pulse loop of raw peer pointers): a suspected **port
  bug, heap use-after-free** (sec. 2.4, Q5). Chosen R2: the error step is queued to the session thread; behaviour change
  on a port-only path (Q4).
- Budget (form K, chosen): **S8a +2 (m -1), S8b +4, S8c +5 (incl. rpcimpl.rs +1, Q2) = +11 booked, +8 m.** Each
  sub-stage <= +6; the stage total is above +6: **OWNER ruling needed (Q1)**, alternatives costed in sec. 4.
- Upstream bugs: none new (sec. 6). Port bug candidate: 1 (Q5).

## 1. Items: path, verdict, form (lines 91609e5c)
Hazards named below: **HC** = a second `&mut Cache` (`(*this).cache.as_deref_mut()` reborrows the Box contents) while an
outer `&mut Cache` is protected; **HT** = the torrent written (stop_now's `&mut *this` from the table pointer,
`set_local_error`, `pending_signals_` pops) or read (`&*root`) through another pointer while a caller's `&mut tr_torrent`
or `&tr_torrent` is protected; **HP** = a peer object written or freed by the swarm stop while a `&mut` of it is protected.
The inline stop: `tr_ioWrite_failed` inout.rs:584 -> `stop_mut` torrent.rs:4636 -> `stop_by_id` :4630 ->
`run_for_torrent` :4389 (inline on the session thread) -> `stop_now` :4471 (`&mut *this` :4481) -> `stopped_` emit
(swarm `on_torrent_stopped` peer_mgr.rs:4818 -> `stop` :2750 -> `remove_all_peers` :2317, peers dropped) ->
`close_torrent_files` session.rs:8128 -> `cache.as_deref_mut()` :8132 -> `flush_torrent_own` -> nested write (fails
again: no second stop, `error_type() == LOCAL`), "Failed to flush", `discard_torrent`.

| # | entry -> chain | held across the inline stop (protected) | verdict | form (sub-stage) |
|---|---|---|---|---|
| 27 | peer_msgs.rs:4214 / webseed.rs:561 / tests -> `write_block_in` cache.rs:300 -> `write` :225 -> `trim` :209 -> `flush_biggest` :184 -> `write_span` :107 -> `torrent_of` :58 (`&mut`) -> `tr_ioWrite` :131 | `&mut Cache` (5 frames), `reg: &tr_torrents`, the `torrent_of` `&mut` (closure arg :129) | **unsound**: HC at every inline write error (the nested close always reborrows the Cache), HT | executor (S8a) |
| 28 | `tr_ioWrite(tor: &mut)` inout.rs:553 -> `tr_ioWrite_failed(&mut)` :584 -> `stop_mut(&mut self)` torrent.rs:4636 | the torrent `&mut` in 3 frames | **unsound**: HT at every write error on the session thread | `pub unsafe fn tr_ioWrite(tor: *mut ..)`, `stop_mut` removed (S8a) |
| 26d | `client_got_block` peer_msgs.rs:4183 (raw `this`, `tor: *const`) -> whole-session `&mut *(*this).base.base.session` :4212 -> `write_block_in` | the Cache and registry borrows derived from the session `&mut` (the local itself is unprotected) | **unsound** (= 27/28); the peer side is as base (D-088 raw, can_read keep-alive peer_msgs.rs:4280; upstream's "this object will be destructed" note) | `tr_session::cache_write_block(s, id, ..)`; no whole-session `&mut` (S8a) |
| CL | `tr_sessionSetCacheLimit_MB` session.rs:7325 (RPC `cache-size-mb` on the session thread) -> `set_limit` :269 -> `trim(None)` | `&mut Cache`, `reg` | **unsound** (= 27, HC); caller holds nothing | `cache_run(session, set_limit_in)` (S8a) |
| RF | read-path flush error: `Cache::read` cache.rs:242 -> `flush_range(.., Some(tor))` :255 -> `write_span` own branch :116-125 -> `torrent_of` `&mut` + `tr_ioWrite_failed` | `read`'s `tor`, `flush_range`/`write_span` `own`, `&mut Cache` (HC, HT); callers: peer_msgs.rs:4772 in `add_next_block(&mut self)` :4723 (HP), inout.rs:493 | **unsound** (HC, HT, HP; sec. 2.4 UAF suspicion) | `tr_session::cache_read`, error step queued (R2) (S8a) |
| S2-a | `close_torrent_files(this, tor: &tr_torrent)` session.rs:8128; callers stop_now torrent.rs:4518, tr_torrentRemoveInSessionThread :4551, set_location :5362, recheck head :6792 (all raw) | the `tor` parameter (new in S2) | **unsound** (HT, nested stop under it) | upstream id form `close_torrent_files(this, tor_id)` (S8a) |
| S2-b | `flush_torrent_files(this, tor: &tr_torrent)` :8117; callers `set_sequential_download_queued(&mut self)` torrent.rs:1580, `on_piece_completed(&mut self)` :7428 | `tor` + the callers' `&mut self` | **unsound** (HT) | upstream id form (S8c, after both callers are ref-free) |
| S2-c | `close_torrent_file(this, tor: &tr_torrent, file)` :8147 <- `on_file_completed(&mut self)` :7390 <- `on_piece_completed` :7443 <- `on_block_received_queued(&mut self)` :7479 <- peer_mgr.rs:3159 | `tor` + 3 `&mut self` frames | **unsound** (HT) | frames by-id, `close_torrent_file(this, tor_id, file)` (S8b) |
| S2-d | `Cache::flush_file_in(.., tor)` :169, `flush_torrent_own(.., tor)` :165 | `tor`, `own` | **unsound** (HT, HC) | executor; own forms removed in S8c |
| S2-e | `recalculate_hash(tor)` inout.rs:463 -> `read_block_slice` :493 | `tor` | **sound** by trace (sec. 2.5) | call line via `cache_read` (S8a) |
| R-s | `stop_mut(&mut self)` torrent.rs:4636 (rest; only caller inout.rs:588) | self | **unsound** (= 28) | removed; `tr_torrentStop(tor)` (upstream text) (S8a) |
| R-i | `do_idle_work(&mut self)` torrent.rs:2938 (rest; only caller c37_regress.rs:181) | self | **unsound**: a ratio/idle or completeness callback may free the torrent under it (BUG-86 class) | `pub unsafe fn do_idle_work(this)` (S8c) |
| R-d | `init_files_wanted(&mut self)` torrent.rs:913 drain (rest; callers torrent_ctor.rs:699/701, resume.rs:236/237) | self, `init_torrent_wanted`'s / `load_dnd`'s `tor: &mut`, `init_load_resume_(&mut self)` :4977 | **unsound at every tr_torrentNew** (sec. 2.7) | swarm observer touches no torrent byte without a wishlist (D1) + own-provenance drain (D2) (S8c) |

## 2. Traces

### 2.1 Items 27, CL, 26d (write side)
- Upstream (cache.cc:96-112, :131-158, :225-252): `write_block` -> `cache_trim` -> `flush_biggest` -> `write_contiguous`
  -> `tr_ioWrite(*tor, ..)`; on error tr_ioWrite sets the local error and calls `tr_torrentStop` **inline** (session
  thread), whose `stop_now` -> `close_torrent_files` -> `cache->flush_torrent` re-enters the Cache; then the error
  propagates (`return err`) through write_contiguous / flush_biggest / cache_trim. No upstream frame uses an iterator
  after the error return, so upstream is memory-safe; the port is not, because `&mut self` is a protected Unique tag.
- Port base: the outer `&mut Cache` is the protected receiver of `write`/`trim`/`flush_biggest`/`write_span`; the nested
  `close_torrent_files` (session.rs:8132) forms a second `&mut Cache` from the Box: HC. Independent of whether the
  torrent has cached blocks (the reborrow happens before the span walk). Also HT: `torrent_of` gives a torrent `&mut`
  that is the protected argument of the `map_or` closure (:129) and of `tr_ioWrite`/`tr_ioWrite_failed`/`stop_mut`,
  and `stop_now` writes the torrent through the table pointer.
- 26d: `session` (:4212) is an unprotected local `&mut tr_session`; the nested stop's raw-pointer accesses to other
  session fields pop it only on those bytes, and nothing reads `session` afterwards. The UB is the Cache/registry chain
  above. The `this` peer may be removed by the swarm stop; `client_got_block` holds it raw and reads nothing of it after
  `return err` (as upstream, "NB: if writeBlock() fails ... this object will be destructed"); `process_peer_message`
  (:3846) is raw and `can_read` holds `msgs_keep_alive` (:4280). Not changed by S8.
- Webseed `on_block(&mut self)` webseed.rs:552: the inline stop reaches no webseed object (stopped_ observers: swarm
  `stop` -> peers only, wishlist reset, handshakes; announcer; verify; close files; resume). Sound for S8; the webseed
  handle (`Core.peer`) is S9's.
- CL: `tr_sessionSetCacheLimit_MB` (raw session; any thread): on the session thread the stop is inline (HC); off it,
  `run_for_torrent` queues (no re-entry).

### 2.2 Item 28 and the stop_mut rest
`tr_ioWrite(tor: &mut)` (:553) holds a protected `&mut` across `tr_ioWrite_failed(tor)` (:566) -> `stop_mut(&mut self)`
-> `stop_by_id` (table lookup) -> `stop_now(table ptr)` -> `&mut *this` (:4481): a foreign write under three protected
`&mut`. Production callers after S8a: none (the Cache uses `tr_ioWrite_io` + the executor). Test callers:
bug88_regress.rs:32 (test thread: the stop is queued, no re-entry), bug38c_regress.rs:18 and cache_test.rs:493 (no
error), the oracle cache_test.rs:271/:302 (test thread, no error in the differential script), rw18_regress.rs:1505
(G26b, session thread, no error). The type is unsound (a safe fn whose error path is UB on the session thread), so the
signature changes.

### 2.3 S2 own-path frames (write)
- S2-a: `close_torrent_files`'s `tor: &tr_torrent` is protected for the whole call; the nested stop of the same
  torrent (mode 2 golden `rw19b_own_flush_error_stop`, rw18_regress.rs:1880-1906) writes it through the table: HT. All
  four callers hold only raw pointers, so upstream's id form is sound for success and error paths.
- S2-b/c: `on_block_received_queued(&mut self)` (peer_mgr.rs:3159 `(*tor).on_block_received_queued(..)`, statement-
  scoped but protected for the whole call) -> `on_piece_completed(&mut self)` -> [sequential: `flush_torrent_files`]
  -> `on_file_completed(&mut self)` -> `close_torrent_file` -> flush error -> inline stop: HT under three protected
  `&mut self`. Reach: every file completion with cached blocks and a failing disk (disk full is the common case);
  sequential mode at every piece completion. Upstream order after the stop: `file_mtimes_[file] = tr_time()`,
  `update_file_path` (rename), the next files of the piece, then the BUG-11c drain at peer_mgr.rs:3161.
- `set_sequential_download_queued(&mut self)` (:1572): flush first, then flag, signal, dirty. Callers: rpcimpl.rs:1155
  `torrent_mut(tor).set_sequential_download_queued(v)` (RPC torrent-set `sequentialDownload`, a `&mut` protected for the
  call), the wrapper `set_sequential_download(&mut self)` :2929 (init: init_dirs_tail_ :4975, resume.rs:561/:626, where
  the new torrent has no cached block, so no IO; tests c37:199, rw15a:263).

### 2.4 Read-path flush error (RF)
- Upstream `read_block` (cache.cc:176-185) never writes: a hit copies, a miss reads the disk. The port's flush before a
  disk read (cache.006) is a deviation, so the read-path stop exists only in the port.
- Base: `add_next_block(&mut self)` peer_msgs.rs:4723 -> `read_block_slice(.., tor_ref, ..)` -> flush error -> inline
  stop -> swarm `remove_all_peers` (peer_mgr.rs:2317) -> `remove_peer` forms `base_peer_msgs_mut()` on this peer
  (foreign write under the protected `&mut self`: HP) and drops the swarm's `SharedPtr`. On the pulse path
  (`bandwidth_pulse` peer_mgr.rs:6474, raw `get_unsized()` pointers, no keep-alive) that is the last strong reference:
  the peer is freed while `add_next_block` runs; it then reads `self.io_ref()` (:4791) and `fill_output_buffer` loops,
  and the pulse loop goes on over the other freed peers of that swarm. **Suspected heap use-after-free, port bug**
  (needs a peer that requests a range crossing a block boundary over a cached block, plus a failing disk; remote peers
  choose request offsets). From `can_read` (keep-alive :4280) it is HP only. Q5 asks a BUG number once the container-
  ASan test B-RF (sec. 5) reproduces it.
- Options: R2 (chosen) queue the error step; R1 no error step on the read path (the blocks stay cached, the next
  trim/close flush stops the torrent); R3 compose the read from cached blocks and disk without flushing (no write on the
  read path at all; G26b and the cache.006 tests change, larger); R-inline keep the inline stop and make the peer frames
  raw (`add_next_block`, `fill_output_buffer(_impl)`, `on_peer_made_request`, ... >= +8) and re-validate the pulse loop.

### 2.5 recalculate_hash (S2-e): sound, closed by trace
`recalculate_hash` (inout.rs:463-533) reads `loc = tor.block_loc(block)`, `len = tor.block_size(block)` for each block.
`Cache::read` (cache.rs:242): a cached block is a hit (`off 0 + len <= cached.len()`); an uncached block flushes
`first..=last` = that one block, which has no span, so `write_span` never runs: no IO, no error step. Pinned by G25v.

### 2.6 do_idle_work rest (R-i)
`do_idle_work(&mut self)` torrent.rs:2938 calls `do_idle_work_queued(self as *mut)` (:2942), whose ratio/idle limit or
completeness callback may call `tr_torrentRemove`: dealloc under the protected `&mut self` (BUG-86 class). Test-only
caller c37_regress.rs:181; "test-only functions stay", so it becomes raw.

### 2.7 init_files_wanted drain (R-d), wider than recorded
- `set_files_wanted__2_queued` (torrent.rs:2510) pushes `FilesWantedChanged` unconditionally, so every tr_torrentNew
  drains twice from `init_torrent_wanted` (torrent_ctor.rs:699/701; resume `load_dnd` :236/237 too when a resume holds
  dnd). The frames above: `init_files_wanted(&mut self)`, `init_torrent_wanted(.., tor: &mut)` / `load_dnd(tor: &mut)`,
  `init_load_resume_(&mut self)` (:4977, called statement-scoped from the raw `init` :5188).
- (a) The emit: the swarm exists since S5 (addTorrent before the resume load), its observer peer_mgr.rs:2195 calls
  `wishlist_notify` (:4789), which builds the mediator **before** testing the wishlist: `tr_swarm::tor_of(&self.tor)`
  (:2237, `&**tor`) is a shared retag of the root, i.e. a foreign read under the protected `&mut`: UB even with no
  wishlist (it is None until `on_torrent_started` :4810).
- (b) The drain (S7e review F1): after the emit `emit_pending_signals` (:2871) re-resolves `tor` through the table
  (:2894) and the next `pending_signals_.pop_front()` (a `&mut` retag of the field) writes through the table pointer.
- Same class, 0-cost to include (S7e review F1 named them): the init-time wrapper drains `set_file_priorities` (ctor
  :685-689, resume :254 via `set_file_priority` :975), `set_sequential_download` (:4975, resume :561/:626),
  `set_sequential_download_from_piece` (resume :564/:632). Their signals' only production observers are the swarm's
  `wishlist_notify` (tags 9-11, peer_mgr.rs:2196-2198); none can remove the torrent.

## 3. Forms

### 3.1 Cache (cache.rs, S8a; RW-11 rewrite file, no `//|` text)
- `torrent_of` (:57-62) -> `torrent_ref(reg, id) -> Option<&tr_torrent>` (`&*tor`; the one unsafe stays, 0). No torrent
  `&mut` is formed anywhere in the Cache after S8a.
- New (safe): `pub struct WriteFailure { pub tor_id, pub error: tr_error, pub resume: Option<Option<tr_torrent_id_t>> }`
  and `pub enum CacheFail { Io(Errno), Write(WriteFailure) }`; the `_in` methods return `Result<(), CacheFail>`.
- `write_span`: the IO through `own` (when its id matches) or `torrent_ref` (statement-scoped `&tr_torrent`) and
  `tr_ioWrite_io`; on error `Err(CacheFail::Write { tor_id, error, resume: None })` with nothing else done. cache.007
  null test unchanged.
- `flush_biggest` (:184-207): on `Write(f)`, when `caller.is_some() && caller != Some(owner)` set `f.resume =
  Some(caller)` and return it (base logged, discarded and returned Ok here); otherwise return it. `trim` propagates.
- New `pub(crate) fn resume_after_failure(&mut self, reg, f: &WriteFailure) -> Result<(), CacheFail>`: for
  `resume = Some(caller)`: the base cache.009 text (log "Cache write error {} for torrent {}", `discard_torrent(owner)`),
  then `self.trim(reg, caller)` (the base loop continues exactly there: `trim` is `while len > max`).
- `write` (:225): the zero-limit branch through `torrent_ref` + `tr_ioWrite_io`, `EINVAL` when unregistered (as base);
  failure -> `Write{.., resume: None}`.
- `read` (:242): unchanged except that a flush failure returns the `Write` value (its entry returns EIO, as base).
- The i32 adapters (:268-303) keep their signatures (cache_test oracle trait and differential loop untouched, F11) and
  return the errno only (`Write(f)` -> `f.error.code()`, read -> EIO): **they no longer run the error step**; doc line
  says so and names the `tr_session::cache_*` entries. Production calls none of them after S8a.

### 3.2 Executor and entries (session.rs, S8a; C10 form, `pub(crate)` safe fns over `*mut tr_session`)
```
pub(crate) fn cache_run(this: *mut tr_session, op: impl FnOnce(&mut Cache, &tr_torrents) -> Result<(), CacheFail>) -> i32
// SAFETY: `this` is live (C10); each Cache/registry borrow is a statement-scoped place borrow; none is live at the
// error step, which may re-enter this fn through stop_now -> close_torrent_files
unsafe {
    let mut r = op((*this).cache.as_deref_mut().unwrap(), &(*this).torrents_);
    loop { match r {
        Ok(()) => return 0,
        Err(CacheFail::Io(e)) => return e,
        Err(CacheFail::Write(f)) => {
            let tor = (*this).torrents_.get(f.tor_id);
            if !tor.is_null() && tr_ioWrite_failed(&mut *tor, &f.error) { tr_torrentStop(tor); }
            if f.resume.is_none() { return f.error.code(); }
            r = (*this).cache.as_deref_mut().unwrap().resume_after_failure(&(*this).torrents_, &f);
        }
    } }
}
```
One block (+1). The `.unwrap()` is the existing one moved (nothing new on the session thread, C9). Entries (no own block):
`cache_write_block(this, tor_id, block, data) -> i32` (upstream `session->cache->write_block`), `cache_flush_file(this,
tor, file) -> i32` (S8a own form `tor: &tr_torrent`, S8b `tor_id`), the 26f fns below. `cache_read(this, tor:
&tr_torrent, loc, setme) -> i32`: one block holding the read and, on `Write(f)`, `tr_session::queue_session_thread(this,
move || <the error step above by id, through a SessionPtr>)`; returns EIO (R2). It is the moved block of
peer_msgs.rs:4772 and inout.rs:493 (booked 0, m -1). If `tr_error` is not `Send`, capture `(code, message bytes)`.
- `tr_sessionSetCacheLimit_MB` (:7332-7339): `let _ = tr_session::cache_run(session, |c, r| c.set_limit_in(r, mem))`;
  its block goes (moved, m -1).
- `flush_torrent_files` (:8117): S8a `cache_run(this, |c, r| c.flush_torrent_own_in(r, tor))` (own form kept, its block
  moves, m -1); S8c `flush_torrent_files(this, tor_id)` with `flush_torrent_in` (upstream form; `flush_torrent_own` gone).
- `close_torrent_files` (:8128): S8a `(this, tor_id)` (upstream form): `let err = cache_run(this, |c, r|
  c.flush_torrent_in(r, tor_id));` then the existing block: `if err != 0 { log; discard }`, `close_torrent(tor_id)`.
- `close_torrent_file` (:8147): S8a `let _ = cache_flush_file(this, tor, file);` then the block for `close_file`; S8b
  `(this, tor_id, file)`.

### 3.3 inout.rs (S8a)
- `tr_ioWrite` (:553): `pub unsafe fn tr_ioWrite(tor: *mut tr_torrent, loc, writeme) -> i32` with `# Safety` (null not
  allowed; live, unreferenced; may be stopped), one block: `let error = tr_ioWrite_io(&*tor, loc, writeme); if
  tr_ioWrite_failed(&mut *tor, &error) { tr_torrentStop(tor); } error.code()` (each reborrow statement-scoped). `//|`
  lines unchanged; `[deviation: inout.013]` reworded (the tr_torrentStop public-entry form, RW-19 S4).
- `tr_ioWrite_failed` (:584): `pub(crate) fn tr_ioWrite_failed(tor: &mut tr_torrent, error: &tr_error) -> bool`: the
  `if error && type != LOCAL { set_local_error; return true } false` part only; the caller runs `tr_torrentStop(tor)`
  after the `&mut` ends. Same steps and order as upstream's if-block. 0 unsafe.
- inout.rs:493: `tr_session::cache_read(tor.session, tor, &block_loc, &mut buffer[..block_len as usize]) == 0` (no block;
  SAFETY text at :492 removed).

### 3.4 torrent.rs
- S8a: `stop_mut` (:4636-4644) removed (its lock block -1, real). Call lines :4518, :4551, :5362, :6792 pass
  `(*this).id()` / `(*tor).id()` / `id` (blocks stay, 0). DEV torrent.557 RW-19 S4 lines (:4601, :4630) reworded.
- S8b (by-id, `pub(crate) fn f(session: *mut tr_session, id, ..)`, one block each, lookup `(*session).torrents_.get(id)`
  then the body's statements on `(*tor)` statement-scoped; `TR_ASSERT` session thread as today):
  `on_block_received_queued(session, id, block)` (:7477-7537), `on_piece_completed(session, id, piece)` (:7408-7447),
  `on_file_completed(session, id, file)` (:7387-7404; `tr_session::close_torrent_file(session, id, file)`). Inside
  on_piece_completed the sequential flush stays `flush_torrent_files(session, &*tor)` until S8c. Caller peer_mgr.rs:3159
  `tr_torrent::on_block_received_queued((*tor).session, (*tor).id(), loc.block)` (existing context, 0). The test-only
  wrapper `on_block_received(&mut self)` (:2960) becomes by-id `pub(crate) fn on_block_received(session, id, block)`
  (queued call, then `emit_pending_signals((*session).torrents_.get(id))` in one block, +1). By-id changes no behaviour:
  the callers resolved this id on the same thread with no code between (S7 (a)/(b) shape); never null.
- S8c: `set_sequential_download_queued` (:1571-1592) -> `pub(crate) unsafe fn(this: *mut, is_sequential)`, one body
  block (+2), flush `tr_session::flush_torrent_files((*this).session, (*this).id())`; wrapper `set_sequential_download`
  (:2929) calls it with `self as *mut` in a block (+1; its callers keep their text). By-id is not sound here: the init
  wrapper callers hold protected `&mut` (as S7e N2). `do_idle_work` (:2938) -> `pub unsafe fn do_idle_work(this: *mut)`
  (+1; the :2942 block stays).
- S8c drain (D2, 0): `emit_pending_signals` (:2865-2905) body moves to `fn drain_pending_signals_(tor, reresolve:
  bool)`; `emit_pending_signals(tor)` = `drain_(tor, true)` (unchanged behaviour); new `pub(crate) fn
  emit_pending_signals_own(this)` = `drain_(this, false)`: pops and emits through the caller's pointer, never reads the
  table (no observer of these signals can remove the torrent). Used by `init_files_wanted` (:922) and the three
  init-time wrappers `set_sequential_download`, `set_sequential_download_from_piece`, `set_file_priorities`
  (:2931-2952). SAFETY text of init_files_wanted (:916-920) corrected.

### 3.5 peer_mgr.rs (D1, S8c, 0)
`wishlist_notify` (:4789-4795): build `med` inside `if let Some(w) = self.wishlist.as_mut()` (disjoint field borrows,
as today). No behaviour change: the mediator has no side effect; with no wishlist no torrent byte is read.

### 3.6 Other call lines
- peer_msgs.rs:4211-4218 (S8a, 26d): `let s = unsafe { (*this).base.base.session };` (the block stays) and `let err =
  tr_session::cache_write_block(s, (*tor).id(), block, block_data);`. :4766-4780: `ok = tr_session::cache_read(s,
  tor_ref, &tor_ref.piece_loc(..), &mut buf[..]) == 0` (block gone, m -1).
- webseed.rs:552-565 (S8a, the only webseed lines S8 touches): `let session = self.core.session as *mut tr_session;`,
  `tr_torrentFindFromId(unsafe { &*session }, tor_id)` (the existing block, now shared), `tr_session::cache_write_block(
  session, tor_id, block, Some(Box::new(data)));`. No whole-session `&mut`.
- rpcimpl.rs:1155 (S8c, **track C file, Q2**): `unsafe { tr_torrent::set_sequential_download_queued(tor, v) }` (+1).

## 4. Budget, alternatives and sub-stages
Per file, booked (m):
| sub | cache.rs | inout.rs | session.rs | torrent.rs | peer_msgs.rs | peer_mgr.rs | webseed.rs | rpcimpl.rs | total |
|---|---|---|---|---|---|---|---|---|---|
| S8a | 0 | +2 (+1) | +1 (0) | -1 | 0 (-1) | 0 | 0 | 0 | **+2 (m -1)** |
| S8b | 0 | 0 | 0 | +4 | 0 | 0 | 0 | 0 | **+4** |
| S8c | 0 | 0 | 0 | +4 | 0 | 0 | 0 | +1 (Q2) | **+5** |
| S8 | 0 | +2 | +1 | +7 | 0 | 0 | 0 | +1 | **+11 (m +8)** |

Alternatives (all keep soundness unless said):
| option | S8a | S8b | S8c | total | keeps upstream order | note |
|---|---|---|---|---|---|---|
| **K (chosen)** | +2 | +4 | +5 | **+11** | yes | frames by-id, set_seq raw |
| K' set_seq left as a rest | +2 | +4 | +1 | +7 | yes | the RPC `sequentialDownload` toggle with cached blocks and a failing disk stays UB; `flush_torrent_files` keeps an own variant for it; no rpcimpl line |
| K-raw frames | +2 | +8 | +5 | +15 | yes | `unsafe fn(this)` for the 4 frames |
| Q defer | +2 | 0 | +1 | +3 | **no** | own-path failure pushed as a `PendingSignal::WriteFailed` and applied at the caller's drain: the stop moves after `file_mtimes_`, `update_file_path` (rename), later files, the seq flag (resume content changes; G27f/G27s kill it) |
| L leave frames | +2 | - | +1 | +3 | n/a | S2-b/c frames stay UB on error |
| 28 by-id `tr_ioWrite(session, id, ..)` | +1 | | | K -1 | yes | adds an unlocked table read on the test thread (S7 criterion (c)): rejected |
| 28 keep `&mut` | 0 | | | K -2 | yes | unsound by type: rejected (D-19045) |
| read R1 / R3 | +2 | | | as K | n/a (port-only) | R1: torrent keeps running until the next flush; R3: larger change, G26b/cache.006 tests |
| read R-inline | >= +10 | | | >= +19 | yes | peer frames raw and pulse re-validation |
Every sub-stage is <= +6; the S8 total (+11) is above +6: **OWNER (Q1)**. Between S8a and S8c the own-form
`flush_torrent_files`/`close_torrent_file` (until S8b) run the error step under their `tor` parameter, as base: acceptable
only if S8a-S8c land in one batch, each its own commit and review (S7 F9 pattern).

## 5. Goldens (write first; mutations by script in the Linux dev container, reverted, one log per run)
Home: **tests/cache_session_thread_test.rs** (append; track A, no mod.rs line), since rw18_regress.rs is track C's (Q3).
Form (A92 sec. 4 rules): TEST_F on SessionTest; one `run_in_session_thread` closure per step group, no assert/unwrap
inside (`let ok = std::fs::write(..).is_ok()`), snapshot sent on a channel, asserts on the test thread; logs via
`tr_logSetQueueEnabled` under `crate::shim::gtest::global_state_lock()`, level and queue restored; broken dir = the
torrent's top directory replaced by a regular file (the cacheTrimErrorGoesToOwningTorrent recipe, ENOTDIR also as root);
fds closed first (`open_files_.close_torrent(id)` in the closure). Hygiene as S7 sec. 5 N8. Base form of each call line,
then its S8 form (D-697 list of the stage).
| test | steps / snapshot (base expectation) | S | mutation (base / stage) | killed because |
|---|---|---|---|---|
| G27a `cacheS8OwnTrimErrorStopsOwner` | limit 32 KiB; A blocks 0, 1 cached; dir broken; A block 2 (trim flushes A's span, caller A): (e2 ENOTDIR, LOCAL, cache len 0, logs [open err, Pausing, open err, Failed to flush A, Discarding A]) | 8a | M27a base: `tor.stop_mut()` removed in tr_ioWrite_failed; M27a' at S8a: `cache_run` skips the error step | logs lack Pausing and the nested lines, len 3 |
| G27b `cacheS8OtherTorrentTrimErrorOrder` | limit 32 KiB; A blocks 0, 1 cached; dir broken; the write of orphan 9999 block 0 trims A's span (the longest; caller 9999): (e 0, LOCAL, logs [open err, Pausing, open err, Failed to flush A, Discarding A, Cache write error 20 for torrent A, Discarding A]) | 8a | M27b base: cache.009 branch returns the error; M27b' at S8a: `resume_after_failure` runs before the error step | e 20 / the nested open err and Failed lines missing and order changed |
| G28 `cacheS8IoWriteErrorStopsInline` | dir broken; `tr_ioWrite` block 0 on the session thread: (rc ENOTDIR, LOCAL, logs [open err, Pausing]) | 8a | M28 base: stop removed in tr_ioWrite_failed; M28' at S8a: `tr_torrentStop` removed in tr_ioWrite | Pausing missing |
| GCL `cacheS8SetCacheLimitErrorStopsOwner` | A blocks 0, 1 cached (default limit); dir broken; `tr_sessionSetCacheLimit_MB(s, 0)`: (LOCAL, len 0, logs as G27a) | 8a | MCL base: `trim` removed from set_limit_in; MCL' at S8a: SetCacheLimit_MB calls `c.set_limit` directly | no error, len 2 |
| G25v `cacheS8VerifyReadNeverFlushes` | Complete A; block 1 cached (its own bytes); `tr_ioTestPiece(A, piece of block 0)`: (cache len 1, `stats().disk_writes` unchanged) | 8a | MV (both trees): in `read` the flush range ends at `last + 1` | reading block 0 flushes block 1: len 0, disk_writes +1 |
| G26r `cacheS8ReadFlushErrorQueuesStop` (written at S8a: pins R2) | A block 0 cached; dir broken; closure 1 `cache_read` [bs-8, bs+8): (EIO, len 1, error none, logs [open err]); closure 2 (next task): (len 0, LOCAL, logs [Pausing, open err, Failed to flush A, Discarding A]) | 8a | M26r: inline error step in cache_read; M26r': no queue | closure 1 shows the stop / closure 2 no LOCAL |
| existing `rw19b_own_flush_error_stop` (rw18, mode 2) | unchanged expectations | 8a | MS2: in close_torrent_files, `discard_torrent` before `cache_run` | nested flush finds nothing: lines missing |
| G27f `cacheS8FileCompletedErrorStopsBeforeMtime` | A block 0 cached, `file_mtimes_[0] = 1`, dir broken; base `(*t).on_file_completed(0)`, S8b `tr_torrent::on_file_completed(s, id, 0)`: (LOCAL, resume `progress.mtimes[0]` == 1, `file_mtimes_[0]` != 1) | 8b | M27f (both trees): the `file_mtimes_` store moved above close_torrent_file | resume holds the new mtime |
| G27s `cacheS8SequentialErrorStopsBeforeFlag` | A block 0 cached, sequential off, dir broken; base `(*t).set_sequential_download(true)`, S8c raw queued call + `emit_pending_signals_own`: (LOCAL, resume `sequential_download` false, `sequential_download_` true) | 8c | M27s (both trees): flag store moved above the flush | resume says true |
| B-RF `bugNN_upload_read_flush_error_no_uaf` (candidate, container ASan only; peer_msgs_test.rs fixture) | a peer request crossing blocks 0/1 with block 0 cached and a broken dir, served from the pulse path | 8a | base itself | heap-use-after-free on base if sec. 2.4 holds; rc 0 at S8a |
Existing pins kept: G7e-b `rw19b_init_files_wanted_bootstraps_and_emits` (count 1, D2), c37 traces (on_block_received
by-id, do_idle_work raw, set_sequential wrappers), cacheTrimErrorGoesToOwningTorrent, cacheTrimErrorOnSessionThread...,
the differential `cacheRewriteMatchesOldImplementation` (no write error in its script: unchanged).
**Miri: none.** Every S8 path needs a session, a registered torrent and the fd pool (C7/S5 reason); the D1/D2 provenance
claims and the "no Cache borrow at the error step" claim are evidenced by review and a grep of the diff.
Filters per sub-stage: A92 sec. 5 base set plus `cache cache_session_thread inout bug38c bug88 move c37 rw15e webseed rw10
peer_msgs peer_mgr rw19b torrent_ctor resume files_wanted p6_uc verify` and the container ASan run of the new tests.

## 6. Order of effects vs upstream, behaviour differences, upstream bugs
| path | upstream | base port | S8 |
|---|---|---|---|
| trim error, own torrent (G27a) | write fails -> local error -> stop (nested close-flush) -> error to writer | same | same (error step in `cache_run` right after the Cache returns; the Cache did nothing after the failed write) |
| trim error, other torrent | as above, the errno goes to the unrelated writer (no discard) | cache.008/.009: stop, then log + discard, trim continues, writer gets 0 | same as base (`resume_after_failure` after the step) |
| close flush (stop_now, remove, set_location, recheck) | flush error -> nested stop -> return | + log, discard, close fds | same |
| file completion | close flush -> (stop) -> mtime -> rename | same | same (by-id frames) |
| sequential toggle / piece | flush -> (stop) -> flag -> signal -> dirty | same | same (raw) |
| read crossing a cached block | no flush, no write (wrong bytes for unaligned hits: cache.006) | flush -> inline stop -> EIO | flush -> EIO; **stop queued** (R2) |
| init drains | emitted inline | queued, drained in the wrapper through the table | drained through the caller's pointer; same emits, same order |
Deviation rows (written on the unit branch before G0): cache.010 new (failures returned, executor, i32 adapters
errno-only); cache.006 extended (R2, behaviour change, port-only path); inout.013 reworded (raw tr_ioWrite, bool error
step); session.453/.459 reworded (upstream id forms restored; `cache_*` entries); torrent.557 (stop_mut gone, frames
by-id, wrapper on_block_received by-id, set_seq raw, do_idle_work raw); torrent.590 (own drain); one row each for
peer_mgr (wishlist_notify), peer_msgs and webseed (the cache entries); rpcimpl if Q2.
Upstream bugs: **none new**. The upstream propagation of one torrent's write errno to an unrelated writer is the known
DISKIO-B2 (cache.008/.009). Port bug candidate: sec. 2.4 (Q5).

## 7. Files and lines (91609e5c; the single source for the published list)
```
A98-S8a: cache.rs(57-62,100-303) inout.rs(486-497,538-590) session.rs(7325-7341,8110-8153 + new fns before 8153) torrent.rs(4515-4519,4548-4552,4598-4645,5360-5363,6790-6793) peer_msgs.rs(4205-4219,4762-4780) webseed.rs(552-565) tests/cache_test.rs(20-36,102-143,267-272,296-303,488-495) tests/cache_session_thread_test.rs(22-60, append) tests/bug88_regress.rs(32-34) tests/bug38c_regress.rs(18) tests/move_test.rs(205) tests/c37_regress.rs(169-177) [Q3: tests/rw18_regress.rs(1505,1734-1850)]
A98-S8b: torrent.rs(2958-2963,7385-7537) session.rs(8140-8153) cache.rs(169-175) peer_mgr.rs(3158-3161) tests/move_test.rs(209) tests/c37_regress.rs(178) tests/cache_test.rs(34-36) tests/cache_session_thread_test.rs(44-46, append) [Q3: rw18 mode-1 line]
A98-S8c: torrent.rs(905-925,1568-1592,2865-2963) session.rs(8110-8120) cache.rs(100-175) peer_mgr.rs(4789-4795) tests/c37_regress.rs(181) tests/cache_session_thread_test.rs(append) [Q2: rpcimpl.rs(1155)]
A98-S8 NOT: rpcimpl.rs (except Q2), rpc_*.rs, sys_net.rs, tests/rpc_test.rs, bug85/86_regress.rs, phase6_regress.rs, rs06_*, rs07b_*, rw18_regress.rs (except Q3), rw22_regress.rs, uns18_regress.rs; webseed.rs outside 552-565; peer_mgr.rs webseed lines; resume.rs; torrent_ctor.rs; tests/mod.rs
```
Test unsafe (booked): S8a +7 (bug88 +1, bug38c +1, cache_test restore +1, c37:171 -1, five new goldens +5; oracle :271/:302
and rw18:1505 Δ0), S8b +1 (G27f), S8c +2 (c37:181, G27s). Changed lines of existing tests are listed by pattern in each
note (D-697): `tr_ioWrite(tor_ref, ..)` -> `unsafe { tr_ioWrite(tor, ..) }` with the following `tor_ref` reads re-derived
(bug88:33-34); `cache.write_block_in(..)` -> `tr_session::cache_write_block(session, id, ..)` where the test expects the
error step (cache_test.rs:128-132, cache_session_thread_test.rs:50-53, move_test.rs:205, c37:171); `close_torrent_file(s,
tor, f)` -> `(s, id, f)` (S8b); the oracle's two tr_ioWrite lines (the oracle is a test copy; reason: the signature).
S9 interaction: S9 rewrites webseed.rs and the peer_mgr.rs webseed lines; S8 holds webseed.rs 552-565 (S8a) and peer_mgr.rs
3158-3161, 4789-4795 (S8b, S8c), disjoint from S9's peer_mgr hunks. Whoever integrates second rebases and keeps
`tr_session::cache_write_block` in `on_block` (one file, two units: needs the named OWNER ruling, Q8).

## 8. Questions for the OWNER
- Q1: S8 form and budget: K (+11 booked, +8 m; S8a +2, S8b +4, S8c +5) or K' (+7, set_seq RPC frame left as a rest) or
  Q (+3, the stop moves after the frame's remaining effects: order change); sub-stages S8a-S8c in one wave and batch.
- Q2: S8c changes one track C line, rpcimpl.rs:1155 (`set_sequential_download_queued` raw call, +1), or K' applies.
- Q3: forced track C test lines in rw18_regress.rs: :1505 (G26b, raw tr_ioWrite, Δ0), the mode-0/1 call lines of
  `rw19b_own_flush_error_case` (:1765-1777, to `cache_read` / `cache_flush_file`) and the mode-0 expectation (R2: a
  second snapshot after the queued stop; no assertion weakened).
- Q4: read-path flush failure: R2 (queue the error step; chosen), R1 (no error step) or R3 (composed read, no flush).
  All are behaviour changes of a port-only path (upstream never writes on read).
- Q5: a BUG number for the read-path inline stop during an upload (peer freed under `add_next_block` / the pulse loop,
  suspected UAF), if B-RF reproduces it under the container ASan; S8a's R2 is its fix.
- Q6: the Cache i32 adapters become errno-only (no error step) for the oracle/differential tests; production uses the
  `tr_session::cache_*` entries. Accept (chosen), or rename them.
- Q7: tests/cache_session_thread_test.rs as the home of the S8 goldens (rw18_regress.rs is track C's).
- Q8: webseed.rs held by S8a (552-565) and S9 (rest of the file) in the same wave: the D-647 "whoever integrates second
  rebases" ruling for that file.
