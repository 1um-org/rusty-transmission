# RF5m-2 applied: D-145 (VR5m reject)

Scope: D-145 items for crates/utils/src/edit.rs, UPSTREAM_BUGS.md, DEVIATIONS.md. No `//|` or `//@` line changed, no row deleted, no id changed.

## Changes

- crates/utils/src/edit.rs (removeURL, announce-list fallback): the call is now `tr_variantListChild(announce_list.as_mut(), 0)` (nullable form, as ruled in D-145). The SAFETY note states both conditions: with no `announce-list` key, announce_list is null and `as_mut()` gives None (upstream edit.cc:104 leaves it uninitialised); otherwise announce_list is live unless the `-d` removal erased it (UB-edit-300).
- UPSTREAM_BUGS.md UB-edit-300: text extended in place to name the uninitialised-pointer path (edit.cc:104 / :159) and the translation's null handling. Id and status unchanged.
- UPSTREAM_BUGS.md UB-edit-301: `what` corrected: `-d` is lost with `-a` or `-s`; `-r` is lost only with `-s`.
- DEVIATIONS.md create.026: upstream locator changed from utils/create.cc:271 to utils/create.cc:270 (the `wait_for` line).

## Evidence

| step | log | result |
|---|---|---|
| full CI (`scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh`) | ci-logs/ci-run-p2w5-RF5m-2.log | CI PASSED, rc 0; workspace tests 741 passed / 0 failed / 14 ignored (per-crate results in the log) |
| line-check crates/utils/src/edit.rs | target/host/debug/line-check --upstream upstream | OK (1 section, 412 lines), rc 0 |
| VR5m reproduction (`transmission-create` announce-only torrent, then `transmission-edit -d <announce>`) | ci-logs/ub-edit-300-repro-p2w5-RF5m-2.log | no panic; "Removed ... from 'announce'", "Changed 1 files", rc 0 |
| devcheck create edit | scratchpad tools/devcheck.py | checked 50, bad 0 |

The reproduction was rerun in the dev image with `transmission-create -o s2.torrent -t http://tracker.example/announce data.bin` followed by `transmission-edit -d http://tracker.example/announce s2.torrent`. The VR5m log (ci-logs/ub-edit-300-repro-p2w5-5m.log) recorded only the failing run (panic at edit.rs:329:71), so this rerun is the before/after pair for that path.
