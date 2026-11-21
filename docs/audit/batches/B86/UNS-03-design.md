# UNS-03 design: retire `OutputIt` and raw `format_to_n`; `tr_url_parsed_t<'a>`; safe `tr_urlPercentEncode*`

Cell B86 (COORD 90), worker 90-1, design phase only (no code, no cargo). Base `port` 18dc8d67.
r2 (worker 90-13): COORD rulings Q1-Q5 and two review fixes folded in; see §8. Code stages S0..S3 by worker 90-13; S4 is not part of this run.
Unit text: `docs/audit/PLAN-units-unsafe.md` UNS-03 (+ D-19027 add `tr_url_parsed_t<'a>`, + UNS-14 rest `tr_urlPercentEncode*`).
Rulings read: D-685 (a site moved into a macro/helper is not a removal), D-697 (migrations: tests never removed, every changed
test line listed with its reason), D-19027 (homes), D-9510/D-9512 (shim/fmt_libtests.rs = {fmt} tests migrated 1:1).
Unsafe base: `scripts/count-unsafe.sh` on 18dc8d67 = TOTAL 1804 (shim/ not counted).

The plan's "73 call sites" predates A56/A82/RW-21/P6: `net.rs` (`to_compact*` already take `&mut Vec<u8>`), `utils.rs`
(BUG-44 String), `clients.rs` (`format_into`), `announcer.rs` (`format_into_nul`), `log.rs` (Vec + copy) are already safe.
What is left is listed below.

## 1. Inventory (grep -rn over crates/ and tools/, code lines only; `//|` C++ comment lines left out)

Commands: `grep -rnE "OutputIt|BackInserter|back_inserter|shim::(copy_n|copy|transform)" crates tools --include='*.rs'`,
`grep -rnE "format_to_n|tr_urlPercentEncode|tr_url_parsed_t|tr_urlParse|announce_parsed|url_view|parsed_view_in" crates tools --include='*.rs'`.
tools/: no hit (tools/difftest uses `to_compact__2(&mut Vec)`, already safe).

### A. Output iterators (`shim/iter.rs`)
| id | file:line | what | unsafe keywords (count-unsafe) |
|---|---|---|---|
| A1 | crates/libtransmission/src/shim/iter.rs:13-94 | `OutputIt` (unsafe `put`), impls for `*mut T`, `BackInserter<Vec<T>>`, `BackInserter<tr_strbuf>`; unsafe `copy_n`/`copy`/`transform`; 7 own tests :96-157 | shim, not counted |
| A2 | crates/libtransmission/src/shim/mod.rs:37 | `pub use iter::{back_inserter, copy, copy_n, transform, BackInserter, OutputIt}` | 0 |
| A3 | crates/utils/src/remote.rs:658-669 | `rpc_parse_list_str`: local `VariantOut(*mut tr_variant)` implements `OutputIt<i32>`, `shim::copy_n(values, n, VariantOut(num_vec.as_mut_ptr()))` | 2 (:662 `unsafe fn put`, :669 block) |
| A4 | crates/utils/src/show.rs:665 | `tr_urlPercentEncode__2(shim::back_inserter(&mut scrape_url), info_hash)` (tr_urlbuf) | 1 |
| A5 | crates/libtransmission/src/announcer_http.rs:374 | `let mut out = shim::back_inserter(url)` (tr_urlbuf), then `out = copy_to_strbuf(..)` at :406, :428, :437, :448, :457, :472, :477, :492, :497 | 0 at call sites |
| A6 | crates/libtransmission/src/announcer_http.rs:1390-1393 | helper `copy_to_strbuf(src, BackInserter<tr_strbuf>)` = `unsafe { shim::copy }` | 1 |
| A7 | crates/libtransmission/src/announcer_http.rs:1396-1399 | helper `url_percent_encode(&mut tr_strbuf, ..)` (callers :476, :496) | 1 |
| A8 | crates/libtransmission/src/announcer_http.rs:1402-1405 | helper `url_percent_encode_digest(&mut tr_strbuf, ..)` (callers :379, :1072) | 1 |
| A9 | crates/libtransmission/src/webseed.rs:474, :617-625 | `makeUrl(base, name, shim::back_inserter(&mut url))`; body `unsafe { let out = shim::copy(base_url, out); tr_urlPercentEncode(out, name, false) }` | 1 (:620) |
| A10 | crates/libtransmission/src/magnet_metainfo.rs:450, :461, :472 | `unsafe { tr_urlPercentEncode(shim::back_inserter(&mut buf), .., true) }` (tr_urlbuf) | 3 |
| A11 | crates/libtransmission/src/web_utils.rs:134-188 | `pub unsafe fn tr_urlPercentEncode<BackInsertIter: OutputIt<u8>>` (`out.put(ch)` :164, `shim::copy(&bformat!("%{:02X}"))` :172); `pub unsafe fn tr_urlPercentEncode__2` (:184) + inner block (:187) | 3 |
| A12 | crates/libtransmission/src/peer_mgr.rs:5284 | `shim::transform(&peers, shim::back_inserter(&mut ret), ..)` inside the existing outer `unsafe {` of `tr_peerMgrPeerStats` (:5258) | 0 own (outer block stays: raw `tor` derefs) |
| A13 | crates/libtransmission/src/tr_dht.rs:1034 | `unsafe { shim::copy_n(shim::slice_from_raw_parts(info_hash, 20), 20, hash.as_mut_ptr()) }` (FFI callback) | 1, stays (FFI pointer read) |
| A14 | crates/libtransmission/src/tests/dht_test.rs:402 | same pattern, mock DHT `search(id: *const u8)` | 1, stays (raw `id`) |

