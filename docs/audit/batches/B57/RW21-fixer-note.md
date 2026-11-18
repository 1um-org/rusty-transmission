# RW-21 fixer note (B57, UDP tracker, UNS-10 rest)

Base a36ba331 (branch B57-RW20). Files: announcer_udp.rs, tests/announcer_udp_test.rs. No other file touched.

## Done
- Golden tests first (all pass before and after): in `announcer_udp.rs` `rw21_golden_tests` (wire bytes of the connect, announce and scrape requests and the send-once rule; expired requests fail in queue order with did_timeout and leave the queue; connect timeout fails that family with the "IPv4 connection failed" text and starts a fresh connect; connect ERROR text from the tracker) and in `tests/announcer_udp_test.rs` `rw21_dns_lookup_failure_logs_the_cxx_text_shape` (real failed lookup of a `.invalid` name: warning shape, family, message, numeric code) and `rw21_dns_failure_message_format_is_pinned` (exact bytes with a fixed code). Existing upstream-port tests and the BUG-24/25/43b tests are unchanged except for the call form of the three tracker entry points (same assertions).
- `tau_tracker`: `on_connection_response`, `upkeep`, `timeout_requests`, `maybe_send_requests`, `fail_family`, `maybe_send_request` take `&mut self`; requests live in `VecDeque`; one generic `take_next` walk replaces the four raw list walks (`fail_matching`, the two timeout walks via `timeout_requests__2`, the send walk via `maybe_send_requests__2`, with a `fn(&mut Self) -> &mut VecDeque<T>` queue picker). A request that is about to be failed, timed out or answered is taken out of its queue first and the callback runs on the owned request, so no borrow of the tracker or queue is used across a callback (std::list erased it after the callback; the surviving order and the callback order are the same; no completion callback can reach the queues, so nothing is appended during a walk; the length is re-read only because the walk itself removes elements).
- The tracker owns authority, host and lookup name (`Vec<u8>`), so `log_name`, upkeep's DNS inputs and `get_tracker_from_url` need no raw views; `maybe_send_request` takes the payload as a slice.
- `tr_announcer_udp_impl`: `announce`, `scrape`, `upkeep`, `handle_message` take `&mut self`, `trackers_` is a `Vec`, `get_tracker_from_url` returns an index; the trait methods call them directly. One accessor `announce_ip` holds the mediator deref.
- BUG-24/25 growth taken back: the per-site blocks of `fail_family`/`fail_matching` (+12) and the `unsafe fn` markers on upkeep/timeout/maybe_send/on_connection_response/announce/scrape/handle_message are gone.

## Review-fix notes
- Golden tests' "before" run used adapted call shapes: the base used a LinkedList, where `announces[0]` does not compile, so the before run used a temporary variant of the tests that reached the element through the list's own accessors (`front_mut()`/iterators) instead of indexing; the assertions are identical and that variant was not committed.
- `rw21_dns_lookup_failure_logs_the_cxx_text_shape` does a real getaddrinfo on `.invalid` (may be slow without a resolver).
- `fail_all` (9 unsafe) is dead code for this unit; removing it (dead-code unit) would bring announcer_udp.rs to 17.
- `tau_action_t: TryFrom<u32>` is dropped from the plan item: the C++ static_cast truncation is reproduced by `as u8`; TryFrom would change malformed-packet handling.

## Why `&mut self` is sound here (and where raw stays)
The announcer reaches the udp announcer only from `announce`/`scrape`/`upkeep` (announcer.rs 754, 794, 3462) and never from a completion callback, and the trait methods are already `&mut self`; so no callback re-enters the tracker while a frame of this file holds a borrow. Raw receivers kept: `fail_all` (dead since BUG-25, D-3930; removal belongs to the dead-code units), the mediator pointer (`tau_tracker::new`, `tr_announcer_udp_impl::new`, `create`, its two derefs `sendto`/`announce_ip`; the mediator is the caller's object, upstream's `Mediator&`).

## DNS decision (D-682, user ruling 3: std first)
`getaddrinfo` stays. std's `ToSocketAddrs` cannot reproduce the logged text: the warning is `Couldn't look up '{address}:{port}' in {ip_protocol}: {error} ({error_code})` with `gai_strerror(rc)` and the numeric `rc`; an `io::Error` from std's lookup carries a fixed "failed to lookup address information" text and no code, and std resolves with SOCK_STREAM hints where the C++ uses SOCK_DGRAM/IPPROTO_UDP (different answers on some resolvers). The failure text is now built by `dns_failure_message` (pinned by the two DNS tests). Unsafe left in the DNS path, each with a SAFETY line: `getaddrinfo`, `gai_strerror` (`cstr_to_sv`), `freeaddrinfo` (guard), `from_sockaddr(ai_addr)` = 4. The `mem::zeroed` for `hints` is removed (named-field struct literal).

## Not done
- `tau_action_t: TryFrom<u32>`: `handle_message` today truncates the 32-bit action to u8, so an action word of 0x100 is read as action 0 (connect); `TryFrom<u32>` would reject it (observable for malformed packets) and removes no unsafe. Left as is (no DEV row wanted).
- `Rc<RefCell<AnnounceData>>`: already `Rc` with cell fields (D-5304).

## Unsafe before -> after (count-unsafe.sh)
announcer_udp.rs 136 -> 26 (incl. +1 in the new golden test helper); tests/announcer_udp_test.rs 24 -> 24; total 3076 -> 2966 (-110). Removed: ~108 call-site blocks and `unsafe fn` markers; concentrated: mediator deref in `sendto` and `announce_ip`. Remaining 26: `fail_all` 9 (dead code), mediator contract 7 (`tau_tracker::new` + transmute, `tr_announcer_udp_impl::new`, `create` + its transmute and call, `announce_ip`, `sendto`), `get_tracker_from_url` 1, DNS 4, in-file tests 5.

## Evidence
`cargo test -p libtransmission --lib announce -- --test-threads=4`: `test result: ok. 85 passed; 0 failed; 1 ignored` (85 includes the 6 new rw21 tests; 79 before they were added). `cargo build --workspace --all-targets` ok; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean. DEVIATIONS.md not edited (not in the file list): the `announcer_udp.600` rows now describe `fail_all` only, and `.050`/`.100` describe the index cursor and take-then-callback erase; coordinator may want to reword them.

Declared rewritten (PLAN §4), last-1to1:f825bcff
