# B03 BUG-05: bitfield invariants

Rows: A12-B12, A12-B13, A12-B14, UB-bitfield-001, A07-B6 (bitfield half). Branch B03-BUG-05, worktree target/wt/B03-BUG-05.

## What changed
- `crates/libtransmission/src/bitfield.rs:538`: `count(begin, end)` clamps `end` to `bit_count_`; empty or reversed range returns 0 (bitfield.003).
- `bitfield.rs:669` and `:910`: `have_all_hint_` only set when `bit_count_ > 0` (bitfield.001).
- `bitfield.rs:781-783`: `set_raw` truncates an over-long buffer to `getBytesNeededSafe(bit_count_)` before the spare-bit mask (bitfield.004).
- `bitfield.rs:851`: `set()` / `set_span()` ignore `nth >= bit_count_` on a sized bitfield (bitfield.002).
- `crates/libtransmission/src/completion.rs:649-650`: an empty tab (n_tabs > block count) is 0.0, not 0/0 = NaN (completion.008).
- Tests: `crates/libtransmission/src/tests/bitfield_test.rs` (`Bitfield.invariantsBug05`), `crates/libtransmission/src/tests/completion_test.rs` (`CompletionTest.amountDoneMoreTabsThanBlocksBug05`). No test removed or weakened; no new `unsafe`.

## Evidence
- GR before: `ci-logs/gr-B03-BUG-05-before.log`, `ci-logs/gr-B03-BUG-05-before-completion.log` (new tests fail before the fix).
- GR after: `ci-logs/gr-B03-BUG-05-after.log`.
- G0: `ci-logs/ci-B03-BUG-05.log` (last line must be `CI PASSED`; passed / failed / ignored and unsafe TOTAL / MISSING are in that log's summary lines).

## Record rows
- DEVIATIONS.md: bitfield.001-004, completion.008 (p6-fix, per D-1200).
- UPSTREAM_BUGS.md: `## Fixed in audit`, one line per bug above.
- DECISIONS.md: D-1200 to D-1203.
