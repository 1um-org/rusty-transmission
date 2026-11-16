# A14 utils-daemon — area review

Reviewer A14 (read-only), branch `port`, HEAD 6548886. Modules: `crates/utils/**` (transmission-create, -edit, -show, -remote, plus their bin shims and 3 integration-test files) and `crates/daemon/**` (daemon.rs, daemon_posix.rs, the bin shim). Paths below are relative to `crates/utils/src/` or `crates/daemon/src/` as the file name makes clear.

## Summary

- Confirmed bugs: 16 in this file (critical 0, high 0, medium 3, low 13). In addition, 5 ledger items that touch this area are already in `review/ledger-bugs.md` and are cited, not repeated: UB-utils-003 (show scrape, medium; extended below as A14-B2), UB-show-300 (show sort, low), UB-remote-100 (remote `format_date`, low), UB-utils-002 (`tr_strratio`, reached from remote), UB-makemeta-003 (reached from create). UB-edit-300/301 are already fixed (526ddde). UB-remote-350 is NOT-A-BUG (A16), and I agree.
- Rejected haiku claims: 27 (last section).
- `unsafe` in the area today: 231 keyword sites outside comments (daemon.rs 107, daemon_posix.rs 32, remote.rs 70, show.rs 14, create.rs 5, edit.rs 3, tests 0). Estimated removable: about 120 (daemon.rs ~65, daemon_posix.rs ~9, remote.rs ~33, show.rs ~9, create.rs 3, edit.rs 2). Most of what remains is real FFI (libevent, libcurl, libc signal/fork/stdio).
- Several sites the haiku pass labelled "FFI-required" are not FFI: `tr_getopt`, `tr_getopt_usage` (`libtransmission/src/tr_getopt.rs:427,475`) and `tr_strerror` (`utils.rs:871`) are safe Rust fns. The `unsafe { tr_getopt(..) }` blocks (create.rs:188,195, edit.rs:97, daemon.rs:441) are unnecessary. The crate-wide `allow(unused_unsafe)` hides this (utils lib.rs:13, daemon lib.rs:12).
- Rewrite candidates: 3. They are remote.rs (option dispatch, request building and print helpers), the daemon's `tr_daemon` ownership and `start()` flow (daemon.rs and daemon_posix.rs together), and edit.rs's announce-list walkers. create.rs and show.rs need local fixes only.
- Test gap: the daemon crate has no tests at all. The utils tests only run the binaries; none cover remote, `show --scrape`, or `create -s`.

## Confirmed bugs

