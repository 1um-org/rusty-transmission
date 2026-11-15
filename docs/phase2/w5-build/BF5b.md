# P2W5 build-fix sub-wave 5b (BF5b)

Module: `resume` (`crates/libtransmission/src/resume.rs`, upstream `libtransmission/resume.h` + `resume.cc`, 2 sections, 1182 upstream lines, 2002 rs lines after reassembly in 1f032d3). Tests: none in 5b (the resume tests are 5j). Inputs: translator notes `docs/phase2/w5-notes/T5b-1..3.md`, `T5b-common.md`. Precedent: `docs/phase2/w5-build/BF5a.md`.

## Method

1. `lib.rs` regenerated with `tools/gen-mods/gen_mods.py` (no hand edit): `pub mod resume;` registered (`#[macro_use]`, same form as its neighbours). No user of resume items existed in stubs or done modules (grep `tr_resume`/`resume::` over `crates/`: none), so nothing was re-pointed. `resume` has no forward stub, so no stub file was deleted.
2. Items resume needs from the untranslated `torrent`/`session` modules were added to `stubs/torrent.rs` (`torrent.008`, `torrent.009`) and `stubs/session.rs` (`session.008`), with `unimplemented!("forward stub: ...")` bodies (D-022/D-098(4)). The stub signatures follow the translator notes' assumed signatures and torrent.h/session.h.
3. Build-fix under the D-064 lock (`<scratchpad>/cargo.lock`, default target `/w/target/linux`; every test/CI command under `scripts/dev.sh timeout`). `cargo check -p libtransmission --tests`: 53 errors (name resolution and missing tr_torrent/tr_session members), then 8 (two stub shapes, an import), then 0. `cargo fmt` fixed one stub line; `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
4. No test, assertion or `//|` / `//@` line was changed. `line-check` on `resume.rs`: OK (2 sections, 1182 lines).

## Changes per file and classification

Per D-093(a), corrections of code or test translation errors are recorded here (no DEV row). Deviations (compile forms the rules do not name, or a stub-shape adaptation) carry a DEV row and a `// [deviation: <id>]` tag.

| File | Change | Classification |
|---|---|---|
| `lib.rs` | `pub mod resume;` registered by `gen_mods.py` | registration (no DEV) |
| `resume.rs` header (after `use crate::torrent::*;`) | `use crate::file_piece_map::*;` (`tr_file_piece_map__piece_span_t` pattern) and `use crate::interned_string::*;` (`tr_interned_string::new__3`) | code translation error (import gap, R4.26; same as BF5a) |
| `resume.rs` ~1283 (`load_progress`, bitfield branch) | `prog.unwrap().value_if__2::<&[u8]>(TR_KEY_bitfield)` becomes `value_if::<&[u8]>(...)`: `prog` is a `tr_variant__Map` (`prog->value_if<...>(key)` upstream), and `value_if__2` is the `tr_variant` element overload (T5b-1 decision 6 applied to a Map) | code translation error (overload choice; `api_compat.rs` uses `value_if::<&[u8]>` on maps) |
| `resume.rs` 860, 910, 972 (`load_filenames`, `save_filenames`) | `tor.file_subpath(i)` read as `.sv()` (three sites; previously `tor.file_subpath(i)` and `.as_slice()` x2). Upstream `file_subpath` returns `&std::string` (torrent.h:482) and the translation was correct against it; the change is needed only because the pre-5b forward stub returns `tr_interned_string` | compile deviation: DEV resume.500 (stub shape) |
| `resume.rs` 314, 328, 1355, 1372, 1384, 1993 | `// [deviation: resume.100..203]` tags exist since the translation; DEVIATIONS locators for resume.200-203 moved from the part files to `src/resume.rs`, and resume.100/101 line numbers corrected | ledger (locators, D-093/ RULEBOOK §8 "src path") |
| `stubs/torrent.rs` | `use crate::bitfield::*;` (for `tr_bitfield` in the new stub signatures); `bytes_corrupt_: CumulativeCount` field; `CumulativeCount::ever`, `set_prev`; 25 `tr_torrent` members used by resume (group torrent.008); nested `tr_torrent__ResumeHelper` opaque struct and its 18 members (torrent.009) | stub additions, DEV torrent.008, torrent.009 |
| `stubs/session.rs` | `tr_session::resumeDir(&self) -> &Vec<u8>` (session.h:658) | stub addition, DEV session.008 |
| `DEVIATIONS.md` | rows resume.500, torrent.008, torrent.009, session.008 appended; resume.100/101/200-203 locators corrected | ledger |

