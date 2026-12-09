# Decisions

One line per decision. Older decisions live in `rewrite-plan/07-decisions-risks/decisions-adrs.md`.

## tr-engine chaos flake (2026-12-09, approved by agy)

- F-1 Root cause of the intermittent `hardening_chaos` `memleak_session::remove_churn_and_recently_active_window_stay_clean` failure: after verify finishes the torrent already reports Running/seeding, while `refresh_verified_paths` still holds its `work.torrent_jobs` slot off-reactor; a `torrent_remove` in that window failed `Busy`. Load widened the window.
- F-2 `torrent_remove` now queues (FIFO, bounded by `ENGINE_COMMAND_CAPACITY`, `Busy` only when full) while a state save is pending or any selected torrent holds a `torrent_jobs` slot, generalising the existing save-time deferral (`actor_remove.rs`). Queued removes are re-submitted after every completion when not saving; still-blocked ones queue again.
- F-3 Selections that match no torrent (including unparseable `ids`) change no state, so they run at once, even
  while a save is pending. Closing answers every queued remove with `Closed` (submit while closing, and a drain
  after `settle_jobs`).
- F-4 Follow-up, out of scope: `torrent_set_location` and `rename_path` still return `Busy` during the same post-verify window; give them the same deferral if clients hit it.
- F-5 Amendment (agy-approved with conditions): a queued remove fences its torrents (`work.remove_fence`): wire
  flushes, metadata staging/retry, verify start and step continuation (pauses between steps), and other torrent
  disk mutations (`set_location` with or without `move`, `rename_path`: `Busy`) take no new `torrent_jobs` slot for them, so the held job
  finishes and the remove runs. A later remove of a fenced torrent queues behind the earlier one.
- F-6 A queued remove still blocked 10 s after it was first queued (engine clock, kept across re-queues) is
  answered `Busy`, as before queueing. Expiry runs on the peer tick, also while saving; it re-submits the rest,
  re-arms the wire flush and resumes verify
  (so does any drain). A wall clock stepped backwards counts as expired, so the wait stays bounded.
  Side effects within the bound: a fenced head of the verify queue delays other verifies, fenced cached blocks
  are not evicted, and a remove of all torrents queued during a save fences every torrent.
- F-7 On save completion queued removes run before a deferred reload. FIFO holds among queued removes only; a
  new unfenced, unblocked remove runs at once, and a queued selection is re-evaluated at drain time.
- F-8 Follow-up: cancelling a running verify for a queued remove (today it pauses at the next step boundary).