| id | sev | where | what | fix sketch | regression test | upstream-inherited |
|---|---|---|---|---|---|---|
| A14-B1 | medium | `edit.rs:396-408` (`replaceSubstr`), reached from `replaceURL` `edit.rs:413-414, 427-428`; option parse `edit.rs:209-218` | `transmission-edit -r "" X f.torrent` hangs until OOM. `tr_strv_contains(sv, "")` is true, then `sv_find(str, "")` returns 0 on every pass, so `str` never shrinks and `ret` grows by `newval` forever. | Reject an empty `oldval` in `tr_main` with an error and usage (exit 1), and make `replaceSubstr` return `str.to_vec()` for an empty needle as defence in depth. Record as DEV. | Run the binary with `-r "" http://x` on a fixture: it exits non-zero within a timeout, and the file is unchanged. | y |
| A14-B2 | medium | `show.rs:668-735` (doScrape) | Extends UB-utils-003 (A16). The inverted `otop.is_some()` check (`:725`) and the condvar misuse (`:690-702`: the callback writes `*response_ptr` and notifies without the mutex; `wait` has no predicate) are confirmed. Also: once the check is fixed, `tr_quark_get_string_view(key)` (`:752`) truncates at the first NUL (QUARK-GROWTH, `quark.rs:3067`), so any info hash containing a 0x00 byte (about 7.5% of hashes) never matches and prints "no match". | As A16. Use an `mpsc::channel` for the response (no raw pointers, removes `:690,693` unsafe). Compare the hash against the raw key bytes, which needs the QUARK-GROWTH fix (no NUL truncation) or a parse mode that keeps binary dict keys as bytes. | A local HTTP tracker stub returns a scrape body whose hash contains `\0`: show prints seeders/leechers. A bad body prints the error. A fast reply does not hang. | y (+ port defect for the NUL) |
| A14-B3 | medium | `remote.rs:4533-4548` (`tr_curl_easy_init`) | `--ssl` turns off both `CURLOPT_SSL_VERIFYHOST` and `CURLOPT_SSL_VERIFYPEER`, so the RPC credentials (`--auth`, `TR_AUTH`, netrc) go to any MITM (CWE-295). The haiku file tags this UB-remote-350, which is wrong: that entry is the `long` width. | Verify by default. Keep self-signed setups working with an explicit opt-out (for example `--ssl-insecure`, or honour `CURL_CA_BUNDLE`/`--cacert`). This changes CLI behaviour, so it needs an OWNER decision and a DEV row. | A stub HTTPS server with a self-signed cert: `--ssl` fails with a cert error, and the opt-out succeeds. | y |
| A14-B4 | low | `remote.rs:4721-4728` (`flush`, 409 arm) | Each 409 recurses into `flush` with no cap, so a server that always answers 409 overflows the stack (crash). | Loop instead of recursing, and retry at most once after a new session id. On a second 409, print an error and return EXIT_FAILURE. | `tools/difftest/remote_stub.py` in an always-409 mode: remote exits 1 with a message. | y |
| A14-B5 | low | `remote.rs:1983` (`i + j`), `:2006` (`j + i - k`), `:2476` (`(i + 1) & 0b11`), `:357` (`tr_getRatio(n as u64, d as u64)`) | Server-supplied i64 values are added unchecked (panic in debug, wrap in release) and negatives are cast to u64 (huge ratio). Upstream has signed-overflow UB and the same implicit conversion. | `saturating_add`/`checked_*` (print "Unknown" on None), `i.wrapping_add(1) & 3`, and clamp negatives to 0 before `tr_getRatio`. | Stub returns `haveValid = i64::MAX`, `haveUnchecked = 1`, `bandwidthPriority = i64::MAX`, `uploadedEver = -1`: `-i` prints with no panic. | y |
| A14-B6 | low | `remote.rs:2565-2566` (`print_file_list`) | `priorities[i]` and `wanteds[i]` panic when the server's `priorities`/`wanted` arrays are shorter than `files`. Upstream `at()` throws and terminates, so both crash. | Use `.get(i)` and print "?" (or skip the row) when it is missing. | Stub returns 2 files with 1 priority: `-l -f` (files) prints both rows with no panic. | y |
| A14-B7 | low | `remote.rs:4103-4112` (`filter_ids`, `r:` filter) | `-F r:abc` or `-F r:` panics through `assert!`, where it should report bad input. Upstream `std::stof` throws and terminates. | Parse with `arg.parse::<f32>()` (or a strtof-compatible prefix parser). On error print "Invalid ratio filter" and exit 1. This also removes the `libc::strtof` unsafe. | `-F r:abc -l` exits 1 with a message and no panic. | y |
| A14-B8 | low | `remote.rs:4999-5003` | A missing `TR_AUTH` with `-ne` prints an error and then `exit(0)`, so scripts see success. | `exit(EXIT_FAILURE)`. | Unset `TR_AUTH`, run `-ne -l`, assert exit code 1. | y |
| A14-B9 | low | `remote.rs:6688-6693` (`process_args` default arm) | An unrecognised getopt code (for example a missing required argument, `TR_OPT_ERR`) prints usage but leaves `status` at success, so the process exits 0. | `status |= EXIT_FAILURE` in that arm. | `transmission-remote -t` (no value) exits non-zero. | y |
| A14-B10 | low | `remote.rs:6805-6828` (`get_host_and_port_and_rpc_url`) | `[::1]:9091` keeps `[::1]:9091` as the host and drops the port. `host:abc` silently leaves the host at the default. | For a leading `[`, split at `]`, then take an optional `:port`. If a port does not parse, report an error. | `transmission-remote '[::1]:9091' -l` against a stub on ::1:9091 connects. `host:abc` exits 1. | y |
| A14-B11 | low | `create.rs:283-290` (`-s`) | `strtoul * KiB` and `*= KiB` wrap modulo 2^32: `-s 4194304` gives 0 (the default is used silently), and `-s 4194305` gives 1024 bytes. | Use `checked_mul` into u64, and reject values that overflow u32 or are not a power of two, with an error. | `create -s 4194304 dir` exits 1 with a message. `-s 2M` still gives 2 MiB pieces. | y |
| A14-B12 | low | `daemon.rs:1832-1843` | The `tr_sys_file_write` result is ignored, but the daemon still logs "Saved pidfile" and sets `pidfile_created`, so a short or failed write (ENOSPC) leaves an empty or partial pidfile that is reported as saved. | Check the write (and the close). On failure log the error, remove the file, and leave `pidfile_created = false`. | Unit-test a pidfile helper writing to `/dev/full`: it returns an error and reports no success. | y |
| A14-B13 | low | `daemon_posix.rs:225-232` (`cleanup_signals` closes `sigfd_` without resetting it), `daemon.rs:67-82` (`Drop` closes it again) | `sigfd_` is closed twice on every normal shutdown. Between the two closes, `tr_sessionSaveSettings`/`tr_sessionClose` (`daemon.rs:2050-2051`) open files that can reuse that number, so the second `close` can close an unrelated descriptor (or return EBADF). | Hold the descriptor as `Option<OwnedFd>` and `take()` it in `cleanup_signals`, which removes both raw `close` calls. | A unit test opens a pipe after `cleanup_signals`, drops the daemon, and asserts the pipe fd is still open (fcntl F_GETFD). | y |
| A14-B14 | low | `daemon.rs:1700-1709` (setup failure), `:1774-1784` (lock contended), `:1800-1808` ("Unreachable code") | These early `return 1` paths skip `event_base_free(ev_base_)`. The last one also leaves the session open and the signals set up. The process exits right after, so the effect is limited to leaks at exit and an unsaved session. | Comes for free with the RAII guards in the daemon rewrite: event base, signals and session as owned guards. | A daemon start against a held config-dir lock under ASan (`scripts/asan.sh`): no leak report. | y |
| A14-B15 | low | `daemon_posix.rs:51-54` (`set_system_error`) | The format string `"{}: {} ({}"` is missing the closing `)`, so the message prints as `fork() failed: ... (12`. | `"{}: {} ({})"`. DEV row (the text differs from upstream). | A unit test on `set_system_error` checks the exact message. | y |
| A14-B16 | low | `daemon_posix.rs:315-329` (`spawn`) | The `open("/dev/null")` result is not checked. When it fails (-1), `dup2(-1, ..)` fails silently and the daemonised process keeps the controlling terminal's stdio. | On -1, `set_system_error(error, errno, "open(/dev/null) failed")` and return false. Use a loop over the 3 fds. | Hard to provoke. Unit-test the extracted `redirect_stdio(path)` with a missing path: it returns an error. | y |

