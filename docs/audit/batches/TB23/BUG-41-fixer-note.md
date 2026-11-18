# BUG-41 fixer note (TB23, track B, branch B23-BUG-41)

Findings: NW-B1, NW-B4, NW-B5, NW-B6, NW-B7, UB-blocklist-002, UB-web_utils-001 (hardening only), tr_pex codecs (peer-mgr review, NW-B1 shape).
Code commit: e7324635 (17 files, +456/-307), parent port aef4dc80. D-numbers for this unit: D-2900..D-2909 (rows written by the paperwork worker).
All 17 files of `handover/wide-files.md` "BUG-41" were edited. The temporary raw-pointer `tr_pex::from_compact_ipv4/6` wrapper was dropped once announcer_udp.rs was released. No file outside the list was needed (`cargo check --workspace --all-targets` is clean).

## What changed

- `net.rs`
  - `tr_address::from_compact_ipv4/6`, `tr_port::from_compact` and `tr_socket_address::from_compact_ipv4/6` now take `&[u8]` and return `Option<(T, &[u8])>`. A short input gives None and reads nothing.
  - `tr_address::to_compact_ipv4/6/to_compact` and `tr_socket_address::to_compact/__2/__4` are now safe fns that append to `&mut Vec<u8>`. `to_compact__3` keeps a raw `sockaddr` pointer and stays `unsafe fn`.
  - `tr_address::display_name(&self, out: &mut [u8]) -> &[u8]`: the result borrows from `out`.
  - `tr_netSetCongestionControl(s, &CStr)`.
  - `to_interface_index`: an `if_nametoindex` result of 0 is now None, through the new `interface_index_from_nametoindex`.
  - `from_ipv4_mapped` uses the slice reader.
- `peer_mgr.rs`
  - `tr_pex::to_compact(&self, &mut Vec<u8>)`, `to_compact__2(&mut Vec<u8>, &[tr_pex])` and `to_variant__2(&[tr_pex])`.
  - `from_compact_ipv4/6(compact: &[u8], added_f: &[u8])`: an empty `added_f` takes the place of upstream's nullptr.
  - `from_variant(&[tr_variant])`.
  - The BEP-40 canonical priority buffer is a Vec indexed by offset, with no pointer arithmetic. `get_peer_stats` uses `display_name(&mut stats.addr)`.
- `blocklist.rs`
  - `save(&[address_range_t])`.
  - New `loaded_: Cell<bool>` flag: set on the first `ensureLoaded` attempt and set by `saveNew`.
  - I/O errors are now logged: a source-line read through the new `read_blocklist_line` helper, a failed prefix read, and a record read error other than `UnexpectedEof`.
  - `strip_suffix(".bin")` in `ensureLoaded` (no rebuild without the suffix) and in `saveNew` (returns None).
  - `parseCidrLine` uses the slice reader.
- `mime_types.rs`: the `x_b`/`x_t` rows move after `x3dz`, so the table is now strictly sorted bytewise. The `//|` mirror is unchanged.
- `web_utils.rs` `getSiteName`: `host.get(top..).unwrap_or(host)` at both slicing sites. This is hardening with no behaviour change: UB-web_utils-001 is NOT-A-BUG.
- Callers:
  - `announcer_http.rs` (display_name x2, pex x2, external ip)
  - `announcer_udp.rs` (pex x2 via `buf.to_string_view()`)
  - `peer_msgs.rs` (ut_pex parse/send, yourip, ipv4/ipv6 handshake fields)
  - `peer_socket.rs` (congestion algorithm as a CStr, cut at the first NUL as `strlen` did)
  - `resume.rs` (`to_variant__2(&pex)`, `from_variant(&l[..n_pex])`)
  - `tr_dht.rs`: the DHT values callback uses one slice. The nodes file is read with `tr_variantDictFindStrView`, which is the same lookup as `tr_variantGetRaw`.
  - `tools/difftest` difftest-lib.rs and difftest-peer.rs. Their output is unchanged: the `used`/`adv` values are computed from the returned remainder.
- Test adaptations, same assertions, API only: `net_test` compact4/compact6 (the writes are copied into the same fixed buffers, so the zero-tail checks still hold) and `dht_test` (x2).

## Regression tests

| Test | Kind | Before (parent) | After |
|---|---|---|---|
| `tests::utils_test::Utils_bug41_mime_table_is_sorted_bytewise` | behavioural | FAILED (`pair[0].suffix < pair[1].suffix` false) | ok |
| `tests::utils_test::Utils_bug41_every_mime_suffix_maps_to_its_type` | behavioural | FAILED (7: x32, x3d* -> application/octet-stream) | ok |
| `tests::blocklist_test::BlocklistTest_bug41BinFileIsLoadedOnce` (NW-B5) | behavioural | FAILED (re-read: contains true, size 1) | ok |
| `tests::blocklist_test::BlocklistTest_bug41SaveNewRejectsBinFileWithoutSuffix` (UB-blocklist-002) | behavioural | FAILED (panic blocklist.rs:1213 slice) | ok |
| `tests::net_test::NetTest_bug41_from_compact_short_input_is_none` (NW-B1) | type-level GR | does not compile (raw-pointer API, E0308/E0599) | ok |
| `tests::net_test::NetTest_bug41_display_name_writes_into_out` (NW-B1) | type-level GR | does not compile (E0061) | ok |
| `tests::net_test::NetTest_bug41_nametoindex_zero_is_none` (NW-B7) | type-level GR (helper) | does not compile (E0425) | ok |
| `tests::blocklist_test::BlocklistTest_bug41ReadErrorIsNotEndOfFile` (NW-B6) | type-level GR (helper) | does not compile (E0425) | ok |