### B. `format_to_n` (`shim/fmt.rs`)
| id | file:line | what | unsafe |
|---|---|---|---|
| B1 | crates/libtransmission/src/shim/fmt.rs:7-65 | `BytePtr` trait (`*mut u8`, `*mut i8`), `FormatToNResult<P>`, `pub unsafe fn format_to_n<P: BytePtr>(buf: P, n, args)` (`copy_nonoverlapping`, `p.add(k)`) | shim, not counted |
| B2 | crates/libtransmission/src/shim/fmt.rs:1694-1710 | own test `format_to_n_truncates_without_nul` (u8 and i8 buffers) | shim |
| B3 | crates/libtransmission/src/shim/fmt_libtests.rs:965-1055 | `lib_format_to_n` (format-test.cc:2217-2250), 6 calls `unsafe { format_to_n(base, n, ..) }` at :982, :994, :1015, :1027, :1039, :1051 | shim |
| B4 | crates/libtransmission/src/shim/mod.rs:35 | re-export `format_to_n, BytePtr, FormatToNResult` | 0 |
| B5 | crates/utils/src/remote.rs:1008-1016 | `format_date`: `unsafe { shim::format_to_n(begin, N, ..) }.out` then `unsafe { slice_from_raw_parts(begin, end.offset_from(begin)) }` | 2 (:1013, :1015) |
| (B6) | clients.rs:83-104, announcer.rs:3725-3729, log.rs:617, utils.rs:1362 | already safe slice/Vec forms; no change needed (see open question Q5) | 0 |

