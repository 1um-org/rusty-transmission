# UNS-03: changed lines of existing tests (D-697, B86 worker rules)

Every changed line of an existing test, with its reason. No test is removed. New tests (the `uns03_golden` modules of S0) are
additions; their expected values were captured on base 18dc8d67 and are not edited by S1..S3.

## S0 (goldens, base code)
No existing test line changed. Added: `web_utils::uns03_golden` (3), `announcer_http::uns03_golden` (1, SessionTest),
`magnet_metainfo::uns03_golden` (1), `webseed::uns03_golden` (1), `announce_list::uns03_golden` (1),
`announcer::uns03_golden` (1, SessionTest), `remote::uns03_golden` (2, utils). Test seams (cfg(test), outside the golden
modules, the only code that follows the output API): `web_utils::uns03_percent_encode`, `web_utils::uns03_percent_encode_digest`,
`webseed::uns03_make_url`.

## S1 (format_to_n over a slice)
- crates/libtransmission/src/shim/fmt.rs `format_to_n_truncates_without_nul` (shim own test) :1690
  `format_to_n(buf.as_mut_ptr(), 4, ..)` -> `format_to_n(&mut buf[..], 4, ..)` and :1697 `format_to_n(cbuf.as_mut_ptr(), 8, ..)`
  -> `format_to_n(&mut cbuf[..], 8, ..)`. Reason: the API takes a slice. Review fix r1: the `unsafe { }` wrappers around the two safe `format_to_n`
  calls and their two `// SAFETY:` comments (buf has 8 bytes / cbuf has 8 bytes) are removed (the calls are safe); the `offset_from` and
  `*r2.out = 0` lines and their SAFETY comments stay (`out` derives from that same borrow and nothing uses the buffer in between).
- crates/libtransmission/src/shim/fmt_libtests.rs `lib_format_to_n` (format-test.cc:2217-2250, D-9510): the SAFETY line :981
  reworded and the 6 call lines :982, :994, :1015, :1027, :1039, :1051 `unsafe { format_to_n(base, n, ..) }` ->
  `format_to_n(unsafe { std::slice::from_raw_parts_mut(base, 4) }, n, ..)`, which rustfmt splits into 5 lines each (new
  lines :982-986, :998-1002, :1023-1027, :1039-1043, :1055-1059, :1071-1075; argument values unchanged). Reason: the API takes a slice; the 4-byte view is
  re-derived from `base` per call so the `base.add(i).write`, `view()` and `base.wrapping_add(k) == result.out` lines and every
  {fmt} input and expected value stay unchanged.

## S2 (percent-encode and output iterators outside A88 files)
No existing test line changed. The cfg(test) seams follow the API: `web_utils::uns03_percent_encode*` call the safe
`tr_urlPercentEncode*` with `&mut Vec<u8>` / `&mut tr_urlbuf` (their 2 unsafe blocks are gone), `webseed::uns03_make_url`
passes `&mut url`. The golden modules are unchanged.

## S3 (tr_url_parsed_t<'a>)
- crates/libtransmission/src/tests/web_utils_test.rs `urlQueryEntries` :379
  `parsed.query = sv!("a=1&b=two&c=si&d_has_no_val&e=&f&g=gee") as *const [u8];` -> `parsed.query = sv!("a=1&b=two&c=si&d_has_no_val&e=&f&g=gee");`.
  Reason: the field is a borrowed slice now (closer to the C++ `parsed.query = "..."sv;`). Same expectations.
- crates/libtransmission/src/tests/p6_ue_regress.rs sitename helper :19-20: the SAFETY comment line is deleted and
  `unsafe { &*parsed.sitename }.to_vec()` -> `parsed.sitename.to_vec()`. Reason: the field is a borrowed slice. Same expectations.
- tests/announce_list_test.rs, tests/rs07b_sitename_golden.rs, announcer_udp.rs, rpcimpl.rs: no change (url_view is the
  identity over `&[u8]`; `&[u8]` coerces to the `*const [u8]` parameter of rpcimpl's parsed_view_in).

## S4 (after A88, rebased on bec3d33d; COORD ruling Q2 option iii)
- crates/libtransmission/src/shim/iter.rs `copy_into_raw_pointer_advances` (old :124-127, new :117-120): the line
  `let base = buf.as_mut_ptr();` is deleted; `let end = unsafe { copy(&[1, 2, 3], base) };` ->
  `let end = copy(&[1, 2, 3], SliceCursor::new(&mut buf)).pos();`; `assert_eq!(unsafe { end.offset_from(base) }, 3);` ->
  `assert_eq!(end, 3);`. Reason: the raw-pointer output iterator no longer exists; the output iterator is the bounds-checked
  `SliceCursor` and its advance is its position. Same buffer expectation `[1, 2, 3, 0]`, same advance 3.
- crates/libtransmission/src/shim/iter.rs `copy_n_into_raw_pointer_writes_prefix` (old :133-136, new :125-128): same change
  (`let base` deleted, `copy_n(&[7, 8, 9], 2, SliceCursor::new(&mut buf)).pos()`, `assert_eq!(end, 2);`). Reason: as above.
  Same buffer expectation `[7, 8, 0, 0]`, same advance 2.
- S4 review fix, crates/libtransmission/src/shim/iter.rs lines 97, 105, 111, 135, 142, 145 (tests `copy_n_appends_prefix_to_vec`,
  `copy_n_past_end_of_src_panics`, `copy_appends_all_to_vec`, `transform_maps_into_vec`,
  `copy_into_tr_strbuf_grows_past_inline_capacity` x2): `unsafe { f(..) };` -> `f(..);`. Reason: wrapper around a now-safe call
  removed. Test names, calls and assertions unchanged.
- crates/libtransmission/src/tests/dht_test.rs `DhtTest__MockDht::search` (mock helper, :402):
  `unsafe { shim::copy_n(shim::slice_from_raw_parts(id, info_hash.len()), info_hash.len(), info_hash.as_mut_ptr()) };` ->
  `let src = unsafe { shim::slice_from_raw_parts(id, info_hash.len()) };` + `info_hash.copy_from_slice(src);` (2 lines).
  Reason: the raw-pointer output iterator is gone; std::copy_n into the array is `copy_from_slice` (RULEBOOK), the length is
  read before the mutable borrow (dht_test.003). Same 20 bytes copied; the raw read of `id` keeps its unsafe.
- No test removed; no expected value changed. Goldens (`uns03_golden`, `rs07b_sitename_golden`) unchanged.
