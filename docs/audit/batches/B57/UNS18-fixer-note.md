# B57 UNS-18 fixer note (rpcimpl, api_compat, rpc_test)

Base: port ae1ce980. Files: `rpcimpl.rs`, `api_compat.rs`, `tests/rpc_test.rs`. No other file touched.

## Done
- api_compat.rs: the map loop and `convert()` use plain `&mut` borrows (`val`, and `top` re-fetched after `convert_keys`); 7 -> 0. DEV rows api_compat.001 and .003 still name a raw pointer; the markers stay in the code, the row text is stale (DEVIATIONS.md is not in this unit's file list; COORD may correct it).
- rpcimpl.rs: 46 session C-API setter/getter sites (`tr_sessionSetX(tgt as *mut tr_session, ..)`) go through two local macros `sess_set!`/`sess_get!` (one `unsafe` each, derived from the live `&mut`/`&` the accessor closure receives; callees are plain setters, no re-entry). The callee signatures live in session.rs, which is not editable.
- rpcimpl.rs: `(*tor)` and `&mut *tor` sites (about 25) use the existing `torrent_ref`/`torrent_mut` bridges (BUG-13 pattern, one reference per call). New `session_ref`/`session_mut` bridges (same pattern) replace 12 `(*session)`/`&*session` sites; none is held across `rpcNotify`.
- rpcimpl.rs: batch state is `Rc<RefCell<Vec>>`, `Rc<Cell<usize>>`, `Rc<RefCell<Option<cb>>>` (the vec borrow is dropped before the final callback); `make_torrent_info*` take `&[tr_quark]` (no raw slice); `shim::transform` replaced by `extend(map)`.
- rpc_test.rs: 14 response captures via `Rc<RefCell<tr_variant>>`, 3 promises via `mpsc` + `recv_timeout(60 s)`, 4 `(*tor).id()` via `torrent_from_ptr`.
- Golden tests (new, pass on base and after; 14/14 stable runs on base at --test-threads=4): `Uns18GoldenSessionSetGet` (31 session fields, exact JSON), `Uns18GoldenBatch`, `Uns18GoldenTorrentSetGet`. dht/pex/utp/lpd toggles are left out of the golden: their getter races the session-thread apply (pre-existing, seen on base).

## Not done, with reasons
- `tr_session::rpcNotify` (about 14 sites, `unsafe fn` raw receiver): a `&mut tr_session` must not be live across the callback, which re-enters the session; kept raw. Handlers keep `*mut tr_session` for the same reason, so "derive `&mut` once in tr_rpc_request_exec" is not done.
- `getTorrents` still returns raw pointers: ids + re-resolve would change every handler and the `tr_torrentsQueueMove*`/`tr_torrentStat` call shapes (the C-API in torrent.rs takes the pointer-bridge form). Bridges used instead.
- Idle-data `Box::into_raw/from_raw` (2), `tr_session::fetch` (3), `tr_blocklistSetContent`, `unique_lock`, `AssertSend`, `setDefaultTrackers__raw`, `&mut *session` in `sessionSet` (setter then notify), `tr_webGetResponseStr` x3, `announce_parsed.sitename`/`p.scheme` `*const [u8]` (need A06/A10 changes), `tr_torrentStat` stat deref x2, `tr_torrentPeers` walk (the C-API is outside the file list).
- rpc_test: 10 left, all in the rpc_server listener tests (`tr_sessionSetRPCPort/Enabled/Close`), which track A edits.

## Unsafe before -> after (scripts/count-unsafe.sh)
- rpcimpl.rs 128 -> 35; api_compat.rs 7 -> 0; tests/rpc_test.rs 31 -> 10.
- Sum of the three files 166 -> 45 (-121). Script exit 0 (every `unsafe` has a SAFETY line).

### rpcimpl.rs 128 -> 35, removed vs concentrated (review fix)
Of the 93 fewer `unsafe` sites, about 44 are CONCENTRATED, not removed; about 49 are removed.
- Concentrated (about 44 of the 93 are not safe by construction, only gathered): 46 calls to `unsafe fn` session setters/getters now sit behind 2 macro families (`sess_set!`/`sess_get!`, 2 `unsafe` blocks, one per macro (`@call` arm)), and 12 `(*session)`/`&*session` derefs moved behind `session_ref`/`session_mut`. These two bridges follow the accepted BUG-13 `torrent_from_ptr` pattern and return an unbounded lifetime (`'a` is free), so the compiler does not stop a caller from holding the reference across `rpcNotify` or past the session's life. That risk is carried by the call sites (each reference lives for one expression) and is not checked.
- Removed (about 49): the `(*tor)`/`&mut *tor` sites via `torrent_ref`/`torrent_mut` are likewise bridged (counted in the bridges), the rest (raw slices, `shim::transform`, batch state, api_compat) became safe code.
- Real removal waits for session.rs setters/getters taking `&tr_session`/`&mut tr_session` (home: RW-17).
- Review fixes: macro arguments are bound to locals before the `unsafe` block (arms for 0/1/2 args); the SAFETY lines state both parts of the session.rs `# Safety` contract (pointer from a live reference, caller on the session thread, macros used only in the `session_accessors` closures); a stale `// SAFETY:` above a line with no `unsafe` was removed.

## Evidence (docker, heavyB4 slot)
- `cargo test -p libtransmission --lib rpc -- --test-threads=4`: ok. 53 passed; 0 failed; 2 ignored (pre-existing).
- `--lib api_compat`: ok. 3 passed. `--lib Uns18Golden`: ok. 3 passed.
- `cargo build --workspace --all-targets`: Finished, no warnings. `cargo clippy --workspace --all-targets -- -D warnings`: Finished clean. `cargo fmt --all -- --check`: clean.
- Not run (not a worker gate): rpc-diff (GRPC), devcheck.
