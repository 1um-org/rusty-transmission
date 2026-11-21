# RW-21 adds review 1 (reviewer 85-R3, cell B83): commit f881fda5 on B83-R (parent ac9fc4cf)

Verdict: ACCEPT (no required fixes; 3 optional notes)

## 1. Correctness
- sitename: base = `tracker.announce.sv()`. The only writer of `announce_parsed` is announce_list.rs 454-470: `announce_interned = tr_interned_string::new__3(url)`, `parsed = tr_urlParseTracker(announce_interned.sv())`, then `tracker.announce = announce_interned; tracker.announce_parsed = parsed.clone()`. So both fields are set together from the same buffer. `.announce` has no other writer (git grep), and announcer.rs 1102 only copies the whole info.
- Stable address: `tr_interned_string` is `Copy { quark_, sz_: &'static [u8] }` (interned_string.rs 355); `sv()` is `sz_` minus the NUL, so it points into the static quark table. Copying the struct (the clone at 470, the `Copy` tracker_info) copies the pointer, not the bytes. The buffer never moves or frees.
- tr_urlParse (web_utils.rs 715-905) gives sitename = getSiteName(host). getSiteName (613-640) returns `host`, `host.get(top..)` (in both psl branches, including the lowercased-copy branch, which slices the original `host`) or `host[..dot]`. All are sub-slices of the stripped input. When there is no authority, the sitename keeps the default empty static slice. parsed_view_in then gives "", which is what the old code gave too.
- isCurlURL: base = `url`, which is the buffer that was parsed. Scheme = `tr_strv_sep__3(&mut url, b':')`, a sub-slice. One foreign case exists: for magnet URIs the scheme is the static literal "magnet" (web_utils 731). parsed_view_in then returns "" instead of "magnet". Neither value is in Schemes, so the result is false either way and the wire is unchanged. The golden's magnet row covers it ("torrent-duplicate" response, same before and after).
- Fallback: a foreign view can only give `b""`. If a view's address range lies inside base, the bytes are the same memory, so the result can only be the right bytes or "", never wrong bytes. For sitename, a foreign view is unreachable (shown above). If it happened, the wire would show `"sitename":""` instead of the name. That path is not tested directly (see note b).

## 2. Unsafe / UB
- parsed_view_in uses only `<*const [u8]>::len()` (safe, stable), pointer-to-usize casts, `checked_sub`/`checked_add` and `base.get(..)`. There is no deref, no `unsafe`, and no `from_raw_parts`. No UB. Provenance does not matter because nothing is dereferenced.
- Diff of crates/: only rpcimpl.rs (+13/-4), tests/mod.rs (+1), new test file. No `unsafe` was added anywhere.

## 3. Unsafe count
- `git grep -c unsafe rpcimpl.rs`: ac9fc4cf 34, f881fda5 32 (the 2 removed blocks plus their SAFETY comments). Counter files: ci-logs/unsafe-B83-R-after.txt vs unsafe-B83-R4-after.txt differ only on the rpcimpl line (30->28, SAFETY 32->30) and TOTAL (1752->1750). No other file changed, so this is removed, not moved (D-685): OK.

## 4. Golden test (tests/rs07b_sitename_golden.rs)
- Sitenames: example (www.example.com), multi-level a.b.co.uk -> "b", example.org, IPv4 192.168.1.5, IPv6 "[::1]", udp opentrackers, localhost, mixed-case host -> "Example" (psl lowercase branch). Checked through both the JSON-RPC 2.0 and the legacy torrent-get paths.
- Schemes: http/https/ftp/sftp give "" (fetch queued), which is distinct from the "unrecognized info" of the non-curl rows, so a false negative would show. Non-curl rows: udp, uppercase HTTP, gopher, magnet, local path. Invalid rows: "http:/x", "http://", "://x". OK.
- Run on unchanged code: ci-logs/gr-B83-R4-before.log shows `Rs07bSitenameTest_GoldenSitenameAndScheme ... ok`, 100 passed / 2 ignored, the same as after. The log does not record the commit it ran on, so "before" rests on the fixer note (head ac9fc4cf, RS07B_DUMP capture). That is acceptable, but see note c.

## 5. Rules
- No `//|` line is touched (the diff has no +/- line with `//|`). No test is removed or changed. The only existing-file test change is one `pub mod` line in tests/mod.rs. The deviation tags rpcimpl.507/503 are kept on the edited lines.

## Optional notes (not blocking)
a. The new doc comment says the view "is always empty or inside base". Magnet's static "magnet" scheme is a known exception. Suggest the comment say "(except the static "magnet" scheme, which no caller needs)".
b. The foreign/empty path of parsed_view_in has no direct unit test. A 3-case test (inside, empty, foreign slice -> "") would pin the fallback.
c. For the gate record: future before/after logs should print `git rev-parse HEAD` at the top.
- Out of scope for this unit but relevant to the cell gate: the fixer note reports the session-fixture ASan groups exit rc 1 (LEAK(harness)). Under D-690 the COORD must give this a home. It is not a pass.
