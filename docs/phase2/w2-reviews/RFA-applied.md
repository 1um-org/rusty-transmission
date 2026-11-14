# RFA applied: review-fix pass for R01, R03, R06, R08, R09 and RULEBOOK 1.3 items

Scope: `clients.rs`, `torrent_files.rs`, `web_utils.rs`, `net.rs` (reassembled; parts already deleted). Line numbers are the current file. Upstream bugs and deviations: `UPSTREAM_BUGS.md` and `DEVIATIONS.md` (appended lines only).

## R01 (clients.rs)
- R01 F-01 clients.rs:509-859 (`id[k] as char` in buf_append) → applied: `B(&id[k..k+1])` (1.3 item 1); DEVIATIONS CORRECTION clients.001.
- R01 F-02 clients.rs:765 (`{:c}` in format_args) → applied: `B(&id[6..7])`; CORRECTION clients.005.
- R01 F-03 clients.rs (blizzard `id[3] + 1`, `id[3] <= b'3'`, `peer_id[1] as i32`) → not applied: the x86_64 signedness of C `char` is a platform choice; R4.1 (`char`→`u8`, always) is a rulebook decision, not a 1.3 item. Needs COORD decision (RP-2); no DEVIATIONS entry added.
- R01 F-04 clients.rs (Strings table placement) → not applied: reviewer misread. §1.1 exempts middle lines of a multi-line statement from tags, and §1.2.5 places the Rust after the statement's last `//|` line.
- R01 F-05 clients.rs (Clients table placement) → not applied: same reason as F-04 (§1.1, §1.2.5).
- R01 F-06 DEVIATIONS clients.001, clients.005 → applied: CORRECTION lines appended.
- R01 F-07 clients.rs:1220 (`struct Compare`) → applied: `#[derive(Clone, Copy, Debug)]` (R4.2.3).

## R03 (torrent_files.rs)
- R03 F1 torrent_files.rs:126 (`insert(0, sv)` as splice) → applied: `// [gap: stl std::string::insert(pos, sv); spliced in place]`.
- R03 F2 torrent_files.rs:667 (`-> &'static [u8]`) → applied: `-> &[u8]`.
- R03 F3 torrent_files.rs:1050 (`[in_upper_sv]` capture) → applied: `move` closure (R4.16).
- R03 F4 torrent_files.rs:1170 (`[os_specific]` capture) → applied: `move` closure (R4.16).
- R03 F5 DEVIATIONS torrent_files.005/006 → already present (checked; no change needed).
- R03 F6 torrent_files.rs locals `sv`, `slot`, `cand`, `up`, `top_files_visitor` → not applied: cosmetic; these are translator locals with no upstream name, so R2.1 is not breached.
- R03 item 2 torrent_files.rs:181 and :1177 (`std::transform` + `back_inserter`) → applied: `shim::transform(..., shim::back_inserter(..), ...)`; both `[gap: stl std::transform...]` tags removed.

## R06 (web_utils.rs)
- R06 F-1 web_utils.rs:127-129 (`BackInsertIter` narrowed to `&mut Vec<u8>`) → not applied: a generic `<O: shim::OutputIt<u8>>` would break the three `tr_urlPercentEncode(&mut tmp, …)` callers in magnet_metainfo.rs:458, 469, 480 (not in this fix set). The gap comment is corrected (it wrongly said std::string only) and the narrowing is recorded as DEVIATIONS web_utils.005. Blocked on the magnet_metainfo.rs owner (COORD).
- R06 F-2 UPSTREAM_BUGS UB-web_utils-001 → applied: CORRECTION line (translated-as panics for the out-of-bounds subcase).
- R06 F-3 web_utils.rs:525-527 (anonymous-namespace tag) → not applied: reviewer misread. §1.1 exempts the `namespace` head line of a construct whose Rust §1.2.2 places at the `{` line, so the tag after `//| {` is the correct one (RB-4).
- R06 F-4 web_utils.rs:628, 632 (SAFETY text on psl_builtin) → applied: text no longer claims the result is always valid.
- R06 F-5 web_utils.rs:669-671 (anchor/SAFETY order) → not applied: §3.2 and §7 each require the note directly above the code; the current order satisfies both; no rule orders them (RB-3).

