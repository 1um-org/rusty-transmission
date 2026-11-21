# RS-06b review 1 (reviewer 85-R2, cell B83, COORD 85)

Commit 655e13bd on B83-S (base 25902279). Files: api_compat.rs, rpc_server.rs, tests/rs06_server_api_compat.rs, tests/mod.rs. Read-only review; no tests re-run (fixer logs `ci-logs/gr-B83-S-before.log` 67 ok on base, `-after.log` 68 ok, cited).

**Verdict: FIX** (no wire change found; items F1-F5 below, all low; F1 and F2 are the ones that must change code).

## Checks

1. Wire behaviour. No change found.
   - api_compat `convert_keys` (api_compat.rs:1345): the `get_if` chain over `Vec<u8>`, `&'static [u8]`, `Vector`, `Map` matches the old visitor exactly (`alt!` in variant.rs:830 maps each type to one `Val` arm; the five scalar arms were no-ops). Order of `path` push/pop and recursion unchanged.
   - `find_api_key` / `find_string_pair` (api_compat.rs:961-968): `find` over the same table in the same order, same `src == current || src == legacy` test; every branch returns the same column as before (Tr5 -> current, legacy RPC and datafiles -> legacy).
   - `convert_encryption_in` (api_compat.rs:1610): same `find`/`end`/`entry_at_mut` as the four removed blocks; all four call sites (args, result, params, args) pass the same map.
   - `convert_files_wanted_response` (api_compat.rs:1479): early `return`s are safe because nothing follows any of the C++ `if` blocks; `Some(None)` (table without `wanted`) returns where C++ did nothing; empty first vector falls through to the Map test, which is false for a vector, as before; `get_if__2::<Map>().is_some()` equals `index() == MapIndex`. Both `[deviation: api_compat.004]` tags kept.
   - `total_size` (api_compat.rs:1085): the guard already requires `is_free_space_response`, so the old ternary always gave `TR_KEY_total_size`. Same value; UB-api_compat-001 tag kept and "translated-as: faithful behaviour" still true.
   - `Settings::new__2` calls `new`: the 14 defaults in `new` (rpc_server.rs:71-86) are byte-identical to the removed literal.
   - `settings_member_ptr!` (rpc_server.rs:213): same 14 struct names, members and types as the removed impls.
   - `tr_rpc_address_type` (rpc_server.rs:856): `repr(u8)`, INET=0 default, UNIX=1, names re-exported; no `.0`/tuple use or FFI user anywhere in `crates/`. `Style` likewise (no user outside api_compat).
   - `HttpStatus` (rpc_server.rs:1548): every send site maps to the same number (200 204 301 404 405 409 421 503, 401/403 via `HttpError*`); `send_simple_response` computes the phrase and body from `code()` as before; headers (`Allow`, `WWW-Authenticate`, `Location`, session-id, rpc-version) untouched; `req.reply(HTTP_OK|HTTP_NOCONTENT, ..)` unchanged.
   - `log_rejected` (rpc_server.rs:1749): same five message literals, same `__!`, same `fmt_runtime` args, same level (Warn), still evaluated only when the level is active. One difference, see F2.
2. libevent / line format. No `evhttp_*`/`evbuffer_*`/`req.*` call changed. `git diff 25902279 655e13bd -- crates | grep '^[-+] *//[|@]'` is empty. The `convert_key` loop collapse puts `if let` under the `//| return` line, between unchanged `//|` lines: allowed by D-7102 ("may be collapsed").
3. Tests. No existing test line changed or removed (mod.rs +1 line only). Goldens: `rs06_every_quark_converts_as_before` sends every predefined quark (1..TR_N_KEYS, so both the current and the `_APICOMPAT` legacy spellings) through 7 shapes (settings, Tr4 request torrent-get and session-get, Tr4 torrents response, free-space response, jsonrpc request and response) to both Tr4 and Tr5, one FNV digest per shape and style: covers legacy->new and new->legacy, both `Style` variants, the Tr5 / legacy-RPC / datafile branches of `convert_key`, and the Vector and Map dispatch arms. The 55 fixed messages cover encryption at all four `convert_encryption_in` sites in both directions and every guard of `convert_files_wanted_response`. Gaps in F3.
4. Unsafe +2 in tests: not needed, see F1.
5. Skips: reasons valid; homes incomplete, see F4.

## Findings

F1 (low, required) rpc_server.rs:2930-2931 and :2943-2944: the two new `unsafe { CStr::from_ptr(tr_webGetResponseStr(..)) }` in tests are avoidable. Fix: add one private helper in rpc_server, e.g. `fn response_text(code: i32) -> &'static CStr` holding the single existing unsafe from `send_simple_response` (rpc_server.rs:1205-1206; production count unchanged, a move under D-685, not a removal), call it from `send_simple_response` and from both tests. Tests then add 0 unsafe (total stays 1753). Update the fixer note's unsafe paragraph.

F2 (low, required) rpc_server.rs:1749: `tr_logAddWarn!` expands `file!()`/`line!()` where it is written, so the log name fallback (`tr_logAddMessage_str`, log.rs:686-690, `"{file}:{line}"` when no name) of all five "Rejected request" warnings is now `rpc_server.rs:1750` instead of each call site's line. Text and level are equal, but the record no longer tells the five sites apart, and the brief asked for the same log output. Fix: make it a `macro_rules! log_rejected` (same body) so `line!()` stays at each call site; or, if the COORD accepts the change, record it (DEV rpc_server.151 text) instead.

F3 (low, recommended) tests/rs06_server_api_compat.rs: (a) all inputs are parsed from JSON, so every string is `Val::Str`; the new `get_if::<&'static [u8]>()` arm (api_compat.rs:1347) is never reached by a golden. Add one case built in code with `tr_variant::unmanaged_string(..)` under `sort_mode` (settings map) converted both ways. (b) `find_string_pair` is pinned for 5 of 10 sort rows and 4 of 8 filter rows; add the remaining rows to `FIXED` (cheap; new digest recorded after, stated as such in the note).

F4 (low, required paperwork) fixer note "Skipped" rows: `from_string -> Option`, mid-file `use` lines, and the `convert_jsonrpc` branch ladder give a reason (D-7102) but no home. Name one: for rpc_server the module's rewrite (RW-31d, or "declared rewrite of rpc_server.rs, none scheduled"); for api_compat say explicitly that no rewrite unit exists ("declared rewrite of api_compat.rs, none scheduled"). `is_inet_addr`/`set_url`: name DC-03 (PLAN-units-rustify-dc.md preface, PD-3), not "final dead-code unit"; note that `rs06_address_type_round_trip` now calls `is_inet_addr`, so DC-03 must list that test. The `&'static CStr` item for `tr_webGetResponseStr` belongs to web_utils.rs: name its home. Per D-691 the skips go into `docs/audit/batches/B83/RS-skipped.md` (item, module, reason), which does not exist yet.

F5 (low, paperwork) records: the commit carries no DECISIONS/LEDGER rows (rulebook: unit rows on the unit branch before G0), and DEV rpc_server.250 (DEVIATIONS.md:1259) still says "module-level i32 constants ... (200, 204, 301, 404, 405)"; it should describe the `HttpStatus` enum with `HTTP_OK`/`HTTP_NOCONTENT` kept as consts for the `req.reply` sites.

No other finding: no behaviour change on the wire, no libevent site touched, no `//|`/`//@` line touched, no test weakened, production unsafe unchanged (51 in rpc_server production per the note).