Already in A16 and cited (not duplicated): UB-remote-100 (`remote.rs:1786-1794`; its fix also removes the 2 `format_to_n` unsafe sites), UB-show-300 (`show.rs:381, 586`), UB-utils-002 (`libtransmission/src/utils.rs:1324-1335`, reached from `remote.rs:350`), UB-makemeta-003 (polled from `create.rs:603`).

## Unsafe removal

| where | removable | enabling refactor | dependencies |
|---|---|---|---|
| `daemon.rs` raw-receiver sites: `reconfigure`/`stop`/`start`/`reopen_log_file`/`report_status`/`periodic_update` (`:839-931`, `:1579-2109`, about 50 field derefs + 6 `unsafe fn`) and `tr_main` `:2199-2213` (3) | ~59 | Split `tr_daemon` into config (immutable after `init`) and runtime state `DaemonRt { ev_base, log_stream: Cell<..>, log_file_name: Option<CString>, seen_hup: Cell<bool>, session: Cell<*mut tr_session> }`, held in a `Box` with a stable address. Callbacks (signal, RPC, timer) get `&DaemonRt` through one trampoline cast each. Methods take `&self`. This replaces D-070..D-072/D-081 for the daemon. | libtransmission `tr_sessionSetRPCCallback` (raw `c_void` user data), libevent sys crate |
| `daemon.rs:493,530,553,565` (`&mut *ctor`), `:1928-1948` | 5 | A `CtorGuard` owning `*mut tr_ctor` with `Drop` -> `tr_ctorFree`, or better, `tr_ctorNew` returning `Box<tr_ctor>` | torrent_ctor area (`tr_ctorNew` returns a raw pointer from a safe fn) |
| `daemon.rs:441` (`unsafe { tr_getopt }`, unnecessary), create.rs:188,195, edit.rs:97 | 4 | Delete the blocks (they compile only because `unused_unsafe` is allowed) | none |
| optarg `cstr_to_sv` sites: daemon.rs:447 and 1244-1544 (10), create.rs:181, edit.rs:90, show.rs:337, remote.rs:4903 | ~14 | A safe `tr_getopt` wrapper over `&[CString]` that returns `Option<(i32, Option<&'a [u8]>)>` tied to argv's lifetime, shared by all 5 binaries | tr_getopt module (other area): its `pub fn tr_getopt(*const *const c_char, ..)` is itself a safe fn over raw pointers |
| `tr_strerror` reads: daemon.rs:861,1700,1986,2005,2030, daemon_posix.rs:53 | 6 | Have `tr_strerror` return `&'static [u8]` (or use `std::io::Error::from_raw_os_error`) | libtransmission utils (other area) |
| `daemon.rs:77` (Drop close), `daemon_posix.rs:230` | 2 | `Option<OwnedFd>` (A14-B13) | none |
| `daemon.rs:1834` (`getpid`), `:2043,2079` (`printf` of literals) | 3 | `std::process::id()`, and `bprint!` (same C stdout stream) | none |
| `daemon_posix.rs:116,209,243` (`unsafe fn`), `:86,95,339`, `:122,150,227` | 9 | The same `DaemonRt` refactor | as above |
| `remote.rs:5755-5870` (`targs`/`sargs`, 14), `:6197` (map-picker closure) | 15 | `enum Target<'a> { Torrent(&'a mut Map), Session(&'a mut Map) }` chosen before the match, and a plain fn `pick_args(&mut tadd, &mut tset, &mut sset, ..) -> &mut Map` | none |
| `remote.rs:4462,4628,4633,4657,4695,4705,4726` (`(*cfg)` reads) | 7 | The header callback writes into a frame-local `RefCell<Vec<u8>>` for the session id instead of into `RemoteConfig`. Copy it into `config` after `curl_easy_perform`, so `flush` keeps `&mut RemoteConfig` | none |
| `remote.rs:6781,6789,6860` (argv shift) | 3 | `Vec<Vec<u8>>` argv with `remove(1)` | the getopt wrapper above |
| `remote.rs:1037,1087,1094,1147,1791,1794,4109,4624` | 8 | `&CStr` param, `collect()` instead of `copy_n`, `is_ascii_digit`, a slice formatter for `format_date`, `str::parse::<f32>` (A14-B7), and `&[u8]` rpcurl | shim `format_to_n` (other area) |
| `show.rs:690,693` | 2 | mpsc channel (A14-B2) | none |
| `show.rs:755,763,766` | 3 | `tr_variantDictFindDict`/`DictChild`/`DictFindInt` returning `Option<&mut tr_variant>` | variant area (VARIANT-B1 rewrite) |
| `show.rs:859,866,897` | 3 | `app_opts.filename: Option<&'a [u8]>` | none |
| `create.rs:206` | 1 | A safe strtoul-compatible prefix parser (A14-B11) | none |
| `edit.rs:105` | 1 | Variant list/dict accessors returning `Option<&mut tr_variant>` | variant area |

