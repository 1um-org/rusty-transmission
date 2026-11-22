# RW-01 design: `tr_strbuf` (shim R1)

COORD 99, worker 99-3 (designer), 2026-11-21. Base `d88ae31f` (C97-U head). Branch `B99-RW01`. Read-only analysis (grep, no cargo): every list below is grep-derived and must be re-checked by the first `cargo check --workspace --all-targets` of the implementation (RULEBOOK-OPS "Wide units").
Sources: plan entry `### RW-01` (docs/audit/PLAN-units-rewrites.md, gates G0, GU, GT), review R1 (`docs/audit/review/shim-core.md:70`, `:110`, `:135`), `handover/wide-files.md` §RW-01 (A21, stale: written before BUG-50a), schedule-4 row RW-01 (strbuf_test, GL), D-685, D-695, D-1310 (BUG-50a), upstream `libtransmission/tr-strbuf.h`.

## 1. Current API, unsafe, target design

### 1.1 Current API at d88ae31f (`crates/libtransmission/src/tr_strbuf.rs`, 747 lines)

`pub struct tr_strbuf<Char, const N: usize> { buffer_: Vec<Char> }` (`#[repr(C)]`, `#[derive(Debug)]`), the NUL kept in spare capacity by `ensure_sz()` (`spare_capacity_mut()[0].write(0)`), the fmt inline capacity N emulated by private `grow_to` (DEV tr_strbuf.019). About 40 one-method `impl` blocks:

| Group | pub items (receiver; return) |
|---|---|
| type aliases | `tr_strbuf__value_type<Char>`, `tr_strbuf__const_reference<'a, Char>`, `tr_urlbuf = tr_strbuf<u8, 2000>`, `tr_pathbuf = tr_strbuf<u8, 4096>` |
| construct / move | `new()`, `Clone::clone`/`clone_from` (dead `ptr::eq` self-check), `new_move(&mut Self)`, `operator_move_assign(&mut self, &mut Self)` (both re-terminate the source, DEV .021/.022, BUG-50a), `new__2<A: tr_strbuf__Args>(tuple)`, `Default` |
| iterators | `begin(&mut)`, `end(&mut)`, `begin__2(&)`, `end__2(&)` (indices 0 and len, DEV .001-.004) |
| element access | `at(&mut, pos) -> &mut Char`, `at__2(&, pos) -> Char`, `operator_index(&mut, pos) -> &mut Char`, `operator_index__2(&, pos) -> Char` (bound `pos <= size()`, D-034) |
| size / data | `size()`, `empty()`, `data(&mut) -> *mut Char`, `data__2(&) -> *const Char`, `c_str(&) -> *const Char`, `sv() -> &[Char]`, `operator_string_view() -> &[Char]`, `operator_auto() -> *const Char` |
| compare | `operator_eq<R: AsRef<[Char]>>`, `ends_with(&Char)`, `ends_with__2<R>`, `ends_with__3(&CStr)`, `starts_with(&Char)`, `starts_with__2<R>`, `starts_with__3(&CStr)`, `PartialEq` (on `sv`) |
| modify | `clear()`, `resize(n)`, `append(&Char)`, `append__2<R: AsRef<[Char]>>(&R)`, `append__3(&CStr)`, `append__4<A: tr_strbuf__Args>(tuple)`, `operator_add_assign<Arg: tr_strbuf__Arg>`, `assign<A: tr_strbuf__Args>(tuple)`, `operator_assign<Arg>`, `push_back(&Char)`, `popdir() -> bool` |
| glue | traits `tr_strbuf__Arg<N>` (impls for `u8`, `CStr`, `[u8]`, `Vec<u8>`, `[u8; K]`, `tr_strbuf<u8, M>`, `&T`) and `tr_strbuf__Args<N>` (tuples of 0..6 and 8; the 7-tuple is missing), `AsRef<[Char]>`, `Display` (via `B`), `shim::HasCStr` (copying `CStrTemp`) |

Unsafe now (`unsafe` tokens, code only): `tr_strbuf.rs` **0** (BUG-50a removed the 3 of the A13 review). On strbuf call lines (all files, every line of the file list in §2 that contains `unsafe`):

| Line | unsafe | Depends on the raw `c_str`? | After RW-01 |
|---|---|---|---|
| tests/strbuf_test.rs:263 (`move`) | 1 | yes: `cstr_to_sv(path.c_str() ..)` | 0 (`path.c_str().to_bytes()`) |
| tests/strbuf_test.rs:388, :396 (`movedFromStaysNulTerminated`) | 1 + 1 | yes: `*src.c_str()` | 0 (`c_str().to_bytes_with_nul()[0]`) |
| announcer_udp.rs:1808 | 1 | no: `getaddrinfo` FFI | 1 (`szname.c_str().as_ptr()`) |
| watchdir_inotify.rs:193 | 1 | no: `inotify_add_watch` FFI | 1 |
| session.rs:4335 (W3) | 1 | no: `(*self.session_).configDir()` | 1 |
| tests/blocklist_test.rs:93, :174, :233; tests/file_test.rs:100; tests/session_test.rs:753, :755 | 1 each | no: session raw deref | unchanged |
| tests/file_test.rs:1689 (`cstr_to_sv(native_separators(buf.data() ..))`) | 1 | no: `data()` (kept) | unchanged (review SF-4) |

Every other call site passes the raw pointer to a safe `fn(*const c_char)` (`tr_sys_file_open`, `tr_sys_path_copy`, `tr_ctorSetMetainfoFromFile`, `createSymlink`, ...) and carries no `unsafe` of its own.

### 1.2 Target design (plan entry; smallest form)

