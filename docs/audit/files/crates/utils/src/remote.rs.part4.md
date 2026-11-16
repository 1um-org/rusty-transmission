# crates/utils/src/remote.rs lines 4186-5721
lines: 1536 | unsafe: 37

## BUG?
- crates/utils/src/remote.rs:4540,4546 — TLS peer and host verification are turned off whenever `use_ssl` is set (SSL_VERIFYHOST and SSL_VERIFYPEER set to 0), tagged UB-remote-350 as an upstream bug and kept for parity.
- crates/utils/src/remote.rs:5003 — a missing TR_AUTH variable exits with status 0, so the error is reported as success (same as the upstream `exit(0)`).
- crates/utils/src/remote.rs:4726 — a 409 response recurses into `flush` with no retry cap, so a server that always answers 409 recurses until the stack overflows (upstream recurses the same way).
- crates/utils/src/remote.rs:4469,4472,4475,4478,4481,4485,4489,4494,4498,4504,4511,4520,4529,4562,4565,4644,4649,4652 — every `curl_easy_setopt` result is discarded with `let _ =`, so a rejected option is silently lost (mirrors the C++ `(void)` casts).
- crates/utils/src/remote.rs:4558 — `curl_slist_append` can return NULL, and that result is passed on unchecked to CURLOPT_HTTPHEADER and CURLOPT_PRIVATE, so the session-id header is dropped silently.

## UNSAFE
- crates/utils/src/remote.rs:4465,4469,4472,4475,4478,4481,4485,4489,4494,4498,4504,4511,4520,4529,4540,4546,4558,4562,4565,4581,4585,4592,4644,4649,4652,4669,4673,4686 — FFI-required — libcurl and libc calls, plus the function-pointer casts for the curl callbacks (4472, 4481).
- crates/utils/src/remote.rs:4462,4628,4633,4657,4705 — removable-with-refactor (read the flags through a plain `&RemoteConfig` or copied locals) — these reads happen while no transfer is running, so the raw pointer is not needed for them.
- crates/utils/src/remote.rs:4695,4726 — removable-with-refactor (reborrow the caller's `&mut RemoteConfig` after `curl_easy_perform` returns and drop the `cfg` raw copy) — the raw pointer is only needed while the transfer is live (D-070).
- crates/utils/src/remote.rs:4624 — removable-with-refactor (take the URL as `&[u8]` at the entry point instead of `*const c_char`) — the C-string conversion is only needed at the boundary.
- crates/utils/src/remote.rs:4903 — removable-with-refactor (wrap `tr_getopt` in a safe helper returning `Option<&[u8]>`) — the unbounded-lifetime `cstr_to_sv` is sound only because argv outlives the loop.

## RUSTIFY
- crates/utils/src/remote.rs:4204,4618 — `c_int` EXIT_SUCCESS/EXIT_FAILURE codes are OR-ed together with `status |=`; a `Result` or small enum would carry the error instead.
- crates/utils/src/remote.rs:4304-4319,4322-4442 — the ID switch is emulated as an i32 `__c` value, a labeled block and a 14-step `if __c <= n` ladder; a `match` on an ID enum, with the TORRENT_ADD fall-through written out, does the same job.
- crates/utils/src/remote.rs:4912,4972,5190,5334 — getopt codes are integer literals (`97 /* 'a' */`, `968`, `940`, `800`) instead of char or enum patterns.
- crates/utils/src/remote.rs:4324,4332,4340,4348,4356,4364,4372,4380,4388,4396,4404,4412,4421 — `result.unwrap()` is repeated 13 times after `result` was made `Some` at 4299; bind it once as a plain reference.
- crates/utils/src/remote.rs:4873,4877,4892 — argv is a raw `*const *const c_char` with a separate argc, `optarg` is an out-parameter of `tr_getopt`, and the usage CString is rebuilt on every loop pass at 4892; take a slice of byte slices and hoist the usage string.
- crates/utils/src/remote.rs:4581,4686 — `curl_easy_getinfo` out-parameters are written through raw casts at each call site; a typed helper returning `Option` would remove the boilerplate.

## DRY / YAGNI / KISS
- crates/utils/src/remote.rs:4508,4517,4526,4552 — four `{ let str = &cfg.x; if !str.is_empty() { ... } }` blocks with copied SAFETY comments; a plain `if !cfg.x.is_empty()` does the same.
- crates/utils/src/remote.rs:4485,4489,4494,4498,4540,4546 — six `let _ = unsafe { curl_easy_setopt(curl, OPT, v as i64) }` lines differ only in option and value; one `setopt_long` helper covers them.
- crates/utils/src/remote.rs:4628,4633,4657,4705 — four `unsafe { (*cfg).field }` reads, each with the same SAFETY comment; one copy of the flags covers them.
- crates/utils/src/remote.rs:4915,4923,5030 — three `if x.has_value() { flush(...) }` blocks; 4931-4947, 5040-5056 and 5156-5172 are three copies of the "add_id_arg into params, then flush tset" block. One helper each covers them.
- crates/utils/src/remote.rs:4765,4801,4837 — `ensure_sset`, `ensure_tset` and `ensure_tadd` are one function with a different method name, id and params capacity, and they repeat the same NLL workaround; a single `ensure_request(var, method, id, params_cap)` covers all three.
- crates/utils/src/remote.rs:5198,5216,5235,5254 — four `for key in XKeys { fields.push(unmanaged_string(*key)) }` loops; `fields.extend(...)` is the direct form.
- crates/utils/src/remote.rs:5189-5302 — the torrent-get arms each repeat "insert id, push fields, add_id_arg, break"; a table of (id, fields, arg mode) replaces them.
- crates/utils/src/remote.rs:5333,5351,5369,5401,5441,5507,5523,5547,5579,5595,5637 — the session-set arms are on/off pairs (e.g. 800/801, 'c'/'C', 'm'/'M') written out one arm each; a table or a bool parameter collapses roughly 200 lines.
- crates/utils/src/remote.rs:4226,4229,4240,4244,4294,4297 — each value is bound with `let mut` and then immediately re-bound by a `let Some(...)`/`let-else`; bind once with `let-else` and drop the intermediate names.

## COMPLEXITY
- crates/utils/src/remote.rs:4204 — process_response: about 40 branch points, including the 14-arm `__c <= n` ladder, 5 early returns and nesting depth 3.
- crates/utils/src/remote.rs:4618 — flush: about 12 branch points (status match with 4 arms, two else-branches, debug and json checks) at nesting depth 3, plus the recursive call.
- crates/utils/src/remote.rs:4460 — tr_curl_easy_init: about 8 branch points (five optional-config blocks, with nested use_ssl and session_id blocks).
- crates/utils/src/remote.rs:4873 — process_args: about 63 match arms (14 meta-command, 8 torrent-get, 41 session-set including defaults) plus nested if-let chains; it continues past line 5721 into the next chunk.

## REWRITE?
no — the port is a faithful line-by-line translation of the C++ switch and option handling; the fixes are local (an ID enum with a match, a curl option helper, a table for the session-set flags), so a full rewrite is not needed.