What stays: the libevent calls (event_new/add/del/free, base new/free/dispatch/loopexit), signalfd/sigprocmask/fork/setsid/dup2/open/close, the libcurl calls and callback ABI (`remote.rs:1534-1619`, `4465-4686`), C `stdout`/`stderr` fflush/fwrite/fopen/fclose, and `tr_urlPercentEncode__2` (unsafe in web_utils). Collapsing the curl setopt calls into one `setopt_long` helper concentrates about 20 sites into 1 without removing the unsafety: count that as a funnel, not a removal.

## Rewrite candidates

1. **remote.rs (6,930 lines)**
   - Why rewrite beats patching: about 105 integer-coded getopt cases in `get_opt_mode` (`:766-1027`) and `process_args` (`:4873-6743`, depth 6). About 9 hand-built JSON-RPC envelopes (`:6408-6681`). 37 copies of the field-print pattern in `print_details` (`:1800-2468`). Duplicated limit, status and session blocks (`:3600-3680`, `:3811-3873`). The raw `targs`/`sargs`/`cfg` aliasing. Patching each item touches the same 3,000 lines several times.
   - Target design:
     - `enum Opt` produced by a typed getopt wrapper.
     - One static table `(Opt, mode mask, Target, key, ValueKind)` that drives the session-set and torrent-set arms, including the on/off pairs.
     - `send_request(method, params, id) -> Result<(), Exit>`.
     - `print_field(label, value)`, `yes_no`, `fmt_limit` helpers.
     - `flush` as a bounded loop (A14-B4).
     - Typed `Mode` bitflags and `IdMode` enum.
   - Risk: output bytes are the contract (scripts parse them). Option precedence, the TORRENT_ADD fall-through, and flush ordering are easy to change by accident.
   - What keeps behaviour identical: `tools/difftest/lib-remote.sh` with `remote_stub.py` (byte diff against reference transmission-remote), `scripts/rpc-diff.sh`, `docker-smoke`/`soak` scripts that drive remote, and new golden tests for every `-i`/`-l`/`-si`/`-st` printer against a recorded stub response.
