# RW-31f S4b record: RS-12 driver spots (tr_udp `on_readable`, tr_lpd `onCanRead` closure)

Worker 104-S4b (COORD 104). Branch C100-S4b on fcb928d9 (accepted S3 head). Spec: design r4 sec. 1.2 (tr_udp, lpd
rows), 2.4, 2.9, 4 "S4b RS-12 driver spots", 5 (G1, F5), 6; D-10601 Q-B, D-10603; B94 RS-12-notes.md "RW-31f Add";
PLAN-units-rewrites.md:320. Code commit: 08b62a2e. Base line numbers below are fcb928d9 = port 94df0eef for tr_udp.rs
(they differ only in line 30, S2's import) and for tr_lpd.rs.

## 1. Changes per design item

| Design item | Base lines | Change |
|---|---|---|
| tr_udp.rs:30 import | 30 | `use crate::ev_loop::evcompat::{event_base, EV_READ};` -> `// [no-equivalent: ...]`: after S4b no name of event2/event.h is used in the file (`event_base` was already unused; `EV_READ` was used only by the closure and the type assert) |
| tr_udp.rs:63-68 `watch_udp_socket` | 63-67 | closure `move \|fd\| on_readable(session_addr as *mut tr_session, fd)` (was `event_callback(fd, EV_READ as c_short, session_addr as *mut c_void)`); SAFETY reworded (the block also covers the closure's call of the `unsafe fn`, design H7 (b)); one comment line added |
| tr_udp.rs:69-78 `event_add_or_close` | - | unchanged (BUG-43b, DEV tr_udp.116 kept) |
| tr_udp.rs:205-327 `event_callback` | 205-322 | `unsafe extern "C" fn event_callback(s, type, vsession)` -> `unsafe fn on_readable(session: *mut tr_session, s: tr_socket_t)` (no extern "C", no `c_void`, no event type). `TR_ASSERT(vsession != nullptr)` -> `TR_ASSERT!(!session.is_null())`; `TR_ASSERT(type == EV_READ)` and `auto* const session = static_cast<...>(vsession)` -> `[no-equivalent]` lines. The `if / else if` chain is a `match udp_packet_kind(&buf[..n_read])` with arms `Dht`, `Tracker`, `Other` (the uTP condition stays the inner `if` of `Other`); `if (session->dht_)` is `if let Some(dht) = (*session).dht_.as_mut()` (one unsafe block instead of two). Every `//\|` line kept, in order |
| RS-12 `match` helper | inserted before 205 | `enum UdpPacketKind { Dht, Tracker, Other }` and `fn udp_packet_kind(&[u8])`: slice patterns `[b'd', ..]`, `[0, 0, 0, 0..=3, _, _, _, _, ..]` (n_read >= 8 and action 0..=3), `_`; same tests and order as tr-udp.cc:124, 132, 139 |
| tr_udp.rs:428-431, 507-510 watch lines | 428, 507 | comment only (the closure calls on_readable); code unchanged |
| tr_lpd.rs:896-902 registration | 899-902 | closure `move \|_fd\| unsafe { (*(this_addr as *mut tr_lpd_impl)).onCanRead(tr_address_type(ip_protocol)) }` (was a call of `Self::event_callback::<ip_protocol>(fd, EV_READ as c_short, this_addr as *mut c_void)`); SAFETY reworded; one comment line |
| tr_lpd.rs:957-972 `event_callback<ip_protocol>` | 962-974 | deleted (the `impl` block with `pub unsafe extern "C" fn` and its inner unsafe block); the upstream `//\|` lines stay, followed by `// [deviation: tr_lpd.017]` and a 3-line note (anchor of the existing row; S5 rewords the row, sec. 5) |
| tr_lpd.rs imports | 190-191 | `use crate::shim::sys::evutil_socket_t;` removed and `c_short` dropped from `use std::ffi::{c_short, c_void};` (both now unused). This shifts the lines after 190 by -1: the RW-19c wave 2 reserved lines 546-552, 628-652, 1353 are now 545-551, 627-651, 1352 (content unchanged; none of them touched) |
| `open_udp_socket(family)` twin | 363-409 (not granted) | NOT done: RS-12 skip, see sec. 4 |
| ev_loop.rs / timer_ev.rs | - | not touched (the S4b text names neither) |

Ranges check (`git diff -U0 fcb928d9 08b62a2e`): tr_udp.rs hunks at 30, 63-67, 204/205-322, 428, 507 (all inside the
grant 30, 55-79, 205-330, 410-520; the insertion is right after line 204, before the `//\| void event_callback` line
205); tr_lpd.rs hunks at 190-191, 899-902, 962-974 (C100 file; reserved lines untouched).

Not changed, outside the grant: tr_udp.rs:23 `use std::ffi::{c_short, c_void};` keeps `c_short`, now unused
(`unused_imports` is allowed crate-wide in lib.rs, so build and clippy are clean). Home: S5 or the next RS cleanup that
holds tr_udp.rs:23.

## 2. Unsafe (scripts/count-unsafe.sh, per file; ci-logs/C104-S4b-unsafe-before.log / -after.log)

| file | before | after | production | tests |
|---|---|---|---|---|
| tr_lpd.rs | 12 | 10 | -2 (extern decl + its inner block; the closure keeps its one block) | 0 |
| tr_udp.rs | 12 | 15 | -1 (`if let` for dht_ merges the `is_some` block and the `handle_message` block; `unsafe extern "C" fn` -> `unsafe fn` keeps its keyword) | +4 (new inline test `rw31f_s4b_session_udp_watch_drains_the_socket`: session deref, `run_in_session_thread`, `libc::recv` peek, `tr_sessionClose`) |
| TOTAL | 2025 | 2026 | -3 | +4 |

Design table (sec. 4, r4 H7): S4b -2 production (tr_lpd -2, tr_udp 0). Measured -3: the extra -1 is the `if let` of
the RS-12 notes ("`if let` for dht_/announcer_udp_"), which the design's count did not include. SAFETY lines equal the
unsafe count in both files (count-unsafe rc 0 before and after).

## 3. SAFETY texts (new or reworded)

- tr_udp.rs `watch_udp_socket`: "the session and its event base outlive the watch: it is dropped before the socket is
  closed, in Drop and in event_add_or_close, and before the session is freed. The closure runs on the loop thread of
  that base while the watch exists, so on_readable gets the live session its contract requires."
- tr_udp.rs `on_readable` (contract of the `unsafe fn`): "session is the live session that owns the watched socket s,
  and the call is on the session's loop thread; watch_udp_socket's closure is the only caller and its watch is dropped
  before the session is freed."
- tr_udp.rs Dht arm: "session is the live session this callback serves (on_readable's contract). The outer &mut dyn to
  dht_ is live across handle_message, which may re-enter this session through a callback (Phase 4 Miri list,
  D-106(a))." (The two former texts merged; the NUL-terminator fact is a plain comment above the call.)
- Tracker and uTP arms: texts unchanged.
- tr_lpd.rs closure: "this_addr is this object (self_), which outlives the watch: events_ is cleared first in Drop,
  which waits for a running callback. The closure runs on the loop thread of event_base and takes the same &mut access
  to this object as upstream's event_callback did (static_cast of vself, then onCanRead)."
- Test blocks in tr_udp.rs `rw31f_s4b_tests`: four SAFETY lines (session live until close; recv peek on a live 1-byte
  buffer, non-blocking; closure uses only its channels; session closed once).

G1 (loop thread): `on_readable` is an `unsafe fn` with the loop-thread contract; its one caller is the FdWatch closure,
which the bridge runs on the loop thread of the session base. F5: neither closure captures an `Arc<Bridge>`/`EvLoop`;
they capture a `usize` address (session, lpd object) and, for lpd, the const `ip_protocol`.

## 4. RS-12 skip: `open_udp_socket(family)` (D-10601 Q-B, D-10603)

Not done and not touched (tr_udp.rs 363-409 is not granted). Status text: "kept: merging the twin departs from
upstream's structure". The port's two blocks of `tr_udp_core::new` (base tr_udp.rs 363-436 IPv4, 440-515 IPv6) mirror
upstream tr-udp.cc:170-214 (IPv4 block) and 216-261 (IPv6 block), which are themselves two inline copies in upstream,
so the duplication is upstream's, not port-only. S5 writes this into the RS-12 status line (PLAN-units-rustify-dc.md).

## 5. Departures and deviation-row texts for S5

No new `[deviation: ...]` id is introduced (the row is S5's; devcheck: 0 findings). Texts:
- tr_udp NEW (anchor: the RW-31f S4b comment at `on_readable`; S5 picks the id): "on_readable replaces event_callback:
  a plain `unsafe fn(session, s)` called by the FdWatch closure of watch_udp_socket (no extern "C", no void* user data,
  no event type; `TR_ASSERT(type == EV_READ)` has no counterpart because the watch only reports reads). The protocol
  test is `udp_packet_kind` (slice-pattern match, same tests and order as tr-udp.cc:124, 132, 139) and the callback
  matches on it; `if (session->dht_)` is `if let`. Upstream: libtransmission/tr-udp.cc:86-157." DEV tr_udp.201 names
  `event_callback` in its location field: S5 rewords it to `on_readable`.
- tr_lpd.017 reworded (S5): add "RW-31f S4b (RS-12): the FdWatch closure calls onCanRead(ip_protocol) directly; the
  event_callback<ip_protocol> trampoline (tr-lpd.cc:454-461) has no counterpart: the `(type & EV_READ) != 0` test is
  always true for a read watch and the object comes typed from the closure."
- Departure from the design text: `announcer_udp_` keeps `.unwrap()` instead of `if let`. Upstream dereferences
  `announcer_udp_` unconditionally (tr-udp.cc:134); an `if let` would turn a broken invariant (panic, upstream UB) into a
  silently dropped packet. Same behaviour as before S4b.
- Departure: the `match` is on a helper (`udp_packet_kind`) rather than inline slice patterns over `buf`, because the
  Dht arm writes `buf[n_read] = 0` while a slice pattern would borrow `buf`; the helper is also what the regression
  test pins.

## 6. Tests (ci-logs/C104-S4b-*.log, rc files next to them)

No existing test changed (git diff touches no test file; the inline `p6_u13_tests` modules of tr_udp.rs and tr_lpd.rs
are byte-identical). Added, inline in tr_udp.rs (granted range), module `rw31f_s4b_tests`:
- `rw31f_s4b_udp_packet_kind_matches_upstreams_if_chain`: the boundaries of the chain. Mutation M2 (`0..=3` -> `0..=4`)
  fails it (ci-logs/C104-S4b-mutations.log: "left: Tracker right: Other").
- `rw31f_s4b_session_udp_watch_drains_the_socket`: real session (DHT, LPD, RPC, port forwarding off), session thread
  held via `run_in_session_thread`, a 'd' datagram sent to the session's IPv4 UDP port is seen queued (MSG_PEEK), then
  the thread is released and the datagram must be read within 5 s. Mutation M3 (watch_udp_socket's closure does not
  call on_readable) fails it ("the session loop never read the UDP socket", ci-logs/C104-S4b-mutation-M3-newtest.log);
  before this test M3 survived every tr_udp/dht/announcer_udp/utp/rw18/rw31c/rs03 test (ci-logs/C104-S4b-mutation-M3.log).
- tr_lpd: the existing ignored upstream tests `lpd_test::LpdTest_DISABLED_*` (3) pass in the container with `--ignored`
  and all three fail under mutation M1 (the lpd closure does not call onCanRead) (ci-logs/C104-S4b-mutations.log). They
  stay `#[ignore]` (upstream DISABLED_; unchanged).

Results on 08b62a2e's tree (ci-logs/C104-S4b-tests.log, rc 0): tr_udp:: 10/0/0; lpd 12/0/3; dht_test 17/0/0;
announcer_udp 25/0/0; utp 4/0/0; rw31c_ 27/0/0; rs12_regress 5/0/0; rw18 45/0/0; rw31f 87/0/0 (85 + the 2 new);
`--ignored lpd_test::LpdTest_DISABLED` 3/0/0. New tests 3 runs: 2/0/0 each (ci-logs/C104-S4b-rw31f_s4b.log). Build rc 0
with 0 warnings (C104-S4b-build.log), `cargo fmt --all --check` rc 0, `cargo clippy --workspace --all-targets -- -D
warnings` rc 0, devcheck rc 0 (0 findings).

## Review fix (104-RV6): lpd watch test

Review verdicts: RV6 (code review) ACCEPT; RV7 (cross-thread drop review) ACCEPT; no findings. The one test gap named by
the review (nothing in G0 pinned the lpd FdWatch closure -> onCanRead; mutation M1 was killed only by the three
`#[ignore]` LpdTest_DISABLED_* tests) is closed by worker 104-S4bt.

Added, at the end of tr_lpd.rs, a new `#[cfg(test)] mod rw31f_s4b_lpd_tests` with
`rw31f_s4b_lpd_watch_reads_a_bt_search_datagram`: a real session (DHT, LPD, RPC, port forwarding off); an lpd object
(`tr_lpd_impl::new_raw` in a `tr_lpd_handle`) with a mediator that has no torrents and records onPeerFound hashes in
`found_` (Arc<Mutex<BTreeSet>>), created while the session thread is held. Each attempt holds the session thread, sends
one BT-SEARCH datagram (`makeAnnounceMsg`, foreign cookie) unicast to 127.0.0.1:6771 from a fresh source port, checks
with MSG_PEEK that it heads this object's IPv4 socket queue, releases the thread, and waits (bounded, 2 s) for `found_`
to hold the hash. Chosen check: the found_ assertion (primary goal), not the MSG_PEEK-drain fallback; MSG_PEEK only
confirms delivery before the release. Port 6771 is shared (SO_REUSEADDR + SO_REUSEPORT) by every lpd object of the test
binary and no existing lock serializes them, so a datagram the kernel hands to another object (or one queued behind a
foreign announce) is retried with a new source port (at most 5 deliveries, 20 s overall); the test passes only when
`found_` holds the hash, and fails with a named message if no datagram ever reached the socket.

Unchanged: every existing line of tr_lpd.rs (the diff is 140 appended lines after line 1508), the RW-19c reserved lines,
`p6_u13_tests`, lpd_test.rs. Unsafe (scripts/count-unsafe.sh): tr_lpd.rs 10 -> 16, all +6 in the new test module
(session deref for timerMaker, run_in_session_thread, event_base, the root's socket read while the thread is held,
libc::recv peek, tr_sessionClose); production unchanged.

Logs (ci-logs/C104-S4bt-*.log, .rc next to them): new test 3 runs 1/0/0 each, rc 0 (run1-3); `--lib lpd` 13/0/3
(12 + the new test); `--lib lpd_test` 2/0/3; mutation M1 (the closure body `{ let _ = (this_addr, ip_protocol); }`,
diff in the log) fails the new test, rc 101: "the session loop never passed a queued BT-SEARCH to onCanRead (5
deliveries; FdWatch closure -> onCanRead)" (mutation-M1.log), reverted after; `cargo fmt --all --check` rc 0;
`cargo clippy --workspace --all-targets -- -D warnings` rc 0; devcheck rc 0 (0 findings); count-unsafe rc 0.