- NW-B6 differs from the parent only in the log output. The parent kept the rules read so far too, so the test checks the read helper instead.
- NW-B7 needs an interface that disappears while it is being looked up. The test therefore checks the mapping helper.
- getSiteName: no GR is possible. The host is ASCII, so the offset is always in range. The pin test `web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host` (tests/p6_ue_regress.rs) still passes.

Logs:
- `ci-logs/gr-TB23-BUG-41-before.log`: part 1 has the behavioural failures, part 2 the type-level compile errors.
- `ci-logs/gr-TB23-BUG-41-after.log`: bug41 8/8 ok. The touched-module tests give 190 passed, 0 failed. `fmt --check`, `check --workspace --all-targets`, `clippy --workspace --all-targets -D warnings`, the difftest bins build and line-check on the 15 changed `//@ upstream:` files are all clean.
- In the full lib run, 944 passed and 4 failed. All 4 are `subprocess_test::SpawnAsync*`, a module BUG-41 does not touch.

## Behaviour changes needing DEV rows (anchors in code; devcheck shows them as the 37 d-orphan-tag findings until the rows exist)

| Anchor | Module | Change |
|---|---|---|
| net.025 | net | compact writers append to `&mut Vec<u8>` (safe fns) instead of a raw output iterator |
| net.026 | net | compact readers take `&[u8]` and return `Option<(T, rest)>`; short input gives None, with no over-read (upstream read a fixed count from a bare pointer) |
| net.027 | net | `if_nametoindex() == 0` is logged and gives None (upstream returned 0 as a valid index) |
| net.028 | net | `display_name(out: &mut [u8])` result borrows from `out` |
| net.029 | net | `tr_netSetCongestionControl` takes `&CStr` |
| peer_mgr.665 | peer_mgr | `tr_pex` codecs take slices or a Vec (`to_compact`, `to_compact__2`, `to_variant__2`, `from_compact_ipv4/6` with an empty `added_f` for nullptr, `from_variant`); BEP-40 buffer is a Vec. Also cited at the announcer_udp.rs call site |
| peer_msgs.476 | peer_msgs | ut_pex and yourip use slices and Vec through the new codecs |
| tr_dht.029 | tr_dht | DHT values callback and nodes file read through slices (`FindStrView`, which is the same lookup as `FindRaw`) |
| blocklist.103 | blocklist | `loaded_` flag: a .bin is loaded once whatever the outcome (upstream re-read an empty, unsupported or unreadable file on every `contains()`) |
| blocklist.104 | blocklist | `save(&[address_range_t])` |
| blocklist.105 | blocklist | read errors are logged: source line (ends the parse, keeps the rules read so far), prefix read, and record read other than EOF. Upstream treated them as EOF or as an unsupported file |
| blocklist.106 | blocklist | `strip_suffix(".bin")`: `saveNew` returns None, and `ensureLoaded` does not rebuild, when the suffix is missing (upstream sliced out of range, UB-blocklist-002) |
| mime_types.001 | mime_types | table sorted bytewise (`x_b`/`x_t` after `x3dz`). `.x32`, `.x3d*`, `.x_b` and `.x_t` now resolve (NW-B4; upstream bug in the generator's localeCompare sort) |

UPSTREAM_BUGS "Fixed in audit" candidates: NW-B4 (mime sort), UB-blocklist-002, NW-B5, NW-B6, NW-B7 (all upstream behaviour). The paperwork worker decides.

## unsafe count (`grep -c unsafe`, port aef4dc80 -> branch)

```
net.rs 111 -> 89          peer_mgr.rs 258 -> 244     blocklist.rs 11 -> 10     mime_types.rs 0 -> 0
web_utils.rs 5 -> 5       announcer_http.rs 11 -> 11 announcer_udp.rs 118 -> 118 peer_msgs.rs 96 -> 96
peer_socket.rs 14 -> 14   resume.rs 83 -> 81         tr_dht.rs 64 -> 63
tests/net_test.rs 17 -> 2 tests/dht_test.rs 18 -> 16 tests/blocklist_test.rs 4 -> 4 tests/utils_test.rs 8 -> 8
difftest-lib.rs 1 -> 1    difftest-peer.rs 6 -> 1
```
None grows. Total 825 -> 763.
