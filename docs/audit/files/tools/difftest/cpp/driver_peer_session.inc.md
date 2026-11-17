# tools/difftest/cpp/driver_peer_session.inc
lines: 548 | unsafe: 0 (C++ file; raw-memory and lifetime hazards listed under UNSAFE)

## BUG?
- tools/difftest/cpp/driver_peer_session.inc:14-31 — `on_session` ignores the return of `wait_for` (L30); after the 20 s timeout the caller returns while the closure queued at L19-28 still holds `[&]` references to its stack locals (see L108-113, L278-290, L454-471). Use-after-return once the session thread runs it.
- tools/difftest/cpp/driver_peer_session.inc:37 — `mkdtemp` result is unchecked; on failure `g_dir` is built from NULL (UB), and the fixed `/tmp/u9b-cpp-XXXXXX` prefix (L36) is predictable.
- tools/difftest/cpp/driver_peer_session.inc:83 — `tr_ctorSetMetainfo(..., &error)` result and `error` are ignored; a bad metainfo only shows up later as `tor == nullptr` (L263), losing the reason.
- tools/difftest/cpp/driver_peer_session.inc:100 — the `wait_for` result is ignored, so an unverified torrent is used as if verification finished (L97-102, then L262).
- tools/difftest/cpp/driver_peer_session.inc:134-136 — `evutil_socketpair` and both `evutil_make_socket_nonblocking` results are unchecked; a failure leaves `fds` at -1, which is then used at L281 and L491.
- tools/difftest/cpp/driver_peer_session.inc:147-148 — `send()` without `MSG_NOSIGNAL` can raise SIGPIPE and kill the process when the peer end is closed; `n <= 0` is then retried silently for up to 20000 spins (L145, L156), dropping the rest of the input with no report.
- tools/difftest/cpp/driver_peer_session.inc:190 — `ioctl(FIONREAD)` return is unchecked; on error `n` stays 0 and `settle` exits early (L193), so a short OUT is reported as normal.
- tools/difftest/cpp/driver_peer_session.inc:196-210 — `settle` gives up after 4000 rounds or the 5 s deadline with no signal to the caller; partial output is emitted as a complete `OUT`.
- tools/difftest/cpp/driver_peer_session.inc:306 — `log.lines` is read at L306-309 without taking `log.m`, while `peer_callback` writes it under that mutex (L231); a data race if any callback runs off the session thread.
- tools/difftest/cpp/driver_peer_session.inc:312-320 — `msgs->` is dereferenced without a null check (`msgs` set at L286); a null from `tr_peerMsgs::create` crashes the whole run instead of reporting it.
- tools/difftest/cpp/driver_peer_session.inc:383-387 — `pad()` ignores `max_bytes` (unnamed parameter `/*maxlen*/`) and always writes 10 bytes and returns 10; caller `handshake.h:249` passes `PadMax`, so any `PadMax < 10` overflows the caller buffer.
- tools/difftest/cpp/driver_peer_session.inc:431 — `memcpy(private_key_, key, size(private_key_))` copies from the base64 decode result without checking its length is 20; a short decode reads past the string.
- tools/difftest/cpp/driver_peer_session.inc:444-448 — `bind` (L444) and `listen` (L445) return values are unchecked; on failure the port is random and `getsockname` (L447) reports whatever it got.
- tools/difftest/cpp/driver_peer_session.inc:482-483 — `accept()` result is unchecked; a -1 fd flows into `evutil_make_socket_nonblocking` (L483), `send_all` (L491, L503, L505) and `tr_net_close_socket` (L546).
- tools/difftest/cpp/driver_peer_session.inc:528-537 — `io->` is dereferenced without a null check after `on_session` (L454-471); if the session-side closure timed out, `io` may be null.
- tools/difftest/cpp/driver_peer_session.inc:463-466 — the handshake callback captures `&result` by reference; if the handshake outlives this frame (the same timeout path as L14-31) it writes to a dead stack slot.

## UNSAFE
- tools/difftest/cpp/driver_peer_session.inc:14-31,108-113,278-290,336-342,454-478,510-545 — `on_session` closures capture `[&]` locals and run on another thread; lifetime hazard on timeout — removable-with-refactor (own the shared state via `shared_ptr` captured by value, and have `on_session` return an error on timeout) — raw cross-thread references.
- tools/difftest/cpp/driver_peer_session.inc:37 — `mkdtemp(std::data(tmpl))` writes into a raw `std::string` buffer — FFI-required (mkdtemp) — could be `std::filesystem::temp_directory_path()` with a checked result.
- tools/difftest/cpp/driver_peer_session.inc:41-42 — `std::string_view{ g_dir + "/dl" }` views a temporary `std::string`; valid only to the end of the full expression — removable-trivially (pass a `std::string`).
- tools/difftest/cpp/driver_peer_session.inc:134-136 — `evutil_socketpair` writes into the raw `fds` array — FFI-required.
- tools/difftest/cpp/driver_peer_session.inc:147,169 — `send` and `recv` on raw `char` buffers, with `walk += n` pointer arithmetic at L151 — FFI-required — the loop should carry an index, not a pointer.
- tools/difftest/cpp/driver_peer_session.inc:190 — `ioctl(FIONREAD, &n)` writes through `&n` — FFI-required.
- tools/difftest/cpp/driver_peer_session.inc:383-387 — `std::fill_n(static_cast<char*>(setme), 10, ' ')` writes a fixed 10 bytes without honouring `max_bytes` — removable-with-refactor (`std::span<std::byte>` and check against `max_bytes`) — caller buffer overrun risk.
- tools/difftest/cpp/driver_peer_session.inc:431 — `memcpy` into `private_key_` from a `std::string` with no length check — removable-with-refactor (`std::span` copy with a size check).
- tools/difftest/cpp/driver_peer_session.inc:440-484 — raw `socket`/`bind`/`listen`/`getsockname`/`accept`/`poll`/`close` with `sockaddr_in` reinterpret-casts at L444 and L447 — FFI-required for the syscalls; removable-with-refactor (RAII socket owner) for the manual `close` at L479 and L484.
- tools/difftest/cpp/driver_peer_session.inc:343,546 — `tr_net_close_socket(sp.fds[1])` closes a raw fd whose twin is owned by `io`; ownership is split by convention — removable-with-refactor (RAII fd owner).
- tools/difftest/cpp/driver_peer_session.inc:8-10 — mutable globals `g_session`, `g_dir`, `g_benc` read from the session thread and the main thread — removable-with-refactor (a context struct passed explicitly).

