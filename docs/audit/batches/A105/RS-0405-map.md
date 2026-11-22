# A105 map: RS-04 getters (rest), RS-05 items 2 and 5 (read-only design)

Code at 3d05d338 (branch A105 e6f81dcc). Nothing built; every "compiles unchanged" below is by reading the types, to be confirmed by `cargo check --workspace --all-targets` when the edit lands.

## (b) RS-04 getters: `name`, `file_subpath`, `webseed` to `&[u8]`

How A91 did `comment`/`creator`/`source`/`errmsg` (RS-04-note.md "getters"): only the signature changed to `-> &[u8]`; the body already returns a `&Vec<u8>` place, which auto-derefs to `&[u8]`; callers that wrote `.as_slice()` dropped it (`<[u8]>::as_slice` does not exist on stable), callers that wrote `.clone()` would become a no-op reference copy.

### Definitions (torrent.rs, impl tr_torrent)
| getter | line | edit |
|---|---|---|
| `file_subpath` | 1046 | `-> &Vec<u8>` to `-> &[u8]` (body 1048 unchanged) |
| `webseed` | 1116 | same (body 1118 unchanged) |
| `name` | 1150 | same (body 1152 unchanged) |

(The `tr_torrent_metainfo` getters of the same names, torrent_metainfo.rs / `.base.`, are other methods and stay `&Vec<u8>`; callers on a metainfo receiver are listed at the end as unaffected.)

### Callers on a `tr_torrent` receiver
Legend: OK = compiles unchanged; EDIT = needs the edit shown; G = one of the four granted lines.

`name()`
| site | now | under `&[u8]` | edit |
|---|---|---|---|
| torrent.rs:3959 (G) | `tor_ref.name().as_slice()` | EDIT | drop `.as_slice()` |
| resume.rs:696 | `tr_variant::new__2(tor.name().as_slice())` | EDIT (not granted) | drop `.as_slice()` |
| rpcimpl.rs:799 | `tr_variant::new__2(tor.name().as_slice())` | EDIT (not granted) | drop `.as_slice()` |
| resume.rs:513, torrent.rs:4643, 4782, 4784, 4786, 5051, 5426, torrent_magnet.rs:319, announcer.rs:1526 (typed `&[u8]`), peer_msgs.rs:1044, tr_logAdd*Tor! macros torrent.rs:3150-3190 (via `tr_logAddMessage_str(.., name: &[u8])`) | passed to `&[u8]` params | OK | none |
| tests/resume_test.rs:954, rw27_regress.rs:209 (`.to_vec()`), 640 | `from_utf8_lossy(t.name())`, `to_vec()` | OK | none |

`file_subpath()`
| site | now | under `&[u8]` | edit |
|---|---|---|---|
| torrent.rs:7831 (G) (let at 7829) | `name.as_slice() == oldpath` (`oldpath: &[u8]`) | EDIT | `name == oldpath` |
| torrent.rs:7921 (G) | `let subpath: Vec<u8> = tor.file_subpath(file_index).clone();` | EDIT (E0308) | `.clone()` to `.to_vec()` |
| resume.rs:356 | `tor.file_subpath(i).as_slice().to_vec()` | EDIT (not granted) | `tor.file_subpath(i).to_vec()` |
| resume.rs:694 | `tr_variant::new__2(tor.file_subpath(i).as_slice())` | EDIT (not granted) | drop `.as_slice()` |
| inout.rs:260 | `&tor.file_subpath(file_index).as_slice()` | EDIT (not granted) | `&tor.file_subpath(file_index)` (type stays `&&[u8]`, as today) |
| torrent.rs:6113 `&tor.file_subpath(0)[..]`, 6404 and 6737 (array elements, expected type `&[&[u8]]`), 7797 (`&name[..]`, `starts_with__2(name, ..)`) | | OK | none |
| resume.rs:368 `subpath != tor.file_subpath(i)` (`&Vec<u8>` vs `&[u8]`, `Vec<u8>: PartialEq<[u8]>`) | | OK | none |
| inout.rs:291, 401 (`B(..)`, `B(pub &[u8])`), webseed.rs:525 (`makeUrl(.., name: &[u8], ..)`) | | OK | none |
| tests: resume_test.rs:333 (`*tor.file_subpath(i)` inside `EXPECT_EQ!`, which does `&$b`; `Vec<u8> == [u8]` ok), 962; rw27_regress.rs:638; rename_test.rs:828-834, 874 (`&[u8]` vs `&[u8]`) | | OK (resume_test.rs:333 is the one to watch: deref of an unsized place; fallback edit is to drop the `*`) | none expected |

