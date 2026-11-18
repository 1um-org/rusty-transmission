# C33 BUG-24: announcer soundness (records)

Commit "BUG-24: announcer soundness" (6af65e50) holds the fix, tests and logs; this unit doc and the rows are in the records commit.

## What changed
- B7 `announcer.rs` onAnnounceDone: `tracker_lacks_scrape_info` is read before any publish call.
- B9 `announcer.rs`: `tr_announcer_impl::new` is `unsafe fn` returning `NonNull<Self>`; new `tr_announcer_root` handle frees the one raw root in `Drop`.
- B10 `announcer.rs`, `announcer_udp.rs`, `session.rs`: `tr_announcer_udp__Resolver` is `Arc<dyn Fn + Send + Sync>`; provided `dns_resolver()` (default `None`); DNS thread runs on owned inputs. `SendPtr` remains only on the `None` path.
- MIRI-M-02 (udp side) `announcer_udp.rs`: `tau_tracker::new` takes the raw mediator pointer.
- B8 step 1: `unsafe fn` + `# Safety` on the announcer entry points; `announcer_http.rs` funnels are `unsafe fn` with 22 SAFETY call-site blocks; `announce_list::set` takes slices; call-site hunks in `torrent.rs`, `tests/announcer_test.rs`, `tests/announce_list_test.rs`.

## Rows added
- DEV announce_list.002 (`announce_list.rs:339`, `set` slices, n = shorter).
- DEV announcer.659 (`announcer.rs:306`, `:845`, `dns_resolver` and `tr_announcer_root`).
- LEDGER.csv: note appended to the `announcer.cc` row.
- DECISIONS D-3910.
- No UPSTREAM_BUGS row: ANNOUNCER-B* are port defects, not upstream bugs.

## Tests
- `announce_list::bug24_tests::bug24_set_takes_slices_and_stops_at_the_shorter_one`
- `announcer_udp::bug24_tests::bug24_dns_lookup_runs_on_the_resolver_not_the_mediator`
- doctests `compile_fail,E0133`: `tr_announcerAddBytes`, `tr_announcerTrackerCount`.
- Before: `ci-logs/gr-C33-BUG-24-before.log` (lib tests do not compile; both doctests FAILED). After: `ci-logs/gr-C33-BUG-24-after.log` (all pass; announce_list 34, announcer_udp 14, announcer 29, doctests 0 failed).
- B7, B9 and the aliasing half of B10 are Stacked-Borrows defects; `scripts/miri.sh` not run here.

## Unsafe counts (`scripts/count-unsafe.sh`)
announce_list 5->4, announcer 189->225, announcer_http 11->31, announcer_udp 120->123, session 333->333, torrent 329->335, tests/announce_list_test 26->26, tests/announcer_test 2->4. TOTAL 3578 -> 3644 (+66), accepted under D-3910 (step 2 = RW-20/RW-21).

## DEFERRED
- `tests/announcer_udp_test.rs:526-538` (B11) and `:756-1153` (B12, MIRI-M-02 fixture side): track B.
- B10 mock `tests/announcer_udp_test.rs:209` (overrides `dns_lookup`, no `dns_resolver`): track B; `AssertSend` removal waits for it.
- `rpcimpl.rs:1609` stays safe (`tr_announcerNextManualAnnounce`, BUG-44 file); `tests/announcer_test.rs:504,509` unchanged.
- `peer_mgr.rs`: no hunk needed.
