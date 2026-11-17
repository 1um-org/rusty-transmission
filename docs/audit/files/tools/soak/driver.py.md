# tools/soak/driver.py
lines: 850 | unsafe: 0

## BUG?
- tools/soak/driver.py:203 — `make_catalog` truncation with `n` of 1 gives `small[:-1]` (19 torrents) plus 2 more, so 21 torrents are returned; with `n=0` it returns 20; the `n - 2 * k` slice is only valid for n >= 2.
- tools/soak/driver.py:475 — `not is_complete(t) or t["error"] or t["have_valid"] != t["size_when_done"] and t["have_valid"] != t["total_size"]` mixes `or` and `and` without parentheses; it evaluates as `A or B or (C and D)`, which is probably intended but is fragile and unreadable as a failure predicate.
- tools/soak/driver.py:424-427 — in `act_remove`, if `d.get(ih)` is still listed after remove, the `raise` at L425 skips `HOLDS[tn].pop(dn)`, so the copy stays marked `complete` although the daemon no longer holds it; later `pick_complete` calls choose it again. `act_readd` (L441-451) has the same gap: a failure after `d.remove(ih, False)` at L442 leaves `complete=True`.
- tools/soak/driver.py:556-557 — `traceback.format_exc()` is called outside any `except` block (the handler ended at L545), so it returns `NoneType: None` and the ACTION-ERROR event never carries the real traceback.
- tools/soak/driver.py:645 — the panic test `"abort" in low` (and `"backtrace"`) also matches ordinary messages such as "aborted", so `log_panic_lines` and LOG-PANIC events are inflated by benign lines.
- tools/soak/driver.py:633-634 — `scan_logs` returns early when `size <= off` and never resets `offsets[name]`; if a daemon log is truncated or recreated (smaller than the stored offset), scanning stops for the rest of the run without any event.

## UNSAFE
- none

## RUSTIFY
- tools/soak/driver.py:46-79 — run state lives in module-level globals (`C`, `DEAD`, `HUNG`, `EVENTS`, `LOGMSGS`, `STATE`, `stop`, `lock`) that every function mutates directly; a small state object passed explicitly would remove the hidden coupling.
- tools/soak/driver.py:541-547 — the worker returns `("error", e)` tuples and `None` as an out-of-band signal (`isinstance(r, tuple)`, `r is None`); an exception or a small result enum would replace the sentinel protocol.
- tools/soak/driver.py:207-209 — `PAYLOADS`, `HOLDS` and `BUSY` are global dicts and sets keyed by name strings and (daemon, torrent) tuples; a per-torrent record type would replace the nested dict-of-dicts.

## DRY / YAGNI / KISS
- tools/soak/driver.py:57, 90, 96, 146, 615, 787, 822, 824 — the `time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(...))` expression is repeated eight times; a single `utc_now()` helper would do.
- tools/soak/driver.py:321-327 and 417-423 — the leftover-after-remove check (`leftovers`, sleep 1 s, re-check after 4 s, bump counter, event) is duplicated between `act_leech` and `act_remove`.
- tools/soak/driver.py:434-524 — `act_readd`, `act_verify`, `act_stopstart` and `act_reannounce` repeat the same prologue (`pick_complete`, `D(dn)`, `try`, `d.add(...)`, `finally: release`).
- tools/soak/driver.py:445 and 498 — the "seeding and complete" predicate `is_complete(...) and status in (SEED, SEED_WAIT)` is written twice inline.
- tools/soak/driver.py:626 — `WARN_SKIP` is assigned and never referenced (dead code, no caller; not test-only).

## COMPLEXITY
- `act_leech` (tools/soak/driver.py:289-380) — about 22 branches, nesting depth 4 (try, if/elif on `r`, several `if left`, except with nested `if`).
- `poll_one` (tools/soak/driver.py:572-623) — about 14 branches, nesting depth 4 (try, if on `n`, if on `sa`, except with timeout and hang branches).
- `scan_logs` (tools/soak/driver.py:629-662) — about 11 branches, nesting depth 4 (for, try, if/elif chain, panic branch, nested key normalisation).

## REWRITE?
no — the workload logic is sound in outline; targeted fixes (catalog slice, remove/readd state, traceback capture, offset reset) and splitting the three long functions are enough.