### C. `tr_url_parsed_t` (raw `*const [u8]` views)
| id | file:line | what | unsafe |
|---|---|---|---|
| C1 | crates/libtransmission/src/web_utils.rs:75-115 | `fn view(p: *const [u8]) -> &'a [u8]` (unbounded lifetime), struct with 9 `*const [u8]` fields, `new()`, `Default` | 1 (:78) |
| C2 | crates/libtransmission/src/web_utils.rs:715-801, 908-946, 956-990 | `tr_urlParse`, `tr_urlParseTracker`, `tr_urlIsValid`, `tr_urlTrackerLogName`, `*_bytes()` accessors, `query_entries` (all via `view`) | 0 own |
| C3 | crates/libtransmission/src/announce_list.rs:104-107, :291, :456-470, :635-697, :943-947 | `tracker_info.announce_parsed` field (derive Clone, Copy, Debug, Default); parse of `announce_interned.sv()`; `get_tier`/`can_add`; `pub(crate) fn url_view(*const [u8])` | 1 (:946) |
| C4 | crates/libtransmission/src/announcer.rs:1102, :1294, :1531-1535, :2996, :3741-3745 | `tr_tracker.announce_parsed` field; `unsafe { &*announce_parsed.host }`, `&*..authority`, `&*announce.host`, `&*announce.sitename` | 4 (:1533, :2996, :3743, :3745) |
| C5 | crates/libtransmission/src/webseed.rs:397-401 | `display_name`: `unsafe { &*parsed.host }` | 1 (:400) |
| C6 | crates/libtransmission/src/magnet_metainfo.rs:537-541 | `unsafe { &*parsed..scheme } != "magnet"` | 1 (:541) |
| C7 | crates/libtransmission/src/announcer_udp.rs:1617, :1631, :1655-1656 | `url_view(parsed.authority/host/host_wo_brackets)` | 0 (compiles unchanged, see §2) |
| C8 | crates/libtransmission/src/rpcimpl.rs:608, :1484-1497 | `parsed_view_in(base, p: *const [u8])` (offset arithmetic, no deref) for `sitename` and `isCurlURL` scheme | 0 (compiles unchanged) |
| C9 | crates/libtransmission/src/web.rs:747, :754, :765-766 | `let parsed = tr_urlParse(&options.url)`; `options` destructured (moves `url`) while `parsed` is live; `unsafe { &*parsed.host }` | 1 (:766) -- web.rs is NOT allowed (Q1) |
| C10 | crates/libtransmission/src/tests/web_utils_test.rs:379 | `parsed.query = sv!(..) as *const [u8]` (other reads use `*_bytes()`) | 0 |
| C11 | crates/libtransmission/src/tests/announce_list_test.rs:72-143 | `url_view(tracker.announce_parsed.host/authority)` (12 lines) | 0 (compiles unchanged) |
| C12 | crates/libtransmission/src/tests/p6_ue_regress.rs:18-20 | `unsafe { &*parsed.sitename }.to_vec()` | 1 (:20) |
| C13 | crates/libtransmission/src/tests/rs07b_sitename_golden.rs | pins rpcimpl `sitename` and isCurlURL outputs (no code change) | 0 |

### D. Not hit (checked)
`net.rs` (OutputIt only in `//|` lines; `to_compact*` already `&mut Vec<u8>`), `utils.rs` (only `//|` lines), `blocklist.rs` (no site),
`session.rs` (`//|` only), `tests/test_fixtures.rs` (no site), `crates/daemon/*` (no site), tools/ (no site).

Site count: 14 (A) + 5 (B, B6 excluded) + 13 (C) = **32 inventory sites**; production unsafe keywords removed: 23, tests: 1 (+1 in web.rs if Q1 is granted).

## 2. Replacement per site (output bytes)

New safe APIs (all in files of the list):
- `web_utils.rs`: `pub trait UrlSink { fn push_byte(&mut self, b: u8); fn push_bytes(&mut self, s: &[u8]); }` with impls for
  `Vec<u8>` (push / extend_from_slice) and `tr_strbuf<u8, N>` (`append` / `append__2`), both in web_utils.rs (no tr_strbuf.rs hunk).
  `pub fn tr_urlPercentEncode<O: UrlSink + ?Sized>(out: &mut O, input: &[u8], escape_reserved: bool)` and
  `pub fn tr_urlPercentEncode__2<O: UrlSink + ?Sized>(out: &mut O, digest: &tr_sha1_digest_t)`. Body line for line as now:
  `out = ch` -> `out.push_byte(ch)`; `fmt::format_to(out, "%{:02X}", ch)` -> `out.push_bytes(&bformat!("%{:02X}", ch))`.
  The plan's `&mut Vec<u8>` form is the `Vec<u8>` instance; the tr_strbuf instance avoids a temporary at the 7 tr_urlbuf callers.
- `shim/fmt.rs`: `pub trait FmtByte: Copy` for `u8`, `i8` (replaces `BytePtr`);
  `pub fn format_to_n<E: FmtByte>(buf: &mut [E], n: usize, args) -> FormatToNResult<*mut E>`: n clamped to `buf.len()`
  (as `clients::format_into`), copy through the slice, `out = buf.as_mut_ptr().wrapping_add(k)` (computed safely, never
  dereferenced by the shim; it keeps the {fmt} `result.out == buffer + k` assertions of the library test unmodified), `size` unchanged.