2. **daemon (daemon.rs `parse_args` `:1049-1573`, `start` `:1669-2109`, plus daemon_posix.rs)**
   - Why rewrite beats patching: about 60 unsafe sites exist only because of the raw `*mut tr_daemon` receiver. `start` is a 440-line goto emulation (`'CLEANUP`) with manual teardown on 4 paths (A14-B14), and `parse_args` is a 50-arm integer switch.
   - Target design:
     - Owned `DaemonRt` with `Cell` fields (see Unsafe removal), with one trampoline per C callback.
     - `start` returns `Result<(), StartError>` and uses guards: `EventBase`, `SignalFd(OwnedFd)` + `SignalEvent`, `Session` (Drop saves and closes), `PidFile` (Drop removes).
     - `parse_args` uses a table `(opt, key, value)` for the about 20 boolean toggles, plus explicit arms for the rest.
     - `spawn`/`init` return `Result<ExitCode, tr_error>`.
   - Risk: shutdown ordering (save settings, then session close, then pidfile removal) and the re-entrancy of SIGHUP and RPC session-close during the loop.
   - What keeps behaviour identical: `scripts/docker-smoke.sh`, `real-torrent.sh`, `rpc-diff.sh`, `soak.sh` (SIGTERM shutdown, `Closing transmission session... done.`), `swarm.sh`, plus new daemon integration tests: `--dump-settings` golden output, pidfile create and remove, SIGHUP reload, and the lock-contended exit code.
3. **edit.rs announce-list walkers (`removeURL` `:262-390`, `replaceURL` `:409-497`, `announce_list_has_url` `:507-546`)**
   - Why rewrite beats patching: 3 copies of the index-driven tier/node walk at nesting depth 5, with remove-while-indexing.
   - Target design: one `for_each_tracker(&mut metainfo, |tier, node| -> Action)` (Keep, Replace(Vec), Remove) over `Option<&mut tr_variant>` accessors, a typed getopt enum, and `str`-free `replace` with an empty-needle guard (A14-B1).
   - Risk: low. The printed messages and tier-numbering order must stay the same.
   - What keeps behaviour identical: `tests/p6_u18_utils.rs`, `tests/p6_ud_edit.rs` (UB-edit-300/301), and new golden tests for `-r`, `-d`, `-a` on multi-tier fixtures.

## Rustification

