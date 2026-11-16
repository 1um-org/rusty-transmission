# crates/utils/src/show.rs
lines: 942 | unsafe: 14

## BUG?
- crates/utils/src/show.rs:734 — `otop.unwrap()` runs only when parsing failed (the check at 725 is inverted, mirroring upstream show.cc:368 `if (!!otop)` per UB-utils-003), so an unparseable scrape response panics instead of printing the error.
- crates/utils/src/show.rs:590 — the sort comparator returns Less for both `(l,r)` and `(r,l)` when the byte tails are equal (compareSecondField uses `<=`), so it is not a strict weak order; `sort_unstable_by` may panic or misorder (UB-show-300).
- crates/utils/src/show.rs:690,693,702 — the callback stores the response and notifies without taking `response_mutex`, and the wait at 702 has no predicate loop; a notify before `wait` is lost (hang) and a spurious wakeup proceeds with an empty response, same shape as upstream show.cc.
- crates/utils/src/show.rs:690 — the write to `*response_ptr` on the web thread is not ordered by the mutex against the read at 708, a formal data race.
- crates/utils/src/show.rs:337 — `optarg` is stored as a raw `*const [u8]` into argv that is only valid while `main`'s CString vector lives; sound today but not enforced by the type.

## UNSAFE
- crates/utils/src/show.rs:19-22 — FFI-required — `extern "C"` declaration of the C `stdout` static (link_name `__stdoutp` on macOS), needed for `fflush`/`fputc`.
- crates/utils/src/show.rs:337 — FFI-required — `cstr_to_sv` on the C-owned `optarg` returned by `tr_getopt`.
- crates/utils/src/show.rs:662 — FFI-required — `tr_urlPercentEncode__2` C call.
- crates/utils/src/show.rs:668,903 — FFI-required — `libc::fflush(stdout)`.
- crates/utils/src/show.rs:712 — FFI-required — `CStr::from_ptr(tr_webGetResponseStr(code))`.
- crates/utils/src/show.rs:929 — FFI-required — `libc::fputc` on C `stdout`.
- crates/utils/src/show.rs:690,693 — removable-with-refactor (capture `Arc<(Mutex<Option<tr_web__FetchResponse>>, Condvar)>` by move into the callback instead of raw pointers to tr_main stack locals) — deref of `response_ptr` and `cv_ptr`.
- crates/utils/src/show.rs:755,763,766 — removable-with-refactor (make `tr_variantDictFindDict` / `tr_variantDictChild` / `tr_variantDictFindInt` return `Option<&mut tr_variant>` or a tuple instead of out-params) — `unsafe { x.as_mut() }` on variant pointers.
- crates/utils/src/show.rs:859,866,897 — removable-with-refactor (store the filename as `&'a [u8]` / `Option<&'a [u8]>` in `app_opts`, see RUSTIFY) — repeated `&*opts.filename` deref.

## RUSTIFY
- crates/utils/src/show.rs:200 — C-style assignment-in-condition `while { c = tr_getopt(...); c != TR_OPT_DONE }`; a `loop { match ... }` with an explicit `TR_OPT_DONE => break` arm reads directly.
- crates/utils/src/show.rs:204-334 — `match c` on integer code points (`98 /* 'b' */`, `102 /* 'f' */`, ...); match `char::from(c as u8)` against `'b'`, `'f'`, etc.
- crates/utils/src/show.rs:161-176 — `filename: *const [u8]` with an empty-slice sentinel default; `&'a [u8]` (or `Option<&'a [u8]>`) removes the raw pointer and the unsafe derefs at 859,866,897.
- crates/utils/src/show.rs:516-521 — manual `while i < n_webseeds { ...; i += 1 }`; `for i in 0..n_webseeds`.
- crates/utils/src/show.rs:547-579 — manual `while i < n { ...; i += 1 }` over file indices; `for i in 0..n`.
- crates/utils/src/show.rs:740-779 — out-param `tr_variant*` plus manual `child_pos` counter in a `while tr_variantDictChild(...)` loop; iterate over the dict children (`for (child_pos, ...)`) once the variant API returns an iterator or Option.
- crates/utils/src/show.rs:802-805 — empty C-string sentinel `b"\0".as_ptr() as *const c_char` for `tr_locale_set_global(""))`; use `c""`.

## DRY / YAGNI / KISS
- crates/utils/src/show.rs:897,866,859 — the same `unsafe { &*opts.filename }` expression is repeated three times; one accessor method on `app_opts` covers all three.
- crates/utils/src/show.rs:668,903 — identical `unsafe { libc::fflush(stdout) }` pair; one helper.
- crates/utils/src/show.rs:19-22 — the `extern "C" static stdout` declaration duplicates the one at crates/utils/src/create.rs:14-17; move it to a shared FFI module.
- crates/utils/src/show.rs:456,459,571 — `Memory::new__2(...).to_string__2()` / `Storage::new__2(...).to_string__2()` formatting repeated three times; a small helper.
- crates/utils/src/show.rs:763,766 — identical `tr_variantDictFindInt` + `unsafe` + ternary pair; one helper.
- crates/utils/src/show.rs:428,462 — two inline `if ... { &b"..."[..] } else { ... }` ternaries built as `&[u8]` values; a small `fn or_default(...)` or `Cow` would tidy both, minor.
- crates/utils/src/show.rs:590 — `compareSecondField` is evaluated twice per comparison (`(l,r)` and then `(r,l)`); a single three-way function would halve the work and remove the non-total-order issue in BUG?.

## COMPLEXITY
- crates/utils/src/show.rs:192 parseCommandLine — `while` plus a 13-arm `match` with a guard arm and default; about 17 branches, depth 3.
- crates/utils/src/show.rs:397 showInfo — about 22 branches (print_info, v1/v2 hash, comment, source, trackers loop and tier check, webseed loop, files loop, bytesize and unsorted sort branches), depth 4.
- crates/utils/src/show.rs:618 doScrape — about 13 branches (scrape-empty, delimiter ternary, response code, parse check, files lookup, while loop, hash match, seeder/leecher ternaries, matched), depth 4 (for, if files, while, if hash).
- crates/utils/src/show.rs:800 tr_main — about 9 branches, depth 3.

## REWRITE?
no — this is a 1:1 port of a CLI with a few local defects; the raw-pointer scrape callback, the inverted parse check and the sort comparator can be fixed in place without restructuring the file.