```rust
// Invariant: buf == content ++ [0]  (buf.len() == size() + 1, always, also after mem::take)
pub struct tr_strbuf<const N: usize> { buf: Vec<u8> }

impl<const N: usize> tr_strbuf<N> {
    pub fn new() -> Self                                   // grow_to(1); push(0)  (same allocation as today's ensure_sz)
    pub fn from_parts(parts: &[&[u8]]) -> Self             // tr_strbuf{ args... }: new() + append_all
    pub fn size(&self) -> usize                            // buf.len() - 1
    pub fn empty(&self) -> bool
    pub fn sv(&self) -> &[u8]                              // &buf[..size()]
    pub fn c_str(&self) -> &CStr                           // CStr::from_bytes_until_nul(&buf).unwrap_or_default()
    pub fn data(&mut self) -> *mut u8                      // buf.as_mut_ptr(): in-place C writers (mkstemp template, native_separators)
    // test-only, kept with today's signatures (COORD ruling MF-2), re-implemented over `buf`; bound pos <= size() (D-034):
    pub fn at(&mut self, pos: usize) -> &mut u8            // &mut buf[pos]: pos == size() is the NUL slot
    pub fn at__2(&self, pos: usize) -> u8                  // buf[pos]
    pub fn operator_index(&mut self, pos: usize) -> &mut u8 / operator_index__2(&self, pos) -> u8   // same as at / at__2
    pub fn begin(&mut self) / end(&mut self) / begin__2(&self) / end__2(&self) -> usize             // 0 and size()
    pub fn starts_with(&self, &u8) / starts_with__2<R: AsRef<[u8]>>(&self, &R) / starts_with__3(&self, &CStr) -> bool
    pub fn ends_with(&self, &u8) / ends_with__2<R: AsRef<[u8]>>(&self, &R) / ends_with__3(&self, &CStr) -> bool
    pub fn new_move(other: &mut Self) -> Self              // std::mem::take(other)
    pub fn operator_move_assign(&mut self, other: &mut Self) // *self = std::mem::take(other) (review MF-2 recommendation)
    pub fn clear(&mut self)                                // buf.clear(); buf.push(0)
    pub fn resize(&mut self, n: usize)                     // grow_to(n + 1); pop; resize(n, 0); push(0)
    pub fn append<A: AsRef<[u8]>>(&mut self, a: A)         // grow_to(size + len + 1); pop; extend; push(0)
    pub fn append_all(&mut self, parts: &[&[u8]])          // for p in parts { append(p) }
    pub fn assign(&mut self, parts: &[&[u8]])              // clear(); append_all(parts)
    pub fn popdir(&mut self) -> bool                       // same logic as today (DEV .016)
    fn grow_to(&mut self, total: usize)                    // kept (DEV .019); `total` now counts the NUL
}
impl Default (= new()), Clone (= from_parts(&[self])), Debug, PartialEq (on sv), Display (B(sv)),
     AsRef<[u8]> (sv), Deref<Target = [u8]> (sv), shim::HasCStr (unchanged)
pub type tr_urlbuf = tr_strbuf<2000>;  pub type tr_pathbuf = tr_strbuf<4096>;
```

Move is `std::mem::take(&mut x)` at the call site (`Default` = `new()`, so the source is empty and terminated): this is the plan's `mem::replace(other, Self::new())` without a named wrapper.

Removed: the `Char` generic and its two aliases; `#[repr(C)]`; `new__2`, `append__2/__3/__4`, `operator_assign`, `operator_add_assign`, `operator_string_view`, `operator_auto`, `operator_eq`, `data__2`, `push_back`, traits `tr_strbuf__Arg`/`tr_strbuf__Args` and the tuple macro (which also closes the missing 7-tuple), the dead self-check in `Clone`, `ensure_sz` (the invariant is kept by each mutator).

**How `c_str() -> &CStr` is sound, and with which unsafe: none.** The plan text says "NUL always in spare capacity". That form needs one `unsafe { slice::from_raw_parts(buf.as_ptr(), len + 1) }` in `c_str()` plus a fragile invariant (every path that touches the Vec must re-write the spare byte; a miss is UB, and `phase6_moved_from_nul_slot_no_panic` shows such a miss happened once, UB-tr_strbuf-001). This design stores the NUL inside the Vec instead, so `c_str()` is `CStr::from_bytes_until_nul(&self.buf)` over initialised, owned bytes: safe std code, no `unsafe` anywhere in the module, and a broken invariant is a logic error, never UB. `from_bytes_until_nul` stops at the first NUL, which is exactly what a C callee saw through today's raw pointer (interior NULs, e.g. `utils.rs:1669` getenv key, `resize` growth). The `unwrap_or_default()` (empty `&CStr`) is reached only if a caller overwrote the terminator through `at_mut(size())` (§3, B1); no assert, no unwrap. Pointer provenance: `c_str().as_ptr()` derives from `&self.buf` (content + NUL) and `data()` from `Vec::as_mut_ptr` (whole allocation), so a C callee may read the terminator; `Deref` (`&buf[..size]`) must not be used to hand a pointer to C (`as_ptr()` of the slice does not cover the NUL; documented on `Deref`).

**Unsafe delta (scripts/count-unsafe.sh):** `tr_strbuf.rs` 0 -> 0; production call sites 0 (the three FFI/raw-session lines above keep their `unsafe`); tests -3 (strbuf_test.rs:263, :388, :396). Golden adapter (§4): +1 in commit C1 (to read the old raw `c_str()`), -1 in C2. **Net: production 0, tests -3, total -3.** Nothing is moved into a helper or macro (D-685): the module gains no `unsafe`, and no call site's `unsafe` is replaced by a call to a new unsafe helper. Raw-pointer proxy (D-608): the 89 raw-pointer conversions (78 `operator_auto()`, 11 `c_str() as *const c_char`/`.cast()`) become `.c_str().as_ptr()` (no cast); raw-pointer methods of the type 4 -> 1 (`data()`).