- All 5 `main()`s hand-build NUL-terminated argv pointer arrays from CStrings (`create.rs:672-678`, `edit.rs:827-833`, `show.rs:936-942`, `remote.rs:6924-6929`, `daemon.rs:2222-2228`). remote casts const to `*mut c_char`, which is sound only because it rewrites pointer slots (`:6860`), not bytes. Replace these with a `&[CString]` getopt wrapper and `fn main() -> ExitCode`.
- The `&'static [u8]` optarg views (`create.rs:150-152,179-182`, `edit.rs:62-68,85-91`, `show.rs:161,337`) are sound only because `process::exit` runs no destructors. Give `app_options<'a>` a real lifetime.
- `extern "C" static stdout/stderr` is declared in 3 files (`create.rs:14-17`, `show.rs:19-22`, `daemon.rs:16-18`). Move it to a single `shim::cstdio::{flush_stdout, stderr}`.
- Daemon option table `daemon.rs:369-417` and the `match c` on code points (`:1088-1560`; DEV daemon.155). Use `b'a' as i32` constants or an `Opt` enum. The same applies in create.rs:228-318, edit.rs:184-231, show.rs:204-334 and remote.rs:766-1027/4912-6690.
- Out-params with a bool return: `parse_args(.., &mut dump_settings, &mut foreground, &mut exit_code)` (`daemon.rs:1049`), `init` (`:2115`), `spawn` (`daemon_posix.rs:243`), `setup_signals(&mut *mut event)` (`:116`), `parse_port_string(&mut u16)` (`remote.rs:6748`), `get_host_and_port_and_rpc_url` (6 out-params, `remote.rs:6777`). Return `Result`/`Option`/a struct instead.
- `LockPatience`/`LockRetryInterval` (`daemon.rs:1717-1719`): use `Duration`. Pull the do-while lock wait out into `wait_for_config_lock(deadline)`.
- Pidfile: replace `tr_sys_file_open` with integer flags and `0o666` (`daemon.rs:1827`) with `std::fs::OpenOptions` and a `PidFile` Drop guard (fixes A14-B12).
- `is_none()` then `unwrap()` chains (`remote.rs:1659-1664, 2495-2532, 2667-2675, 2815-2820, 2898-2903, 2993-3020, 3159-3163, 3576-3577`, `edit.rs:757-766`, `show.rs:725-731`): use `let-else` or tuple `if let`.
- Index `while` loops with `'cont:` labels (`remote.rs:1876-1887, 2546-2623, 2715-2753, 2824-2871, 3359-3394`, `show.rs:516-521, 547-579`, `create.rs:491-510`): use `for (i, x) in iter().enumerate()`.
- `match` on literal tracker-state and priority integers with `/* TR_* */` comments (`remote.rs:2075-2093, 2365-2436, 3224-3337, 2583-2601`): match the named constants.
- `remote.rs:733-734` (`numarg` calls `process::exit` inside a helper): return `Result` instead.
- daemon_posix uses Linux-only `signalfd` with no cfg gate. It is faithful to the reference configuration (`docs/phase2/w5-notes/T5l-1.md:10`; builds run in Docker per D-014), but state it explicitly with `#[cfg(target_os = "linux")]` and a `compile_error!` elsewhere instead of failing on a missing symbol.

## Simplification (DRY/YAGNI/KISS, complexity)

- Crate-wide lint allows (`utils lib.rs:3-24`, `daemon lib.rs:2-25`): `dead_code`, `unused_*`, `unused_unsafe`, `clippy::all`, `unsafe_op_in_unsafe_fn`. They hide the 4 unnecessary unsafe blocks and the dead constants below. Narrow them to the items that need them (nonstandard_style) once the rewrite lands.
- Dead constants: `SPEED_K_STR`, `MEM_M_STR` (`remote.rs:91,93`). The C macro concatenation was inlined into the option strings (`:432-661`), so the constants are unused. Either derive the strings from them or delete them.
- `daemon.rs:1,145` duplicate `use crate::*;`; `daemon.rs:14` `use libc;`; `daemon_posix.rs:36-37` double shim import; `utils lib.rs:31-37` `rustfmt::skip` on one-line mods; `daemon_posix.rs:305` commented-out `chdir` (keep only if it is a `//|` C++ line).
- `report_status` (`daemon.rs:896-906`) reads two speeds and does nothing (sd_notify is compiled out, DEV daemon.109). Make it a no-op without the 2 session calls, or gate it on a `systemd` feature.
- `daemon.rs:1796-1937`: `settings_.get_if__2().unwrap()` is re-derived 6 times. Bind it once after the `:1800` check (this is safe, since settings_ is not reassigned after `init`).
- 4 copies of the `tr_strerror` error message (`daemon.rs:1700,1986,2005,2030`) and 4 identical `printMessage__2` calls. Use `log_errno(msg, code)` and `print_err(msg)`.
- `daemon.rs:974-1047`: `utp`/`no_utp` share the `preferred_transports` lookup. Use one helper with a predicate. The same applies to `remote.rs:1260-1319` (`add_labels`/`set_preferred_transports`).
- `daemon_posix.rs:126-135, 319-325`: replace with loops over `[SIGINT,SIGTERM,SIGHUP]` and the 3 std fds.
- create.rs: `derive(Default)` (`:158-173`); 3 copies of the "Couldn't X: error" exit block (`:398-435, 644-657`); the `last.is_none() ||` term is redundant (`:607`).
- show.rs: run `compareSecondField` once as a three-way `Ordering` (also fixes UB-show-300).
- remote.rs: `ensure_sset`/`ensure_tset`/`ensure_tadd` (`:4765-4870`) become one `ensure_request(var, method, id, cap)`. The 8 weekday blocks (`:3700-3767`) become a `(mask, name)` table. Add a `yes_no` helper (12 sites), a `send_request` helper (9 sites), and drop the needless trailing `return`s.
- Complexity hot spots (rough branch counts): `process_args` (remote.rs:4873, about 110 arms), `get_opt_mode` (`:766`, about 105 patterns), `print_details` (`:1800`, about 75), `parse_args` (daemon.rs:1049, about 60), `print_session` (remote.rs:3400, about 50), `process_response` (`:4204`, about 40), `filter_ids` (`:3945`, about 30), `start` (daemon.rs:1669, about 25, depth 5), `showInfo` (show.rs:397, about 22), create `tr_main` (create.rs:344, about 22). The rewrites above cover all but the last two, which split cleanly into helpers.
- Tests (strengthen, never weaken): `p6_u18_utils.rs:206-217` asserts only `!success()` (a crash would pass), so also assert the usage text and exit code 1. `p6_ud_edit.rs:58` should check the exact announce-list bytes, as at `:48`. `run_transmission_show.rs:52-63, 145-148` swallows spawn and read errors, so `expect()` them so a failure names its cause. The `run_edit` helper is duplicated in `p6_u18_utils.rs:15` and `p6_ud_edit.rs:5`; move it to a shared `tests/common` module.