- `web_utils.rs`: `pub struct tr_url_parsed_t<'a> { pub scheme: &'a [u8], .. pub full: &'a [u8], pub port: u16 }` (derive Clone, Copy,
  Debug, Default; `Default` stays because `tr_announce_list__tracker_info` (announce_list.rs:103) derives Default while holding a
  `tr_url_parsed_t<'static>`; the derived default is all empty slices and port 0, as the current `Default`); `new() -> tr_url_parsed_t<'static>`; `tr_urlParse<'a>(url: &'a [u8]) -> Option<tr_url_parsed_t<'a>>` (same for
  `tr_urlParseTracker`); `view()` deleted; the `*_bytes()` accessors stay and return the field (`&'a [u8]`), so
  web_utils_test.rs reads stay unchanged. Stored copies are `tr_url_parsed_t<'static>` parsed from `tr_interned_string::sv_static()`
  (the quark table lives for the process; `sv_static()` returns the same slice as `sv()`, so the views point at the same bytes as today).

| id | replacement | output |
|---|---|---|
| A3 | `let num_vec: tr_variant__Vector = values.iter().map(\|&v\| tr_variant::new__2(v)).collect();` (drop `VariantOut`, resize, copy_n); DEV remote.650 corrected | identical variant (same ints, same order, same length) |
| A4 | `tr_urlPercentEncode__2(&mut scrape_url, metainfo.base.info_hash())` | identical bytes |
| A5/A6 | drop `out`; each `out = copy_to_strbuf(&x, out)` -> `url.append__2(&x)`; delete `copy_to_strbuf` | identical bytes (same appends, same order) |
| A7/A8 | delete both helpers; callers call `tr_urlPercentEncode(&mut encoded, ..)` / `tr_urlPercentEncode__2(&mut escaped_info_hash, ..)` (and `&mut *scrape_url` :1072) | identical |
| A9 | `fn makeUrl(base_url: &[u8], name: &[u8], out: &mut tr_urlbuf)`: `out.append__2(&base_url)`; `if ends_with "/" && !name.is_empty() { tr_urlPercentEncode(out, name, false) }`; caller `makeUrl(.., &mut url)`; DEV webseed.004 corrected | identical |
| A10 | `tr_urlPercentEncode(&mut buf, .., true)` x3 | identical magnet link |
| A11 | see new API above | identical (same predicate, same `%XX` uppercase) |
| A12 | `ret.extend(peers.iter().map(\|peer\| peer_stat_helpers::get_peer_stats(peer.get_unsized(), now, now_msec)));` DEV peer_mgr.603 text updated | identical stats, same order |
| A13 | `hash.copy_from_slice(unsafe { shim::slice_from_raw_parts(info_hash, hash.len()) });` (unsafe stays: FFI pointer) | identical |
| A14 | same as A13 for `info_hash` from `id` (test file; changed line listed) | identical |
| A1/A2 | after A3-A14: see Q2 (delete vs keep-safe); re-export line follows | n/a |
| B1 | new safe `format_to_n` above; `BytePtr` deleted (no user outside shim/fmt.rs + mod.rs) | identical text and truncation; NUL never written |
| B2 | fmt.rs own test, 2 changed lines: `format_to_n(buf.as_mut_ptr(), 4, ..)` -> `format_to_n(&mut buf[..], 4, ..)`, `format_to_n(cbuf.as_mut_ptr(), 8, ..)` -> `format_to_n(&mut cbuf[..], 8, ..)`. Reason: the API takes a slice. The `offset_from` and `*r2.out = 0` lines stay (out is derived from that same borrow, no use of `buf` in between: Stacked/Tree Borrows clean). | same assertions |
| B3 | fmt_libtests.rs: 6 call lines `unsafe { format_to_n(base, n, ..) }` -> `format_to_n(unsafe { std::slice::from_raw_parts_mut(base, 4) }, n, ..)` and the SAFETY line :981 reworded. Reason: the API takes a slice; the 4-byte view is re-derived from `base` each call so the `base.add(i).write`, `view()` and `base.wrapping_add(k) == result.out` lines stay unchanged (D-9510: library test kept, inputs and expected values untouched). No other line changes. | same {fmt} expectations |
| B4 | re-export `format_to_n, FmtByte, FormatToNResult` | n/a |
| B5 | `let r = shim::format_to_n(&mut buf[..], N, format_args!(..)); return &buf[..r.size.min(N)];` DEV remote.104 text updated | identical bytes (same strftime text, same cut at N) |
| C1/C2 | new struct and parser above; every `x as *const [u8]` in the parser becomes `x`; every `view(p.f)` becomes `p.f` | identical parse results |
| C3 | field `tr_url_parsed_t<'static>`; :456 parses `announce_interned.sv_static()`; `get_tier`/`can_add` take `&tr_url_parsed_t<'_>`; `url_view` becomes the safe identity `pub(crate) fn url_view(p: &[u8]) -> &[u8] { p }` so C7 and C11 compile unchanged (no unsafe left: a real removal, not a move) | identical; `Debug` text of tracker_info changes from pointers to bytes (R4) |
| C4 | field `tr_url_parsed_t<'static>`; the 4 `unsafe { &*x.f }` -> `x.f` | identical log and view text |
| C5 | `let host: &[u8] = parsed.host;` | identical |
| C6 | `parsed.as_ref().unwrap().scheme != sv!("magnet")` | identical |
| C7 | none (`&[u8]` arguments to the identity `url_view`) | identical |
| C8 | none required (`&'static [u8]` coerces to `*const [u8]`; `parsed_view_in` gives the same sub-slice). Optional cleanup in the LAST stage: `tracker.announce_parsed.sitename` and `p.scheme` directly, `parsed_view_in` deleted, DEV rpcimpl.503 updated; rs07b goldens must pass unmodified | identical |
| C9 | web.rs (needs a ruling, Q1): compute the owned host before the destructure: `let host = tr_urlParse(&options.url).map(\|p\| p.host.to_vec());` ... `let Some(host) = host else { .. }`; delete :765-766 | identical (same host bytes; parse moves 0 lines relative to the lock) |
| C10 | 1 changed test line: `parsed.query = sv!("a=1&b=two&c=si&d_has_no_val&e=&f&g=gee");` Reason: the field is a borrowed slice now (C++ line `parsed.query = "..."sv;` is matched more closely) | same expectations |
| C12 | 2 changed test lines: SAFETY comment deleted, `unsafe { &*parsed.sitename }.to_vec()` -> `parsed.sitename.to_vec()`. Reason: field is a borrowed slice | same expectations |

