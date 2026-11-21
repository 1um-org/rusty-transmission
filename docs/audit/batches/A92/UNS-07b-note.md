# UNS-07b typed rename callback (A92)

Change: `tr_torrent_rename_done_func` is now `Option<Box<dyn FnMut(*mut tr_torrent, *const c_char, *const c_char, i32) + Send>>`: the `void* user_data` argument is gone from the alias, from `tr_torrentRenamePath`, `tr_torrent::rename_path` and `rename_path_in_session_thread`. The callback is `+ Send` and moves to the session thread as it is, so the `AssertSend` in `rename_path` (torrent.rs) is deleted. Called at the same point with the same values (once, on the session thread, torrent pointer, old, new, error).

rpcimpl.rs `torrentRenamePath`: the reply `Pending` is not `Send`, so the `AssertSend` moves from torrent.rs into this one caller (one `unsafe`, SAFETY above it). Net production unsafe is therefore 0: -1 torrent.rs, +1 rpcimpl.rs. The unsafe is now at the single place that owns the non-Send value; making `Pending` Send is outside this unit (rpcimpl reply type).

New golden: tests/uns07b_regress.rs (called once per rename, torrent/old/new/error incl. error 22 on a miss, session thread); after the change (not run on the base: it uses the 4-argument signature and does not compile there).

Review fixes (UNS-07b-code-review.md): SAFETY text in rpcimpl.rs replaced (the reply is not always created on the session thread); DEVIATIONS.md row torrent.595 and its two `[deviation: torrent.595]` tags; the base claim corrected; the golden's session-thread `lock().unwrap()` is now `if let Ok(..)`.

Changed lines of existing tests (all: the `user_data` argument no longer exists):
- c30_tor_regress.rs: closure `|_t, _o, _n, _e, _u|` -> `|_t, _o, _n, _e|`; call drops `std::ptr::null_mut()`.
- rw27_regress.rs: closure drops the `_u: *mut c_void` parameter; call drops `std::ptr::null_mut()`.
- torrents_test.rs: call drops `std::ptr::null_mut()`.
- rename_test.rs `torrentRenameAndWait`: the closure captures `Arc<AtomicI32>` (`move`) instead of reading `user_data` through `Arc::from_raw`; `Arc::into_raw`, the `ManuallyDrop` and its `unsafe` are removed; call drops the user-data argument. Same stored value, same wait.
- tests/mod.rs: one line, `pub mod uns07b_regress;`.

Unsafe (scripts/count-unsafe.sh, rc 0; the golden's 2 unsafe are in both columns): production 1194 -> 1194 (torrent.rs -1, rpcimpl.rs +1); tests 617 -> 616 (rename_test.rs -1); TOTAL unsafe 1811 -> 1810.

Tests: `cargo test -p libtransmission --lib -- uns07b rename c30_tor rw27 torrents rpc`: 91 passed, 0 failed (2 ignored, pre-existing).
