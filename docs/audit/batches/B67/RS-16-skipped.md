# RS-16 skipped items (B67, after round 2)

| item | module | reason |
|---|---|---|
| UNS-20 rest: the last `libc::dup2(2, 1)` | tools/difftest/src/common.rs `split_stdout` | std has no dup2 (accepted by the COORD). The three copies are now one: 3 -> 1 |
| UNS-20 rest: trait `unsafe fn periodic` and `search` | crates/libtransmission/src/tr_dht.rs, tests/dht_test.rs, tools/difftest/src/lib_dht.rs | both take a C callback (`dht_callback_t`) and its context pointer, which the library calls back with: a safe fn taking a caller-chosen fn pointer plus pointer would be unsound. `periodic` also needs the byte at `buflen` to be a NUL (outside a `&[u8]` of `buflen`). Making them safe needs the callback redesigned as a closure with a trampoline (`tr_dht_impl::callback` and its `//|` lines). get_nodes, ping_node, init, uninit are safe now: `unsafe fn` 6 -> 2 |
| EV_ET/EV_CLEAR/EV_SIGNAL allowlist entries | crates/tr-libevent-sys/build.rs | tried in round 1: bindings.rs changed (pub const EV_SIGNAL, EV_ET dropped); off limits (the libevent EV_* lines) |
| tr-dht-sys link.rs libc | crates/tr-dht-sys/tests/link.rs | needs a `libc` dev-dependency (Cargo.toml and Cargo.lock held) |
| panic message from the `catch_unwind` payload | tools/difftest main.rs, difftest-lib.rs, difftest-peer.rs | the record text is the panic hook's `PanicHookInfo` Display (location and message); a payload downcast drops the location and changes the text (and the non-`&str`/`String` case), so it is not byte-identical. The capture is written once in common.rs (`install_panic_hook`, `panic_text`) |
| `unhex` with `u8::from_str_radix` | tools/difftest difftest-lib.rs | `from_str_radix` accepts a leading `+`; the current check dies on it ("non-hex character in field"), so the error text and exit would change for such input |
| main.rs `v.index()` magic numbers | tools/difftest/src/main.rs | no typed variant is exposed by `tr_variant` yet (A08); nothing to match on |
| do_bitfield table of ops | tools/difftest difftest-peer.rs | not in the COORD's round-2 list; the ops draw from a shared `Reader` in order and each emits its own record line |
| session_modes.rs named owner for the tuple and `#[allow(dead_code)]` | tools/difftest session_modes.rs | not present any more in the file (no `allow(dead_code)`, no such tuple) |
| do_handshake split into setup, exchange and collect | tools/difftest session_modes.rs | not mechanical: about 15 locals (`sp`, `listener`, `out`, `io_cell`, `hs_cell`, `result`, `mediator`, flags) are shared by moved closures across the three parts; a split needs a state struct and re-derived borrows |
| MockMediator::new safe fn over a raw pointer | tools/difftest/src/lib_dht.rs | `unsafe fn` only moves the unsafe to the two callers; an owned EventBase wrapper is a new type used in 2 places for no removal |
| line-check scaffold error enum | tools/line-check/src/lib.rs | not in the round-2 list; changes the return type of the public `scaffold` |
| bindgen `header(path)` | crates/tr-libpsl-sys (already `header`), others use `header_contents` for a multi-header wrapper | miniupnpc and libutp include several headers or add flags through a generated wrapper; crcany and wildmat done |
| compose `cap_add: [NET_ADMIN]` move | docker/u11/compose.yml | changes privileges (the COORD: skip) |
| Dockerfiles, dockerignore | docker/dev, docker/reference | held (shared images) |
| docker/soak compose and entry | docker/soak | off limits (the user's soak) |
| `command -v perl` preflight | scripts/lib.sh, docker-ci.sh, docker-smoke.sh | new behaviour (the COORD: keep skipped) |
| difftest-parsers.sh hard-coded /w/target/difftest | scripts/difftest-parsers.sh | the paths sit inside single-quoted container scripts |
| soak.sh SVCS, .keep probe | scripts/soak.sh | user's soak, off limits |
| count-stubs/count-unsafe shared walk | scripts | bash vs python, different walks (count-unsafe skips -sys and shim) |
| real-torrent.sh start helper | scripts/real-torrent.sh | user acceptance test, off limits |
| upstream-watch.py hunk_range_old/new helper | scripts/upstream-watch.py | the review's two functions no longer exist: `hunk_range` is already the one helper for both sides |