## 3. Unsafe delta (`scripts/count-unsafe.sh`, shim/ not counted; only real removals, D-685)

| file | before | after | removed sites |
|---|---|---|---|
| crates/libtransmission/src/web_utils.rs | 4 | 0 | :78 view, :134, :184, :187 |
| crates/libtransmission/src/announcer_http.rs | 9 | 6 | :1393, :1399, :1405 (helpers deleted, callers safe) |
| crates/libtransmission/src/magnet_metainfo.rs | 4 | 0 | :450, :461, :472, :541 |
| crates/libtransmission/src/webseed.rs | 13 | 11 | :400, :620 |
| crates/libtransmission/src/announcer.rs | 68 | 64 | :1533, :2996, :3743, :3745 |
| crates/libtransmission/src/announce_list.rs | 1 | 0 | :946 (url_view now identity, no unsafe) |
| crates/utils/src/remote.rs | 5 | 1 | :662, :669, :1013, :1015 |
| crates/utils/src/show.rs | 4 | 3 | :665 |
| crates/libtransmission/src/tests/p6_ue_regress.rs | 3 | 2 | :20 |
| peer_mgr.rs, tr_dht.rs, tests/dht_test.rs, rpcimpl.rs | 181/44/8/28 | same | 0 (A12 inside an outer block that stays; A13/A14 FFI reads stay) |
| **total** | 1804 | **1780** | **-24** (production -23, tests -1) |
| web.rs (only if Q1 granted) | 10 | 9 | :766 -> total 1779 |

Shim (not counted, for the record): iter.rs loses its unsafe trait method, the `*mut T` impl and the 3 unsafe fns; fmt.rs loses
`unsafe fn format_to_n` and its `copy_nonoverlapping`/`add`; fmt_libtests.rs keeps one `unsafe` per call (slice from `base`).
No site is moved into a macro or helper: every removed keyword is gone, not concentrated (A6-A8 helpers are deleted, not kept).

## 4. Stages (each one commit that builds and passes its module tests)

- **S0 goldens (base code, no production change).** New `#[cfg(test)] mod uns03_golden` blocks inside web_utils.rs,
  announcer_http.rs, magnet_metainfo.rs (or tests/magnet_metainfo_test.rs additions), crates/utils/src/remote.rs; expected values
  captured on 18dc8d67 code and never edited afterwards (rs07b pattern). No tests/mod.rs line needed (avoids the B86-P1 line).
