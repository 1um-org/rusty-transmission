# Review 1: upstream-watch script, worklist, RUNBOOK (4.1.4 -> origin/4.1.x)

Reviewer: independent check, no existing file edited. Upstream read-only (`git -C upstream diff`, `show`). The script was re-run with `--out` into a scratch directory only; its CSV matched the committed one exactly (Generated line aside).

## What was verified

- Hunk mapping: all 82 hunks in the 22 `applies` files were checked by a separate parser (`git diff -U0` counts, Rust `//|` sections). The `//|` sequence of every ledgered section equals the 4.1.4 file line for line (22/22). For each hunk, the `//|` lines in `rust_start..rust_end` equal the old upstream lines (replace and delete: 45 hunks). For each of the 37 pure insertions, the marker before `rust_start` is old line `a` and the marker at `rust_start` is old line `a+1`. Result: 82/82 correct, 0 problems.
- Four required picks, by hand:
  - Pure insertion: `libtransmission/open-files.h` `@@ -33,0 +35,7` maps to Rust 62. Line 61 is `//|` for upstream 33 (blank), and line 62 is `//|` for upstream 34. Correct point.
  - `.h` whose `.rs` also holds a `.cc` section: the same `open_files.rs` has `//@ upstream: libtransmission/open-files.h` (line 3) and `.../open-files.cc` (line 170). Covered by the first pick.
  - Test file, deletion: `tests/libtransmission/announce-list-test.cc` `@@ -19,4 +15,0` maps to Rust 34-41. That is the four `#include` lines (upstream 19-22) plus their `use crate::…::*;` lines. Correct.
  - Replace in a `.h`: `libtransmission/torrent.h` `@@ -508,1 +508,1` maps to Rust 1046-1047 (the declaration line and its tag). Correct. Also `announce-list.h` `@@ -21 +20,0` maps to 35-36 (`//| struct tr_error;` and its tag). Correct.
- Classification: all 50 changed files were checked against `git -C upstream diff --name-only 4.1.4 origin/4.1.x`. No in-scope file is marked out-of-scope, and no `gtk/`, `qt/`, `macosx/` or `.mm` file is marked applies. The 2 build files are `tests/interop/CMakeLists.txt` and `tests/qt/CMakeLists.txt`. `tests/interop/*` and `tests/qt/*` are correctly out of scope.
- RUNBOOK CLI: `--to` (required), `--from` (default 4.1.4) and `--out` match `scripts/upstream-watch.py` argparse (lines 252-254). The `line-check --upstream <dir> <files>` form matches `tools/line-check/src/main.rs:9`. `target/debug/line-check` is correct, because `tools/line-check` is a workspace member (`Cargo.toml:4`). RUNBOOK §5b is accurate (`scripts/ci-inner.sh:47,51,55` hardcode `--upstream upstream`). The scripts named in §5d exist.

## Findings

### High

1. `scripts/upstream-watch.py:39`, `:307`, `:425` (also `docs/upstream-watch/worklist-4.1.x.md:246`, CSV status column). The worklist labels test assets "assets (copy byte-for-byte)" and says to copy them. `docs/upstream-watch/RUNBOOK.md:31` says "Not copied" and `docs/rulebook/format-files.md:73` says `tests/libtransmission/assets/*` is "not copied". An operator following the worklist would copy assets that the rulebook says to reuse in place. Fix: relabel the status and note to "assets (not copied; reused in place)", regenerate the worklist, and make RUNBOOK §2/§3 name the exact status strings the script emits.

### Medium

2. `scripts/upstream-watch.py:29-40`, `:86-91` (`classify`). `watchdir-kqueue.cc` and `crypto-utils-{ccrypto,mbedtls,wolfssl}.cc` are not in LEDGER and not in OUT, so they fall through to `new`. A probe confirmed `classify("libtransmission/watchdir-kqueue.cc")` returns `new`. `RUNBOOK.md:28` and `format-files.md:77` list them as out-of-scope. Not triggered by the 4.1.x range. Fix: add these names to an explicit OUT set, and add a test.