`webseed()`
| site | now | under `&[u8]` | edit |
|---|---|---|---|
| rpcimpl.rs:594 (G) | `tr_variant::new__2(tor.webseed(idx).clone())` | EDIT (would be `&[u8]` copy, clippy noop_method_call) | `.clone()` to `.to_vec()` (keeps the owned `Vec<u8>` value) |
| peer_mgr.rs:2684 (`let url: &[u8] = (*self.tor).webseed(i)`) | | OK | none |

Unaffected (metainfo receivers, own getters): utils/src/show.rs:524, 563, 572; torrent.rs:385, 390, 1071, 1142, 1048/1118/1152 bodies, 5260, 5265; torrent_magnet.rs:501; test_fixtures.rs:848 (`metainfo: &tr_torrent_metainfo`, line typed `&Vec<u8>` stays valid); torrent_metainfo_test.rs, magnet_metainfo_test.rs, makemeta_test.rs, announce_list_test.rs; tools/difftest/src/main.rs:131, 145, 199 (metainfo).

### Answer
- Callers needing a change outside the four granted lines: 5 (resume.rs:356, 694, 696; inout.rs:260; rpcimpl.rs:799), each a one-token edit (`.as_slice()` dropped, or `.to_vec()` after the drop at 356). Files needing a grant beyond torrent.rs and rpcimpl.rs: resume.rs, inout.rs; rpcimpl.rs gets a second line (799). A91's earlier grant for these lines (D-647) is not in this task.
- Total edits: 3 signatures + 4 granted lines + 5 more = 12 lines. No test line needs a change (resume_test.rs:333 to be confirmed by the compile).

## (c1) RS-05 item 2 (item 11 of the B101 map): userAgent literal

Location now: session.rs:3978-3980 (B101 map said 4355-4357 at 520bd0f3):
```
//|     return TR_NAME "/" SHORT_VERSION_STRING;
        Some(&b"Transmission/4.1.4"[..])
```
Upstream: libtransmission/session.cc:321-324 `return TR_NAME "/" SHORT_VERSION_STRING;`; both macros are string literals (version.h.in:9 `SHORT_VERSION_STRING "${TR_USER_AGENT_PREFIX}"`, session.h `TR_NAME "Transmission"`).

Rust side: `TR_NAME` is `pub const TR_NAME: &[u8] = b"Transmission";` (session.rs:27); `SHORT_VERSION_STRING: &[u8] = b"4.1.4"` is in version.rs:16 (`pub mod version`, session.rs:3483 already has `use crate::version::*;`). They are `&[u8]` consts, not literals, so `concat!` cannot join them (`concat!` takes literals only; `concat_bytes!` is unstable).

Proposal (byte-identical output `Transmission/4.1.4`, no new file, no version.rs change): a `static` joined at compile time, placed directly above `impl tr_session__WebMediator` at session.rs:~3976 (inside A-range, outside the C driver range), next to the function:
```
// [deviation: session.NNN] TR_NAME "/" SHORT_VERSION_STRING: both are `&[u8]` consts, joined in a const block
static WEB_USER_AGENT: [u8; TR_NAME.len() + 1 + SHORT_VERSION_STRING.len()] = {
    let mut out = [0u8; TR_NAME.len() + 1 + SHORT_VERSION_STRING.len()];
    let mut n = 0;
    let mut i = 0;
    while i < TR_NAME.len() { out[n] = TR_NAME[i]; n += 1; i += 1; }
    out[n] = b'/';
    n += 1;
    i = 0;
    while i < SHORT_VERSION_STRING.len() { out[n] = SHORT_VERSION_STRING[i]; n += 1; i += 1; }
    out
};
...
        Some(&WEB_USER_AGENT[..])
```
(`static`, not `const`: `&CONST[..]` would be a temporary.) Alternative with no const code and precedent (peer_msgs.rs:3070 `LTEP_V.get_or_init(|| [TR_NAME, &b" "[..], USERAGENT_PREFIX].concat())`): `static UA: OnceLock<Vec<u8>>` and `Some(UA.get_or_init(|| [TR_NAME, b"/", SHORT_VERSION_STRING].concat()).as_slice())`. Recommended: the const form (no lazy init, no allocation). If a shared helper is wanted later, a `const fn concat3<const N: usize>(a, b, c) -> [u8; N]` could sit in version.rs, but one use does not justify it.
Output check: tests/rw19c_regress.rs:635 expects `"Transmission/4.1.4"`; add or reuse an equality test `assert_eq!(WEB_USER_AGENT, *b"Transmission/4.1.4")`. Other `4.1.4` literals (daemon.rs:222 Usage, rw24 golden) are not this item.
The 1:1 line: the `//|` line stays; only the Rust line under it changes. Track: this is session.rs WebMediator range (A91-held "~4404" area at 520bd0f3), not the C driver range.