- **S1 format_to_n.** shim/fmt.rs (B1, B2), shim/mod.rs (B4), shim/fmt_libtests.rs (B3), crates/utils/src/remote.rs (B5).
  Starts after B86-P1 has committed its shim/fmt.rs strftime_checked lines (same file). Unsafe -2.
- **S2 percent-encode and output iterators outside A88 files.** web_utils.rs (A11 + UrlSink), announcer_http.rs (A5-A8),
  magnet_metainfo.rs (A10), webseed.rs (A9), crates/utils/src/show.rs (A4), crates/utils/src/remote.rs (A3).
  Temporary compatibility shim: shim/iter.rs and its re-export stay untouched (still used by peer_mgr.rs A12, tr_dht.rs A13,
  tests/dht_test.rs A14); it goes away (or becomes safe, Q2) in S4. Unsafe -13.
- **S3 `tr_url_parsed_t<'a>`.** web_utils.rs (C1, C2), announce_list.rs (C3), announcer.rs (C4), webseed.rs (C5),
  magnet_metainfo.rs (C6), tests/web_utils_test.rs (C10), tests/p6_ue_regress.rs (C12), and web.rs (C9).
  rpcimpl.rs and announcer_udp.rs compile unchanged (coercion / identity url_view). **Blocked on Q1**: without the 4-line web.rs
  hunk the crate does not build (borrow of `options.url` across the move of `options`). Needs no A88 file. Unsafe -9 (-10 with web.rs).
- **S4 LAST, only after A88 is on `port` (rebase first).** peer_mgr.rs (A12), tr_dht.rs (A13), tests/dht_test.rs (A14; A88 S5
  lists tr_dht.rs and tests/dht_test.rs, so they are treated as A88-held too), optional rpcimpl.rs cleanup (C8), then shim/iter.rs
  per Q2 and shim/mod.rs:37. blocklist.rs, session.rs, tests/test_fixtures.rs: no hunk needed (inventory D). Unsafe 0 counted.
- Records with each stage commit (paperwork worker): DEVIATIONS corrections web_utils.001, web_utils.100, webseed.001, webseed.004,
  announcer_http.106-114, remote.104, remote.650, peer_mgr.603, dht_test.003, rpcimpl.503 (if C8), announcer.100/.200/.250 text
  (raw deref gone); PLAN-units-unsafe.md UNS-03 and UNS-14 status lines; LEDGER rows of touched files if the line numbers move.

## 5. Full file list (for handover/wide-files.md)

In the schedule list: crates/libtransmission/src/shim/iter.rs, shim/fmt.rs, web_utils.rs, webseed.rs, announcer_http.rs,
crates/utils/src/show.rs, crates/utils/src/remote.rs, peer_mgr.rs (S4), rpcimpl.rs (S4, optional). In the list but no hunk:
net.rs, utils.rs, blocklist.rs.

