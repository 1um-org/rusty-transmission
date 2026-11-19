# RW-10 fixer note (B60, webseed.rs rewrite)

Base `2882d9bc` + RW-09 review fix-ups (`c7934c42`), branch `B60-RW09`. Last 1:1 text of webseed.rs: `last-1to1:eba5bb3c` (`git show eba5bb3c:crates/libtransmission/src/webseed.rs`). webseed.rs is declared rewritten (`//@ rewritten-from:` for webseed.h and webseed.cc, `//|` lines dropped; PLAN.md section 4). 1272 -> about 560 lines.

## Design
- `tr_webseed_impl` keeps what the peer manager reads (`base: tr_webseed`, `have_`, `bandwidth_`, timer) plus `tasks: TaskSlab` (`Vec<Option<Task>>`, free list, never-reused task id; no new crate), the connection limiter and the URL. `TaskKey { slot, id }` names a task: a stopped task's callback (or one whose slot was reused) finds nothing.
- `Core` (an `Arc`, cloned into every callback) holds the callback and its data, the session and torrent addresses (as `usize`, so `Core` is `Send + Sync`), the torrent id, the session mutex `Arc`, and the address of the boxed webseed (`AtomicPtr`, set in `new`, cleared in `Drop`). `Core::with_peer` is the one place that turns it into `&mut tr_webseed_impl`. The fetch done closure captures `(Arc<Core>, TaskKey)`; the idle timer captures `Arc<Core>`; the curl-thread data callback captures `(Arc<Core>, TaskKey)` and is `Send`.
- Methods that mutate (`request_spans`, `request_next_chunk`, `partial_data_fetched`, `use_fetched_blocks`, `on_rejection`, `on_block`, `data_received`) take `&mut self` and return `Steps` (`Publish(event)`, `Fetch(options)`, `Block{..}` (written to the cache on the session thread), `UnsetRequests`, `GotData`, `Idle`). `run_steps` runs them after the borrow has ended, so a published event or an inline fetch/mediator that re-enters the webseed meets no live `&mut`. `on_idle` is three phases (limits under a short borrow, `tr_peerMgrGetNextRequests` with no borrow, then `request_spans`).
- Data callback (curl thread): takes the session lock (`RecursiveRawGuard::new(core.session_mutex.clone())`, no raw `tr_session::unique_lock`), resolves the task under it, books bandwidth, publishes `GotPieceData`, then `GotData` (limiter reset), as before.
- web.rs: `on_data_received` is `Option<Box<dyn FnMut(usize) + Send>>` (`DataReceivedFn`); `CurlThreadCallback` and its `unsafe impl Send` are gone.

## Files
webseed.rs (rewrite), web.rs (the `Send` type, 3 hunks), tests/rw10_webseed_golden.rs + tests/mod.rs (new goldens). Not touched: peer_mgr.rs, torrent.rs, session.rs, transmission.rs, peer_*.rs, web_utils.rs; the webseed API they use (`tr_webseed::create`, `tr_webseed__virtual`, `tr_peer_callback_webseed`) is unchanged. No call-site change was needed.

## Unsafe (scripts/count-unsafe.sh, MISSING none)
webseed.rs 92 -> 10; web.rs 11 -> 10 (`CurlThreadCallback: Send` removed); new test file +1 (`run_in_session_thread` in `on_session`); total 2467 -> 2385.
- Removed outright (no helper or macro behind them), about 64: every `Box::into_raw`/`from_raw`/deref of a task, the `BTreeSet<*mut Task>`, the `SendPtr` captures of task and webseed, the leaked `block_buf` box (the data is a `Vec<u8>` moved into the step), `(*this)` webseed derefs in `got_piece_data`, `on_rejection`, `request_blocks`, `on_idle`, `publish` (the callback is called with the address from `Core`, a plain cast), the raw `unique_lock` callers (two, now safe lock of the mutex `Arc`), the `unsafe fn` receivers (webseed.007/008).
- Moved into helpers (about 18 former sites, still unsafe, now 6 blocks): torrent deref `tor()` (1) and in `new` (1); `with_peer` (1: replaces the scattered webseed/task pointer derefs); session deref in `new` (1) and `on_block` (1); `run_steps` fetch (1) and `run_in_session_thread` (1).
- Unchanged kinds (3): `tr_peerMgrGetNextRequests` call (raw peer/torrent pointers, peer_mgr API), `display_name` host view (UNS-14 may remove), `makeUrl` (`shim::copy` + `tr_urlPercentEncode` are unsafe fns of the output-iterator shim).
Remaining 10: with_peer, tor(), new tor deref, new session deref, on_block session, fetch, run_in_session_thread, get_next_requests, display_name host, makeUrl.
The pointers that cannot go while peer_mgr owns the `Box` and calls back with `*mut dyn tr_peer__virtual`: the stored address in `Core` and the torrent and session addresses.