## (c2) RS-05 item 5: `tr_direction` as a real enum

Today (transmission.rs:728-741): four consts (`TR_CLIENT_TO_PEER`=0, `TR_UP`=0, `TR_PEER_TO_CLIENT`=1, `TR_DOWN`=1) and
`#[repr(transparent)] #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)] pub struct tr_direction(pub u8);`.
The C enum has two aliased pairs, so a Rust enum cannot name all four as variants (duplicate discriminants are an error).

Proposal:
```
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum tr_direction { #[default] Up = 0, Down = 1 }
pub const TR_CLIENT_TO_PEER: tr_direction = tr_direction::Up;
pub const TR_UP: tr_direction = tr_direction::Up;
pub const TR_PEER_TO_CLIENT: tr_direction = tr_direction::Down;
pub const TR_DOWN: tr_direction = tr_direction::Down;
```
(The four `pub const` lines keep their `//|` lines; the enum body sits under `//| };` as now. Enum consts work as match patterns because the enum derives `PartialEq, Eq`.) Variant names Up/Down are free; the C enumerator names stay as consts.

### Sites that need a change (all outside the pass-2 file set)
| file:line | now | edit |
|---|---|---|
| transmission.rs:728-741 | struct + `tr_direction(0/1)` constructions (the only constructions in the tree) | enum + 4 consts as above |
| bandwidth.rs:265, 322, 359, 516, 891, 1128 | `band_guard[dir.0 as usize]`, `[direction.0 as usize]` | `dir as usize` / `direction as usize` (6 lines) |
| peer_msgs.rs:218, 316 | `self.is_active_[direction.0 as usize]` | `direction as usize` (2 lines) |
| peer_mgr.rs:4909, 4911 | `active_peer_count[TR_UP.0 as usize]`, `[TR_DOWN.0 as usize]` | `TR_UP as usize`, `TR_DOWN as usize` (2 lines) |
| torrent.rs:5792, 5794 | `active_peer_count[TR_DOWN.0 as usize]`, `[TR_UP.0 as usize]` | `TR_DOWN as usize`, `TR_UP as usize` (2 lines) |
| peer_msgs.rs:1219-1235 (`active_req_count`: `match dir { TR_CLIENT_TO_PEER => .., TR_PEER_TO_CLIENT => .., _ => { TR_ASSERT!(false); return 0; } }`) | the `_` arm becomes an `unreachable_patterns` warning (CI is -D warnings) | keep the `_` arm (it is upstream's `default:`) and put `#[allow(unreachable_patterns)]` on the fn, with a `[deviation: ..]` tag; or no change if the clippy gate tolerates it (it does not) |

Total edits: 14 lines in 5 files (transmission.rs, bandwidth.rs, peer_msgs.rs, peer_mgr.rs, torrent.rs) plus one attribute line.

### Sites that compile unchanged
- `fn f(dir: tr_direction)` parameters, pass-through calls, `dir == TR_UP` / `dir == TR_DOWN` (derives kept), `for dir in [TR_UP, TR_DOWN]` (bandwidth.rs:887, session.rs:4774, tests), tuple arrays `[(TR_DOWN, ..), (TR_UP, ..)]`, `const Dir: tr_direction = TR_UP` (peer_io.rs:1394, 1611), `Default` (derive with `#[default] Up`, value 0 as before).
- Single-const matches with `_` arm (session.rs:2345, 2354, 2659, 2670, 2683, 4702, 5933, 7502, 7536): not unreachable (`_` still covers the other variant).
- `tr_isDirection(d)` (transmission.rs:2616, `d == TR_UP || d == TR_DOWN`): compiles; always true now (no clippy lint expected; it is the C `TR_ASSERT` helper).
- No `transmute`, `extern "C"`/FFI, `{:?}` print or `tr_direction(..)` construction touches the type outside transmission.rs; `Debug` output changes from `tr_direction(1)` to `Down` (no test asserts it: grep of the tree finds none).
- Counts of use-site lines (non-comment, all of crates/ and tools/): 394, of which 90 are in pass-2 files and 304 elsewhere; of the 304, 14 need an edit (table above) and 290 compile unchanged. Per file (all lines): session.rs 39, bandwidth.rs 47, rpcimpl.rs 33, peer_msgs.rs 29, torrent.rs 27, peer_mgr.rs 15, webseed.rs 13, resume.rs 6, session_alt_speeds.rs 4, peer_common.rs 2, transmission.rs 7; tests (non-pass-2): a91_r3_bandwidth_share 10, rw18_regress 12, bug07 8, bug07b 8, torrent_test 6, rw10_webseed_golden 4, rw27 4, rw19c 4, torrents_test 4, phase4 3, bug67 2, c40 2, uns07r 2, session_test 2, bug86 2, rw15a 2, rw29 1; tools/difftest session_modes.rs 6. None of those 290 uses `.0`.

### Pass-2 files (track C pass 2 plus B103 RS-17 and C100 test lists)
| file | sites | forms |
|---|---|---|
| peer_io.rs | 20 | params (295, 305, 1860, 1887), `TR_UP`/`TR_DOWN` args, `const Dir` (1394, 1611), `dir == TR_UP/TR_DOWN` (1865, 1895) |
| daemon.rs | 3 | param (447), args (693, 694) |
| announcer_http.rs | 4 | param (88), `direction == TR_DOWN` (100), args (640, 1143) |
| session.rs driver range 4524-4591 | 0 | no tr_direction use in that range (hits are at 2343-4038 and 4649-7548) |
| tests/resume_test.rs (B103) | 1 | `for d in [TR_DOWN, TR_UP]` (955) |
| tests/cache_session_thread_test.rs (B103) | 2 | `uses_speed_limit(TR_UP)` (481, 500) |
| tests/peer_msgs_test.rs (B103) | 2 | `set_enabled(TR_UP/TR_DOWN, true)` (294, 295) |
| tests/rw31c_peer_io.rs (C100) | 19 | args, `first: tr_direction` param (427), `first == TR_UP` (435) |
| tests/rs03_peer_wire_golden.rs (C100) | 39 | args, `for dir in [TR_UP, TR_DOWN]` (37), tuple array (412) |
| ev_loop.rs, tr_dht.rs, tr_udp.rs, sys_net.rs, net.rs, daemon_posix.rs, session_thread.rs, shim/conc.rs, lib_dht.rs, tr_lpd.rs, watchdir_inotify.rs, timer_ev.rs, utils_ev.rs, rpc_server.rs, rpc_conn.rs, announcer_udp.rs, other listed tests (test_fixtures, rw15b/c/f, bug40, move_test, rename_test, blocklist_test, net_test, announcer_udp_test, timer_test, block_info_test, getopt_test, port02c_*, watchdir_test, dht_test, handshake_test, rw31c_bridge_io, rw31c_listener, rw31d_conn_core, bug83, lpd_test) | 0 | no mention of the type or the consts |

### Key question: can the enum be introduced with every pass-2 site compiling UNCHANGED?
Yes. All 90 sites in the pass-2 files use only the type name in signatures, the four consts as values and arguments, `==` against a const, `const X: tr_direction = TR_UP`, and array/tuple literals of consts. None uses `.0`, `tr_direction(..)`, `as usize` indexing, a match on the consts, or FFI. No blocking site. The 14 lines that do need an edit are all in A-files (transmission.rs, bandwidth.rs, peer_msgs.rs, peer_mgr.rs, torrent.rs), so the type change can land without touching any pass-2 file. Caveat: unverified by compiler (read-only task); a `cargo check --workspace --all-targets` after the edit is the proof.
