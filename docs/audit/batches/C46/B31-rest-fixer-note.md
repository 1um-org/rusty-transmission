# B31-rest (C46-L): fixer note

Changes (crates/libtransmission/src):
- cache.rs:70 `Cache::new(max_size)`: the unused `_torrents: &mut tr_torrents` parameter is gone. Callers: session.rs (the session constructor) and tests/cache_test.rs:551; no other caller exists (tools/daemon/utils build checked).
- torrent.rs: the torrent's own bandwidth is created with `tr_bandwidth::new_shared(None, false)` (~:395); the three `set_parent(Some(&mut ..))` calls (init ~:4778, set bandwidth group ~:6619 and ~:6629) now call `bandwidth__2().set_parent_shared(Some(&..))`.
- session.rs: `getBandwidthGroup` creates the group with `tr_bandwidth::new_shared(Some(&self.top_bandwidth_), true)` (~:7550).
- bandwidth.rs: new test `p6_bandwidth_tests::shared_forms_keep_the_parent_link_and_limit` (session top, group and torrent linked through the shared forms only: link, child counts, the parent's limit reaching the child, moving between parents).
- The `&mut` forms `tr_bandwidth::new` / `set_parent` stay (used by the older bandwidth tests); behaviour unchanged (they only forwarded to the shared forms).

Tests: lib tests of cache_test, move_test, bandwidth, torrent, session before/after in ci-logs/gr-C46-B31-rest-{before,after}.log: all pass (bandwidth 3 -> 4, the new test). Workspace build, fmt, clippy -D warnings, line-check (bandwidth.rs, session.rs, torrent.rs), devcheck 0 findings: ok.

Unsafe (count-unsafe): TOTAL 3543 -> 3543; no module changed (the session derefs in torrent.rs keep their blocks).

Deferred: none. Note: the cache.004 DEV row (if it names the torrents parameter) needs its text updated by the paperwork worker. Not done here: Cache callers moving to the Result API, miri.sh filter (not on line L / track A).
