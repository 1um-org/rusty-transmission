# UNS-19 rest fixer note (B54-UNS19: edit.rs, show.rs, remote.rs)

## Changed
- edit.rs: `app_options<'a>` borrows from argv; `getopt`/`next_opt` use `tr_getopt` with `Option<&CStr>`; `optarg_sv` is `CStr::to_bytes` (no `cstr_to_sv`, no `'static` claim).
- show.rs: `app_opts<'a>` with `filename: &'a [u8]` (was `*const [u8]` with 4 derefs); `tr_getopt`; `val` of the scrape reply is turned into one `Option<&mut tr_variant>` shared by the two `FindInt` calls (2 unsafe -> 1).
- remote.rs: `process_args` uses `tr_getopt` and `Option<&CStr>` optarg; `optarg_sv` safe; `get_encoded_metainfo` takes `Option<&CStr>`; `-` sequential-download check uses `is_some()`.

## Unsafe (scripts/count-unsafe.sh, before -> after)
- edit.rs 2 -> 1; show.rs 12 -> 7; remote.rs 66 -> 64; total 3202 -> 3194. All removals are real removals (not moved behind an accessor), except show's `val` (concentrated 2 -> 1).

## Not done
- show scrape fetch stays on `tr_web__FetchOptions::new(.., null_mut(), ..)`: `with_closure` needs `Send`, `tr_web__FetchResponse` contains a raw `*mut c_void`, so the `mpsc::Sender<FetchResponse>` captured by the closure is not `Send` (compile error tried and reverted).
- remote `pick_args` / `enum Target` do not exist in this code; the other remote unsafe (curl FFI, `process_args(rpcurl: *const c_char)`, `*mut targs/sargs`) is RW-24 material.

## Tests
- New crates/utils/tests/uns19_rest.rs (5 tests): edit -a/-s/-r/-d change the torrent; edit unknown option / missing args exit 1; show prints Name/File/trackers and magnet; show errors exit 1 with the "Error parsing torrent file" message; remote -V, unreachable endpoint with -n, unknown option nonzero.
- ci-logs/gr-B54-UNS19-after.log: `cargo test --no-fail-fast -p utils` all ok (rc 0), build --workspace --all-targets rc 0, clippy -D warnings rc 0, fmt rc 0. The tests pass on both old and new code (behaviour-preserving refactor: no failing "before" exists).
- No `//|`/`//@` line edited (diff checked).