## TEST-ONLY candidates

None. Evidence: the three integration tests (`Cargo.toml [[test]]` entries for `run_transmission_show.rs`, `p6_ud_edit.rs`, `p6_u18_utils.rs`) only spawn the built binaries (`CARGO_BIN_EXE_*`) and import nothing from the `utils` library. There is no `#[cfg(test)]` module in `crates/utils/src/*.rs` or `crates/daemon/src` (grep `cfg(test)|mod tests`: no hits; the `use super::*` at `remote.rs:1550,4454` are the `flush_utils`/callback inner modules). The daemon crate has no tests, and no other crate references `daemon::`. Every non-test function is reachable from a binary `main`. The unused `SPEED_K_STR`/`MEM_M_STR` are dead, not test-only (see Simplification). The haiku `TEST-ONLY:` tags are all test helpers inside test files, which do not qualify (see Rejected).

## Rejected haiku claims

- daemon.rs.part2:1078 (tr_getopt with no unsafe block "will not compile"): `tr_getopt` is a safe Rust fn (`tr_getopt.rs:475`), and the crate builds in CI.
- daemon.rs.part2:1703 (file!/line! instead of `__FILE__`): the Rust location is the true source location of the message. It is not a defect.
- daemon.rs.part2:1864 (`unwrap` may panic): `settings_` is assigned only in `init` (`:2117`). `reconfigure` calls `tr_sessionSet` and never touches `settings_`, so the `:1800` check holds. Kept as a simplification item.
- daemon.rs.part2:1900 (`dir` lifetime into `Watchdir::create`): `create`/`create_generic` copy the path (`watchdir_base.rs:69` `dirname.to_vec()`).
- daemon.rs.part2:2226 (`args.len() as i32`): Linux ARG_MAX caps argc far below i32::MAX.
- daemon.rs.part2:1708, 1783, 1808: confirmed, merged into A14-B14 (not rejected, listed for traceability).
- daemon_posix.rs:140 (signals stay blocked after a signalfd failure): `start` then returns 1 and `tr_main` exits the process. No code runs afterwards that relies on those signals.
- daemon_posix.rs:146 and lib.rs:34 (no signalfd cfg gate): the port targets the Linux reference configuration with `HAVE_SYS_SIGNALFD_H` (`docs/phase2/w5-notes/T5l-1.md:10`, D-014). This is a portability statement, moved to Rustification.
- create.rs:180, edit.rs:85-91, show.rs:337 (`&'static` argv views): argv's CStrings live until `std::process::exit`, which runs no destructors. Sound today; moved to Rustification.
- create.rs:14-17,188,195 and edit.rs:97 and daemon.rs.part1:441 labelled "FFI-required": `tr_getopt`/`tr_getopt_usage` are safe Rust fns, so those unsafe blocks are unnecessary, not FFI (moved to Unsafe removal).
- edit.rs:564,590,602 (`announce` view after `dict_add_list`): the view points at the string's `Vec<u8>` heap buffer, which moving the map entry does not relocate. No live misuse. The root cause is the unbounded lifetime in VARIANT-B1 (A08).
- edit.rs:783,802 and :368: already fixed (UB-edit-300/301, 526ddde, tests in A16 section 2). Not open bugs.
- show.rs:690 (separate "formal data race" item): merged into A14-B2.
- transmission-remote.rs bin (6926 `*mut` cast): remote only rewrites pointer slots (`remote.rs:6860`) and never writes the bytes. Moved to Rustification.
- remote.rs.part1:1289 (`set_group` dangling): both callers pass argv (`:6091`) or a static (`:6099`). No live misuse. The root cause is VARIANT-B2 (A08).
- remote.rs.part2:1697,1711 (NaN prints "NaN"): the JSON reader has no NaN/Inf parsing (default rapidjson flags, `shim/rapidjson.rs:25-28`), so `recheck_progress` cannot be NaN.
- remote.rs.part3:3980 (embedded NUL in a filter): the filter comes from argv, and C strings cannot contain NUL.
- remote.rs.part4:4540,4546 tagged UB-remote-350: the bug is real but the tag is wrong. Re-filed as A14-B3; UB-remote-350 itself is NOT-A-BUG (A16).
- remote.rs.part4:4469-4652 (`curl_easy_setopt` results discarded): every option is a constant that the linked libcurl supports. The only failure is OOM, and a failed setup then surfaces from `curl_easy_perform` or the response code, which `flush` reports.
- remote.rs.part4:4558 (`curl_slist_append` NULL): OOM only. A missing header yields a 409, which the retry path handles (bounded once A14-B4 lands).
- remote.rs.part5:6370-6373,6725-6726 (tset flushed twice): `flush` ends with `var.clear()` (`remote.rs:4756`), so the final block finds no map and sends nothing.
- remote.rs.part5:6191-6197 (unbounded `&mut Map` lifetime): sound today (the three locals are distinct). Moved to Unsafe removal.
- p6_u18_utils.rs:206-217, p6_ud_edit.rs:58, run_transmission_show.rs:52-63,145-148 (filed as BUG?): these are test-strength issues, not product bugs. Moved to Simplification (strengthen).
- p6_u18_utils.rs:6,15,132,150; p6_ud_edit.rs:5; run_transmission_show.rs:9,141,152,177 (`TEST-ONLY:`): these are helpers inside test files. The category covers production functions only, and removing them would remove tests.
- create.rs:82-110 (const `Options` "fresh temporary per call", implied hazard): the temporary lives until the end of the call statement, and `tr_getopt` does not keep the pointer. Rustify only (`static`).
- daemon.rs.part1 BUG? "none": I agree for part 1, except for the module-level `sigfd_` double close (A14-B13), which spans `Drop` (part 1) and daemon_posix.

