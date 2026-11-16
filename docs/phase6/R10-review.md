# Phase 6 R10: `unsafe` metric spot-check (D-607)

Question: besides U12 (webseed.rs 92 -> 27 by merging blocks, cosmetic, not merged), did another Phase 6 unit lower `unsafe` the same way? Read-only review. Baseline `port-1to1-baseline`; "after" is `port` (integrated units) or the unit branch.

## Method
Script (scratchpad `m.py`, not committed) strips comments and strings, then per file counts: **kw** `unsafe` keywords; **ulines** lines inside brace-matched `unsafe` blocks/fns (the unsafe surface); **ptr** `*mut`/`*const` occurrences; **deref** `(*x` derefs; **rawops** `from_raw`, `as_ref()/as_mut()`, `.add/.offset`, `ptr::`, `as *`; **ffi** `libc::f(` / `extern`. Regex proxies, so +-few. Calibration p6-u12 webseed.rs: kw 92->27 but ulines 362->374, ptr 35->34, deref 78->76, rawops 21->19. That signature (kw falls, the others flat) is "cosmetic". Genuine shows ulines and deref falling together.

## Table (baseline -> after)
| unit | file | kw | ulines | ptr | deref | rawops | ffi |
|---|---|---|---|---|---|---|---|
| u12 (calib.) | webseed | 92>27 | 362>374 | 35>34 | 78>76 | 21>19 | 1>1 |
| u2 | verify | 31>5 | 165>5 | 10>4 | 29>1 | 14>16 | 1>1 |
| u2 | file_piece_map | 11>5 | 11>5 | 8>6 | 9>3 | 4>2 | 1>1 |
| u2 | torrent_files | 15>4 | 15>4 | 20>8 | 5>4 | 14>7 | 3>2 |
| u3 | clients | 30>3 | 30>3 | 44>2 | 3>1 | 8>2 | 2>2 |
| u3 | values | 12>1 | 12>1 | 5>0 | 1>0 | 2>0 | 0>0 |
| u3 | tr_strbuf | 11>3 | 11>3 | 12>12 | 2>2 | 21>14 | 0>0 |
| u7 | variant_benc | 21>1 | 23>1 | 18>14 | 17>6 | 6>4 | 3>0 |
| u7 | announcer_http | 51>13 | 71>13 | 17>13 | 26>0 | 22>18 | 2>2 |
| u1 | log | 42>4 | 69>10 | 28>8 | 18>2 | 20>4 | 2>1 |
| u1 | tr_getopt | 44>6 | 49>11 | 24>24 | 26>4 | 31>10 | 12>2 |
| u16 | subprocess_posix / file_capacity / crypto_utils | 22/16/18 unchanged | unchanged | unchanged | unchanged | unchanged | unchanged |
| u13 (branch) | tr_udp | 44>25 | 156>138 | 27>28 | 18>7 | 36>37 | 12>8 |
| u13 | tr_lpd | 49>23 | 87>55 | 59>30 | 30>20 | 64>40 | 18>7 |
| u14 | session_thread | 28>22 | 171>110 | 33>30 | 23>6 | 25>24 | 13>13 |
| u14 | torrent_ctor | 14>5 | 14>5 | 20>20 | 4>0 | 9>12 | 1>1 |
| u14 | bandwidth | 12>7 | 12>7 | 14>16 | 13>4 | 10>14 | 0>0 |
| u17 | variant_json | 30>3 | 30>3 | 27>19 | 24>3 | 18>9 | 0>0 |
| u17 | inout | 18>5 | 18>5 | 21>16 | 9>2 | 14>8 | 1>1 |
| u17 | file_posix | 40>30 | 38>30 | 39>53 | 1>1 | 25>23 | 31>29 |
| u18 | edit (utils) | 31>3 | 30>3 | 24>12 | 1>0 | 16>10 | 5>5 |
| u18 | create (utils) | 16>5 | 16>5 | 16>13 | 0>0 | 15>11 | 8>8 |
| u18 | web_utils | 27>9 | 77>57 | 42>42 | 1>2 | 35>29 | 5>1 |

u16 touched no unsafe except crc32c (FFI call replaced by one slice `unsafe`; the doc says the goal was not unsafe reduction). ud/ue docs state unsafe unchanged.

## Verdicts
Pattern found in this set is milder than U12: not "merge blocks in place" but **funnel derefs into one accessor** (`fpm()`, `node_mut()`, `view()`, `parent_ref()`, `session()`): the pointer stays stored, the deref count drops, the surface is concentrated and documented. Where the accessor is a safe `fn` with an unsafe precondition it is an encapsulation trade-off (u1 doc admits it, R U1-3), not removal.

