# RW-31f S4b hand-off (worker 104-S4b), for the code review and the cross-thread drop review

State: branch C100-S4b, code commit 08b62a2e on fcb928d9 (S3 head). Record: S4b-record.md. Own tests, fmt, clippy
(`--workspace --all-targets -D warnings`), devcheck all rc 0; unsafe production -3 (tr_lpd -2, tr_udp -1), tests +4.

Done: tr_udp `event_callback` -> `unsafe fn on_readable(session, s)` with `match udp_packet_kind(..)` and `if let` for
dht_; watch closure calls it directly; tr_lpd `event_callback<p>` trampoline deleted, the FdWatch closure calls
`onCanRead(p)`. `open_udp_socket` twin NOT done (RS-12 skip, D-10601 Q-B; upstream tr-udp.cc:170-214 / 216-261).

Code review, look at:
1. tr_udp.rs `udp_packet_kind` vs upstream tr-udp.cc:124/132/139 (order Dht, Tracker, else uTP; `n_read > 0` holds at
   the call, the empty slice is Other).
2. Dht arm: the `&mut` from `(*session).dht_.as_mut()` now lives from the `if let` to the call (before: re-derived for
   the call). `buf[n_read] = 0` sits in between but touches only the local `buf`; the re-entrancy note (D-106(a)) is
   the same as before.
3. `announcer_udp_` keeps `.unwrap()` (departure from "if let for announcer_udp_", reason in record sec. 5).
4. tr_udp.rs:23 still imports `c_short` (unused; line not granted).

Cross-thread drop review, look at:
1. tr_udp: closure captures only `usize` (session address). The watch is dropped in `Drop for tr_udp_core` before the
   socket close and in `event_add_or_close`; FdWatch drop = `remove_source`, which waits for a running callback.
   `on_readable` runs only on the session loop thread (G1 contract in its SAFETY).
2. tr_lpd: closure captures `usize` (self_) and the const `ip_protocol`; `Drop for tr_lpd_impl` clears `events_`
   first (waits for a running `onCanRead`), then closes the sockets. No strong `Arc<Bridge>`/`EvLoop` captured (F5).
3. The new test holds the session thread with a blocking closure (channels only) and closes the session after
   releasing it; it never drops a watch off the loop thread except through `tr_sessionClose`.

Open points: DEV rows (tr_udp NEW, tr_udp.201 location, tr_lpd.017 reword) are S5's, texts in record sec. 5; RS-12
status line (skip text) is S5's. The RW-19c reserved lines of tr_lpd.rs moved up by one line (record sec. 1).
