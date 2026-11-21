# PLAN units, category 4 (rustification and simplification, RS) and the final dead-code unit (DC)

Part of `docs/audit/PLAN.md`. RS units implement the "Rustification" and "Simplification (DRY/YAGNI/KISS, complexity)" sections of the cited review file for modules NOT already rewritten (a rewrite unit absorbs its module's items). Rules for every RS unit:
- No behaviour change: G0 plus the module's differential checks; test assertions untouched (test DRY = extract helpers only).
- Modules still on the 1:1 mapping keep the `//|` order. A simplification that would reorder `//|` lines (e.g. merging one-method `impl` blocks) is either skipped or the module is declared rewritten under PLAN.md §4 (LEDGER/DECISIONS record).
- Complexity: split every function listed as a hot spot to ≤ ~10 branches where the review gives a split.
- Plain dead code with no caller anywhere (not TEST-ONLY) and not public API may be deleted in the RS unit of its area (YAGNI); public-API dead code goes to DC-03.

Line format: **Risk · Gate · Depends · Parallel · Model · Size**.

---

### RS-01 Lint hygiene (shim-core Simplification; utils-daemon Simplification)
- What: in `tools/gen-mods/gen_mods.py` (lib.rs is generated) drop `allow(unused_must_use)`, stale `allow(static_mut_refs)`, enable `unsafe_op_in_unsafe_fn`; narrow `crates/utils/src/lib.rs:3-24` and `crates/daemon/src/lib.rs:2-25` allows (`unused_unsafe`, `clippy::all`). Every `Result` the compiler now flags is either handled or, if dropping it hides an error, fixed as a new bug (GR/GD rules apply). `allow(dead_code)` is lifted in DC-01, not here.
- Medium (fallout size) · G0, GRPC, GS · category 3 done · n (touches every crate root) · sonnet · M

### RS-02 peer-mgr (review `peer-mgr.md` Rustification + Simplification)
- Typed enums (`tr_peer_event__Type`, pex flags table), `Ord` impls instead of `compare()->i32` functors and `bool→Ordering` adapters, `select_nth_unstable_by` for full-sort-then-truncate (keep DEV peer_mgr.300/350/351/401/403 semantics), DRY constructors/counters/pool erase, `for` loops, drop `#[repr(C)]`, hot spots `on_handshake_done`, `rechokeUploads`, `get_peer_stats`, `get_peer_candidates`, `candidate_list_upkeep`.
- Low-medium · GS, GRPC, wishlist tests · RW-15c · y · sonnet · M

### RS-03 peer-wire (review `peer-wire.md`)
- Real enums (`ReadState`, `tr_preferred_transport`, socket type), boxed closures for Rust-to-Rust callback triples, `read_uint* -> Option`, std min/saturating, `peer_mse` no `Copy/Debug` on key material, `&'static str` log names, bandwidth/peer_io/peer_msgs DRY helpers, hot spots `parse_ltep_handshake`, `read_handshake`, `read_piece_data`; document `update_interest` as intentional (do not delete the call).
- Low · GPe, GS · RW-13b, RW-12 · y · sonnet · M
- Status (A85, D-8930): partial: ReadState, poll_event, read_u* Option, bandwidth/peer_msgs/peer_mse helpers, socket Type enum done; rests: tr_preferred_transport -> RS-05; set_callbacks closures and read_handshake -> track C handshake unit; Filter Copy drop (bug08_regress.rs:57, :70 .clone()) -> RS-03 rest in DC; &'static str log names -> log.rs unit; process_peer_message split and remaining DRY -> proposed RS-03b.

### RS-04 torrent (review `torrent.md`)
- Enums for verify state, ctor mode, priority, idle/ratio limits, completeness; `Option` sentinels; `Result` out-params; slices; queue move helper with direction (S6); one log macro (S7); setters helper (S4); merge duplicate pairs (S5); `mem::take`; tests fixture helpers (S11). Hot spots `stats`, `start`, `activity`, `renameTorrentFileString`, `on_tracker_response`, `recheck_completeness`, `set_location_in_session_thread`, `set_download_dir`.
- Low-medium · GRPC, GS (u8-move/rename), torrent tests · RW-27 · y · sonnet · M

### RS-05 session (review `session.md`)
- `Field__MemberPtr` macro (session, alt_speeds, stats), non-`Option` subsystems after RW-19, `TrScript` enum + `[ScriptSlot; 3]`, `CString` shadows, closures instead of `(fn, void*)`, `tr_direction` match, `select_nth_unstable_by` queue, `retain`+`binary_search`, 20-byte digest copy, `make_subdir` helper, user agent from version macro, stats `Default`, session_test helpers. Hot spots `session_load_torrents`, `bandwidthGroupRead`, `on_queue_timer`.
- Low · GRPC, session_test, settings_test, GDC smoke · RW-19 · y · sonnet · M

### RS-06 rpc (review `rpc.md`)
- `#[repr(i16)] enum` error codes, `HttpStatus` enum, `matches!` on variants, iterators, `CString`/`&'static CStr`, RAII `EvBuffer` (pre-mio code only), api_compat `match` visitor and lookup helper (four loops), encryption fix-up once, rpc_test `exec_sync`/`assert_error`/RAII remove guard. Hot spots `convert_jsonrpc`, `convert_key`, `convert_files_wanted_response`.
- Low · GRPC byte-equal, rpc_test, api_compat_test · RW-22, RW-23 · y · sonnet · M
- Status (B83, D-9101, D-9110): done: rpcimpl.rs (`TrFormat` enum, `make_torrent_info*` take `&tr_torrent`, one `queue_move` and one `start_torrents`, `let ... else` guards, iterator loops, rpc_test `exec_sync` and RAII `RemoveTorrentGuard`; unsafe 31 -> 30), rpc_server.rs and api_compat.rs (`tr_rpc_address_type` and `Style` enums, `HttpStatus`, `find_api_key`/`find_string_pair`, `convert_encryption_in`, `settings_member_ptr!`, `log_rejected!`, guard-clause `convert_files_wanted_response`; unsafe 51 -> 51, 1 moved). Skipped, with homes: `Error::Code(i16)` enum, `is_none()`+`unwrap()` in `tr_rpc_request_exec_impl`, rpc_test `assert_error` and the two `index()` matches, `is_inet_addr`/`set_url` dead code: DC-03; evhttp/C-string items (`Option<&CStr>`, `peer_host`, `tr_webGetResponseStr` `&'static CStr`): RW-31d; `from_string -> Option`, mid-file `use`, `convert_jsonrpc` ladder (`//|` blocks, D-7102): declared rewrite of the module, none scheduled. List: docs/audit/batches/B83/RS-skipped.md. Goldens tests::rs06_rpcimpl_golden (41 cases) and tests::rs06_server_api_compat.

### RS-07 announcer (review `announcer.md`, non-rewritten parts: announcer_http, announce_list, announcer_common)
- `StopKey` newtype, `Option` returns, `-1` → `Option` mapped at RPC, `Ordering` comparators, `strip_suffix`, `FetchOptions` constructor, `Handler` direct impl, `remove_at`, URL validation prelude, `#[derive(Default)]`, drop `#[repr(C)]`, dead items (`StopsCompare::operator_call`, unused `primary_ip`, `row_`).
- Low · GS tracker-smoke(-utp), announcer_test, GRPC `trackerStats` · RW-20, RW-21 · y · sonnet · S
- Status (B65, D-7101): done. Dropped `repr(C)` and derived `Default`; `StopKey` newtype for `stops_`; dead `StopsCompare::operator_call` and `AnnounceHandler::row_` removed; announce_list `find` returns `Option`. Skipped: `-1` to `Option` (rpcimpl, track A). Unsafe unchanged; 10 rs07_golden tests.
- B83 (D-9130): `-1` -> Option done (tr_tracker_view counts Option<i32>, tr_announcerNextManualAnnounce Option<i64>, -1 only at RPC); golden tests::rs07b_trackerstats_golden

### RS-08 metainfo (review `metainfo.md`, non-rewritten modules)
- Drop `#[repr(C)]`, enums (`BasenameFormat`), `Option`/`Result`, `for` loops, descriptive names for `__2` overloads, `is_power_of_two`/`clamp`, one migrate/remove helper over `BasenameFormat`, magnet `parseHash`/`&dn=`/`&tr=`/`&ws=` helpers, verify `BTreeSet::retain`, `parseMagnet` and `verify_torrent` hot spots.
- Low · GP, GK, metainfo/magnet/verify tests · RW-07, RW-16 · y · sonnet · M
- Status (B65, D-7111): done. `repr(C)` drop, BasenameFormat enum, while/is_some cleanups; skipped Option/Result out-params, `__2` renames, parseMagnet/verify_torrent splits (rewrite or DC unit), verify `retain` (behaviour change, not done).

### RS-09 variant leftovers (review `variant.md`, items not in RW-03..06)
- `Map::sorted_entries()` shared by both writers, `insert_or_assign` single search, quark `+1` chain macro (optional), interned_string std traits, values tests helpers, `assert_ne!` restoring upstream's static_assert in `tests/variant_test.rs:240`, assert the `benc::parse` return in `tests/benc_test.rs:201` (strengthening only).
- Low · GP, GRPC, variant tests · RW-06 · y · haiku · S
- Status (B65, D-7110): done. Shared `Map::sorted_entries`, `assert_ne!` and `is_ok` test strengthening; skipped quark chain macro and interned_string traits (DC-03), values/variant test helpers (1:1 `//|` mirrors, not extracted).

### RS-10 disk-io (review `disk-io.md`)
- `Result` error layer beyond file_posix (file_capacity, open_files, lock_file, watchdir); `OwnedFd`/`Dir`/`Bufferevent` RAII handles; enums for path type, preallocation, lock status, watchdir action; `Option` sentinels; `#[must_use]` on lock_file; `checked_add` assert; `Watchdir__generic_rescan_interval_` const; one errno-to-`tr_error` helper; one "Couldn't {verb}" log helper; preallocate helpers as two `if`s; hot spots `tr_sys_path_copy`, `get__2`, `tr_sys_file_lock`, `processFile`.
- Medium (errno texts) · GK, GS u8-*, file tests · UNS-13a..c, RW-11 · y · sonnet · M
- Status (B65, D-7121): done. errno and log helpers, `#[must_use]`, `checked_add` assert, Default; skipped error-layer and handle refactors, I/O-loop helpers (rewrite unit), `setTimeoutDuration`/`retryDuration`/`new_move` (DC-03), rescan const (track C).

### RS-11 net-web leftovers (review `net-web.md`: web_utils, blocklist, mime_types, ip_cache)
- `tr_urlParse` split (scheme/authority/path), `split_once`, `find_map` parsers, `windows(2)`, `&'static str` mime table, one `warn_io`, `parse_addr` helper, `ensureLoaded` split, scheme list once, `psl_builtin_ctx`, test tables (net_test predicates, web_utils parts, ip_cache mediators, blocklist asserts) keeping every case.
- Low · GRPC (`sitename`), GK, net/web_utils/blocklist tests · RW-08, RW-09, RW-10 · y · sonnet · M
- Status (B65, D-7120): done. `warn_io!`, `repr(C)` drops, `?`/let-else cleanups; skipped tr_urlParse/ensureLoaded splits and `//|`-reordering items (D-7102), ip_cache merges, net_test predicate table (track C).

### RS-12 dht-udp leftovers (review `dht-udp.md`)
- Enums for state newtypes, counts struct returns, `Option<tr_socket_t>`, `BufRead::split` + `parse_port`, tr_lpd `sort_unstable_by_key`, `for` over families, plain `if` instead of the `if constexpr` glue, `create` returns `Box`, drop `#[repr(C)]`, DRY v4/v6 twins (`open_udp_socket(family)`), YAGNI constants, test fixture helpers. Hot spots `tr_udp_core::new`, `event_callback`, `get_nodes_from_bootstrap_file`, `parseAnnounceMsg`, `onCanRead`, `announceUpkeep`, `init_state`.
- Low · GS u7-dht/lpd/utp, GL dht, dht/lpd/timer tests · RW-31f · y · sonnet · M
- Adds (D-19027): ip_cache libc socket FFI and `from_sockaddr` (the UNS-14 rest) -> RS-12 (D-19027).

### RS-13 core-utils (review `core-utils.md`)
- `Option` sentinels, `tr_strv_sep` returns, `tr_compare_3way -> Ordering` (26 callers), `Result` file helpers, log level enum and macro, `error.rs` `Default`/naming, `digest(parts)` instead of variadic emulation, `Iterator` for salt shaker, drop `Copy` on RNG buffers, clients `fn` formatter/`partition_point`, bitfield ops traits and `set_span` single pass, `platform` `env_nonempty`, curl init in `call_once`, history `fold`. Hot spots `tr_file_move`, `tr_file_save`, `decodeShad0wClient`, `tr_logAddMessage`, `tr_getWebClientDir`.
- Low · GL, GPe, utils/crypto/clients/bitfield tests · UNS-15, UNS-25 · y · sonnet · M
- Status (B67, D-7300): done. tr_arc4 `for`/`swap`/`wrapping_add`, history `for`, error `Default` and plain splice, platform `env_nonempty` (Vec), utils range `extend`/`sort_unstable`/`log_read_error!`, `tr_compare_3way -> Ordering` (26 callers), dead stores, log `Fmt`, `Iterator` for salt shaker and urbg, `strint` slices, clients `fn` table and `for` loop, bitfield `div_ceil`/`count_ones`/`|=`/`&=` (COORD waiver for bitfield.rs), `#[repr(C)]` drops, test `while` to `for`. Skipped 32 rows: docs/audit/batches/B67/UT-skipped.md (held files, `//|` hot spots, public API, rewrite units).

### RS-14 shim and top-level (review `shim-core.md`)
- `#[cfg(test)]` on `shim::gtest` (not exported as API), one generic lock guard, wait helper, `parse_spec` with `Peekable`, internal `Result` for fast_float/slice/utf8, rapidjson `ParseError`, stack buffer, const `pow10` table, writer prefix dedup, `SV_NPOS → Option`, `tr_assert` one definition per macro, `transmission.rs` enum macro and `Default`s, `tr_getopt` cursor (daemon save/restore kept), drop `process::exit` in the library. Hot spots kept byte-exact but split into helpers (`parse_number`, `prettify`, `digit_gen`, `from_chars_f64`, `validate_next`, `tr_getopt`, `fmt_runtime`).
- Low-medium (byte-exact formatters) · GP, GRPC, GL, shim unit tests · UNS-16, RW-01 · y · sonnet · M
- Status (B67, D-7310): done. Two fix rounds: sealed `RawLock` and one `Guard`, `Condvar::park`, `PState`, rapidjson `ParseError` and splits, internal `Result` cores (fast_float, slice, utf8), `ParseFlags` enum, `fmt_runtime` helpers, gtest `__gt_*` delegation, `small.rs` `find_or_push`. Skipped 15 rows (DC-03, 1:1 `//|` modules, A08, UNS-03, RW-01; see RS-14-skipped.md). Unsafe 2045 -> 2045 (3 moved, 1 removed, 1 added). 22 b67_sh goldens before and after; review FIX then ACCEPT.

### RS-15 utils and daemon leftovers (review `utils-daemon.md`)
- `fn main() -> ExitCode` with the getopt wrapper, single C stdio helper (if any remains after UNS-16), `Duration` for lock patience, `wait_for_config_lock`, `let else`, `for … enumerate`, named constants instead of literal TR_* integers, `numarg` returns `Result`, `#[cfg(target_os = "linux")]` + `compile_error!` for daemon_posix, dead `SPEED_K_STR`/`MEM_M_STR`, create/show helpers, `compareSecondField` once; strengthen `p6_u18_utils.rs:206-217`, `p6_ud_edit.rs:58`, `run_transmission_show.rs:52-63,145-148`, shared `tests/common` `run_edit`. Hot spots `showInfo`, create `tr_main`.
- Low · GL lib-remote, utils binary tests, GDC smoke · RW-24, RW-25, RW-26 · y · sonnet · M
- Adds (D-19027): tr_getopt.rs:104 (the UNS-16 rest) -> RS-15 (D-19027).
- Status (B92, D-9501, D-9511): utils part done (note `docs/audit/batches/B92/RS-15-utils-note.md`, utils tests 97 passed). Daemon part: C87.
- Status (C87, daemon part): done in crates/daemon: `fn main() -> ExitCode` (bin shim and `daemon::main`), `Duration` lock patience and retry with `DaemonRt::wait_for_config_lock`, named `OPT_*` constants for the option codes (Options table, TOGGLES, STRING_OPTS, apply_option, parse_args), `#[cfg(target_os = "linux")]` on daemon_posix with a `compile_error!` elsewhere. Skipped with homes: `let else`/`for enumerate` (no remaining site in the daemon: RW-25 already used them), `numarg`, create/show/edit/remote helpers, `compareSecondField`, p6_*/run_transmission_show test strengthening, `tests/common run_edit` (utils part, later cell), tr_getopt.rs:104 (later cell), single C stdio helper (utils; daemon already uses `bprint!`), dead `SPEED_K_STR`/`MEM_M_STR` (utils). Note: docs/audit/batches/C87/RS-15-daemon-fixer-note.md

### RS-16 tools, scripts, Docker (review `tools-sys-infra.md` Rustification + Simplification)
- `scripts/lib.sh` (`bounded`, run-detached/wait-healthy/logs/die, difftest arg setup), compose YAML anchors and the duplicate `/cfg/<daemon>` mount, `cap_add` least privilege, fold `daemon-entry.u8.sh`, small script fixes listed (`difftest-parsers.sh` `bs()`/`$work`, `disk-compat.sh` helper and dead `cleanup()`, `soak.sh` dead lines, `swarm.sh` duplicates, `asan.sh $tgt`, shared crate walk, `rpc-diff.sh` `docker create` fn, `real-torrent.sh` start helper), sys build scripts derive defines once and drop dead allowlist entries, `tools/difftest/src/common.rs` (esc, hex, panic capture, STATUS ERR, DH setup), line-check `run` split. Do NOT edit `scripts/real-torrent.sh` behaviour (user acceptance test); refactors there must keep CLI and output identical.
- Low · every touched script run once on HEAD with the same result; GP, GL, GPe (record streams identical); G0 · BUG-53, UNS-20 · y · sonnet · M
- Status (B67, D-7320): done. `scripts/lib.sh`, `start_healthy`, `edit_json`, compose anchors, u8 entry folded into `daemon-entry.sh`, difftest `common.rs`, `do_bitfield` op table, `ScaffoldError`, `get_nodes`/`ping_node` safe. Skipped 18 rows (docs/audit/batches/B67/RS-16-skipped.md: `cap_add`, Dockerfiles, docker/soak, EV_* allowlist, soak and real-torrent scripts). Unsafe: libtransmission 2045 -> 2042.

### RS-17 Remaining test DRY (all `tests/` files not covered by RS-02..RS-15)
- Shared fixture helpers and tables for repeated setup in getopt_test, strbuf_test, phase4_regress, p6_u16_regress, timer/dht/lpd tests, announcer tests, net_test; keep every TEST_F name, input and assertion; `//|` lines kept where line-check applies.
- Low · G0 (test count and names identical; per-test pass list diff empty) · RS-02..RS-15 · y · haiku · M

---
- Adds (D-19027): blocklist_test raw `session_` (the UNS-14 rest) -> RS-17 (D-19027).

## Portability (D-5080; 32-bit is not a built target; PORT.md)

### PORT-01 64-bit-only type assumptions: C `long`, `off_t`, `time_t`, `statvfs`, size accumulators
- What: correct on the built targets (linux/arm64, linux/amd64), wrong on a 32-bit target: curl `setopt` varargs passed as i64 (curl reads C `long`), `posix_fallocate` truncation above 2 GiB, `statvfs` EOVERFLOW on large volumes, torrent file sizes and per-mime sums above 4 GiB, `time_t` narrowing in `fmt_strftime` (2038). Fixes are neutral on 64-bit.
- Where: `web.rs:1537-1743` (15 setopt lines; consts at :1276, :1280) and `crates/utils/src/remote.rs:4498,4502,4507,4511,4554,4560,4671`, `get_timeout_secs` (:4614): `c_long`; `file_posix.rs:219`: `posix_fallocate64` / `off64_t`; `file_capacity.rs:416-426`: `statvfs64`; `torrent_files.rs:677,685`: u64 map values; `makemeta.rs:494,653`: u64 file size; `blocklist.rs:1023,1091`: `usize::try_from`; `shim/fmt.rs:291,310`: `time_t::try_from`, None on failure.
- Deps: the curl lines are absorbed by RW-09 (web.rs) and RW-24 (remote.rs), which move to the curl crate; do not edit them before. Other lines wait for their hot-file owners: file_posix.rs and file_capacity.rs now; torrent_files.rs after BUG-55c; blocklist.rs after UNS-14; shim/fmt.rs after BUG-50b rest and UNS-03.
- Gates: G0; `cargo check --workspace --target <32-bit>` once PORT-32 exists; new tests runnable on 64-bit: torrent_files mime sizes summing above 2^32; makemeta with a 5 GiB file size through `TorrentFile::new`; `fmt_strftime_checked` returns None for an out-of-range value; blocklist size guard. Unchanged results of makemeta_test, file_capacity, torrent_files and blocklist tests.
- Low · as above · see Deps · n · sonnet · S (non-curl rows, about 40 lines; the curl rows are in RW-09 and RW-24)
- Status (A52, D-5802): free rows done: file_posix.rs (posix_fallocate64, off64_t), file_capacity.rs (statvfs64), torrent_files.rs (u64 mime sums), makemeta.rs (TorrentFile::new takes u64); unsafe unchanged; new tests port01_primary_mime_type_sums_above_4gib and port01_builder_keeps_5gib_file_size. 32-bit check waived (D-672). Open: web.rs and crates/utils/src/remote.rs curl setopt rows (RW-09, RW-24: do not edit before), blocklist.rs:1023,1091 (after UNS-14), shim/fmt.rs:291,310 (after BUG-50b rest and UNS-03).
- Status (B60, D-6601): web.rs curl rows done (typed setters); open: remote.rs (RW-24), blocklist.rs, shim/fmt.rs.
- Status (B64, D-7010): the remote.rs curl rows are done in RW-24 (typed setters; URL, USERAGENT, USERPWD and NETRC_FILE through a byte-exact `set_bytes_opt`; CURLOPT_TIMEOUT_MS from a `Duration`, `get_timeout_secs` returns u64); open: blocklist.rs, shim/fmt.rs.
- Status (B86, D-9610): shim/fmt.rs row done (`strftime_checked` uses `time_t::try_from`, None on failure; tests port01b_strftime_out_of_range_is_none, port01b_strftime_in_range_unchanged); open: blocklist.rs.

### PORT-32 32-bit check lane (was PORT-02; closed D-672; relabelled D-7600 because D-695 reuses the ID)
- Status: closed (D-672).
- What: a 32-bit target in the dev image (for example `i686-unknown-linux-gnu` with multilib gcc, or an armv7 cross toolchain) with the sysroot that bindgen and the vendored C libraries need, and one check wrapper under `scripts/`. Production image and docker-ci platforms unchanged. Fallback if the sysroot is too costly: `cargo check` of the pure-Rust library parts for the 32-bit target (not tried).
- Why: no gate catches a 32-bit regression while no 32-bit target is installed (the dev image has only aarch64, ci-logs/port-A44-PORT-check.log); PORT-01 cannot meet its own gate without it.
- Gates: `cargo check --workspace --target <32-bit>` passes at base after PORT-01.
- Low · the check above · PORT-01 · y · sonnet · M (sysroot setup). If the OWNER does not want 32-bit: close the portability row as "audited, 6 latent sites, not a supported target" (D-5080); the PORT-01 non-curl rows are still cheap hygiene.

### PORT-02 Third-party C ports to the 1:1 form (user, D-695, D-697)
- What: the third-party C we ported ourselves gets the original C line above every ported Rust line (`//|` form) and the library's own tests ported to Rust where they exist; existing oracle tests kept; no test removed; every changed line of an existing test is listed with its reason in the unit record (D-697). Scout: `docs/audit/batches/P02/scout.md`.
- Where, one sub-item per library (C paths under `upstream/third-party/`, Rust under `crates/libtransmission/src/`):
  - PORT-02a wildmat: `utils.rs:943-1015` (`wildmat_do_match`, port of `DoMatch`); C `wildmat/wildmat.c` (109 lines). Tests: the library ships none; keep `tests/uns22_wildmat_oracle.rs` (C oracle `tr-wildmat-sys`). S. Status (A78, D-8440): done on branch A78-P02a: `wildmat_do_match` moved unchanged to new `wildmat.h`/`wildmat.c` sections at the end of `utils.rs` with 121 `//|` lines, line-check ok, code lines identical (order-insensitive diff empty), no library tests exist, 42 tests same before/after; note `docs/audit/batches/P02/A78-P02a-note.md`.
  - PORT-02b libnatpmp: `port_forwarding_natpmp.rs:626-817` (`default_gateway`, `natpmp_response`, `natpmp_client`); C `libnatpmp/natpmp.c` (403), `natpmp.h`; `getgateway.c` stays unported (DEV port_forwarding_natpmp.010, `/proc/net/route`). Tests: none for the message code (`testgetgateway.c` covers the dropped gateway code, `natpmpc.c` is a manual CLI); keep `tests/port_forwarding_natpmp_test.rs`. M.
    - Status (A78, D-8445): PORT-02b done on branch A78-P02b: 625 `//|` lines (natpmp.h and natpmp.c as two line-check sections), production code unchanged (codediff log empty), 6 tests migrated from natpmpc.c's flows plus natpmp.c checks (all pass on the code as it is), existing tests untouched; note `docs/audit/batches/P02/A78-P02b-note.md`. Review FIX round 1 (D-8446): C lines directly above their Rust items (strnatpmperr, natpmp_response/natpmp_client, consts moved byte-identically); test reaches natpmp.c:322-326; all re-run green.
  - PORT-02c libevent/evutil helpers: `net.rs:2631-2878` (`inet_pton4/6`, `inet_pton6_scope`, `parse_sockaddr_port`, `inet_ntop`, with the `c_isspace`/`c_strtoul10`/`c_atoi`/`scan_dotted_quad` helpers); `sys_net.rs` and `timer_ev.rs` in their C61 layout (reuseable/nonblocking/closesocket, Bridge, FdWatch). C `libevent/evutil.c` (ntop 1896, pton_scope 1992, pton 2027, parse_sockaddr_port 2139, socketpair 202, nonblocking 318, reuseable 365, closesocket 454), `event.c`, `minheap-internal.h`, `evmap.c`, `epoll.c`. Tests to port: `test/regress_util.c` `ipv4_parse`, `ipv6_parse`, `ipv6_parse_scope`, `sockaddr_port_parse`, `sockaddr_port_format` as Rust data tables (helpers are private; tests go through `tr_address::from_string`/`display_name` or the helpers get `pub(crate)`); `sockaddr_predicates` does not match (not ported). Timer and fd-watch rows: the Bridge has no 1:1 mapping to event.c; `regress.c` timer cases (`test_simpleread`-style) need a real event_base and would be rewritten, not copied: record the one-line reason or ask the OWNER. Keep `rw08_*`, `rw31a_*`, `RW31_*`. Text helpers M, sockets S, timer/fd-watch L.
    - Status (C84, D-9004..D-9006): PORT-02c done: evutil.c as whole-file line-check sections in net.rs and sys_net.rs with 7 tests migrated from regress_util.c (D-9004); 19 libevent regress timer/fd cases passing on both builds, mapping table for the bridge part of timer_ev.rs (D-9005); finding test_many_events_one_at_a_time fixed in the bridge (D-9006); notes `docs/audit/batches/P02/C84-P02c-*.md`.
  - PORT-02d libpsl: `web_utils.rs:610-795` (`mod psl_port`, wrappers); C `libpsl/src/psl.c`, `lookup_string_in_fixed_set.c`, `psl-make-dafsa`. Tests to port: `libpsl/tests/test-is-public.c`, `test-is-public-builtin.c`, `test-is-public-all.c`, `test-registrable-domain.c` (tables); `test-is-cookie-domain-acceptable.c` not (needs the cookie API, not ported). Keep `tests/uns24_psl_oracle.rs`. M.
    - Status (B81, D-8704): PORT-02d done on branch B81-P02d: `mod psl_port` and the wrappers moved whole and byte-identical into whole-file line-check sections for lookup_string_in_fixed_set.c and psl.c, 9 tests migrated and passing on unchanged code; note `docs/audit/batches/P02/B81-P02d-note.md`.
  - PORT-02e crc32c: `crypto_utils.rs:1019-1058` (table, `tr_crc32c`, `tr_crc32c_slice`); C `madler-crcany/crc32iscsi.c`. Tests: none shipped; keep `tests/p6_u16_regress.rs`. The table/fold is a different algorithm from the C file: the sub-item records which C lines map and which do not. S.
    - Status (B81, D-8701): PORT-02e done on branch B81-P02e: crc32iscsi.h and .c as whole-file line-check sections, the CRC32C table and fold moved byte-identically, crc32c tests 8/8 before and after; note `docs/audit/batches/P02/B81-P02e-note.md`.
  - PORT-02f rapidjson: `shim/rapidjson.rs` (2345 lines, no `//|` today); C `rapidjson/include/rapidjson/**`. Tests to port: `rapidjson/test/unittest/` `readertest.cpp`, `writertest.cpp`, `prettywritertest.cpp`, `dtoatest.cpp`, `strtodtest.cpp`, `encodedstreamtest.cpp`, `jsoncheckertest.cpp` (with `bin/jsonchecker` corpus); DOM, schema and pointer tests not (parts not ported). Keep the 17 `#[test]` in the shim and `tests/json_test.rs`. L.
    - Status (B81, D-8705, D-8706): PORT-02f done: the C lines part (16 whole-file line-check sections in shim/rapidjson.rs) and the tests part (67 of 132 gtest cases in 8 new tests/p02f_rapidjson_*.rs files) are accepted; notes `docs/audit/batches/P02/B81-P02f-clines-note.md` and `docs/audit/batches/P02/B81-P02f-tests-note.md`.
  - PORT-02g utf8 / utfcpp: `shim/utf8.rs` (196 lines: `sequence_length`, `validate_next`, `utf8_replace_invalid`); C `utfcpp/source/utf8/{checked,core,unchecked}.h`. Tests to port: the `replace_invalid` and `validate_next` cases of `utfcpp/tests/apitests.cpp`. Keep the 3 shim tests and `tests/utils_test.rs`. S.
    - Status (B81, D-8702): PORT-02g done on branch B81-P02g: core.h and unchecked.h as whole-file line-check sections in shim/utf8.rs, UtfError and REPLACEMENT_MARKER moved byte-identically, 8 migrated tests in tests/p02g_utf8_regress.rs; note `docs/audit/batches/P02/B81-P02g-note.md`.
  - PORT-02h own-design shims (D-698, D-19038): own-design shims keep their design (not 1:1 ports, not crate swaps by default). Files: `shim/fast_float.rs` (value from `str::parse::<f64>`, grammar only), `shim/wide.rs` (wide-integer, own limb representation), `shim/fmt.rs`, `shim/small.rs`, `shim/random.rs` (std `<random>`). Library tests: `upstream/third-party/fast_float/tests`, `wide-integer/test`, `fmt/test`, `small/test`; random: C++ standard [rand.predef] values and the libstdc++ or libc++ testsuite. Rule: for each shim, the library's own tests for the API we use are migrated to Rust and pass on the shim unmodified; or the shim is swapped for an existing Rust crate that does the whole job. A migrated test that fails is a shim bug (BUG number from the COORD); the test is never changed to pass. Tests added are never removed; changed lines of existing tests are listed with reason. Tests live in new files `shim/<name>_libtests.rs`, included from the shim. Notes: `docs/audit/batches/P02/B92-P02h-<name>-note.md`. Gates: G0, full asan, PORT-02 acceptance. Cell B92 (COORD 89), M. See the scout section "Own design, not a 1:1 port".
    - Status (B92, D-9510): done; fast_float 26 tests, wide-integer 20, small 37, random 11 (libstdc++ gcc-14 testsuite, D-9502), fmt 77 (migration plus BUG-87); notes `docs/audit/batches/P02/B92-P02h-*.md`; no crate swap.
- Deps: starts after B65, B67 and C61 land on `port` (they hold these files); PORT-02c follows C61's final file layout (`sys_net.rs`, `timer_ev.rs`, `net_test.rs`). Not in scope: swaps onto existing crates (`mio`, `base64`, `flate2`, `openssl`, `curl`, `socket2`). The 1:1 rule binds every new direct port (RULEBOOK-OPS "Migrations and third-party C").
- Gates/acceptance, per sub-item: the C line above every ported Rust line; each test of the library ported, or a one-line reason why not; the existing oracle tests kept and passing, no test removed, each changed line of an existing test listed with its reason; G0 and full `scripts/asan.sh test` rc 0; GL where the code is on a compared path (libevent text helpers: GL `addr` mode; sockets, timers and fd-watch are not on GL, covered by GS, GPe, GA).
- Low · G0, asan, GL (`addr` for 02c) · B65, B67, C61 · y (sub-items touch different files; 02c waits for C61) · sonnet (02f and 02c timer rows: opus) · L in total (02f and 02c are the large ones)
- Status: done (B92, D-9510).

## Final unit: dead code (user clarification, binding)

Starts only when every BUG, UNS, RW and RS unit is done and green, including a full GDC NO_CACHE. Removal log: `docs/audit/dead-code-removal-log.md` with one row per item: item, file:line, evidence (compiler output / grep), production callers (must be 0), tests removed or adapted (name and file), commit.

### DC-01 Compiler evidence and candidate list
- What: lift `allow(dead_code)` (via `tools/gen-mods/gen_mods.py`) and, for each `pub` item, make it `pub(crate)` in a scratch worktree to get rustc `dead_code` output for the non-test build of every crate (`cargo build --workspace` without `cfg(test)`); combine with the reviewers' TEST-ONLY and no-caller lists (index in PLAN.md §8). An item qualifies when the non-test build of every binary and library crate has no use of it (FFI/`#[no_mangle]` exports count as uses; a `pub use` re-export does not, PD-3). Grep and generic/trait dispatch are double-checked by deleting the item in the scratch worktree and building.
- Low (read-only result: the log) · the log lists each candidate with evidence · all RS units · n · sonnet · M

### DC-02 Remove crate-internal TEST-ONLY and no-caller items
- What: delete the DC-01 items that are not re-exported public API, together with exactly the tests (or the assertions inside a test) that exercise only them; tests that also cover live code are kept and rewritten on the live API where the review says so (e.g. `tr_file_piece_map::new__2` tests move to `new(&tm)`, `config_dir_lock::is_held` asserts become `status() == Held`, watchdir knobs become constructor arguments).
- Low-medium · G0 (test count drops by exactly the logged tests), GP, GL, GPe, GRPC, GK, GS, GW · DC-01 · n · sonnet · M

### DC-03 Remove public-API (`transmission.rs` re-export) TEST-ONLY and no-caller items (PD-3)
- What: same as DC-02 for the libtransmission public API items with no production caller in this workspace (torrent.md, session.md, rpc.md, net-web.md, core-utils.md, variant.md lists), in one separate commit so the user can revert it as a unit.
- Low-medium · as DC-02 · DC-02 · n · sonnet · M

### DC-04 Sys crates: test-only bindings and oracle dev-dependencies
- What: retarget the 4 link smoke tests to bindings production uses (`libdeflate_crc32 → libdeflate_gzip_compress` only if `tr-libdeflate-sys` still exists, `psl_is_public_suffix → psl_registrable_domain`, `strupnperror → upnpDiscover`, `evbuffer_remove → evbuffer_get_length/drain`) and drop the allowlist entries; remove the oracle `-sys` dev-dependencies kept by pattern P3 (crcany, libb64, wildmat, libdeflate, libpsl, libnatpmp, openssl-sys bindings crate if unused) together with exactly their oracle tests, each logged.
- Low · G0, GDC · DC-03 · y · sonnet · S

### DC-05 Final verification
- What: full gate set on HEAD: G0, GP, GL, GPe, GRPC, GK, GS (15 + u7), GW, GA (smoke and test), Miri SB and TB (`MIRI_TREE=1`) compared with HK-10's baseline, `NO_CACHE=1 scripts/docker-ci.sh` both arches; Z2-style unsafe report (`docs/audit/unsafe-final.md`, per module, before/after, funnels flagged); then the OWNER asks the user to run `scripts/real-torrent.sh rusty-transmission/transmission:latest` (acceptance) and then the 72 h soak (user, after HK-13; `handover/owner-handover.md` section 4a).
- Low · all of the above · DC-04 · n · sonnet · M
