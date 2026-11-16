# Phase 6 review R3: p6-u3 (clients.rs, values.rs, tr_strbuf.rs)

Reviewed with `git diff $(git merge-base port p6-u3)..p6-u3`; line numbers are on branch p6-u3 (commit 8c7f17c). Files read in full diff: clients.rs, values.rs, tr_strbuf.rs, the two added tests, `tools/difftest/src/bin/difftest-lib.rs`, `docs/phase6/u3.md`; shim `format_to_n` and `Global` consulted. Tests were not re-run; `ci-logs/ci-p6-u3.log` ends with CI PASSED (summed `test result` lines: 764 passed / 0 failed / 14 ignored, line-check OK for the three files, count-unsafe 3 / 1 / 3 with 0 MISSING).

Totals: 0 high / 0 medium / 5 low. Verdict: merge (the lows can be folded in by the integrator).

## What was checked and found fine

- Line mapping: the sequence of `//|` and `//@ upstream` lines is identical base vs branch in all three files (compared with grep + cmp); the only removed comment lines in the diff are `// SAFETY:` notes of removed `unsafe`s, no original comment or `[deviation:]` marker was dropped or reordered.
- `buf_append` (clients.rs:~110): `format_to_n(buflen)`, `end = min(buflen - 1, out)`, NUL at `end`, advance by `end` is the same arithmetic as upstream; `BufCur::buflen()` = `len - pos` equals upstream's returned `buflen - (end - buf)`. After any `buf_append` the remaining `buflen()` is >= 1, so the following `format_to_n_nul` (n = buflen - 1, NUL at `pos + out` with `out <= n`) can never index past the slice; `buflen == 1` and every larger truncation point work. Initial `buflen == 0` is still rejected by `assert!(buflen > 0)` (UB-clients-004), so no new panic is reachable from `tr_clientForId`.
- `reborrow()` copies `pos` but shares the buffer, which reproduces upstream's pass-by-value `(buf, buflen)`: decodeShad0wClient then decodeBitCometClient then the table formatter all write at the original start, and the no-match test `*buf == '\0'` still looks at index 0 (`buf.pos` is 0 in `tr_clientForId`).
- decodeShad0wClient trailing-dot removal: `buf.pos > buf_in` / `buf.buf[buf.pos - 1] = 0` is the same condition and index as `buf > buf_in` / `buf[-1]`.
- `strint(&id[N..], span, base)`: all callers pass `N + span <= 20`, so `&pch[..span]` cannot panic; same bytes as the old pointer view.
- No-match scratch `out[32]`: at most 8 chars of at most 3 bytes = 24 < 32, `room = end - walk - 1` is never negative, `format_into` clamps to the sub-slice and returns `min(size, n)` exactly as the shim's `k`; `walk` index arithmetic matches.
- `format_into` (clients.rs:94-99): `n` clamped to `buf.len()`, one `unsafe` with SAFETY; result `(min(size, n), size)` equals the shim's `out - buf` and `size`. For `n <= len` it is the old behaviour byte for byte.
- values.rs: `set_name` writes at most 31 bytes then NUL at `out <= 31` (array is 32); `to_string` uses `n = buf.len() - 1`, NUL at `out`, then `nul_terminated(buf)` which returns the same prefix as `cstr_to_sv(buf)`; `display_name` returns the same text (entries are NUL-terminated by construction) or `""`. `config_units` SAFETY is accurate: grep shows `Config__memory/storage/speed` are only defined in utils.rs and read in values.rs, `Config__Units` has no public `&mut self` method, and `get_ptr()` only initialises once.
- `to_string` signature change: callers are `to_string__2` (64-byte array, whole slice) and `difftest-lib.rs` (`&mut buf[..buflen]`, buf is 128, corpus buflen values are 1, 2, 3, 5, 8, 9, 12, 64 for values and 2, 3, 6, 10, 80 for clients). Workspace members include `tools/difftest`, and the gate compiles it; no other caller exists.
- tr_strbuf.rs: `sv`, `ends_with`, `starts_with` are the same reads with bounds checks that cannot fire (`n = size() = buffer_.len()`, `n != 0` / `!empty()` guarded first). `ensure_sz`: `grow_to(n + 1)` guarantees `capacity >= len + 1` in both branches (reserve(1) or `with_capacity(max(total, 2N))`), so `spare_capacity_mut()[0]` cannot panic there, and the written value/slot are the same as before. The `at`/`operator_index` pair at `pos == size()` writes the NUL slot (same slot as the old pointer), `__2` pair returns 0, identical while the invariant holds.
- Tests: only additions in `clients_test.rs` (+20) and `strbuf_test.rs` (+17); nothing weakened, ignored or removed; ignored count unchanged (14).
- Every remaining `unsafe` has a SAFETY note directly above (clients.rs 98, 1190, 1287; values.rs 35; tr_strbuf.rs 343, 379, 456 are the pre-existing `cstr_to_sv` C-string entry points, unchanged).
- byte identity vs C++ was not re-run by me; the unit doc reports `cmp` identical on 1819 clients and 3908 values cases of the Phase 4 corpus (which does include truncating buflens). By reading, no code path changes output; the integrator's `scripts/difftest-lib.sh` / `difftest-peer.sh` run on `port` remains the check.