- **u2: genuine.** verify: ulines 165 > 5, deref 29 > 1, `Locked<VerifyState>` replaces the pinned `*mut` object. torrent_files/file_piece_map: ptr 20>8; partly accessor (`fpm()`) for the file_piece_map share (~1/3 funnel).
- **u3: genuine** for clients (ptr 44>2, safe `BufCur` cursor) and values (ptr 5>0). **tr_strbuf cosmetic**: ptr 12>12, 11>3 is helper merging (strbuf.rs:357,393,470 style `unsafe { cstr_to_sv(..) }` remain in `ends_with_ptr` etc.); it is 8 of 66 removed keywords, so the unit stays ~85% genuine.
- **u7: genuine for variant_benc** (ffi 3>0, deref 17>6); **partly for announcer_http**: deref 26>0 and ulines 71>13 but ptr 17>13, rawops 22>18; ~15 derefs funnelled into `announce_data_mut`/`session_ref`/`scrape_data_mut` (doc u7.md:25). Roughly half funnel (partly cosmetic ~50%).
- **u1: mostly genuine** (log: ulines 69>10, ptr 28>8; tr_getopt: deref 26>4, ffi 12>2). Share cosmetic: tr_getopt ptr 24>24, signatures keep `*const`; helpers `opt_sv`, `opt_table`, `argv_slice`, `optind_get` (tr_getopt.rs:78-112) are safe-signature wrappers around raw pointers. ~30% of tr_getopt reduction is funnel; log ~15%. Verdict genuine with caveat on tr_getopt.
- **u13 (p6-u13): partly cosmetic (~50%).** One `sys_*` wrapper per libc call (u13.md): ffi 12>8 and 18>7, derefs 18>7 / 30>20, ulines tr_udp only 156>138; tr_udp ptr 27>28, rawops 36>37. `session()` merges 7 blocks into 1 (u13.md) while keeping the raw `session_` pointer. tr_lpd is more genuine (ptr 59>30).
- **u14 (p6-u14): partly cosmetic (~40%).** session_thread genuine (Box::into_raw/from_raw and `(*this_ptr)` removed, deref 23>6, ulines 171>110, `OnceLock`/`UnsafeCell`). torrent_ctor cosmetic: ptr 20>20, rawops 9>12; keyword 14>5 comes from one `session` deref and `c_arg_slice` helpers (torrent_ctor.rs:558-564). bandwidth cosmetic-leaning: ptr 14>16, rawops 10>14, deref 13>4 via `parent_ref`/`parent_mut` (`unsafe { self.parent_.as_ref() }`, bandwidth.rs:517-523); the raw tree links remain.
- **u17 (p6-u17): partly cosmetic (~55%).** variant_json: deref 24>3, ptr 27>19 through `top_mut`/`leaf_mut`/`with_writer` (u17.md): half funnel, half real (`val` slice path). inout ptr 21>16 partly. **file_posix cosmetic**: ffi 31>29, ptr 39>53, ulines 38>30; the diff only merges `let x = unsafe{libc::..}` statements into fewer blocks and adds wrappers; every libc call and raw `*const c_char` argument remains.
- **u18 (p6-u18): partly cosmetic (~35%).** edit genuine (`child_of` returns `Option<&mut tr_variant>`, ptr 24>12, deref gone). create 16>5 with ptr 16>13, ffi 8>8: cosmetic. web_utils 27>9 with ptr 42>42, deref 1>2: cosmetic, funnelled via `view()` (web_utils.rs:78 `unsafe { &*p }`), `tr_url_parsed_t` keeps raw slice pointers (annotated `[gap: stored string_view]`); the removed unsafe on percent-encode were redundant inner blocks inside `unsafe fn` (real removals of redundancy, not of pointers).

## Findings for the integrator
1. No unit repeats U12's block-merge exactly (ulines never stays flat while kw halves except torrent_ctor, bandwidth, file_posix, web_utils, tr_strbuf, create: those six files show kw down with ptr flat).
2. Cosmetic-leaning files to report honestly: tr_strbuf, torrent_ctor, bandwidth (u14), file_posix (u17), create/web_utils (u18). Their kw reduction ~ (11-3)+(14-5)+(12-7)+(40-10)+(16-5)+(27-9) ~ 81 of the listed unit-reductions; the exact cosmetic share per unit is in the verdicts above (estimates).
3. Suggest the Z2 report states two numbers: keyword count and raw-pointer deref/`*mut` count, and flags accessor-funnel as "concentrated, not removed".
