# VR5f: verification of RF5f-1 (ce60970) and RF5f-2 (73f0760) against D-121, with evidence

Role R. Read the diffs `git diff c726d7f 73f0760` and the code at HEAD. Evidence run in the container under the D-104 lock (foreground, released). No file edited except this report and ci-logs/*-p2w5-5f-final.log. No sub-agent.

## Verdicts

| File | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| crates/libtransmission/src/rpcimpl.rs | SIGN-OFF for D-121 (a)-(f) | 0 | 0 | 0 |
| crates/libtransmission/src/torrent.rs | SIGN-OFF (rename only) | 0 | 0 | 0 |
| crates/libtransmission/src/makemeta.rs (caller) | SIGN-OFF (uses the `tr_announce_list` overload name; builds) | 0 | 0 | 0 |
| DEVIATIONS.md (rpcimpl, torrent rows) | SIGN-OFF | 0 | 0 | 0 |

## D-121 items

- (a) Layout: the `//|`/`//@` stream of rpcimpl.rs is byte-identical (md5 equal) at c726d7f and 73f0760, so RF5f-2 moved code only; the 584 diff lines of `//|` are position moves. Scan of the whole file found no remaining block-form function. `using namespace` lines carry `[no-equivalent: using-directive]`. BlocklistTmpSuffix and the libdeflate guard are fn-local in onBlocklistFetched; DEV 253/254 rewritten. Done.
- (b) Aliasing: `session_accessors()` (rpcimpl.rs:3674) returns `*mut` map; the local `&mut` in the fill (:3681) is dead before the return; get_session_fields (:4795) takes a shared place access; sessionSet (:4826) and sessionGet (:4872) hold short-lived entries with no second reference to the map. SAFETY notes name the re-entry paths (setters, getters, observer emits at torrentSet 2242-2314, with torrent.rs:2461, 6620, 1542, 1576). Static kept as `MAP_STORAGE` because a `let map` cannot shadow a static (E0530): D-121 allows a DEV; rpcimpl.501 added. remove_trackers takes `&mut tr_torrent` (:2146). R5f-2 D accepted. Done.
- R5f-2 9 (`let mut torrents`, torrentRenamePath): ACCEPTED. `(*torrents[0]).rename_path(..)` selects IndexMut so `let torrents` is E0596; the only fix adds a statement upstream lacks. Keeping `let mut` is the minimal correct form (no wrong behaviour, no DEV needed).
- (c), (d) per RF5f-1: applied as listed (pointer+length pairs, iota loop, transform/back_inserter, wrapping ops, rpcimpl.500 portTest row and tag, rpcimpl.201 glue tags, `_args_out`, reserve pairs, R4.10 `if`, DEV 300/451/250/252, unused_mut).
- (e) torrent.rs: `set_announce_list` = `tr_announce_list` overload (:6665), `set_announce_list__2` = `&[u8]` overload (:6653); callers in torrent.rs (:6657, :6854) and rpcimpl.rs follow; no other caller (makemeta.rs uses the unchanged name for the list overload, build passes). Done.
- (f) DEV: no row id removed (id set at c726d7f is a subset of that at 73f0760); locators re-derived from tags; devcheck per RF5f-2: 0 mismatches for rpcimpl/torrent (the 1 bad is the pre-existing NOFILE torrents.001).

## Open items

None.

## Evidence

- ci-logs/ci-run-p2w5-5f-final.log: fmt rc=0; build --workspace --all-targets Finished; clippy -D warnings Finished (only the pre-existing unused-dependency manifest warnings); line-check over 140 translated files: 140 OK, 0 non-OK; count-unsafe and count-stubs tails.
- ci-logs/cargo-test-p2w5-5f-final.log: `cargo test --workspace -- --test-threads=1` rc=0: 618 passed / 0 failed / 9 ignored (one `test result` line is garbled by interleaved output, holds 2 passed; counted).
- ci-logs/pass-compare-p2w5-5f-final.log: 43 test .cc files: 442 expected / 441 passed / 0 failed / 1 missing (`TorrentsPieceSpanTest.exposesFilePieceSpan`, D-110) / 7 extra. Exit 1 only for that missing.
- scripts/count-unsafe.sh: MISSING 0; TOTAL unsafe=3507 SAFETY=3501.
- scripts/count-stubs.sh: 1 file (stubs/rpc_server.rs, 24 items).

## Summary

All D-121 items applied correctly and minimally; 0 open items; evidence at target (618/0/9, 441/442, MISSING 0, 1 stub file).
