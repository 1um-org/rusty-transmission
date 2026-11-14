# OV3: OVERLOADS.tsv check for Wave 3

Scope: `OVERLOADS.tsv` (read-only in this task), `tools/overloads/overloads.py`, Wave 3 modules. No cargo run.

## 1. Generator run

- Command: `python3 -I tools/overloads/overloads.py --out <scratch>/OVERLOADS.gen.tsv --verbose` (scratch dir, not the committed file).
- Result: 301 rows, byte-identical to the committed `OVERLOADS.tsv` (`diff` empty).
- Decision: committed table NOT replaced (nothing to add or correct from the generator).

## 2. Generator gap (not fixed here)

- The generator emits no rows for `cache` or `inout` (both in LEDGER.csv, owner P2W3). Cause seen: `upstream/libtransmission/cache.h:91-102` declares `CompareCacheBlockByKey` as an anonymous `static constexpr struct { operator()(Key,CacheBlock); operator()(CacheBlock,Key); } CompareCacheBlockByKey{};`. The generator does not pick up members of that anonymous struct.
- Expected rows, if the generator handled it (scope = `Cache::CompareCacheBlockByKey`, name `operator_call`):
  - `cache	<scope>	operator_call	1	operator_call(Key const&, CacheBlock const&) const`
  - `cache	<scope>	operator_call	2	operator_call(CacheBlock const&, Key const&) const`
- Not verified: other sets in cache/inout/verify that the generator might also miss. Fixing the generator is out of scope for this task (only OVERLOADS.tsv and the report may be edited).

## 3. The three flagged names

| flagged | code location | table | verdict |
|---|---|---|---|
| `cache.rs` `operator_call__2` | `crates/libtransmission/src/cache.rs:163` (also calls at 461, 498, 576, 577, 589, 590) | no `cache` rows (generator gap, section 2) | Ordinal 2 = `(CacheBlock, Key)`, matching `cache.h:98` declaration order. Code and C++ agree; the row is missing. |
| `cache.rs` `to_string__2` | `crates/libtransmission/src/cache.rs:412`, impl at `values.rs:567` | `values	libtransmission::Values::Value	to_string	2	to_string() const` | Match (assuming `max_size` is a `Values::Value`; the cache.cc call on line 118 does not show the type). |
| `inout.rs` `piece_size__2` | `crates/libtransmission/src/inout.rs:489` (call on `tor`); also `verify.rs:361` on `metainfo()` | `torrent	tr_torrent	piece_size	2	piece_size(tr_piece_index_t) const`; `torrent_metainfo	...	piece_size	2` | Match. The call passes a piece index, so ordinal 2 is correct. |

## 4. Wave 3 rows vs code

Each row's ordinal checked against the `fn` name in the module (unsuffixed = 1, `__N` = N). Entries marked "no mismatch" were read directly.

| module | table row | code | result |
|---|---|---|---|
| bandwidth | `tr_bandwidth` new 1 `(tr_bandwidth*, bool)` | `bandwidth.rs:669` `new(parent, is_group)` | match |
| bandwidth | `tr_bandwidth` new 2 `(bool)` | `bandwidth.rs:146` `new__2(is_group)` in `impl tr_bandwidth` | match |
| blocklist | `Blocklist` new 1 `()` / new 2 `(string_view,bool)` | `blocklist.rs:130` `new()`, `blocklist.rs:146` `new__2(bin_file,is_enabled)` | match (not fully inspected: `blocklist.rs:53` is another `new()`; the owning impl was not confirmed) |
| open_files | `tr_open_files` get 1 / get 2 | `open_files.rs:376` `get`, `open_files.rs:413` `get__2` (6 params) | match |
| peer_socket | `tr_peer_socket` new 1/2/3 | `peer_socket.rs:51` `new()`, `:308` `new__2(session,addr,sock)`, `:341` `new__3(addr,UTPSocket*)` | match |
| session_thread | `tr_session_thread` queue 1/2, run 1/2 | `session_thread.rs:535` `queue`, `:554` `run`, `:86` `queue__2`, `:90` `run__2` (template) | match |
| tr_buffer | `BufferWriter` add 1/2; `StackBuffer` new 1/2 | `tr_buffer.rs:537` `add`, `:546` `add__2`, `:653` `new()`, `:676` `new__2` | match |
| tr_dht | `tr_dht_impl` is_ready 1/2/3 | `tr_dht.rs:733` `is_ready(status)`, `:743` `is_ready__2(af)`, `:753` `is_ready__3()` | match |
| open_files / others | no further rows | not checked further | - |

Wave 3 modules with no rows in the table (ip_cache, peer_common, port_forwarding*, subprocess*, tr_lpd, tr_utp, verify, watchdir*, web) were not checked for ordinal mismatches. The code uses `__2`/`__3` suffixes there (e.g. `port_forwarding.rs:285` `create__2`, `tr_lpd.rs:536` `create__2`, `web_utils.rs:180` `tr_urlPercentEncode__2`), but those names belong to callee overload sets owned by other modules, which need the cross-module call resolution (a separate pass). Not verified here.

Cross-module note: `bandwidth.rs:615` calls `tr_bandwidth__Speed::new__2(bytes, unit)` for `Values::Speed`, which is outside the bandwidth rows and not checked here.

## 5. Mismatches

Count: **0** ordinal mismatches among the checked Wave 3 rows and flagged names.

Missing rows (generator gap, not ordinal mismatches):
- `cache.rs:163 — operator_call — no table row; code ordinal 2 correct per cache.h:98`

## 6. Result

- `OVERLOADS.tsv`: unchanged (generator output identical; no rows added).
- Rows added: 0.
- Ordinal mismatches: 0. Missing rows: 1 set (cache `operator_call`, 2 rows), a generator gap.
