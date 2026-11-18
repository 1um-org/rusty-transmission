# UNS-10 fixer note (B54, D-6030)

Base a79a73d2 (UNS-06 commit). Files: announcer.rs, announce_list.rs, tests/announce_list_test.rs, tests/announcer_udp_test.rs.

## Done
- `tr_tracker.scrape_info` is `Option<tr_interned_string>` (the URL, the key of `scrape_info_`); `tr_announcer_impl::scrape_info` returns `Option<&mut tr_scrape_info>`; `checkMultiscrapeMax` uses it; `multiscrape` copies the entry by key from the announcer map; `trackerView` takes `scrape` from the key (no pointer deref).
- `tr_tier::currentTracker -> Option<&mut tr_tracker>`, `currentTracker__2 -> Option<&tr_tracker>`; callers (needsToScrape, countDownloaders, buildLogName, getTierFromScrape, publishMessage, on_announce_error, on_scrape_error, announce-done, scrape-done, create_announce_request, multiscrape, trackerView `isBackup`) use `if let`/`map`. `useNextTracker` keeps its raw return (its deref in on_announce_error stays as upstream).
- `create_announce_request`: the former null deref (UB, after a TR_ASSERT) is now an `expect` panic; unreachable for a tier with a current tracker.
- announce_list.rs: `url_view` helper (one unsafe, concentrated) replaces 4 derefs; tests/announce_list_test.rs: `CStr::to_bytes`, a slice borrow, `std::fs::remove_file`, `url_view` -> 0 unsafe; tests/announcer_udp_test.rs: one `zeroed_sockaddr_storage` helper replaces 12 `mem::zeroed` sites.

## Not done (behaviour or ownership would change, or held files)
- DNS via `std::net::ToSocketAddrs`: std drops `gai_strerror` text and the numeric `error_code` that the "Couldn't look up" warning logs and uses SOCK_STREAM hints; it would change the log text. Left on getaddrinfo (fmt_runtime statements there belong to track C).
- trackerView `format_to_n` copies: they are `fmt_runtime`-class statements (track C).
- `announce_list` `set` slice form already safe; `tr_url_parsed_t` offsets need web_utils.rs (not in this unit): stored `*const [u8]` fields stay, `url_view` concentrates reads in announce_list.rs only.
- announcer_udp.rs unchanged (authority/host raw views, `*mut` tracker re-entrancy design); announcer_test.rs unchanged (4 unsafe).
- `tr_session::unique_lock` raw call left as instructed; `tau_announce_data` already Rc (D-5304).

## bug25 test (a full plain lib run was started, hung over 10 min and was killed: no verdict from it)
`announcer_udp::bug25_tests::bug25_unspec_request_fails_only_when_no_other_family_is_up`: 3 of 3 pass by name at a79a73d2; passes in the `announcer_udp` filter run after the change. Not timing-flaky in isolation; announcer_udp.rs unchanged since 275a0ac0.

## Unsafe before -> after
announcer.rs 225 -> 194; announcer_udp.rs 136 -> 136; announce_list.rs 4 -> 1; tests/announce_list_test.rs 26 -> 0; tests/announcer_udp_test.rs 36 -> 24; tests/announcer_test.rs 4 -> 4. Six-file total 431 -> 359 (-72). Removed: the pointer derefs of tracker/scrape_info (announcer.rs 31, 0 concentrated). Concentrated, not removed: `url_view` (1), `zeroed_sockaddr_storage` (1). Workspace total 3286 -> 3214.