Plan items not built, with reason (KISS, no user): `From<&[u8]>` (`from_parts(&[x])` covers the single-argument constructor; one constructor, not two), `Extend<u8>` and `fmt::Write` (no call site needs them: byte sinks use `append([b])`, `bformat!` output goes through `append`), `append_all!` macro (every argument converts to `&[u8]` by deref/unsize coercion inside `&[..]`, so a plain `fn append_all(&[&[u8]])` does the job without a macro). Kept beyond the plan: `size`, `empty`, `data` (upstream names used across the tree; keeping them leaves their callers untouched), and the test-only methods listed in the sketch above (COORD ruling MF-2: test-only functions stay, with today's signatures, so the existing strbuf_test lines and their DEV anchors stay; their removal is a later DC unit). The inherent `starts_with(&u8)`/`ends_with(&u8)` shadow `[u8]::starts_with/ends_with` reached through `Deref`: a future `buf.starts_with(b"x")` does not compile (call `buf.sv().starts_with(..)`); a compile error, not a silent change (stated on the `Deref` impl).

Module form: the rewritten module keeps every `//|` line in its place (D-695 in this cell's context): the Rust under each upstream member is rewritten; a member without its own Rust gets `// [rewritten: RW-01] <where it went>`; LEDGER notes get `last-1to1:d88ae31f` (PLAN §4). Call-site files keep their `//|` lines; only the Rust line under them changes.

## 2. File list (published file list, D-643)

Change kinds: **ctor** `X::new__2((a, b))` -> `X::from_parts(&[a, b])`; **append** `append__2(&x)`/`operator_add_assign(&x)` -> `append(x)`, `append__4((a, b))` -> `append_all(&[a, b])`, single byte `append(&c)`/`push_back(&c)` -> `append([c])`, `&b'/'` -> `b"/"`; **assign** `assign((a, b))` -> `assign(&[a, b])`, `operator_assign(x)` -> `assign(&[x])`; **cstr** `x.operator_auto() as *const c_char` / `x.c_str() as *const c_char` / `x.c_str().cast()` -> `x.c_str().as_ptr()`; **sv** `operator_string_view()` -> `sv()`; **move** `a.operator_move_assign(&mut b)` -> `a = std::mem::take(&mut b)`, `X::new_move(&mut b)` -> `std::mem::take(&mut b)`; **eq** `x.operator_eq(y)` -> `x.sv() == y`; **type** `tr_strbuf<u8, N>` -> `tr_strbuf<N>`; **acc** (strbuf_test only) accessor shapes per §4.3. Argument fixes inside the same line: `&b'c'` -> `b"c"`, a `&CStr` part -> `.to_bytes()`, `&b"..."` -> `b"..."`, a strbuf value part -> `&value`. `U` after a line number: the line holds an `unsafe` (see §1.1).

Excluded after inspection (same method name, other type, or kept API): torrent.rs:7662 (`operator_eq` on `tr_interned_string`), rpcimpl.rs `operator_assign` (tr_variant), test_fixtures.rs:674/684 (variant map), open_files.rs:117-128 (`tr_open_files__Val`), torrent.rs:7465 (`tr_torrent` counter), `.push_back` on deques; `data()` callers (kept): makemeta.rs:570, torrent.rs:3849, tests/file_test.rs:1689, tests/makemeta_test.rs:97, :99, tests/strbuf_test.rs:155, :159; `HasCStr` generic callers in file.rs (trait unchanged); `size()/empty()/sv()/clear()/resize()/popdir()` callers (kept).

| File | W3 | Lines | Kinds | Line numbers at d88ae31f |
|---|---|---|---|---|
| `crates/libtransmission/src/tr_strbuf.rs` | | whole | core | rewrite (747 lines, the upstream comment lines kept) |
| `crates/daemon/src/daemon.rs` |  | 4 | cstr 2, cstr+ctor 1, ctor 1 | 319 323 355 360 |
| `crates/libtransmission/src/announcer_http.rs` |  | 12 | append 11, assign 1 | 407 428 437 448 457 472 477 492 497 1062 1070 1465 |
| `crates/libtransmission/src/announcer_udp.rs` |  | 2 | cstr 1, ctor 1 | 1798 1808U |
| `crates/libtransmission/src/blocklist.rs` |  | 5 | ctor 5 | 380 701 1183 1287 1341 |
| `crates/libtransmission/src/config_dir_lock.rs` |  | 1 | ctor+sv 1 | 119 |
| `crates/libtransmission/src/crypto_utils.rs` |  | 6 | append 1, type 5 | 138 222 372 387 894 895 |
| `crates/libtransmission/src/file_posix.rs` |  | 3 | assign 1, sv 2 | 1856 1858 1876 |
| `crates/libtransmission/src/inout.rs` | W3 | 1 | ctor 1 | 260 |
| `crates/libtransmission/src/lock_file.rs` |  | 2 | cstr 1, ctor 1 | 53 154 |
| `crates/libtransmission/src/magnet_metainfo.rs` |  | 4 | append 3, ctor 1 | 441 447 457 467 |
| `crates/libtransmission/src/makemeta.rs` |  | 4 | ctor 4 | 568 630 841 930 |
| `crates/libtransmission/src/open_files.rs` |  | 4 | cstr 2, ctor 2 | 447 454 498 504 |
| `crates/libtransmission/src/platform.rs` |  | 2 | ctor 2 | 273 537 |
| `crates/libtransmission/src/rpc_server.rs` |  | 2 | ctor 2 | 1526 1743 |
| `crates/libtransmission/src/resume.rs` | W3 | 1 | sv 1 | 513 |
| `crates/libtransmission/src/rpcimpl.rs` | W3 | 2 | ctor 2 | 1380 1624 |
| `crates/libtransmission/src/session.rs` | W3 | 5 | ctor 5 | 3888 4026 4335U 4770 4792 |
| `crates/libtransmission/src/session_id.rs` |  | 3 | append 1, cstr 2 | 175 198 347 |
| `crates/libtransmission/src/shim/fmt.rs` |  | 1 | type 1 | 1329 |
| `crates/libtransmission/src/shim/iter.rs` |  | 3 | append 1, type 2 | 60 62 141 |
| `crates/libtransmission/src/shim/strings.rs` |  | 1 | type 1 | 79 |
| `crates/libtransmission/src/stats.rs` |  | 3 | ctor 3 | 287 297 342 |
| `crates/libtransmission/src/tests/announce_list_test.rs` |  | 1 | ctor 1 | 680 |
| `crates/libtransmission/src/tests/blocklist_test.rs` |  | 4 | ctor 4 | 93U 174U 233U 249 |
| `crates/libtransmission/src/tests/bug36_regress.rs` |  | 1 | ctor 1 | 178 |
| `crates/libtransmission/src/tests/a44_ub_regress.rs` |  | 2 | sv 2 | 63 68 |
| `crates/libtransmission/src/tests/copy_test.rs` |  | 3 | cstr 1, ctor 2 | 50 63 69 |
| `crates/libtransmission/src/tests/crypto_test.rs` |  | 5 | sv 5 | 212 218 224 334 379 |
| `crates/libtransmission/src/tests/dht_test.rs` |  | 2 | ctor 2 | 1163 1342 |
| `crates/libtransmission/src/tests/file_test.rs` |  | 77 | assign 4, cstr 43, ctor 30 | 100U 403 405 471 528 571 582 624 626 660 684 774 776 778 857 860 864 880 895 918 944 958 962 977 1016 1023 1032 1057 1085 1122 1124 1131 1147 1392 1411 1413 1415 1502 1506 1543 1590 1592 1594 1686 1703 1705 1713 1726 1736 1746 1760 1766 1774 1794 1805 1815 1821 1829 1852 1890 1892 1953 1974 2006 2008 2055 2108 2110 2122 2166 2168 2196 2200 2208 2224 2226 2275 |
| `crates/libtransmission/src/tests/makemeta_test.rs` |  | 1 | ctor 1 | 95 |
| `crates/libtransmission/src/tests/move_test.rs` | W3 | 5 | assign 2, ctor 3 | 141 146 297 345 399 |
| `crates/libtransmission/src/tests/open_files_test.rs` |  | 11 | assign 1, ctor 10 | 74 113 135 165 193 221 251 283 291 340 364 |
| `crates/libtransmission/src/tests/platform_test.rs` |  | 3 | ctor 3 | 138 192 194 |
| `crates/libtransmission/src/tests/remove_test.rs` |  | 18 | cstr 1, cstr+ctor 1, ctor 10, sv 6 | 354 356 363 488 490 526 528 536 538 572 574 583 601 624 640 646 648 650 |
| `crates/libtransmission/src/tests/rename_test.rs` |  | 9 | assign 5, ctor 4 | 99 111 116 121 126 345 363 390 888 |
| `crates/libtransmission/src/tests/resume_test.rs` |  | 1 | ctor 1 | 382 |
| `crates/libtransmission/src/tests/session_test.rs` |  | 2 | cstr+ctor 2 | 753U 755U |
| `crates/libtransmission/src/tests/strbuf_test.rs` |  | 79 counted (MF-2: real edit 30 lines, §4.3, plus the golden adapter) | append 4, assign 1, cstr 3, ctor 14, ctor+move 3, type 1, anchor 1, comment 3 | 38 43 58 72 81 95 128 133 138 151 153 157 180 193 212 229 253 261 263U 272 313 351 352 354 367 368 370 383 388U 390 396U |
| `crates/libtransmission/src/tests/test_fixtures.rs` |  | 10 | cstr 1, cstr+ctor 1, ctor 7, sv 1 | 446 570 670 682 688 854 857 864 945 947 |
| `crates/libtransmission/src/tests/torrent_files_test.rs` |  | 11 | ctor 10, sv 1 | 157 167 169 196 236 246 248 267 271 364 367 |
| `crates/libtransmission/src/tests/torrent_magnet_test.rs` |  | 2 | ctor 2 | 207 224 |
| `crates/libtransmission/src/tests/torrent_metainfo_test.rs` |  | 11 | ctor 9, sv 2 | 217 250 252 308 320 342 360 415 439 588 589 |
| `crates/libtransmission/src/tests/torrent_queue_test.rs` |  | 3 | ctor 3 | 143 215 294 |
| `crates/libtransmission/src/tests/torrents_test.rs` |  | 2 | ctor 2 | 436 499 |
| `crates/libtransmission/src/tests/utils_test.rs` |  | 2 | assign 2 | 520 550 |
| `crates/libtransmission/src/tests/watchdir_test.rs` |  | 1 | ctor 1 | 178 |
| `crates/libtransmission/src/torrent.rs` | W3 | 18 | append 1, assign 1, cstr 3, ctor 11, eq 2 | 3847 6037 6351 6353 6688 6692 6708 7692 7695 7703 7715 7735 7773 7779 7791 7992 7994 7997 |
| `crates/libtransmission/src/torrent_files.rs` |  | 18 | append 4, assign 3, ctor 11 | 119 547 616 626 724 726 770 852 865 870 889 902 914 1023 1027 1170 1183 1202 |
| `crates/libtransmission/src/torrent_metainfo.rs` |  | 15 | append 5, ctor 1, move 3, sv 6 | 331 341 351 405 760 893 923 964 984 997 1000 1108 1110 1113 1115 |
| `crates/libtransmission/src/torrent_queue.rs` |  | 1 | ctor 1 | 180 |
| `crates/libtransmission/src/tr_dht.rs` |  | 2 | ctor 2 | 548 566 |
| `crates/libtransmission/src/utils.rs` |  | 11 | cstr 2, ctor 6, ctor+type 1, sv 2 | 646 668 701 780 877 1444 1446 1462 1484 1531 1669 |
| `crates/libtransmission/src/watchdir.rs` |  | 1 | ctor 1 | 198 |
| `crates/libtransmission/src/watchdir_inotify.rs` |  | 1 | cstr+ctor 1 | 193U |
| `crates/libtransmission/src/web_utils.rs` |  | 3 | append 2, type 1 | 121 123 126 |
| `crates/libtransmission/src/webseed.rs` | W3 | 1 | append 1 | 618 |
| `crates/utils/src/show.rs` |  | 3 | append 2, ctor 1 | 657 661 662 |

Records (not code, same unit): `DEVIATIONS.md`, `UPSTREAM_BUGS.md` (UB-tr_strbuf-001/-002 notes), `LEDGER.csv` (tr-strbuf.h and strbuf-test.cc rows: `last-1to1:d88ae31f`), `DECISIONS.md`, `docs/audit/PLAN-units-rewrites.md` (RW-01 status line), `docs/audit/batches/B99/*`. Not touched: `tests/mod.rs` (the goldens go into strbuf_test.rs), `lib.rs`, Cargo files, tools/.

**Totals (MF-1 applied): 59 code files (tr_strbuf.rs + 58 call-site files: 33 production, 25 test), 411 call-site lines (the strbuf_test.rs row keeps its original count of 79; MF-2 shrinks its real edit to the §4.3 lines). W3: 7 files, 33 lines** (torrent.rs 18, session.rs 5, tests/move_test.rs 5, rpcimpl.rs 2, inout.rs 1, webseed.rs 1, resume.rs 1). Grep method (review MF-1): the type names `tr_strbuf`/`tr_pathbuf`/`tr_urlbuf`, the aliases `tr_sha1_string`/`tr_sha256_string`, the strbuf-returning functions (`info_hash_string()`, `info_hash2_string()`, `tr_sha1_to_string`, `tr_sha256_to_string`) and fields (`FoundFile::filename()` torrent_files.rs:249, `file_subpath` torrent_metainfo.rs:713, `tr_lock_file::filename_` lock_file.rs:123, `info_hash*_str_` magnet_metainfo.rs:153-154), then each removed method name; re-checked by the first `cargo check --workspace --all-targets`. No W3 line is a multi-line statement; each W3 edit is one line. C97-owned files (rpc_server.rs, rpc_conn.rs, rpc_http.rs): rpc_server.rs:1526, :1743 (ctor) only; C97 is in the base, so no conflict. Stale comment lines left as they are (W3 rule): torrent.rs:6036 and :7996 cite `tr_strbuf.rs:627`; a CORRECTION row in DEVIATIONS.md points them to the new module.

## 3. Behaviour differences

| # | Difference (vs today; vs upstream) | Row |
|---|---|---|
| B1 | `c_str()` after the terminator was overwritten through `at(size())`/`operator_index(size())` or a raw write through `data()` returns `""` (today's `data()` writers, native_separators and the mkstemp templates, never write the NUL slot). Today: a raw pointer to unterminated bytes, the reader runs past the buffer; upstream: same (unchecked fmt buffer, UB-tr_strbuf-002 family). Reachable only by writing a non-zero byte at `size()`; no call site does (grep: `at(`/`operator_index(` on a strbuf only in strbuf_test, and only reads at `size()`). | new **DEV tr_strbuf.023** (p6-fix): NUL stored inside the Vec, `c_str()` is `CStr::from_bytes_until_nul` with an empty fallback; plus a line under UB-tr_strbuf-002 |
| B2 | API shape only: variadic/overloaded `append`, `assign`, constructor, `operator=`, `operator+=`, `push_back` become `from_parts`/`append`/`append_all`/`assign` over `&[&[u8]]`; `operator auto()` and `operator std::string_view()` become explicit `c_str().as_ptr()` and `sv()`; `operator==` becomes `sv() ==`; `begin()/end()/starts_with/ends_with` come from `Deref<[u8]>`; the `Char` parameter is gone (`tr_strbuf<char, N>` is the only upstream instantiation). No runtime change. | new **DEV tr_strbuf.024** (compile); WITHDRAWN .011 (`data() const`), .020 (`operator=`/`+=`); CORRECTION .001-.008 (kept test-only methods, now over the NUL-in-Vec buffer; MF-2), .010, .012-.015, .017 (ensure_sz -> invariant), .021/.022 (move = `mem::take`, same observable state); strbuf_test.001/.002 (`&CStr` parts -> `.to_bytes()`), WITHDRAWN strbuf_test.003 (no raw `c_str`) |
| - | Moved-from object: empty, `c_str() == ""`, `at(0) == 0` (today: same, via `ensure_sz` on the source, BUG-50a). | none |
| - | Interior NUL: `c_str()` ends at the first NUL; today the C view of the raw pointer ends there too. | none |
| - | Inline-capacity emulation: the heap switch happens when `size() + 1 > N`, as today and as upstream's `reserve(n + 1)` (pinned by `heap` and G4). `Clone` keeps today's path (`from_parts(&[self])`). | none |
| - | `Debug` output shows field `buf` with the trailing 0 (was `buffer_` without it); only seen in failed test messages; also in the derived `Debug` of `tr_magnet_metainfo` (magnet_metainfo.rs:147), `tr_torrent_files__FoundFile` (torrent_files.rs:288), `tr_lock_file` (lock_file.rs:121), none printed with `{:?}` by a test (grep). | none |
| - | `c_str()` cost O(1) -> O(n) `memchr` (n <= 4096) per call; negligible next to the syscall at the callers (open_files.rs:447-504, URL builders). | none |
| - | `clone_from` no longer reuses the destination buffer (derived default); no `.clone_from(` in `crates/`. | none |

**Behaviour differences: 1 (B1), with 1 new p6-fix row; plus 1 compile-only row (B2).**

## 4. Golden-test plan

### 4.1 Form
The goldens go into `crates/libtransmission/src/tests/strbuf_test.rs`, after the phase-6 section, as `// ---- Rust-only section: RW-01 golden (written on the old API, d88ae31f)`, so `tests/mod.rs` (A98 appends there) is not touched. They are written in commit C1 against the old code and must pass there (evidence: `scripts/dev.sh cargo test -p libtransmission --lib strbuf` before/after logs). All golden assertions go through a small adapter block at the top of the section; the adapter is the only golden code that changes in C2 (each changed line listed in the unit record), the test bodies stay byte-identical:

| Adapter fn | Old (C1) | New (C2) |
|---|---|---|
| `type Sb<const N: usize>` | `tr_strbuf<u8, N>` | `tr_strbuf<N>` |
| `mk3(a, b, c) -> Sb<N>` | `Sb::new__2((&a, &b, &c))` | `Sb::from_parts(&[a, b, c])` |
| `app(b, p)` / `app_all(b, p, q)` | `append__2(&p)` / `append__4((&p, &q))` | `append(p)` / `append_all(&[p, q])` |
| `byte(b, c)` | `append(&c)` | `append([c])` |
| `asg2(b, p, q)` | `assign((&p, &q))` | `assign(&[p, q])` |
| `cz(b) -> Vec<u8>` (bytes up to and incl. the first NUL, as C reads them) | `unsafe { CStr::from_ptr(b.c_str().cast()) }.to_bytes_with_nul().to_vec()` (1 unsafe, `// SAFETY:` above) | `b.c_str().to_bytes_with_nul().to_vec()` |
| `nul_at(b, i) -> u8` | `b.at__2(i)` | `b.at__2(i)` (kept, MF-2) |
| `mk_sb(other, tail) -> Sb<N>` / `app_sb(b, other)` (G6b) | `Sb::new__2((other, &tail))` / `b.append__2(other)` | `Sb::from_parts(&[other, tail])` / `b.append(other)` |
| `len(b) -> usize` (G9) | `b.sv().len()` | `b.len()` (through `Deref`) |
| `take(b) -> Sb<N>` / `mv(dst, src)` | `Sb::new_move(b)` / `dst.operator_move_assign(src)` | `std::mem::take(b)` / `*dst = std::mem::take(src)` |
| `ptr(b) -> *const u8` | `b.data()` | `b.data()` |

### 4.2 Golden tests (all `TEST!(StrBuf, rw01_*)`)

| Test | Asserts (on old and new code) |
|---|---|
| G1 `rw01_cstr_tracks_every_append` | `Sb<8>`, 20 single-byte appends then 3 slice appends crossing N: after each step `cz == sv ++ [0]`, `size` as expected, bytes as expected |
| G2 `rw01_clear_resize_assign_keep_nul` | `mk3("ab","/","cd")`: `cz == "ab/cd\0"`; `resize(2)`: sv `"ab"`, cz `"ab\0"`; `resize(5)`: sv `"ab\0\0\0"`, size 5, cz `"ab\0"`; `clear()`: sv `""`, cz `"\0"`, `nul_at(0) == 0`; `asg2("x","yz")` on a non-empty buffer: sv `"xyz"`, cz `"xyz\0"` |
| G3 `rw01_move_leaves_empty_terminated_source` | `take`: dst sv `"abc"`, cz `"abc\0"`; src size 0, cz `"\0"`, `nul_at(src,0) == 0`; `app(src,"q")`: cz `"q\0"`; same through `mv` |
| G4 `rw01_heap_switch_when_size_plus_nul_exceeds_n` | `Sb<8>` from empty, one byte at a time: `ptr` equal for sizes 1..=7, different at size 8, content intact. (Old code: `new()` reserves 1 -> capacity 8 (RawVec minimum for `u8`); the move at size 8 allocates while the old block is alive, so the address must differ.) |
| G5 `rw01_popdir_table` | inputs `"/a/b/c"`, `"/a/b/"`, `"/a"`, `"/"`, `"a/b"`, `"a"`, `""`, `"//x"`: after `popdir()` `sv == tr_sys_path_dirname(input)`, return value `== (dirname != input)`, `cz == sv ++ [0]`; literal pins `"/a/b/c" -> "/a/b"`, `"/a" -> "/"`, `"/" -> "/"` (false). A literal that fails on the old code is wrong, not the code (fix the literal in C1). |
| G6 `rw01_ctor_and_append_all_order` | `mk3("/dir","/","name")`, then `app_all(".part","")`: sv `"/dir/name.part"`; a 5000-byte part into `tr_pathbuf` (> N): bytes and `cz` exact; `mk3("","","")` is empty with cz `"\0"` |
| G7 `rw01_interior_nul_cstr_is_prefix` | `mk3("ab","\0","cd")`: size 5, sv `"ab\0cd"`, `cz == "ab\0"` |
| G8 `rw01_clone_eq_display` | clone: equal `sv` and `cz`; appending to the original leaves the clone unchanged; `==` true for equal content, false after the append; `format!("{}", b) == "a/b"` |
| G6b `rw01_strbuf_part_and_append_strbuf` (review SF-1) | a strbuf as a part (`mk_sb(&other, b".added")`, daemon.rs:360 pattern) and `app_sb(b, &other)`: bytes exact, `cz == sv ++ [0]`; the `Deref`/`AsRef` coercion path that the new `Clone` also uses |
| G9 `rw01_hascstr_matches_sv` (review SF-1) | `shim::HasCStr::c_str(&b).to_bytes() == b.sv()`, `AsRef::<[u8]>::as_ref(&b) == b.sv()`, `len(b) == b.size()` for empty, short, interior-NUL and > N content |
| `rw01_overwritten_terminator_cstr_empty` (review SF-1; new code only, added in C2: on the old code it reads past the buffer) | `*b.at(b.size()) = b'x'`: `c_str() == c""`, `sv()` unchanged; pins B1 / DEV tr_strbuf.023 |

Existing tests: every `StrbufTest`/`StrBuf` test stays with its name and its assertions (`append`, `assign`, `cStr`, `clear`, `constructorDefault`, `constructorAssign`, `heap`, `indexOperator`, `iterators`, `move`, `startsWith`, `endsWith`, `phase6_nul_slot_at_size`, `phase6_moved_from_nul_slot_no_panic`, `movedFromStaysNulTerminated`); their changed lines are call-shape adaptations of removed non-test-only APIs only (GT), listed in §4.3. The lines that call the kept test-only methods stay byte-identical (MF-2). Also unchanged in content and expected to pass: `shim::iter` `copy_into_tr_strbuf_grows_past_inline_capacity`, the web_utils/webseed UNS-03 seams, announcer_http `scrape_url_new_table`, and all file/remove/rename/move/open_files tests (GL per schedule).

### 4.3 strbuf_test.rs existing-line adaptations (C2; each line listed with reason in the unit record; shrunk by MF-2)
Only removed non-test-only APIs change: `append__2(&&V[..])` -> `append(&V[..])` (38, 43, 153, 157); `operator_assign(&V)` -> `assign(&[V])` (58); `new__2((x,))` -> `from_parts(&[x])` and `c"..."` parts -> `.to_bytes()` (72, 81, 95, 128, 133, 138, 180, 193, 212, 229, 253, 272, 313, 354, 370, 383, 390; on 81, 133, 138 only the `new__2` argument changes, `operator_move_assign` is kept); `tr_strbuf::<u8, 10>` -> `tr_strbuf::<10>` (151); `cstr_to_sv(path.c_str() ..)` -> `path.c_str().to_bytes()` (263, -1 unsafe) and its `[deviation: strbuf_test.003]` anchor (261, row WITHDRAWN); `unsafe { *x.c_str() }` -> `x.c_str().to_bytes_with_nul()[0]` (388, 396, -2 unsafe; their `// SAFETY:` comments 387, 395 go with them). Comment lines 351-352 and 367-368 ("spare capacity", "empty Vec with no capacity") become false: rewritten to the NUL-in-Vec wording (review SF-3; listed as changed lines). Unchanged (MF-2): 182, 195, 214-237, 274-346, 356-363, 371, 374-377, 384, 392, and the `heap` test's `data()` lines (155, 159).

### 4.4 Mutations of the NEW code (each must make at least one named test fail; run in the Linux container, plain build, not ASan: G4's M11 kill depends on glibc realloc growing an 8-byte block in place, which ASan never does)

| # | Mutation in new tr_strbuf.rs | Killed by |
|---|---|---|
| M1 | `append`: extend without popping the NUL first | G1, G6, `append`, `constructorAssign` |
| M2 | `append`: no `push(0)` after extend | G1 (`sv` loses the last byte, `cz` wrong) |
| M3 | `clear`: `buf.clear()` without `push(0)` | G2 (`size()` underflow panics), `clear` |
| M4 | `resize`: off by one (`resize(n + 1, 0)` before the NUL) | G2 |
| M5 | `popdir`: in-place branch `resize(parent.len() + 1)` (off by one) | G5, file_test popdir cases |
| M6 | `popdir`: returns `!changed` | G5 |
| M7 | `Default` derived (empty Vec, no NUL): moved-from has no NUL slot | `phase6_moved_from_nul_slot_no_panic` (index panic in `at(0)`), G3, `movedFromStaysNulTerminated` |
| M8 | move written as `mem::replace(src, src.clone())` (moved-from not empty) | G3, `phase6_moved_from_nul_slot_no_panic` (size 0) |
| M9 | `c_str` over `&buf[..size()]` (NUL excluded): always the empty fallback | G1, `cStr`, `move` |
| M10 | `c_str` with `from_bytes_with_nul(..).unwrap_or_default()` (interior NUL -> `""`) | G7 |
| M11 | `grow_to` not counting the NUL (`grow_to(size + len)` in `append`) | G4 (pointer unchanged at size 8), `heap` |
| M12 | `grow_to` takes the heap branch on every growth | G4 (pointer changes before size 8) |
| M13 | `from_parts`/`append_all` iterate parts in reverse or skip the first | G6, `constructorAssign` |
| M14 | `assign` does not clear first | G2 (`asg2`), `assign` |
| M15 | kept accessors `at`/`at__2`/`operator_index`/`operator_index__2` bound `pos < size()` (NUL slot unreachable) | `phase6_nul_slot_at_size` |
| M16 | `Clone` as `Self { buf: self.sv().to_vec() }` (no NUL) | G8 (`cz` of the clone) |
| M17 | `Display` over `buf` (prints the NUL) | G8 |
| M18 | `Deref` over `&buf` (NUL included) | G6b, G8 |
| M19 | `AsRef` over `&buf` (NUL included) | G9, G6b |
| M20 | `c_str` as `from_bytes_until_nul(..).unwrap()` (panics on an overwritten terminator) | `rw01_overwritten_terminator_cstr_empty` |

Mutation runs: one mutant at a time in a scratch copy, `cargo test -p libtransmission --lib strbuf` (plus `file_test` for M5), revert; results table in the unit record.

## 5. Staging and rebase list

Commits on `B99-RW01` (base d88ae31f), no co-author line:

| # | Commit | Files | Builds alone |
|---|---|---|---|
| C1 | RW-01 golden: G1-G8 + adapter on the old API (+1 test unsafe) | tests/strbuf_test.rs (append only) | yes; goldens pass on old code (log `ci-logs/gr-B99-RW01-before.log`) |
| C2 | RW-01 core: tr_strbuf.rs rewrite; strbuf_test.rs adapter swap + §4.3 lines (-4 test unsafe); type spellings in shim/iter.rs, shim/fmt.rs, shim/strings.rs, crypto_utils.rs, web_utils.rs; records (DEVIATIONS .023/.024 + WITHDRAWN/CORRECTION rows, UPSTREAM_BUGS notes, LEDGER `last-1to1:d88ae31f`, PLAN status, DECISIONS line) | tr_strbuf.rs, tests/strbuf_test.rs, shim/{iter,fmt,strings}.rs, crypto_utils.rs, web_utils.rs, records | no (callers still on the old API) |
| C3 | RW-01 call sites, non-W3 | the other non-W3 call-site files of §2 (45 after MF-1) | no (W3 callers still old) |
| C4 | RW-01 call sites, W3: one line each, 33 lines | torrent.rs, session.rs, webseed.rs, inout.rs, rpcimpl.rs, resume.rs, tests/move_test.rs | yes: first building head; unit tests + mutation runs + gates run here |

C2-C4 are one API change split only so that the rebase onto track A's wave-3 head touches W3 files in one small commit; if the COORD needs every commit to build, squash C2-C4 after the rebase (the rebase list does not change). C1 and C2 can be reviewed separately (goldens before code, D-697 style).

Rebase list format (`docs/audit/batches/B99/RW-01-rebase.txt`, written in C4; one row per touched line): `path | line@d88ae31f | kind | anchor`, where `anchor` is a unique fixed substring of the old line (`grep -nF` re-finds it after A's wave moves lines). On a conflict in a W3 file: take track A's file, then re-apply each row's one-line edit at the anchor; a row whose anchor is gone is reported, not guessed. W3 rows at d88ae31f:

```
crates/libtransmission/src/torrent.rs | 3847 | ctor   | tr_pathbuf::new__2((tor_ref.current_dir().sv(),))
crates/libtransmission/src/torrent.rs | 6037 | cstr   | ret.hash_string = tor.info_hash_string().c_str() as *const c_char;
crates/libtransmission/src/torrent.rs | 6351 | ctor   | tr_pathbuf::new__2((found.base(), b'/', self.file_subpath(file), tr_torrent_files::PartialFileSuffix))
crates/libtransmission/src/torrent.rs | 6353 | ctor   | tr_pathbuf::new__2((found.base(), b'/', self.file_subpath(file)))
crates/libtransmission/src/torrent.rs | 6688 | assign | filename.assign((&base.sv().to_vec(), &b'/', subpath));
crates/libtransmission/src/torrent.rs | 6692 | ctor   | let mut dir = tr_pathbuf::new__2((&filename.sv().to_vec(),));
crates/libtransmission/src/torrent.rs | 6708 | cstr   | filename.c_str().cast(),
crates/libtransmission/src/torrent.rs | 7692 | ctor   | let newpath = if tr_strv_contains(oldpath, b'/') { tr_pathbuf::new__2((tr_sys_path_dirname(oldpath)
crates/libtransmission/src/torrent.rs | 7695 | eq     | if newpath.operator_eq(&oldpath) {
crates/libtransmission/src/torrent.rs | 7703 | ctor   | let newpath_as_dir = tr_pathbuf::new__2((newpath.sv(), &b'/'));
crates/libtransmission/src/torrent.rs | 7715 | eq     | if newpath.operator_eq(name) || tr_strv_starts_with__2(name, newpath_as_dir.sv()) {
crates/libtransmission/src/torrent.rs | 7735 | ctor   | let oldpath_as_dir = tr_pathbuf::new__2((oldpath, &b'/'));
crates/libtransmission/src/torrent.rs | 7773 | ctor   | let mut src = tr_pathbuf::new__2((base.sv(), &b'/', oldpath));
crates/libtransmission/src/torrent.rs | 7779 | append | src.operator_add_assign(tr_torrent_files::PartialFileSuffix);
crates/libtransmission/src/torrent.rs | 7791 | ctor   | let tgt = if tr_strv_ends_with(src.sv(), tr_torrent_files::PartialFileSuffix) { tr_pathbuf::new__2((parent
crates/libtransmission/src/torrent.rs | 7992 | ctor   | let szold = tr_pathbuf::new__2((oldpath,));
crates/libtransmission/src/torrent.rs | 7994 | ctor   | let sznew = tr_pathbuf::new__2((newname,));
crates/libtransmission/src/torrent.rs | 7997 | cstr   | cb(this, szold.c_str() as *const c_char, sznew.c_str() as *const c_char, error);
crates/libtransmission/src/session.rs | 3888 | ctor   | let filename = tr_pathbuf::new__2((config_dir, &b'/', BandwidthGroupsFilename));
crates/libtransmission/src/session.rs | 4026 | ctor   | to_file(&out, tr_pathbuf::new__2((config_dir, &b'/', BandwidthGroupsFilename)).sv());
crates/libtransmission/src/session.rs | 4335 | ctor   | let path = tr_pathbuf::new__2((unsafe { (*self.session_).configDir() }, b"/cookies.txt"));
crates/libtransmission/src/session.rs | 4770 | ctor   | let filename = tr_pathbuf::new__2((config_dir_sv, sv!("/settings.json")));
crates/libtransmission/src/session.rs | 4792 | ctor   | let bad = tr_pathbuf::new__2((config_dir_sv, sv!("/settings.json.bad")));
crates/libtransmission/src/webseed.rs | 618 | append | out.append__2(&base_url);
crates/libtransmission/src/inout.rs | 260 | ctor   | let filename = tr_pathbuf::new__2((&base.sv(), &b'/', &tor.file_subpath(file_index).as_slice(), &suffix));
crates/libtransmission/src/resume.rs | 513 | sv     | t.info_hash_string().operator_string_view()
crates/libtransmission/src/rpcimpl.rs | 1380 | ctor   | let filename = tr_pathbuf::new__2((config_dir, &BlocklistTmpSuffix));
crates/libtransmission/src/rpcimpl.rs | 1624 | ctor   | else if tr_sys_path_exists__2(&tr_pathbuf::new__2((&filename,)), None) {
crates/libtransmission/src/tests/move_test.rs | 141 | assign | path.assign((cs(incomplete_dir), &b'/', cs(tr_torrentFile(torr(tor), 0).name), tr_torrent_files::PartialFileSuffix));
crates/libtransmission/src/tests/move_test.rs | 146 | assign | path.assign((cs(incomplete_dir), &b'/', cs(tr_torrentFile(torr(tor), 1).name)));
crates/libtransmission/src/tests/move_test.rs | 297 | ctor   | let expected = tr_pathbuf::new__2((cs(download_dir), &b'/', cs(tr_torrentFile(torr(tor), i).name)));
crates/libtransmission/src/tests/move_test.rs | 345 | ctor   | let target_dir = tr_pathbuf::new__2((this.session().configDir(), sv!("/target")));
crates/libtransmission/src/tests/move_test.rs | 399 | ctor   | let expected = tr_pathbuf::new__2((&target_dir, &b'/', cs(tr_torrentFile(torr(tor), i).name)));
```

A new strbuf call line that track A's wave 3 adds in a W3 file breaks the C4 build after the rebase; it is fixed in a follow-up one-line commit on `B99-RW01` and added to the rebase list.

## 6. Gates (RW rules)
G0 on the C4 head (rebased), GU (count-unsafe: total -3, production 0, tr_strbuf.rs 0 -> 0), GT (test names a superset: 15 existing strbuf tests + 10 goldens + 1 new-code test; only the §4.3 lines and the adapter block change, every one listed), GL per schedule-4, full `scripts/asan.sh test` (D-692), opus review of the unit before the gate.

## 7. Open questions for the COORD
1. Worker rule "test-only functions stay" vs removing the test-only emulation methods (`begin/end*`, `at__2`, `operator_index*`, `starts_with__2/3`, `ends_with__2/3`): this design removes them (slice methods through `Deref` replace them; the tests' assertions are kept and only their call shapes change, GT). Confirm, or name the methods to keep as one-line wrappers.
2. The plan says "NUL in spare capacity"; this design stores it in the Vec (0 unsafe instead of 1, no UB on a missed re-termination). Confirm the deviation from the plan text.
3. Plan items dropped for lack of a user: `From`, `Extend`, `fmt::Write`, the `append_all!` macro (a fn over `&[&[u8]]` instead). Confirm.
4. C2 and C3 do not build alone (C4 is the first building head). Accept, or squash C2-C4 after the rebase.
5. Schedule-4 lists UNS-03 and the UNS-07/19 rests as dependencies of RW-01. UNS-03 S4 (retire `OutputIt`, shim/iter.rs) is still open at d88ae31f; RW-01 touches shim/iter.rs only at :60, :62, :141 (type spelling, one `append`). Confirm RW-01 may go first (whoever lands second rebases those three lines).

## 8. COORD rulings applied (2026-11-21, worker 99-6)
- Review accepted. MF-1: resume.rs:513 (W3), tests/crypto_test.rs (5 lines), tests/a44_ub_regress.rs (2 lines) added; totals 59 files / 411 lines, W3 7 files / 33 lines; rebase-list row added.
- MF-2: the test-only methods stay with today's signatures (`begin/end/begin__2/end__2`, `at(&mut self) -> &mut u8`, `at__2`, `operator_index`, `operator_index__2`, `starts_with{,__2,__3}`, `ends_with{,__2,__3}`, `new_move`), re-implemented over the new `buf`; the new `at`/`at_mut` pair is dropped. `operator_move_assign` is kept too (review recommendation; keeps strbuf_test 81/133/138/392 unchanged; becomes test-only after C3). Their DEV rows (.001-.008) and anchors stay (CORRECTION, not WITHDRAWN); removal is a later DC unit.
- SHOULD-FIX: SF-1 (G6b, G9, `rw01_overwritten_terminator_cstr_empty`, M18-M20), SF-2 (rows in §3), SF-3 (anchors: `[deviation: tr_strbuf.NNN]` kept for every active row, .016 in `popdir`, .018 on `Display`, .019 in `grow_to`, .001-.008 on the kept methods, new .023 on `c_str`, .024 on the struct; `[upstream-bug: UB-tr_strbuf-001]` on `new_move`/`operator_move_assign`, `[upstream-bug: UB-tr_strbuf-002]` on `at`; strbuf_test.rs:261 anchor and the 351-352/367-368 comments listed in §4.3), SF-4 (file_test.rs:1689 row) all taken. None skipped.
- NUL inside the Vec, no unsafe in the module; no `From`/`Extend`/`fmt::Write`/`append_all!` (no user).
- Goldens live in strbuf_test.rs (no tests/mod.rs edit), as §4.1 says.
