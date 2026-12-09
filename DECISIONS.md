# Decisions

One line per decision. Older decisions live in `rewrite-plan/07-decisions-risks/decisions-adrs.md`.

## tr-engine chaos flake (2026-12-09, approved by agy)

- F-1 Root cause of the intermittent `hardening_chaos` `memleak_session::remove_churn_and_recently_active_window_stay_clean` failure: after verify finishes the torrent already reports Running/seeding, while `refresh_verified_paths` still holds its `work.torrent_jobs` slot off-reactor; a `torrent_remove` in that window failed `Busy`. Load widened the window.
- F-2 `torrent_remove` now queues (FIFO, bounded by `ENGINE_COMMAND_CAPACITY`, `Busy` only when full) while a state save is pending or any selected torrent holds a `torrent_jobs` slot, generalising the existing save-time deferral (`actor_remove.rs`). Queued removes are re-submitted after every completion when not saving; still-blocked ones queue again.
- F-3 Selections that match no torrent (including unparseable `ids`) change no state, so they run at once, even
  while a save is pending. Closing answers every queued remove with `Closed` (submit while closing, and a drain
  after `settle_jobs`).
- F-4 Follow-up, out of scope: `torrent_set_location` and `rename_path` still return `Busy` during the same post-verify window; give them the same deferral if clients hit it.
