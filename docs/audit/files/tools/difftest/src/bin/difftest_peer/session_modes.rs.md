# tools/difftest/src/bin/difftest_peer/session_modes.rs
lines: 750 | unsafe: 30

## BUG?
- tools/difftest/src/bin/difftest_peer/session_modes.rs:62-65 — on_session gives up after MAX_WAIT_SECS and discards the timeout (`let _ =`), so the queued closure can still run after the caller frees the state it captured (tor_p L360, ctx_p L351, med_p L620, freed at L486-487 and L749).
- tools/difftest/src/bin/difftest_peer/session_modes.rs:134-136 — the verify-done wait's timeout result is discarded, so a torrent that never finishes verifying is used silently.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:151-164 — remove_torrent retries 2000 times and then returns with no error even if the torrent is still registered.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:171,173-174 — socketpair and fcntl return values are ignored; on failure the fds stay -1 and later send/recv fail silently.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:183,196-199 — send_all silently drops the unsent tail after 20000 failed attempts, so truncated input is never reported.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:589-590,669 — for outgoing connections sp[0] stays -1 (only sp[1] is assigned at L669), so the FIONREAD ioctl at L246 fails silently and settle's first wait exits after one pass (L248), skipping the wait for the session to consume what was sent (used at L675 and L681-702).
- tools/difftest/src/bin/difftest_peer/session_modes.rs:525-529 — pad ignores `_max_bytes` and always writes 10 bytes into the caller's buffer.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:548-553 — modes[3] duplicates modes[0], so flags&3==3 silently maps to TR_CLEAR_PREFERRED; confirm intent.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:658-659 — poll() error (-1) and timeout (0) are both reported as STATUS NOACCEPT, losing errno.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:667 — accept().unwrap() panics and aborts the whole driver instead of emitting a status line.

## UNSAFE
- tools/difftest/src/bin/difftest_peer/session_modes.rs:52,113,147,157,235,287,301,366,367,370,373,393,413,429,451,469,470,520,626,630,643,726 — FFI-required — raw derefs of C++-owned session, torrent, ctor, peer and io objects, the run_in_session_thread call, and the C callback data pointer at L287.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:246 — FFI-required — FIONREAD has no std equivalent.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:527 — FFI-required — writes into the C padding buffer passed by the handshake.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:171,186,209,658 — removable-with-refactor (std::os::unix::net::UnixStream::pair with set_nonblocking plus Read/Write, and a nonblocking accept loop in place of poll) — these are plain socket calls with no C ABI need.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:432 — removable-with-refactor (move an Arc<Ctx> clone into the closure instead of smuggling ctx_p as usize) — the lifetime is currently held only by convention.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:495 — removable-with-refactor (keep the handshake on the session thread only, e.g. in a session-owned slot, so HsBox needs no Send impl) — the Send impl is only needed to move the box through Arc<Mutex<..>>.

## RUSTIFY
- tools/difftest/src/bin/difftest_peer/session_modes.rs:588-593,603-613,669 — sp = [-1,-1] sentinel fds with mutation of sp[1] later; use Option<OwnedFd> or a typed pair.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:150,351,359-360,620 — raw pointers stored as usize to satisfy 'static closures; use Arc or owned handles (this is the lifetime hazard in the BUG? item at L62-65).
- tools/difftest/src/bin/difftest_peer/session_modes.rs:505-516 — manual loop with early return; `self.torrents.values().find(..).copied()` expresses it directly.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:548-553,621 — index-to-mode lookup table with a duplicated entry; a match on flags & 3 with named arms is clearer.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:493-495 — tuple wrapper with #[allow(dead_code)] exists only to keep a box alive; a named field used in Drop or an explicit owner would avoid the allow.

## DRY / YAGNI / KISS
- tools/difftest/src/bin/difftest_peer/session_modes.rs:344-347,594-597 — identical `tr_socket_address::new__2(&tr_address::from_string(b"127.0.0.1").unwrap(), tr_port::from_host(8080))` construction; factor into one helper.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:419-422,479-484,623-649,706-709,742-747 — the Arc<Mutex<Option<..>>> cell plus on_session write-back pattern is repeated five times; one helper would cover all.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:476,740 — identical `OUT {} {}` record writing and out_rec append in do_msgs and do_handshake.
- tools/difftest/src/bin/difftest_peer/session_modes.rs:693 — unnamed magic byte count 96 + 30 for the expected outgoing handshake reply.

## COMPLEXITY
- do_handshake:541 — about 210 lines and roughly 20 branch points (outgoing ternaries at L589, L598, L603, L627; if/else at L561, L573; poll and flag checks at L658, L673, L680-699).
- do_msgs:330 — about 160 lines and roughly 6 branch points, with closures nested two levels.
- settle:219 — about 7 branch points across two while loops (L241, L258), nesting depth 3 at L241-254.

## REWRITE?
no — this is a test driver whose logic is mostly sound; fix the outgoing sentinel fd, the discarded results and the shared scaffolding in place.
