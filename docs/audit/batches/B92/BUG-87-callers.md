# BUG-87 production callers of shim/fmt.rs (reviewer R-B87C, static only)

Tree: B92-FM worktree, head 0ef0bf56 (production code = base d5807140; the branch changes only fmt.rs +4 lines and fmt_libtests.rs).
Scope: `crates/` (libtransmission, daemon, utils, every other crate) and `tools/` (no hits in tools/). Test code (`#[cfg(test)]` modules, `src/tests/`, fmt_libtests.rs) excluded except where noted.

## Entry points and production call counts
| entry point | prod call sites | notes |
|---|---|---|
| `fmt_runtime` | 113 call sites + 4 macros (blocklist.rs:3 `warn_io!`, open_files.rs:3 `log_open_files_error!` x4 uses, rpc_server.rs:1201 `log_rejected!` x5 uses, watchdir_inotify.rs:3 `log_watch_error!`) | every format string is a literal: `__!` is identity (utils.rs:56, no gettext catalogs), `tr_ngettext!` picks one of two literals (utils.rs:63); inout.rs:349-362 `fmtstr` and net.rs:1965 choose between literals |
| `fm!` | 0 | defined only in fmt_libtests.rs:11 (test macro) |
| `fmt_float` | 1: announcer.rs:2269 `shim::fmt_float((announce_at - tr_time()) as f64)` (trace log) | not fmt_runtime; finite integral value |
| `fmt_strftime` / `_gmt` | show.rs:357 `"%a %b %d %T %Y"`; remote.rs:992 `"%a %b %d %T %Y"` (wrapped in format_to_n `"{}"`); torrent.rs:3841 `"%a %b %d %T %Y%n"`; log.rs:620 `"%FT%R:"`, log.rs:621 `"%S"` (gmt), log.rs:623 `"%z"`; rpc_server.rs:1354 `"%a %b %d %T %Y%n"` (gmt) | none uses `%Ez`, `%Oz` or `%Z` |
| `format_to_n` | remote.rs:992 only (`format_args!("{}", ...)`); clients.rs / announcer.rs / utils.rs use their own Rust-format slice writers | Rust `format_args!`, not the shim spec parser: parts (a)-(h) do not reach it |

## Static check of all fmt_runtime format strings
Script over every production call (literal extraction, placeholder vs. argument-name set): 120/120 hits OK. Every placeholder is a bare `{name}` with no `:spec`; every name is in the argument list; no unbalanced `{`/`}`; no positional `{}`/`{N}`. Argument types: strings (`B`, `&str`, `String` from fmt_locale_int) and integers (error codes, ports, counts, sizes, `pos`); no f32/f64, no bool, no char argument in any production call.

## Table
| part | production call sites that can reach the changed path | output changes after fix | on GL lib-remote path |
|---|---|---|---|
| (a) missing arg / unmatched `{` returns error instead of panic | none: all 120 fmt_runtime literals have matching names and balanced braces; no runtime-built format string | no | no |
| (b) width/precision in display columns | none: no width/precision spec in any production fmt_runtime string (non-ASCII args such as paths are only `{name}`) | no | no |
| (c) zero flag with sign | none (no `0` flag) | no | no |
| (d) zero flag with explicit align | none (no align spec) | no | no |
| (e) NaN as `nan` (fmt_runtime `{}`) | none: no float argument to fmt_runtime; fmt_float (announcer.rs:2269) already prints `nan` and is not part (e) | no | no |
| (f) radix type letters o/x | none (no type letters; `{:#o}` callers use fmt_alt_octal, unchanged) | no | no |
| (g) bool type letters d/c | none (no bool argument, no type letters) | no | no |
| (h) float formatting in fmt_runtime | none (no float argument); fmt_float/fmt_fixed/fmt_locale_float callers are separate fns | no, provided the fix does not change `fmt_float` itself (announcer.rs:2269 trace log; also b67 pin `fmt_float_fixed_locale`) | no |
| (i) chrono `%Ez` / `%Z` | none: production formats above; log.rs:623 uses `%z` (must stay `+hhmm`) | no, provided only `%Ez`/`%Oz`/`%Z` are rewritten (not `%z`) | remote.rs:992 and show.rs:357 are on the remote/show output path but use `%a %b %d %T %Y`: unchanged |

Conclusion: no production output changes for any part; BUG-87 is test-visible only. lib-remote (transmission-remote) output path: remote.rs:992 only, unaffected.

## Test-side impact the fixer must handle (not production)
- `crates/libtransmission/src/tests/b67_sh_golden.rs:125` `b67_sh_fmt_runtime_specs` pins fmt_runtime output (`pin(..., 0xd6d7447430118e5e)`, line 220) for formats that hit (a) `"{"`, `"{a"`, `"{zz}"`, `"{9}"`, `"{a:{}}"`; (b) `{s:.2}`/`{s:^7}`/`{s:é^7}` on `"héllo"`; (c)/(d) `{n:06}` on -3.5, `{a:08}`, `{a:0>5}`, `{a:08.3}`, `{:08}`; (e)/(h) f64/f32 args -3.5 and 0.1f32; (f) `{a:x}`, `{a:10x}`, `{a:>8.3x}` on 12345i64; (g) bool `s` = true. The pin hash will change (or panic texts become errors); the change must be listed in the fixer's note per the existing-test-line rule.
- Same file :224 `b67_sh_fmt_strftime` pins `"%a %b %e %j %U %w %y %Z %%"` for both localtime and gmtime (`pin(..., 0x43b1eb63f9c52f45)`, line 265): a `%Z` fix (gmt `GMT` -> `UTC`) changes this pin.
- crates/libtransmission/src/shim/fmt.rs:545/551 `b9_*_panics` are `#[should_panic]` on width/precision overflow: if (a) turns all format errors into a returned error rather than panics, these tests change too (overflow is not in part (a)'s list; keep them panicking or list the change).