Not changed: `inout.rs`, `webseed.rs` (done modules that call `file_subpath(...).sv()` on the stub's `tr_interned_string` return; they stay as they are, which is why resume.500 adapts instead of changing the stub signature).

### Stub-shape finding for 5c

The pre-5b stub `tr_torrent::file_subpath` returns `tr_interned_string`, which does not match torrent.h:482 (`&std::string`, which `torrent_metainfo.rs:93` returns as `&Vec<u8>`). 5c must make the real signature `&Vec<u8>` and then: remove `.sv()` at the three resume.rs sites (DEV resume.500 is withdrawn with them), and update `inout.rs` and `webseed.rs` (`.sv()` on `file_subpath`), both done modules.

### Translator-side notes for 5c

- `resume::load` and `resume::save` (`pub fn`) have no caller yet; `torrent.cc` (5c) must call `crate::resume::load(tor, &mut helper, fields, ctor)` and `crate::resume::save(tor, &helper)`.
- The helper stub is `tr_torrent__ResumeHelper` (opaque; the real one holds `tor_: *mut tr_torrent` and must match the friend access in torrent.h:70-106).
- Aliasing (T5b-2 decision 4, T5b-3 decision 2): `load_progress` and the helper loaders hold `&mut tr_torrent` while the helper writes through `tor_`. The stubs do not run; the Phase 4 Miri list keeps these (next to D-106(a)).

## Stub items (D-022 / D-037 / D-098(4))

| File | Before (BF5a) | After (BF5b) | Change |
|---|---|---|---|
| `stubs/session.rs` | 165 | 166 | +1 `resumeDir` (DEV session.008) |
| `stubs/torrent.rs` | 151 | 196 | +45: `CumulativeCount::ever`, `set_prev` (2); `tr_torrent` members (25); `tr_torrent__ResumeHelper` members (18). Field `bytes_corrupt_` is not counted (fields are not `forward stub:` items). DEV torrent.008, torrent.009 |
| `stubs/rpcimpl.rs` | 1 | 1 | none |
| total | 317 (3 files) | 363 (3 files) | `scripts/count-stubs.sh`: `TOTAL stub files=3 forward-stub items=363` |

## DEV ids

| Id | Category | Site | Reason |
|---|---|---|---|
| resume.100 | replaced-library | `resume.rs` 314 | `fmt::format` to `bformat!` (BF/T5b-1) |
| resume.101 | replaced-library | `resume.rs` 328 | same (IPv6) |
| resume.200-203 | replaced-library | `resume.rs` 1355, 1372, 1384, 1993 | `fmt::format` to `bformat!` (T5b-3) |
| resume.500 | compile | `resume.rs` 860, 910, 972 | `.sv()` on the stub's `tr_interned_string` return of `file_subpath` (stub shape; withdrawn in 5c) |
| torrent.008 | compile | `stubs/torrent.rs` 58, 75, 80, 759-837 | D-022 stub group: field `bytes_corrupt_`, `CumulativeCount::ever`/`set_prev`, 25 `tr_torrent` members (5c replaces) |
| torrent.009 | compile | `stubs/torrent.rs` 839-904 | D-022 stub of nested `tr_torrent::ResumeHelper` (5c replaces) |
| session.008 | compile | `stubs/session.rs` 811-817 | D-022 stub member `resumeDir()` (5d replaces) |

No UB row was added: UB-resume-150 (`resume.rs` 1189 anchor, upstream resume.cc:663) is the one from T5b-2.

## Evidence

- CI equivalent: `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` under the lock, `ci-logs/ci-run-p2w5-BF5b.log`: **CI PASSED**. fmt, build, clippy `-D warnings`, cargo test, line-check (133 translated files OK, self-test OK), count-unsafe (MISSING 0) all passed in that run.
- `cargo test --workspace -- --test-threads=1` (`ci-logs/cargo-test-p2w5-BF5b.log`, and the `test result` lines of the CI run): **564 passed, 0 failed, 9 ignored** (unchanged from BF5a; 5b adds no test).
- `tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w5-BF5b.log` over the 38 test files of `ci-logs/pass-compare-p2w5-5a-final.log` (`ci-logs/pass-compare-p2w5-BF5b.log`): **TOTAL 387 expected, 387 passed, 0 failed, 0 missing, 7 extra**. announcer-test 7/7, makemeta-test 13/13.
- `scripts/count-unsafe.sh`: TOTAL unsafe 2687, SAFETY 2676, MISSING 0 (resume.rs 57/57).
- `scripts/count-stubs.sh`: 3 stub files, 363 forward-stub items (session 166, torrent 196, rpcimpl 1).
- `cargo fmt --all --check`: clean (after `cargo fmt -- stubs/torrent.rs stubs/session.rs`).

## Notes for review

- No stub item was reached by a test (no test runs `resume`); a reached `unimplemented!` would fail the test (D-022).
- No test file, assertion or `#[test]` changed; no `//|` or `//@` line changed.
- Owned files not edited: `DECISIONS.md`, `LEDGER.csv`, `UPSTREAM_BUGS.md`, `RULEBOOK.md`.
