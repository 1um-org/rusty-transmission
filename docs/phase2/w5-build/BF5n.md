# BF5n: build-fix, utils/remote.cc (sub-wave 5n)

Method: wired `remote` (lib.rs, Cargo.toml, bin shim), `cargo build -p utils` in rounds (container, D-064 lock, `timeout`), then `ci-inner.sh` (fmt, build, clippy -D warnings, workspace tests, line-check, count-unsafe), DEV locator repair, smoke. Lock released after each run.

## Changes
- crates/utils/src/lib.rs: `pub mod remote;` (rustfmt::skip, as create/edit/show). Compile fix (wiring).
- crates/utils/Cargo.toml: `tr-curl-sys` dependency (remote.rs uses it, as libtransmission does); `[[bin]] transmission-remote`.
- crates/utils/src/bin/transmission-remote.rs: thin shim (DEV remote.600, text as show.250); `pub fn main` added at the end of remote.rs (builds argv, calls `tr_main`; show.rs pattern).
- remote.rs `use` lines (each right after its `//|` include): std::collections::BTreeSet (<set>), `libtransmission::shim` (fmt/format.h; the `shim::*` glob was dropped: it clashed with locals `seconds/hours/minutes`), api_compat (module path), crypto_utils, file, quark, rpcimpl (T5n-3 item), variant. Translation errors, D-093(a), no DEV.
- remote.rs fixes (D-093(a), no DEV): `JsonRpc::Version` -> `Version` (namespace flattened in rpcimpl.rs, 2 sites); `CURLOPT_ENCODING` -> `CURLOPT_ACCEPT_ENCODING` (name in tr-curl-sys, as web.rs); `tr_variant::Map` type -> `tr_variant__Map`; `get_encoded_metainfo(optarg)` -> `optarg_sv`; `tr_sys_path_exists__2(filename)` (needs Sized) -> `tr_sys_path_exists(shim::strings::c_str(filename).as_ptr(), None)` (upstream takes `char const*`); `unmanaged_string__2(*key)` at 4 sites (iter of usize); `add_id_arg` explicit lifetime `'a`.
- 31 missing `// SAFETY:` notes added (write_func, parse_response_header, curl_easy_setopt/perform/slist sites, `(*cfg)` derefs; true reasons, D-070..D-072 form kept). No `//|`/`//@` line changed (checked against HEAD).
- DEVIATIONS.md: remote.001-022 and remote.059 category `fmt` -> `replaced-library` (only text change; 23 rows). Locator repair: every DEV remote.* row locator was a part-relative line (and rows 100-105, 1xxx-1614 pointed at crates/utils/parts/*.part); path/line updated in place to the `[deviation: id]` line in crates/utils/src/remote.rs (252 rows); no id changed, no row deleted. New row remote.600.
- fmt sites: all bformat!/bprint!/beprint! sites carry a tag (scripted check, 0 untagged).

## DEV ids
remote.600 (new). Existing rows remote.001-1614 kept. devcheck `. remote`: checked 253, bad 0.

## Failures
Round 1: unresolved tr_curl_sys, missing use lines (885 errors), shadowing glob, 4 type errors; all fixed above. CI round 1 failed line-check (my global replace had touched `//|` lines: restored from HEAD) and count-unsafe (31 MISSING: fixed). Final CI PASSED.

## Evidence
- ci-logs/ci-run-p2w5-BF5n.log: CI PASSED; ci-logs/cargo-test-p2w5-BF5n.log: workspace 741 passed / 0 failed / 14 ignored.
- ci-logs/pass-compare-p2w5-BF5n.log: identical to BF5m (558/558 + ctest 6/6).
- count-unsafe unsafe=4254 SAFETY=4236 MISSING 0; count-stubs 0 files, 0 items.
- Smoke ci-logs/smoke-p2w5-BF5n.log: Rust daemon `-f -g /tmp/cfg`; transmission-remote `-l`, `-si`, `-st`, `-a <Inner_Sanctum_movie_archive.torrent> --start-paused`, `-l` (lists id 1), `-t 1 -i`, `-t 1 -r`, `-l`: all exit 0, upstream-shaped output; daemon stopped.

## rs line map of remote.rs (upstream line -> rs line)
1 -> 4; 392 -> 702; 752 -> 1349; 986 -> 1789; 1352 -> 2478; 1653 -> 3078; 2033 -> 3788; 2365 -> 4421; 2575 -> 4838; 3551 -> 6713; 3650 (end) -> 6889; file end 6900 (pub fn main appended).
