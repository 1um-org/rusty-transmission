# R5f-4b review: rpcimpl.rs 3729-4811 (upstream rpcimpl.cc 2056-2649, session_accessors)

Reviewer: R. Completes the partial R5f-4 (its findings on dispatch/handlers and the `session_accessors` `&'static mut` aliasing, findings 1-2, stand and are not repeated here).

Range read: rpcimpl.rs 3720-4819 (every line of 3729-4811 read, plus the lead-in and the start of `get_session_fields`). Upstream read: rpcimpl.cc 2050-2649 (every line of 2056-2648).

## Per-entry comparison

Entries checked against upstream: 58 of 58 (`try_emplace` sites upstream, counting the two `row.*` sites inside the `tr_session::Scripts` loop; the Rust `for row in tr_session::Scripts.iter()` loop produces the same two entries per row).

- Key order: identical to upstream (56 named keys, then the two script-row keys), checked by diffing the key sequence.
- Getter for every entry: the same `tr_session` accessor (or the same FFI call with the same direction/unit argument: TR_DOWN/TR_UP, KByps, `static_cast` replacements) as upstream. Nullable setter entries (blocklist_size, config_dir, download_dir_free_space, rpc_version, rpc_version_minimum, rpc_version_semver, session_id, tcp_enabled, units, version) are `None`, matching upstream `nullptr`.
- Setter for every entry: `value_if` type matches upstream (`int64_t` -> `i64`, `bool` -> `bool`, `double` -> `f64`, `std::string_view` -> `&[u8]`), the same setter called, same argument transform. Verified the C/Rust signatures for all FFI setters used: `tr_sessionSetAltSpeed_KBps(usize)`, `tr_sessionSetAltSpeedBegin/End(usize)`, `tr_sessionSetAltSpeedDay(tr_sched_day)` with `tr_sched_day(val as u8)` (uint8 = `static_cast<tr_sched_day>`), `tr_sessionSetAntiBruteForceThreshold(i32)`, `tr_sessionSetCacheLimit_MB(usize)`, `tr_sessionSetIdleLimit(u16)`, `tr_sessionSetPeerLimit(u16)`, `tr_sessionSetPeerLimitPerTorrent(u16)`, `tr_sessionSetPeerPort(u16)`, `tr_sessionSetQueueSize(usize)`, `tr_sessionSetQueueStalledMinutes(i32)`, `tr_sessionSetRatioLimit(f64)`, `set_reqq(usize)`. Each `as` cast matches the upstream `static_cast` or implicit conversion (same modular result).
- Error paths: `download_dir` and `incomplete_dir` (PATH_NOT_ABSOLUTE, relative-path check first, empty check second), `encryption` and `preferred_transports` (INVALID_PARAMS): code and message bytes identical to upstream; the `"...s"` suffix in upstream is a no-op for the byte payload.
- Conversions (R4.18): `tr_variant__Val` for `usize`/`u16`/`u64` stores `self as i64` (same as the upstream integral store). `download_dir_free_space` uses `unwrap_or(tr_sys_path_capacity::new()).free` (= `value_or(tr_sys_path_capacity{}).free`). `speed_limit` getter `count(KByps) as i64` matches `static_cast<int64_t>`. `rpc_version_semver` uses `TrRpcVersionSemver.as_bytes()` (static, no copy needed).
- Setter side-effect order: each setter is a single call on the target; no ordering issue within the range. The `tgt` `&mut` is only used through the raw pointer derived from it or through `&mut self` methods; no use after the call.
- SAFETY note at 3734: covered by R5f-4 finding 2 (not repeated).

## DEV and tags

- `[deviation: rpcimpl.350]`: 58 tags in range; the DEVIATIONS.md locator list for rpcimpl.350 (58 numbers) matches the in-range tag lines exactly (no diff).
- Untagged change in range: see finding 1.

## Findings

1. rpcimpl.rs:4806-4810 (`impl tr_variant__Val for tr_sched_day`, `this.operator_assign(self.0 as i64)`) — a glue impl that is not in upstream (the uint8_t alias is covered there by the generic integral store). It has no `[deviation: ...]` tag and no DEVIATIONS.md row; the existing rpcimpl.201 row lists only lines 1417/1423 (tr_stat_errtype, tr_torrent_activity). Behaviour is identical (`as i64` = the integral store), so this is documentation only. Severity: rule-violation (missing tag and DEV row; the recurring glue-impl miss). Fix: add `[deviation: rpcimpl.201]` (or a new row) at 4806 and the locator to the DEV row.

## Counts
- wrong-behaviour: 0
- rule-violation: 1 (finding 1)
- cosmetic: 0

COORD: none for this range.

Verdict: REJECT (one rule finding, tag/DEV row only; no behaviour change).
