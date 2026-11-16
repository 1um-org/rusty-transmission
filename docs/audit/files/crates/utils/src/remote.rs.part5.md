# crates/utils/src/remote.rs lines 5722-6930
lines: 1209 | unsafe: 18

## BUG?
- crates/utils/src/remote.rs:6839-6846 — bracketed IPv6 with a port (`[::1]:9091`) takes the multi-colon branch, so the port is never parsed and the host keeps `:9091`; mirrors upstream/utils/remote.cc:3607-3608.
- crates/utils/src/remote.rs:6688-6693 — an unknown option prints usage but leaves `status` unchanged, so the process can exit 0; mirrors upstream/utils/remote.cc:3520.
- crates/utils/src/remote.rs:6370-6373,6725-6726 — `tset` is flushed inside MODE_TORRENT_ACTION and again at the end of process_args with its id arg re-added and never cleared; mirrors upstream/utils/remote.cc:3353 and 3539, so a possible duplicate request.
- crates/utils/src/remote.rs:6191-6197 — raw pointers let the returned `&mut tr_variant__Map` have an unbounded lifetime; it is sound today only because nothing else touches tadd/tset/sset during the call.

## UNSAFE
- crates/utils/src/remote.rs:5755,5758,5766,5769,5784,5792,5807,5810,5818,5821,5836,5844,5862,5870 — removable-with-refactor (replace the raw `targs`/`sargs` pointers with a borrow chosen before the match, e.g. an `enum Target { Torrent(&mut Map), Session(&mut Map) }`) — the pointers are set in exactly one branch per iteration and dereferenced only in the same iteration, so no raw pointer is needed.
- crates/utils/src/remote.rs:6197 — removable-with-refactor (replace the raw-pointer immediately-invoked closure with a plain fn taking `&mut tadd, &mut tset, &mut sset` and a bool and returning `&mut tr_variant__Map`) — the three locals are distinct, so safe reborrows suffice.
- crates/utils/src/remote.rs:6781,6789,6860 — removable-with-refactor (pass argv as a `Vec<Vec<u8>>`/slice and replace the shift loop with `remove(1)`) — argv is built only by `main()` in this chunk, so the C-style pointer array serves no caller.

## RUSTIFY
- crates/utils/src/remote.rs:5726,5728,6191-6194 — raw `*mut`/`*const` pointers to the request maps and config stand in for ordinary borrows; use `Option<&mut tr_variant__Map>` or an enum.
- crates/utils/src/remote.rs:5749,5778,5801,5830,5853,6065,6073,6089 — getopt codes matched as bare integers with `/* 'd' */` comments (integer-as-enum); use `b'd'` literals or a typed `enum Opt`.
- crates/utils/src/remote.rs:5881,5935,5961,6003 — `status |= libc::EXIT_FAILURE` integer error accumulation; return `Result` or a bool from the option handlers.
- crates/utils/src/remote.rs:6748 — `parse_port_string(sv, port: &mut u16) -> bool` is an out-param; return `Option<u16>`.
- crates/utils/src/remote.rs:6777-6865 — `get_host_and_port_and_rpc_url` takes six out-params (`argc`, `host`, `port`, `rpcurl`, `config`); return a struct and let the caller drop argv[1].
- crates/utils/src/remote.rs:6853-6863 — manual argc decrement and index shift loop over argv; `argv.remove(1)` does this.
- crates/utils/src/remote.rs:6916-6919 — rpcurl is converted to a C string only to pass `*const c_char` into process_args; pass `&[u8]`.
- crates/utils/src/remote.rs:6924-6929 — `main()` builds CStrings and a null-terminated pointer vec, then calls `std::process::exit`; iterate `args_os()` and return `ExitCode`.

## DRY / YAGNI / KISS
- crates/utils/src/remote.rs:6408-6425,6449-6459,6468-6481,6490-6503,6511-6525,6533-6559,6600-6613,6621-6651,6666-6681 — each block hand-builds `{jsonrpc, method, params, id}`, wraps it in `top`, and calls `status |= flush(...)`; one `send_request(rpcurl, method, params, id, config) -> i32` helper removes about nine copies.
- crates/utils/src/remote.rs:6589-6612 — the set-location envelope duplicates 6534-6559 (move variant) apart from the `move` flag; share one helper.
- crates/utils/src/remote.rs:5749-5770,5779-5793,5802-5822,5831-5845,5857-5870 — five copies of the `if targs non-null {..} else {..}` pair with the same keys; one helper taking the key pair removes them.
- crates/utils/src/remote.rs:6059,6188-6215,6435-6436 — three copies of the "use tadd if set, else tset/sset" selection; one helper.
- crates/utils/src/remote.rs:6370-6373,6722-6726 — the `add_id_arg` plus `flush(tset)` block is written twice (see BUG? above); one helper.
- crates/utils/src/remote.rs:6792,6799 vs 6839 — two helpers for the same prefix check (`tr_strv_starts_with__2` and `tr_strv_starts_with`) are used in the same function.

## COMPLEXITY
- crates/utils/src/remote.rs:4873 process_args (tail in this chunk, closes at 6743) — 47 match arms and 9 mode branches in lines 5722-6743, nesting up to depth 6 (5854-5884).
- crates/utils/src/remote.rs:6777 get_host_and_port_and_rpc_url — about 8 branches, nested if/else to depth 4 (6812-6849).

## REWRITE?
yes — option dispatch is an integer-coded getopt switch with raw-pointer map aliasing and about a dozen hand-built request envelopes; a typed option enum plus one request helper would shrink this chunk to a fraction while keeping every option.
