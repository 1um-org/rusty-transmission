# A47 UNS-04 fixer note (branch A47-UNS04)

## Converted
- shim/ptr.rs: `make_shared_cyclic` (`Arc::new_cyclic`) replaces `make_shared_esft` and the `EnableSharedFromThis` trait (no unsafe write into a half-built pointer); new `SharedPtr::from_box_cyclic` for objects that must keep their `Box` address (+ test). shim/mod.rs exports updated.
- ip_cache.rs: the hand-copied `weak_this` write (~:507) is gone; `tr_ip_cache::new` builds through `from_box_cyclic`.
- peer_io.rs `tr_peerIo::create`: `weak_this`, the bandwidth `set_peer` link and the flush callback are set while the box is built (`from_box_cyclic`); 5 raw `.get()` writes removed.
- announcer_udp.rs `tau_announce_data`: `SharedPtr` -> `Rc<tau_announce_data>`; fields are `Cell`/`RefCell`, methods take `&self`; the callback and the stored failure response are taken out of their cell for the call, so no RefCell borrow spans the callback (a re-entrant `on_response` would see no callback and return, instead of aliasing `&mut`). The three `.get()` sites (:511/:537/:589) are now safe calls. `has_callback()` is `true` (an `Rc` is never null and `data_` is never reset). Edits there are limited to the `tau_announce_data` struct/impl, the request ctor's `data` parameter, the `data_` field and the two `make_shared(tau_announce_data::new(..))` sites (one in the file's tests); none touch C46's hunks (ctor `unsafe fn`, sendto, handle_message) but the test site ~2072 sits next to a C46-L hunk (trivial rebase if any).

## Deferred (kept on `SharedPtr`; why)
- `tr_peer_info` (peer_mgr.rs ×20 `.get()`): `tr_peerMsgsBase::peer_info` and `tr_peerMsgsImpl::new/create` are in peer_msgs.rs (held by C46 BUG-55c "call sites"), so a type change would half-convert. I prototyped `Rc<RefCell<tr_peer_info>>` (pool, `on_got_port`, `on_handshake_done`, `peer_candidate`, `initiate_connection` with the handshake built outside any borrow) and reverted it for that reason. Ready to redo once C46 lands.
- `tr_peerIo` (`SharedPtr<tr_peerIo>` in handshake.rs, peer_msgs.rs, bandwidth.rs `WeakPtr`, tests/handshake_test.rs): other files; also re-entrant (try_write/callbacks), so the raw `ptr.get()` in the flush callback stays.
- `SharedPtr<dyn tr_peerMsgs__virtual>` (peer_msgs.rs), `tr_ip_cache` (`session.rs` `ip_cache_`, tests/ip_cache_test.rs; timer callbacks re-enter via `this_ptr`), mediators in session.rs (deferred until C46 lands, per the task).
- `SharedPtr` test-only extras: untouched (DC).

## Unsafe count (scripts/count-unsafe.sh, shim excluded by the script): total 3259 -> 3250
- peer_io.rs 59 -> 54; ip_cache.rs 25 -> 24; announcer_udp.rs 135 -> 132; peer_mgr.rs 278 -> 278; shim/ptr.rs: one `unsafe` block removed (not counted by the script). No module grew.

## Tests (container, ci-logs/unit-A47-UNS04-tests.log)
`cargo build --workspace --all-targets`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check`: clean. `cargo test -p libtransmission --lib -- --test-threads=1 peer_mgr peer_io peer_msgs handshake ip_cache announcer_udp tr_peer_info shim::ptr`: 106 passed, 0 failed. Note: with `--test-threads=4` `announcer_udp::bug25_tests::bug25_unspec_request_fails_only_when_no_other_family_is_up` failed once (passes alone 3/3 and at 1 thread); it depends on the cached clock `tr_time()` that other tests move (its own comment says so), not on this change.