## Findings

### R3-1 LOW: `at()` / `operator_index()` at `pos == size()` on an empty-capacity buffer now panics (was UB)
`crates/libtransmission/src/tr_strbuf.rs:190, 216`

`spare_capacity_mut()[0]` panics when `capacity == len`. That state exists for a buffer after `new_move` / `operator_move_assign` (`mem::take` leaves `Vec::new()`, UB-tr_strbuf-001: upstream does not re-terminate the moved-from buffer, but its fmt buffer keeps inline storage so `other[0]` still reads a valid slot). The doc says "no difference" except for the non-NUL write case; this case is not mentioned. Before, the same call wrote through a dangling pointer, so it is not a regression in safety, but it is a new panic on a short (zero-capacity) buffer and a place where the C++ result is well defined (0).
Fix: in the `pos == size()` branch of the two mutable accessors call `self.ensure_sz()` first (restores the NUL slot, cannot panic, same effect as the old write), or at minimum state the case in the UB-tr_strbuf-001 CORRECTION note. Optionally add a test: move out of a buffer, then `other.at__2(0)` must be 0 and `other.at(0)` must not panic.

### R3-2 LOW: new tests do not cover all the formatters whose write path changed
`crates/libtransmission/src/tests/clients_test.rs:~240` (test `phase6_clientForId_truncates_inside_buffer`), values

The test uses four ids (Transmission, uTorrent, BitComet table entry, `exbc` BitComet) and misses the other changed write paths: decodeShad0wClient (first-byte letter ids), BitSpirit (`peer_id[0]==0`, `[2]=='B'`, `[3]=='S'`), the no-match `%XX` fallback (`out[32]`, `format_into` on a sub-slice), and the other `format_to_n_nul` users (two-major-two-minor e.g. `-TIx`, DNA, XT `-XT`, Transmission `0.xx`). Nothing exercises `Value::to_string` with a small buffer in the Rust unit tests either (only the difftest corpus does, which runs outside CI). Nothing is weakened; this is a gap in the safety net for the exact change made.
Fix: add ids for those paths to the `ids` array (same loop works), and a values test that calls `Memory::new__2(1536, ...)`/`Speed` `to_string` with `buflen` 1..=12 and checks NUL inside the buffer and prefix-of-full-string, as the clients test does.

### R3-3 LOW: DEVIATIONS.md rows now describe the old code, and their line numbers are stale
`DEVIATIONS.md` rows clients.001-004, 009, 010, 014; values.001-004; tr_strbuf.005-008 (unit doc says "none new")

The text says "replaced by shim::format_to_n", "the NUL is written through the returned out pointer", "`strint` passes `id[N..].as_ptr()`"; after this unit the code goes through `format_into` / `BufCur::format_to_n_nul`, writes the NUL by index, and passes `&id[N..]`. The behavioural claim of each row is still true, but a reader following the row finds different code. Line numbers shift by about +32 in clients.rs (BufCur block) and +8 in values.rs.
Fix: integrator updates the three kinds of wording (one sentence: "through the safe wrapper `clients::format_into`", "NUL written by index", "strint takes a slice") and the line numbers; no new tags needed.

### R3-4 LOW: values.rs now depends on `clients::format_into`; unused public trait impl removed
`crates/libtransmission/src/values.rs:206, 518` use `crate::clients::format_into`; `values.rs:~245` removed `impl Config__Units__Arg for *const c_char`

`format_into` is a generic "format into a slice" helper living in an unrelated module, so values.rs now reaches into clients.rs (`pub(crate)`). Harmless, but the natural home is `shim/` (not touchable in this unit) or utils.rs. The removed impl mirrored upstream's `string_view{char const*}` constructor argument; it had no user (compile of the whole workspace and tests pass) but it is a public-surface removal that the unit doc mentions only in passing.
Fix: none needed to merge; note both in the doc / ledger (helper to move to shim in a later unit, impl removal), or restore the impl if exact C++ constructor coverage is wanted.

### R3-5 LOW: SAFETY note of the buffer view in `tr_clientForId` is incomplete
`crates/libtransmission/src/clients.rs:1189-1190`

`// SAFETY: the caller's buffer holds buflen bytes, as upstream` omits that `buf` must be non-null and not aliased for the call (the slice is `&mut`), which `from_raw_parts_mut` requires and which upstream's callers (handshake, peer_msgs, tests, difftest) satisfy. Fix: extend the note to "buf is non-null, valid for buflen writable bytes and not accessed elsewhere during the call (callers pass a local array)".

## Not findings (noted for the record)

- `Value::to_string` with an empty slice, a formatter with `buflen == 0`, and `strint` on a too-short slice panic where upstream is UB; none is reachable from existing callers, and the unit doc states it.
- `difftest-lib.rs` `do_clients` still passes `buf.as_mut_ptr()` with an unbounded `buflen` into a 128-byte array (pre-existing, corpus max 80); `value_record` now panics instead of overflowing for `buflen > 128`.
