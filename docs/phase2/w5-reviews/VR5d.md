# VR5d: verification of RF5d-1 (dafb554) and RF5d-2 (eff0677) against D-115, with evidence

Role R (verification). Read the code at HEAD (b0f7eae), not the reports. Checked every D-115 item (a1-a4, b-j) site by site in crates/libtransmission/src/session.rs, plus announcer_http.rs, announcer.rs, webseed.rs, DEVIATIONS.md and UPSTREAM_BUGS.md rows touched. Evidence run in the container under the D-104 lock (foreground, released). No file edited except this report and ci-logs/*-p2w5-5d-final.log. No sub-agent.

## Verdicts

| File | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| crates/libtransmission/src/session.rs | SIGN-OFF for D-115 (a)-(j); 1 cosmetic open (W1) | 0 | 0 | 1 (W1) |
| crates/libtransmission/src/announcer_http.rs | SIGN-OFF | 0 | 0 | 0 |
| crates/libtransmission/src/announcer.rs, webseed.rs, torrent.rs (caller edits only) | SIGN-OFF | 0 | 0 | 0 |
| crates/libtransmission/src/stubs/rpc_server.rs | SIGN-OFF (unchanged since c8ac8dd; 24 forward-stub items remain, as expected) | 0 | 0 | 0 |
| DEVIATIONS.md (session, announcer_http rows) | SIGN-OFF | 0 | 0 | 0 |
| UPSTREAM_BUGS.md (UB-session-550, 551) | SIGN-OFF | 0 | 0 | 0 |

## D-115 item status (code read)

- (a1) Raw receiver `this: *mut tr_session`: `fetch` (session.rs:3072, only `(*this).web_` by place; callers IPCacheMediator::fetch :773, tr_sessionFetch :4396, announcer_http.rs:578, 1155, webseed.rs:1245; the two `*const`-to-`*mut` casts are gone, announcer.rs passes `as *const` only to on_scrape_error, unrelated); `rpcNotify` :2908; `onIdleLimitHit` :2461, `onRatioLimitHit` :2495, `onMetadataCompleted` :2529, `onTorrentCompletenessChanged` :2563 (field reads by place, callback invoked after copying the fn and user data, "the callback is the re-entry path" in each note); `on_now_timer` :4863 (`alt_speeds_` and `now_timer_` by place), `on_queue_timer` :5031 (the `&mut tr_torrents` is a temporary ended before `tr_torrentStartNow`), `on_save_timer` :5086 (snapshot loop, DEV session.554), `onAdvertisedPeerPortChanged` :5834 (snapshot, session.551); `PortForwardingMediator::on_port_forwarded` :494 calls `tr_session::onAdvertisedPeerPortChanged(self.session_)` with a raw pointer and a note naming the mediator path; constructor timer closures call the raw forms (:8150-8160). DEV session.100 rewritten, announcer_http.501 WITHDRAWN + CORRECTION, session.553 added. Done.
- (a2) `setSettings__2` :5208 (raw `this` derived once at :5218 after the swap and refresh; no `self` use below it, checked by grep to :5486; note names ip_cache_ update_addr, setDefaultTrackers/announcer, SetPortForwardingEnabled, tr_udp_core::new, lpd/dht create, receiver and Miri list); `setDefaultTrackers` :7071 (raw `this` derived before the snapshot, note names announcer_->resetTorrent and Miri list); `verify_add` :7793 (raw worker pointer, note names tr_verify_worker::add and Miri list); `maybe_add_dht_node` :3104 unchanged (DhtMediator path does not re-enter, per RF note; accepted by D-115 "if"). Done.
- (a3) constructor :8126: `addr_of_mut!` on the field place, `&mut dyn` derived from the boxed object. Done (note: W1).
- (a4) eight mediator `torrents()` sites (session.rs:4079, 4110, 4131, 4150, 4175, 4210, 4254, 4353) each carry the D-106(a)/D-115(a4) SAFETY note and the outer-borrow wording. Done.
- (b) `tr_sessionGetDownloadDir` :5621, `GetConfigDir` :5634, `GetIncompleteDir` :5699 return `*_c_.as_ptr()`; fields :3642-3644; refreshed in setDownloadDir :2088, setIncompleteDir :2138, constructor :8043-8047, `refresh_c_str_copies` :5194 from setSettings__2 (also blocklist_url_c_ and script_c_); setScript :2199, blocklist setter :2272, :7272, :7557 refresh the others. DEV session.302 rewritten, 400/401 updated. Done.
- (c) makeResumeDir/makeTorrentDir/makeBlocklistDir (:7936, :7954, :7968): byte joins, no from_utf8_lossy. session.450 WITHDRAWN + CORRECTION, 456 corrected. Done.
- (d) `verifier_: Option<Box<tr_verify_worker>>` :3698, `= None` :6447, constructor `Some`, verify_remove/verify_add `if let`/Option. session.350, 452 WITHDRAWN. Done.
- (e) `useScript__2` :2178, `script` :2207 read through `&self`, DEV session.552, gap tags gone. Done.
- (f) UB-session-550 (:4017) and 551 (:4781) present in UPSTREAM_BUGS.md with anchors. Done.
- (g) session.550 (:4926 partial_sort), session.551 (:5839); the `[gap: stl resize]` tag is gone (remaining gaps: chrono time_point_cast :4879 with session.500, partial_sort :4927 with session.550). Done.
- (h) stale gap tags 1077/1310 gone, `Settings::new__2` = `new()` + `load` (:996-997), session.050/052/054 text, header block re-indented, `[gap: drop order]` removed, duplicate SAFETY removed. Done.
- (i) `devcheck.py . session rpc_server announcer_http torrent`: checked 181, bad 2: NOFILE torrents.001 (old one-pipe WITHDRAWN row of a deleted stub file) and MISMATCH session_id.005 (WITHDRAWN row, module session_id, pre-existing; expected). 0 session / rpc_server / announcer_http / torrent mismatches.
- (j) generic SAFETY notes accepted; every (a) site names its re-entry path except the constructor note (W1). C3, C4 accepted per D-115.

## Constraint checks

- `git diff c8ac8dd HEAD` over `*.rs`: no added or removed `//|` or `//@` line; no `assert`/`#[test]` line changed; no file under tests/ or parts/ in the diff.
- DEVIATIONS.md: 912 distinct row ids at 0c72801, 923 at HEAD, 0 ids missing. Removed text lines are locator rewrites (id kept) and one batch of re-derived locators.
- Review coverage: R5d-1..6 findings are each fixed in code above or covered by a D-115 acceptance (a4, C3, C4, j, COORD-d); no unresolved finding found.

## Open items

- W1 (cosmetic) — session.rs:8125 — D-115(j)/(a3): the constructor SAFETY note does not name the re-entry path (tr_announcer::create reaching the session through the announcer's mediator) nor the Miri list, which (j) requires for every (a) site. No code change.

## Evidence

- ci-logs/ci-run-p2w5-5d-final.log: [a] cargo fmt --check rc=0; [b] build --workspace --all-targets Finished; [c] clippy -D warnings Finished (only the two pre-existing unused-dependency manifest warnings); [e] line-check over 136 translated files: 136 OK, 0 non-OK, rc=0; [f] count-unsafe. (Run as separate foreground steps; the literal `CI PASSED` is not in this log; RF5d-2's ci-run-p2w5-RF5d-2.log has it. The line-check self-test samples were not rerun.)
- ci-logs/cargo-test-p2w5-5d-final.log: `cargo test --workspace -- --test-threads=1`, rc=0: 571 passed / 0 failed / 9 ignored.
- ci-logs/pass-compare-p2w5-5d-final.log: 40 test .cc files: 395 expected / 394 passed / 0 failed / 1 missing (`TorrentsPieceSpanTest.exposesFilePieceSpan`, D-110) / 7 extra; identical to pass-compare-p2w5-BF5d.log. Script exits 1 only for the expected missing.
- scripts/count-unsafe.sh: MISSING 0; TOTAL unsafe=3356 SAFETY=3349 (session.rs 327/329, announcer_http.rs 51/51).
- scripts/count-stubs.sh: 2 files (stubs/rpc_server.rs 24, stubs/rpcimpl.rs 1), 25 items.
- ci-logs/devcheck-p2w5-5d-final.log: checked 181, bad 2 (expected, above).

## Summary

session.rs: D-115 applied as ruled, 0 wrong-behaviour, 0 rule-violation, 1 cosmetic (W1). All other files sign-off. Evidence matches expectations (571/0/9, 394/395, MISSING 0, 2 stub files).
