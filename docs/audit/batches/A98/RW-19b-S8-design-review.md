# RW-19b S8 design addendum review (A98, reviewer 98-8 opus; no code run, no build)

Reviewed: `RW-19b-S8-design.md` r1 (2817e696) against the code at 91609e5c (worktree A98-D8), upstream
`upstream/libtransmission/{cache,inout,torrent,webseed}.cc`, the S9 addendum (`git show cd9acfd8:...RW-19b-S9-design.md`,
sec. 8 and Q2), D-19045 and D-19050. Lines are of 91609e5c, `crates/libtransmission/src/` unless named; "a:" = line of
the addendum. Every claim was re-traced in the code; the addendum's conclusions were not taken as given.

## Verdict: ACCEPT WITH CHANGES
The verdicts hold (each "unsound" has a real path, and recalculate_hash is sound), the suspected read-path UAF is real by
code reading, form S8a keeps upstream's order of effects including cache.009 and item 28, and the counts are right.
The changes asked are text and test details, plus one soundness gap in S8c that the addendum's own item 28 criterion
already covers (F1). No form changes; the budget stays at K: +11 booked, +8 measured.

Findings: 11. High 0. Medium 4 (F1, F2, F3, F4). Low 7 (F5-F11). Must fix before the OWNER packet: F1, F2, F3, F4.

## Checks (task items 1-9)
| # | claim | checked in code | result |
|---|---|---|---|
| 1 | 27, CL: HC | `close_torrent_files` session.rs:8132 creates `&mut Cache` from the Box (a write retag of the Cache in SB) before any span walk, while `write`/`trim`/`flush_biggest`/`write_span` hold the outer `&mut Cache` as a protected receiver. SB: the Unique retag pops the protected outer tag, so it is UB. TB: the retag is a foreign read on an Active protected tag (the outer `&mut Cache` wrote `blocks.insert` :237 / `max_blocks` :217), so the tag becomes Disabled, which is UB. The nested flush then writes | holds |
| 1 | 27/28: HT | `torrent_of` :58 `&mut` is the protected closure argument :129 and the `tr_ioWrite` argument inout.rs:553; `stop_now` torrent.rs:4483 writes through the table pointer (`&mut *this`): a foreign write under a protected Unique (SB pop, TB Disabled) | holds |
| 1 | 26d | `session` peer_msgs.rs:4213 is an unprotected local; the nested raw accesses only pop it, and it is not read again. The UB is the Cache chain. The protected `&tr_torrents` is **not** a hazard (F6) | holds |
| 1 | RF | `read` :242 holds `tor: &tr_torrent` (protected SharedReadOnly); `write_span` own branch :122 forms `&mut` from the table and `set_local_error` writes the torrent: a foreign write under a protected SRO, UB in both models; HC as above; HP in sec. 2.4 | holds |
| 1 | S2-a..d | `close_torrent_files(.., tor: &tr_torrent)` :8128: the first close-flush failure (error not yet LOCAL) runs `set_local_error` and the nested `stop_now` write under the protected `&tr_torrent` (mode-2 golden rw18_regress.rs:1880). S2-b/c: three `&mut self` frames torrent.rs:7390/7408/7479 protected across `close_torrent_file` :7394 / `flush_torrent_files` :7428 | holds |
| 1 | S2-e sound | `recalculate_hash` inout.rs:486-493 reads `block_loc(block)`, `block_size(block)`: a cached block is a hit (`cached.len()` = block size; `client_got_block` peer_msgs.rs:4194 and webseed :541 enforce it); a miss gives `first == last == block` :253-254, an uncached block has no span, so `write_span` never runs | holds |
| 1 | R-i, R-s | `do_idle_work(&mut self)` :2938 -> `do_idle_work_queued` -> completeness callback may free (BUG-86); `stop_mut` :4636 = item 28 | holds |
| 1 | missed paths | `setSettings__2` session.rs:5529 also calls `tr_sessionSetCacheLimit_MB` (holds nothing: owned settings copies :5489); not named (F6). The `set_sequential_download` / `_from_piece` / `set_file_priorities` wrappers at runtime: F1. Webseed `on_block`: sound (item 9). Swarm GotBlock handler peer_mgr.rs:3150-3161 after an inline stop: the peer is kept by `can_read` :4280; webseeds are not removed by a stop | one gap (F1) |
| 2 | init drain UB | `addTorrent` session.rs:8521-8528 registers the torrent and builds the swarm before `init_load_resume_` torrent.rs:5188. `set_files_wanted__2_queued` :2526 pushes `FilesWantedChanged` every time. (a) the observer peer_mgr.rs:2195 -> `wishlist_notify` :4791 builds `med` first: `tor_of` :2239 `&**tor` through the swarm's root pointer = a foreign read of the whole torrent while `init_files_wanted`'s `&mut self` is protected and Active (written through its child `this` at :2521). SB: the read pops the protected Unique. TB: foreign read on a protected Active tag = Disabled, UB. (b) `emit_pending_signals` :2896 re-resolves through the table and the next `pop_front` :2879 writes through it | holds, at every tr_torrentNew |
| 3 | RF UAF | `pumpAllPeers` peer_mgr.rs:6446-6474 collects raw `get_unsized()` pointers, no strong refs; `pulse` :4455 -> `fill_output_buffer(&mut self)` -> `add_next_block(&mut self)` :4644 -> `read_block_slice` :4772 -> flush error -> inline stop -> `on_torrent_stopped` :4818 -> `stop` :2758 -> `remove_all_peers` :2317: `tmp` drops the swarm's `SharedPtr`s at :2333. With no other strong owner the current peer is freed; `add_next_block` then reads `self.io_ref()` :4795 (freed), and the loop :6470 pulses the other freed peers of that swarm. Reach: a request with `block_offset + length` past the cached block or ending in a cached block (offsets are the remote peer's choice; `is_valid_request` does not require alignment) plus a failing write. Upstream `read_block` (cache.cc:176-185) never writes, so upstream cannot reach it | **real** (port-only); test needs F4 |
| 4 | S8a order | traced base vs S8a for G27a, G27b, GCL, mode 2: the failed write returns with nothing done; `flush_range` stops at the first failing span before `remove_span` (as base); the executor runs `set_local_error`, `tr_torrentStop` (nested close: second failure, LOCAL, no second stop, "Failed to flush", discard), then cache.009 (log, discard, `trim(caller)`, the same `while len > max` loop). The tails of `write` :238 and `set_limit_in` :221 are the `trim` call, so nothing of the Cache runs after the failure | holds (nits F7, F8) |
| 5 | costs | S8a +2 (m -1), S8b +4, S8c +5 re-counted per file; matches. No cheaper sound form found: the stop must run inline under the frames, so each frame must be reference-free (by-id = 1 block each is the floor; raw = fn + block); `set_sequential_download_queued` cannot be by-id (init `&mut` callers) nor keep `&mut self` (unsound by type, as item 28). K' leaves an RPC-reachable UB, against D-19045 | K is the floor |
| 6 | Q4 | a form with no behaviour change keeps the inline stop under the peer frames, and so the UAF: it would need raw `add_next_block`/`fill_output_buffer(_impl)`/`on_peer_made_request` and keep-alives in `pumpAllPeers` that upstream does not have, and removed peers would still be pulsed. A behaviour change on this port-only path is needed | R2 (F3 form) |
| 7 | track C lines | rpcimpl.rs:1155 forms `&mut` through `torrent_mut(tor)` and must change if the RPC path is fixed (precedent: D-19050 let S7 change rpcimpl caller lines). rw18 :1505 is forced by the signature; :1765-1777 are forced because a Cache method cannot run the error step soundly | unavoidable under K |
| 8 | goldens | deterministic and named, mutation pairs kill what they claim (re-traced: G27a, G27b, G28, GCL, G25v, G26r, MS2, G27f, G27s). B-RF is underspecified (F4); hygiene F9 | F4, F9 |
| 9 | S9 | S9 sec. 8 / Q2 asks S8 to either move the `on_block` write into a `Step` or prove the precondition; the addendum asserts the proof (a:80-82) but does not answer S9's Q2 or record it where S9 can cite it | F2 |