## R08 (net.rs, header section)
- R08 #1 net.rs:338 (`to_compact_ipv4` unimplemented) → applied: real body via `shim::copy_n` over the s_addr bytes; fn is now `pub unsafe fn` with `OutputIt: shim::OutputIt<u8>` (R4.15, 1.3 item 2). Gap tag removed.
- R08 #2 net.rs:352 (`to_compact_ipv6` unimplemented) → applied: `shim::copy_n` over s6_addr.
- R08 #3 net.rs:983 (port bytes unimplemented) → applied: `shim::copy_n` over the network-order port bytes.
- R08 #4 net.rs:1169 (IPv6 hash unimplemented) → applied: hashes the 16 addr6 bytes with `DefaultHasher`; DEVIATIONS net.023 (replaced-library), gap tag kept.
- R08 #5 net.rs:1193 (no `Hash` for tr_socket_address) → applied: glue `impl std::hash::Hash` forwarding to `std__hash__tr_socket_address.operator_call` (1.3 item 3); the explicit-specialisation gap tag at the struct removed.
- R08 #6 net.rs:253, 868, 1222 (`this` tail placement in ctors) → not applied: cosmetic; R4.8.3 placement is unchanged and behaviour is identical.
- Item 4 (no `unimplemented!`/`todo!`/`panic!` placeholders in translated code): all four removed in these four files (grep: 0).

## R09 (net.rs, source section)
- R09 #1 net.rs:2564 (`is_valid_for_peers` missing `!`) → applied: `!self.port_.empty()`.
- R09 #2 net.rs:2596 (`from_sockaddr` raw pointer) → applied: `from: Option<&libc::sockaddr>` (R4.13 row 2). Callers updated: to_compact__3/__4 (now Option chain, unsafe fns), net.rs:2077, 2415 (`ifa_addr.as_ref()`), 2564.
- R09 #3 net.rs:2442 (`let ret` placed before its `//|` line) → applied: moved after `auto const ret` line (SAFETY note kept above it).
- R09 #4 net.rs (`std::max` in array length) → not applied: cosmetic; the value is identical and R4.15 has no const-context row.
- R09 #5 DEVIATIONS `<line>` fields → not applied: cosmetic; §8 makes `<line>` informational.

## RULEBOOK 1.3 items
- Item 1 (char through fmt → `shim::B(&[c])`): applied in clients.rs (49 `id[k] as char` sites and the `{:c}` site).
- Item 2 (output iterators): applied in net.rs (3 copy_n), torrent_files.rs (2 transform); not applied in web_utils.rs (narrowing, see R06 F-1 / web_utils.005).
- Item 3 (std::hash specialisation form and glue): applied in net.rs.
- Item 4 (no `unimplemented!` in translated code): applied in net.rs; 0 occurrences left in the four files.
- Item 5 (labelled continue-wrap): no case in these files needs it (net.rs `'cont` loop has no plain break; torrent_files already labelled `'loop_i`).
- Item 6 (else-if with init): already conforms (web_utils.rs:663-700).
- Item 8 (`char*` C-string buffer → `*mut c_char`): applied in clients.rs (buf_append, format_func, tr_clientForId, formatter buffers; `use std::ffi::c_char;` added).
- Item 17 (already-imported tags): already conforms in these files (no change).
- Item 19 (local unique_ptr with custom deleter → guard struct with Drop): already conforms (net.rs to_interface_index guard).
- Items 7, 9–16, 18: not in the scope of these four modules (or already conform).

## Verification
- `target/host/debug/line-check --upstream upstream` on the four files: OK (2 sections each).
- `scripts/dev.sh cargo check -p libtransmission --tests`: clean, no warnings.