3. `scripts/upstream-watch.py:175`, `:183` (`parse_rs`). Markers are matched without stripping leading whitespace. `format-files.md:10` and `tools/line-check/src/lib.rs:80` (`trim_start`) both accept indented markers. A probe on `    //| b` dropped that marker, so the section had 2 markers where it should have 3. No indented markers exist in `crates/` today, so this is latent. The marker-count note at `:335` would fire, but the mapping after the indented line would be wrong. Fix: `lstrip()` each line before matching in `parse_rs`.

### Low

4. `scripts/upstream-watch.py:195-197`, `:452-454`. An insertion is written to the CSV with `rust_start == rust_end == pt`, the same encoding as a one-line replace. Only `old_count == 0` tells them apart. Fix: add a `kind` column (insert/replace/delete), or document the encoding in RUNBOOK §2.

5. `scripts/upstream-watch.py:164-167` (`parse_rs`). Only `FileNotFoundError` is caught. An empty `rs_path` makes `open()` hit the repo directory and crash with `IsADirectoryError`, which a probe confirmed. No LEDGER row has an empty `rs_path` today. Fix: treat `not rs` or a non-file path as missing.

6. `scripts/upstream-watch.py:181-182`. A duplicate `//@ upstream:` key in one `.rs` is silently ignored (first wins, second section's `//|` lines dropped). `line-check` rejects duplicates (`tools/line-check/src/lib.rs:412`). Fix: add a note to the worklist for duplicates, or fail.

7. `scripts/upstream-watch.py:84-85`. The BUILD check (`.txt`, `.json`, `.in`) runs before the in-scope check. A new `tests/libtransmission/*.json` or `.txt` fixture outside `assets/` is reported as "out-of-scope (build)" and not as new. A probe confirmed this. Fix: test the tests-directory case before BUILD, or list fixtures explicitly.

8. `scripts/upstream-watch.py:401`. The "Upstream commits touching in-scope files" log pathspec is `tests`, which includes `tests/interop` and `tests/qt`. Fix: use `tests/libtransmission tests/utils`.

9. `scripts/upstream-watch.py:335-337`. The marker check counts `b"\n"`, which is one short for a final line without a newline, so it can raise a false mismatch. Fix: use `len(r.stdout.splitlines())`.

10. `scripts/upstream-watch.py:266`, `docs/upstream-watch/RUNBOOK.md:19-21`. The default filename uses `--to` with `/` replaced, so `--to origin/4.1.x` writes `worklist-origin_4.1.x.md`, not the committed `worklist-4.1.x.md`. RUNBOOK documents neither this nor `--out`. Fix: document `--out`, or name the file by a tag.

11. Rename handling is not exercised (this range has no renames) and not documented. `scripts/upstream-watch.py:296-297` notes "renamed to", but nothing tells the operator to update the `//@ upstream:` marker and the LEDGER `upstream_path`. The lookup via the old path is correct. Fix: add the steps to RUNBOOK §4 and a test with a rename.

12. `docs/upstream-watch/RUNBOOK.md:21` and `:63`. Both say the script is being written or does not exist. It exists (`scripts/upstream-watch.py`, commit 1e0610d). Fix: remove the stale sentence and the open item.

13. `docs/upstream-watch/RUNBOOK.md:15`. `tar -x -C "$SCRATCH/upstream-<tag>"` fails if the directory does not exist, and `$SCRATCH` is never defined. Fix: add `mkdir -p` and define `SCRATCH`.

14. `docs/rulebook/format-files.md:73` and `:77` cite §9.8, which `docs/rulebook/tests-gtest.md` does not contain. RUNBOOK.md:64 acknowledges this, but the asset rule's citation still dangles. Fix: fix the citation or add §9.8.

## Not findings

- The `[e]` failure for changed files (RUNBOOK §5b) is consistent: "changed" means ported to the new tag before the pin moves.
- The script's `(copy byte-for-byte)` label is the only conflict with the rulebook on assets. The LEDGER note that assets stay in `upstream/tests/utils/assets` supports the RUNBOOK's "reused in place".