## Findings

### Medium (must fix before the OWNER packet)
- **F1 (a:232-242, torrent.rs:2929-2955; tests c37_regress.rs:199-201, rw15a_regress.rs:263-264).** After S8c the safe
  `&mut self` wrappers `set_sequential_download`, `set_sequential_download_from_piece`, `set_file_priorities` (and
  `set_file_priority` :973) are sound only for a torrent with **no wishlist and no cached block** (bootstrapping): with a
  wishlist the observer's `tor_of` reads the root under the wrapper's protected `&mut self` (D2 does not change that), and
  `set_sequential_download` with cached blocks reaches the torrent through the table under it: on success too after S8c
  (the by-id `flush_torrent_in` -> `write_span` forms `torrent_ref` from the table, a foreign read of the Active protected
  tag; base wrote through the caller's own reference), and with a failing disk the stop writes it. Runtime test callers:
  rw15a :263-264 (a started torrent, the wishlist exists) and c37 :199 if the blocks written at c37 :171 are still cached
  (the torrent is started only at :204). By the addendum's own item
  28 criterion ("a safe fn whose error path is UB"), this is a gap. Change: (i) state the precondition in the D2 SAFETY
  text and in a doc line on the four wrappers ("bootstrapping only: no wishlist, no cached block; runtime callers use the
  raw `_queued` fn and `emit_pending_signals`"); (ii) move the runtime test callers to the raw queued fn +
  `tr_torrent::emit_pending_signals(t)` (the c37 :190-197 shape), listing the changed lines (D-697) and the test unsafe;
  (iii) make the wrappers `pub(crate)` if no caller outside the crate exists (grep `crates/`). 0 production unsafe. If
  rw15a_regress.rs is not track A, name it as a forced line in Q3.
- **F2 (a:80-82, a:341-343; S9 sec. 8, Q2).** Record the answer to S9's Q2 in S8: the precondition holds (checked:
  `stopped_` has one production observer, peer_mgr.rs:2190; `stop` :2750-2768 touches peers, wishlist, handshakes only;
  `remove_peer`'s `wishlist_notify` :2280 calls `on_peer_disconnect`, which ignores the mediator (peer_mgr_wishlist.rs:254),
  and the mediator's `&self.webseeds` retags only the Vec header; `set_is_queued` :1390 starts nothing; a cache.009 stop of
  another torrent reaches only that torrent's swarm). Reviewer's view: take S9's `Step::CacheWrite { block, data }` in S8a
  (0 unsafe, order unset -> write -> publish as webseed.cc:392-394, hunks :193 and :278 are outside S9's lines) so the
  write no longer depends on a cross-module precondition under S9's `RootCell` `&mut`; if the OWNER prefers no code, put
  the proof above as a comment at webseed.rs:560 and in the S8a note. Either way the addendum names the choice and Q8 cites it.
- **F3 (a:196-199, R2 queued step).** Specify the queued closure as `move || { let _ = tr_session::cache_run(sp.get(),
  move |_, _| Err(CacheFail::Write(f))); }` with `sp: SessionPtr`: the error step then has one text (in `cache_run`), the
  closure has no unsafe op (no hidden op inside the `cache_read` block's lexical scope, booking basis S7 F6), and the
  torrent is re-resolved by id when the task runs (gone -> nothing; already LOCAL -> no second stop). `tr_error` is `Send`
  (error.rs:151, `Vec<u8>` + `i32`), so the `(code, bytes)` fallback is not needed; drop it.
- **F4 (a:301, B-RF).** Write B-RF as a deterministic recipe, or Q5 cannot be decided: one complete piece (checked, so
  `ensure_piece_is_checked` :4749 passes), block 0 cached through `cache_write_block` with a large limit, broken dir; a peer
  in the swarm whose only strong owner is `swarm.peers` (two peers for the loop variant); push `peer_request{index 0, offset
  bs-8, length 16}` into `peer_requested_` with write space available; then, in one session-thread closure, call
  `tr_peerMsgsImpl::pulse(raw)` (or `bandwidth_helpers::pumpAllPeers`) directly, not `on_peer_made_request` (that path
  runs under `can_read`'s keep-alive and frees nothing). Expected: base, container ASan heap-use-after-free in
  `add_next_block` (`io_ref` :4795) or in the next `pulse`; S8a rc 0 and the torrent stopped one task later. Name the
  container command and the log file.

### Low (should fix)
- **F5 (a:194, the `cache_run` sketch line 189).** The second `.unwrap()` on `(*this).cache` is a new session-thread
  unwrap (L2). Use `let Some(c) = (*this).cache.as_deref_mut() else { return f.error.code() };` for the resume call.
- **F6 (a:36-38, a:48, a:51).** The "held" column lists `reg: &tr_torrents` as a hazard: a protected SharedReadOnly is only
  invalidated by a write, and nothing on these paths writes `torrents_` (stop does not unregister). Say so; verdicts are
  unchanged. Add `setSettings__2` session.rs:5529 (holds nothing) to the CL row.
- **F7 (a:158).** `resume: Option<Option<tr_torrent_id_t>>` is set only when `caller.is_some()`: use
  `resume: Option<tr_torrent_id_t>` (the caller id).
- **F8 (a:223-231, S8b by-id).** "Never null" is argued; the by-id bodies still return when the lookup is null (no
  TR_ASSERT-only, no unwrap), so a test torrent outside a session cannot reach a null deref.
- **F9 (a:293, a:295, hygiene).** G27b leaves torrent 9999's block cached (later "Dropping cached blocks of removed torrent
  9999" at close): discard it in the closure. GCL leaves the limit at 0: restore the old limit in the closure.
- **F10 (Q6, a:171-173).** Errno-only adapters are accepted; add to the S8a evidence a grep showing no production call of
  `set_limit`/`flush_file`/`flush_torrent`/`read_block_slice`/`write_block_in` outside cache.rs and tests.
- **F11 (a:276).** Name R3 (composed read, no write on read: the upstream shape, also fixes the cache.006 unaligned hit) as
  a later unit candidate; not for S8.

## Answers to the designer's questions (reviewer's view)
- Q1: K (+11 booked, +8 m), S8a-S8c in one wave and batch, each its own commit and review; not K' (RPC UB left), not Q
  (order change).
- Q2: yes, rpcimpl.rs:1155 one line (+1), the D-19050 precedent.
- Q3: yes, forced (signature and adapters); add rw15a :263-264 if not track A (F1).
- Q4: R2, in the F3 form.
- Q5: yes, a BUG number now (the path is shown by reading, port-only, no UPSTREAM_BUGS row); B-RF per F4 confirms.
- Q6: accept, with the F10 grep.
- Q7: yes.
- Q8: D-647 "whoever integrates second rebases", plus the S9-Q2 answer recorded per F2.