## RUSTIFY
- tools/difftest/cpp/driver_peer_session.inc:8-10 — global mutable statics; a context object passed by reference removes them.
- tools/difftest/cpp/driver_peer_session.inc:14-31 — the `make_shared<mutex>` + `make_shared<condition_variable>` + `make_shared<bool>` triple is a hand-rolled one-shot latch; `std::promise`/`std::future` expresses this directly and gives a timeout result.
- tools/difftest/cpp/driver_peer_session.inc:65-70 — `Verified` is a hand-rolled one-shot latch (mutex, cv, bool); same fix as above.
- tools/difftest/cpp/driver_peer_session.inc:126-138 — `SocketPair` uses `-1` as the "not open" sentinel and `make_socketpair` has no owning type; a move-only RAII pair is idiomatic.
- tools/difftest/cpp/driver_peer_session.inc:140-160 — `send_all` is a hand-rolled spin loop with a retry counter and `sleep_for(1ms)`; `poll` on the fd or a blocking socket removes the spin.
- tools/difftest/cpp/driver_peer_session.inc:182-211 — `settle` is a hand-rolled polling loop with magic counts (4000, 20, 2000, 5 s); named constants or a condition with a deadline would be clearer.
- tools/difftest/cpp/driver_peer_session.inc:252,408 — mode flags as raw bit masks (`flags & 1U`, `2U`, `4U`, `8U`, `16U`, `32U`, `64U`, `128U`); an `enum class` with bit operators.
- tools/difftest/cpp/driver_peer_session.inc:417 — `Modes[flags & 3U]` indexes a C array with an integer-as-enum.
- tools/difftest/cpp/driver_peer_session.inc:489-505 — the "staged delivery" offsets (96, 30, `96 + 30`) are unnamed magic numbers.
- tools/difftest/cpp/driver_peer_session.inc:349-400 — `MediatorMock` exposes `torrents` and `private_key_` as public data members; private members with a constructor would be idiomatic.
- tools/difftest/cpp/driver_peer_session.inc:235-238 — `tri()` maps `optional<bool>` to the `"-"` sentinel string; formatting directly from `optional` is simpler.

## DRY / YAGNI / KISS
- tools/difftest/cpp/driver_peer_session.inc:14-31,65-70,99-101 — the mutex + condition_variable + done-flag pattern is written three times (`on_session`, `Verified`, `new_torrent` wait); one helper.
- tools/difftest/cpp/driver_peer_session.inc:288-289 and 469-470 — `io->set_enabled(TR_UP, true)` and `set_enabled(TR_DOWN, true)` duplicated in `do_msgs` and `do_handshake`; one helper.
- tools/difftest/cpp/driver_peer_session.inc:294,298,488 — the `if (io) { io->flush_outgoing_protocol_msgs(); }` lambda is duplicated (inline at L294, L298, and as `flush` at L488).
- tools/difftest/cpp/driver_peer_session.inc:49 — `std::getenv("U9B_PEER_PORT")` is read twice and passed to `atoi` without validation; a single read with a parse check.
- tools/difftest/cpp/driver_peer_session.inc:336-342 and 539-545 — the teardown `on_session` block (reset of handle/io objects) is repeated in both modes.
- none for dead functions: `remove_torrent`, `recv_all`, `make_socketpair`, `send_all`, `settle`, `EventLog`, `dump_pool`, `tri`, `MediatorMock` and `do_*` all have a caller in `driver_peer.cc` main (no TEST-ONLY items).

## COMPLEXITY
- tools/difftest/cpp/driver_peer_session.inc:408 `do_handshake` — about 22 branches, nesting depth 4 (flag checks, outgoing/incoming, poll/accept failure, staged-delivery branch with a nested ternary at L504).
- tools/difftest/cpp/driver_peer_session.inc:252 `do_msgs` — about 10 branches, nesting depth 3 (empty check, torrent null, flags, pulse branch).
- tools/difftest/cpp/driver_peer_session.inc:182 `settle` — about 9 branches, two nested loops (4000 outer, 2000 inner) with compound conditions at L193 and L209.
- tools/difftest/cpp/driver_peer_session.inc:72 `new_torrent` — about 5 branches (magnet, metainfo, tor null, verify wait).
- tools/difftest/cpp/driver_peer_session.inc:33 `session_setup` — 2 branches (getenv ternary) and a long settings block.

## REWRITE?
yes — the session harness (`on_session` with `[&]` captures, raw fds, and the timeout path that lets closures outlive their frame) should be rebuilt around owned shared state and RAII sockets; the per-mode record logic can stay as is.