## Coverage

Finding files read (all 21 of the area):
- `docs/audit/files/crates/daemon/src/bin/transmission-daemon.rs.md`
- `docs/audit/files/crates/daemon/src/daemon.rs.part1.md`
- `docs/audit/files/crates/daemon/src/daemon.rs.part2.md`
- `docs/audit/files/crates/daemon/src/daemon_posix.rs.md`
- `docs/audit/files/crates/daemon/src/lib.rs.md`
- `docs/audit/files/crates/utils/src/bin/transmission-create.rs.md`
- `docs/audit/files/crates/utils/src/bin/transmission-edit.rs.md`
- `docs/audit/files/crates/utils/src/bin/transmission-remote.rs.md`
- `docs/audit/files/crates/utils/src/bin/transmission-show.rs.md`
- `docs/audit/files/crates/utils/src/create.rs.md`
- `docs/audit/files/crates/utils/src/edit.rs.md`
- `docs/audit/files/crates/utils/src/lib.rs.md`
- `docs/audit/files/crates/utils/src/remote.rs.part1.md` … `remote.rs.part5.md` (5 files)
- `docs/audit/files/crates/utils/src/show.rs.md`
- `docs/audit/files/crates/utils/src/tests/p6_u18_utils.rs.md`
- `docs/audit/files/crates/utils/src/tests/p6_ud_edit.rs.md`
- `docs/audit/files/crates/utils/src/tests/run_transmission_show.rs.md`

Ledger sweep: `UPSTREAM_BUGS.md` (grep `UB-(remote|show|edit|create|daemon|utils)-`, entries at `:763-815`), `DEVIATIONS.md` (grep daemon/edit/show/remote), `DECISIONS.md` (grep signalfd/platform), and `docs/audit/review/ledger-bugs.md` (cited ids).