## Tests
Goldens (pinned on the 1:1 code first, commit `790db2b1`; unchanged after): `rw10_webseed_golden` with a real session, a zero-filled 3-file torrent and a local Range server:
- `rw10WebseedFetchesBlocksAndCountsThroughput` (SentRequest, GotPieceData sum = 32768, GotBlock 0 and 1, the Range sent, active requests cleared, piece speed > 0, `is_downloading` false);
- `rw10WebseedTaskSpansFilesAndJoinsTheLastBlock` (a task over the tail of file 0 and files 1 and 2: three Range requests, last block built from 4096 + 512 bytes);
- `rw10WebseedRejectionPublishesEveryBlockOfTheTask` (200 for a range request: GotRejected for each block, requests cleared);
- `rw10WebseedBanWhileATaskRunsDropsItsLateAnswer` and `rw10WebseedDropWhileATaskRunsIsQuiet` (cancel/stop with a held response: only `SentRequest`, no data, block or rejection event afterwards).
New unit tests (`webseed::rw10_slab_tests`): slab reuse with stale keys, clear, limiter pause/reset. Evidence: `cargo test -p libtransmission --lib` filters, `--test-threads=1`: rw10 5 + slab 3 passed; web_test 18, rw09 17, peer_mgr 43, torrent_metainfo 22, magnet 15, torrent_magnet 5 all passed. `cargo build --workspace --all-targets` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo fmt --all -- --check` clean. No existing test removed or weakened. Not run (not mine): GS u7-ws-*, Miri webseed (the PLAN names a new Miri webseed unit test: not added; Miri needs a copy root).

## Behaviour notes
- Active requests are marked (`set_span`) before the fetch is handed to the web layer, not after (the order of events is unchanged: fetch, then `SentRequest`). Only visible if a fetch completes inline and fails, where the old order left the span marked with no task.
- A task's `dead` flag is gone: `stop()` empties the slab and the stale key finds nothing, which has the same effect (answer dropped, limiter not decremented, as before).
- The data callback checks the task under the session lock (before: dead flag read before the lock).
- Block-written closures run through `run_in_session_thread` from `run_steps` after the borrow, one per block in order, before the next chunk's fetch (before: inline in the loop; same order of effects).

## Records not written (for the paperwork worker)
- Tags removed from webseed.rs: webseed.002, 007, 008, 012. Tags kept: 001, 004, 006, 011 (lines moved), 009, 010 (text changes).
- `WITHDRAWN webseed.002 | superseded by RW-10 (B60): the block data is a Vec<u8> moved into the step, no Box<Cache__BlockData> leak; tag removed from the code`
- `WITHDRAWN webseed.007 | superseded by RW-10 (B60): the methods are safe &mut self methods returning Steps that run after the borrow; no unsafe fn receivers; tag removed from the code`
- `WITHDRAWN webseed.008 | superseded by RW-10 (B60): the task functions are methods of tr_webseed_impl keyed by TaskKey; tag removed from the code`
- `WITHDRAWN webseed.012 | superseded by RW-10 (B60): the raw torrent pointer is read once (tr_webseed_impl::new takes it as the swarm passes it); tag removed from the code`
- `CORRECTION webseed.009 | RW-10 (B60): the lock is taken with RecursiveRawGuard::new(session_mutex Arc) (the Arc is cloned once in new), no raw tr_session::unique_lock` and the same for `webseed.010`.
- Lines of webseed.001, 004, 006, 009, 010, 011 changed: re-point the line column (devcheck).
- LEDGER: `libtransmission/webseed.cc` and `libtransmission/webseed.h`: `line_checked` = `n/a (rewritten)`, notes `1:1 mapping dropped (RW-10), last-1to1:eba5bb3c`.
- DECISIONS (D-6602, number free in COORD 60's range): `RW-10 (B60): webseed.rs rewritten: tasks in a slab with never-reused ids, callbacks hold Arc<Core> + TaskKey and reach the webseed through Core::with_peer on the session thread (curl thread under the session lock), mutating methods return Steps run after the borrow; webseed unsafe 92 -> 10 (about 64 removed outright, about 18 moved into 6 accessor blocks); web.rs CurlThreadCallback (unsafe impl Send) removed, on_data_received is Send; goldens pinned on the 1:1 code first.`

## Open items
- `tr_peer__virtual::request_blocks(&mut self, ..)` is the peer manager's trait method: `run_steps` runs inside it while its `&mut self` is live, so an inline re-entry from there still aliases (peer_common / peer_mgr track; needs a raw-receiver or handle API).
- `Core` stores the Box address from a reborrow of the Box before it moves (peer_mgr moves it into its Vec): fine under the current rules; a Miri (Stacked Borrows) run of a webseed test is not done here.
- `tr_webseed_impl::new` still takes `*mut tr_torrent` (peer_mgr.rs `rebuild_webseeds` call site, other track).
- session.rs `WebMediator::run` `AssertSend` (RW-09 note) is still there.
