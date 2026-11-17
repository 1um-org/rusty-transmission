# B03 BUG-23: announcer state (COORD 9, worker)

## Changes (file:line in this worktree)
- `announcer.rs` resetTorrent (~3699): callback moved from the replaced announcer to the new one (ANNOUNCER-B1, DEV announcer.654).
- `announcer.rs` tr_announcerNextManualAnnounce (~1870): starts at i64::MAX, -1 when no tier runs (ANNOUNCER-B3, DEV announcer.655).
- `announcer.rs` onAnnounceDone/onScrapeDone stores (~2299, ~2930) and the time sums (~1446, ~2113, ~2320, ~2515, ~2551): clamp to i32::MAX and saturating_add (ANNOUNCER-B2, DEV announcer.653).
- `announcer.rs` trackerView (~3413, ~3456) and new `saturate_count` helper: counts saturate to i32::MAX (ANNOUNCER-B5, DEV announcer.656).
- `announcer.rs` scrape error log: `errmsg.unwrap_or(b"")` (UB-announcer-200, existing DEV announcer.200).
- `announcer_http.rs` Int64 (~707-716): interval, min interval, min_request_interval clamped to 0..=i32::MAX at parse (DEV announcer.652).
- `announcer_http.rs` peer port (~744) and new `pex_bad_port` flag (struct, constructor, StartDict, EndDict) (ANNOUNCER-B6, DEV announcer.657).

## B4 (added)
- `announcer.rs` resetTorrent (~3702-3758): tier state comes from the one old tier whose current tracker is in the new tier (else first matched); pending events of the other matched old tiers are merged via tier_announce_event_push (ANNOUNCER-B4, DEV announcer.658).
- Tests for B1, B3, B4, B5 use the existing SessionTest fixture (zeroTorrentInit): `SessionTest.phase6_announcer_reset_keeps_callback`, `phase6_announcer_next_manual_announce_is_minimum`, `phase6_announcer_reset_merges_tier_events`, `phase6_announcer_tracker_view_saturates_counts` (in announcer_test.rs). DEV announcer.658 added to the record rows.

## Tests (crates/libtransmission/src/tests/announcer_test.rs)
- `AnnouncerTest.parseHttpAnnounceResponseClampsIntervals` (B2): before FAILED (interval 9223372036854775807 vs 2147483647, min -5 vs 0), after ok.
- `SessionTest.phase6_announcer_done_huge_interval_clamped` (B2 end to end: onAnnounceDone with i64::MAX intervals, asserts stored i32::MAX and announceAt, manualAnnounceAllowedAt > now) and `SessionTest.phase6_announcer_scrape_error_null_message` (UB-announcer-200: on_scrape_error with None).
- `AnnouncerTest.parseHttpAnnounceResponseDropsBadPeerPort` (B6): before FAILED (pex len 0 vs 1), after ok.

## Evidence
- Before (unmodified code): `ci-logs/gr-B03-BUG-23-before.log`: all BUG-23 regression tests FAILED.
- After: `ci-logs/gr-B03-BUG-23-after.log`: both new tests ok; `cargo test -p libtransmission announcer`: 22 passed, 0 failed.
- clippy `-D warnings`: rc 0 (`ci-logs/clippy-B03-BUG-23.log`). fmt --check: rc 0 (`ci-logs/fmt-B03-BUG-23.log`).
- devcheck (host, worktree with submodules initialised): findings 0.

## Record rows
- DEVIATIONS: announcer.652 to .657 (category p6-fix).
- UPSTREAM_BUGS: UB-announcer-200 fixed; ANNOUNCER-B1 note.
- DECISIONS: D-1208.

- unsafe count (grep -c unsafe): announcer.rs base 188, now 188 (merge uses safe references); tests/announcer_test.rs 2 (bug23_ref helper, one onAnnounceDone call).