**Outside the schedule list (flag):**
- crates/libtransmission/src/shim/mod.rs (S1 re-export line :35, S4 :37)
- crates/libtransmission/src/shim/fmt_libtests.rs (S1, 7 lines, B3; D-9510 file)
- crates/libtransmission/src/magnet_metainfo.rs (S2 A10, S3 C6)
- crates/libtransmission/src/announce_list.rs (S3 C3)
- crates/libtransmission/src/announcer.rs (S3 C4; A88 lists it as NOT, so free)
- crates/libtransmission/src/tests/web_utils_test.rs (S3, 1 line)
- crates/libtransmission/src/tests/p6_ue_regress.rs (S3, 2 lines)
- crates/libtransmission/src/tr_dht.rs (S4, A88 S5 file)
- crates/libtransmission/src/tests/dht_test.rs (S4, A88 S5 file)
- crates/libtransmission/src/web.rs (S3, 4 lines) -- **not allowed by the task; needs a ruling (Q1)**
- S0 golden additions go into files already listed above (no new test file, no tests/mod.rs line).
Not touched: clients.rs, log.rs, rpc_server.rs, announcer_udp.rs, tests/announce_list_test.rs, tests/rs07b_sitename_golden.rs,
session.rs, tests/test_fixtures.rs, crates/daemon/*.
`cargo check` re-check of this list is owed before the list is published (no cargo in this design task).

## 6. Tests per stage

Run through the worktree's `scripts/dev.sh` (Linux container), libtransmission lib tests filtered by module:
- S0: the new `uns03_golden` tests pass on base code (they are equality pins, so "failing before" does not apply; they are
  captured on base and must pass unmodified after S1-S4).
- S1: `shim::fmt` (incl. `fmt_libtests::lib_format_to_n` and `format_to_n_truncates_without_nul`, all 77 libtests),
  `cargo test -p utils` (remote.rs unit tests). New: `remote::uns03_golden::format_date_bytes` (N=64 and N=8 truncation, equal
  to the first N bytes of `fmt_strftime("%a %b %d %T %Y", t)` for 3 fixed `t`, TZ=UTC set inside the container run).
- S2: `tests::web_utils_test`, `web_utils::uns03_golden`, `announcer_http::rs07_golden`, `announcer_http::uns03_golden`,
  `tests::magnet_metainfo_test`, `tests::rw10_webseed_golden`, `cargo test -p utils` (incl. run_transmission_show). New goldens:
  (a) `tr_urlPercentEncode` over all 256 byte values, both `escape_reserved` values, into a `Vec<u8>` and into a `tr_urlbuf`
  (same bytes); (b) `tr_urlPercentEncode__2` of two fixed digests; (c) `announce_url_new` for a fixed request on a SessionTest
  session (encryption preferred and required; corrupt, event, trackerid set); (d) `scrape_url_new` multi-hash already in
  rs07_golden; (e) `magnet()` text of a metainfo with name, 2 trackers, 1 webseed containing reserved characters; (f) webseed
  `makeUrl` for base with and without trailing `/`, name with reserved characters; (g) `rpc_parse_list_str(b"1-3,5")` -> variant
  vector `[1,2,3,5]`, and the single and invalid cases.
- S3: `tests::web_utils_test`, `tests::announce_list_test`, `announce_list::rs07_golden`, `tests::announcer_test`,
  `tests::p6_ue_regress`, `tests::magnet_metainfo_test`, `tests::web_test`, `tests::rw10_webseed_golden`,
  `tests::rs07b_sitename_golden` (rpcimpl unchanged but reads the new field type). New: (h) every field of a stored
  `announce_parsed` lies inside `announce.sv_static()` (pointer range check) and equals a fresh `tr_urlParse` of the same URL;
  (i) `trackerView` host_and_port/sitename bytes and the announcer log name for a fixed tracker (byte-equal to captured values).
- S4: `tests::peer_mgr*` (peer stats), `tests::dht_test`, `tests::rs07b_sitename_golden` (if C8), `shim::iter` (if kept, Q2).
  Then the batch gates named by the plan: G0, GP, GL, GRPC (+ full ASan per D-690 at the cell gate).

## 7. Risks and open questions for the COORD

- **Q1 (blocker for S3):** web.rs:747-766 must change (4 lines) once `tr_urlParse` returns a borrowing type; the task forbids
  web.rs. Options: (a) named OWNER ruling to let UNS-03 S3 take this hunk (web.rs is held by no in-flight cell today; UNS-06b is
  open and unscheduled), (b) move S3 whole into UNS-06b (cell B89 or later) as an add, (c) S3 lands without the type change
  (no option keeps web.rs compiling with borrowed fields). Recommended: (a).
- **Q2:** "delete OutputIt/BackInserter/copy_n/copy/transform" vs "no test is removed": shim/iter.rs has 7 own tests (not C,
  not library tests). Options: (i) OWNER ruling to delete iter.rs with its tests (they test only the deleted shim API);
  (ii) keep iter.rs dead (shim, uncounted); (iii) keep a safe iter.rs: safe `put`, the `*mut T` impl replaced by a
  `SliceCursor<'a, T>` over `&mut [T]`, 5 tests unchanged (their `unsafe {}` wrappers compile, `unused_unsafe` is allowed in
  lib.rs), 2 raw-pointer tests changed (about 6 lines, each listed). Recommended: (iii) unless the OWNER rules (i).
- Q3: tr_dht.rs and tests/dht_test.rs are in A88 S5's list but not in the task's HARD ORDER list; this design treats them as
  A88-held (S4). Confirm.
- Q4: format_to_n `n > buf.len()`: design clamps (as `clients::format_into`); the alternative is a panic. No caller passes more.
- Q5: clients::format_into / announcer::format_into_nul duplicate the new safe shim `format_to_n`; folding them in is
  optional cleanup with no unsafe gain; left out of UNS-03 unless the COORD wants it (clients.rs then joins the list).
- R1: shim/fmt.rs is also edited by B86-P1 (strftime_checked lines): S1 rebases after P1; line hunks are disjoint.
- R2: `format_to_n` result `out` is a raw pointer computed with `wrapping_add` and never dereferenced by the shim; only the two
  shim tests dereference / compare it. If the COORD prefers an offset (`usize`), fmt_libtests.rs changes 4 more assertion lines.
- R3: `tr_url_parsed_t<'static>` stored in tracker_info / tr_tracker relies on `sv_static()` (quark table never freed). A tracker
  built from a non-interned buffer would not compile, which is the intended guard.
- R4: `#[derive(Debug)]` output of tracker_info / tr_tracker changes (pointer addresses -> bytes). No log or golden prints it
  (grep of `{:?}` near tracker/parsed/announce: only torrent_metainfo_test.rs:587, which prints a Vec<String>); noted for GL.
- R5: the struct becomes `Send + Sync` (was `!Send` through raw pointers); no `unsafe impl Send` exists for it or its holders, so
  nothing becomes redundant; no new cross-thread use is introduced.
- R6: announce_list.rs, announcer.rs, magnet_metainfo.rs, shim/mod.rs, shim/fmt_libtests.rs, two test files are outside the
  schedule list (see §5); publish them in inflight-B.txt before S2/S3.

## 8. r2: rulings and review fixes (COORD 90)

- Q1 (OWNER): option (a). S3 may change web.rs lines 747-766 only; no other web.rs line.
- Q2: option (iii). shim/iter.rs stays as a safe module (S4, after A88; not in this run). With `put` safe, the
  `impl<T: Copy> OutputIt<T> for *mut T` (iter.rs:23-34) goes. Replacement: `pub struct SliceCursor<'a, T> { buf: &'a mut [T], pos: usize }`
  with `pub fn new(buf: &'a mut [T]) -> Self`, `pub fn pos(&self) -> usize`, and `impl<T: Copy> OutputIt<T> for SliceCursor<'_, T>`
  (`put` writes `buf[pos]` and advances; panics past the end, as a bounds check instead of UB), re-exported at shim/mod.rs:37
  next to `BackInserter`. Changed test lines (each with its reason, all because the raw-pointer iterator no longer exists):
  - `copy_into_raw_pointer_advances` :124-127: `let base = buf.as_mut_ptr();` -> (deleted line, replaced by
    `let end = copy(&[1, 2, 3], SliceCursor::new(&mut buf)).pos();` at :125); :127 `assert_eq!(unsafe { end.offset_from(base) }, 3);`
    -> `assert_eq!(end, 3);`. Reason: the output iterator is a bounds-checked slice cursor; the advance is its position.
  - `copy_n_into_raw_pointer_writes_prefix` :133-136: same change (`copy_n(&[7, 8, 9], 2, SliceCursor::new(&mut buf)).pos()`,
    `assert_eq!(end, 2);`). Reason: as above.
  - The other 5 tests (`copy_n_appends_prefix_to_vec`, `copy_n_past_end_of_src_panics`, `copy_appends_all_to_vec`,
    `transform_maps_into_vec`, `copy_into_tr_strbuf_grows_past_inline_capacity`) do not change: their `unsafe { }` wrappers
    become `unused_unsafe`, which lib.rs:14 allows. No test is removed.
- Q3: tr_dht.rs, tests/dht_test.rs, peer_mgr.rs, rpcimpl.rs, blocklist.rs, session.rs, tests/test_fixtures.rs are held by
  track A: not touched in S0..S3. S4 (A12, A13, A14, C8, iter.rs per Q2, shim/mod.rs:37) runs later, after A88.
  Consequence for S2: shim/iter.rs and its re-export stay unchanged in S0..S3 (A12-A14 still use the raw-pointer impl).
- Q4: `format_to_n` keeps the {fmt} truncation semantics: writes at most `n` (clamped to `buf.len()`), returns the full
  formatted size; no panic.
- Q5: no merge of `clients::format_into` / `announcer::format_into_nul`; clients.rs stays out of the list.
- Review fix (2): `tr_url_parsed_t<'a>` keeps `Default` (see §2).
