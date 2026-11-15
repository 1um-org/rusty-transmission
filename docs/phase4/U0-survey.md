# Phase 4 U0: survey

Checked 2026-11-15 on the host (macOS, Docker server 29.4.0, Docker Compose v5.1.2). Both images are aarch64. The host has no `timeout`, so every bounded command used `perl -e 'alarm N; exec @ARGV' <cmd>`. No build was started; nothing was pushed; no image was changed.

## 1. Reference image `rusty-transmission/reference:4.1.4`

- **Binaries.** Installed in `/usr/local/bin/`: `transmission-daemon`, `transmission-remote`, `transmission-create`, `transmission-show`, `transmission-edit`. Built copies remain in `/opt/transmission-build/daemon/transmission-daemon` and `/opt/transmission-build/utils/transmission-{create,edit,show,remote}`. Checked with `ls` inside the image.
- **Build tree kept.** Yes: `/opt/transmission-build` (CMake, `build.ninja`, `CMakeCache.txt`). Source kept: `/opt/transmission-src` (a `COPY` of `upstream/`).
- **Static libraries present** (checked with `find /opt/transmission-build -name '*.a'`):
  - `/opt/transmission-build/libtransmission/libtransmission.a`, and `libtransmission-app/libtransmission-app.a`
  - libevent: `third-party/libevent.bld/pfx/lib/libevent.a`
  - libdeflate: `third-party/libdeflate.bld/pfx/lib/libdeflate.a`
  - dht: `third-party/dht.bld/pfx/lib/libdht.a`
  - libutp: `third-party/libutp.bld/libutp.a`
  - libb64: `third-party/libb64.bld/src/libb64.a`
  - natpmp, miniupnpc, psl: under `third-party/*.bld/pfx/lib/`
  - crc32c (Madler crcany): `third-party/madler-crcany/libMadlerCrcany.a`
  - wildmat: `third-party/wildmat/libwildmat.a`
- **Headers.** Nothing is installed to `/usr/local/include` (empty). Use the source headers in `/opt/transmission-src/libtransmission/` and `/opt/transmission-src/third-party/`, plus the generated `pfx/include` directories under `/opt/transmission-build/third-party/*`.
- **Verified C++ driver: yes.** A 12-line program calling `tr_variant_serde::benc().parse()` and `to_string()` (from `libtransmission/variant.h`) compiles, links and runs in the image. Input `d3:bari1e3:fooli1ei2eee` round-trips to the same text. Build flags come from `ninja -t commands` on `variant.cc.o` and the daemon link line. The working script is below. Run it with `docker run --rm -v <dir>:/sp rusty-transmission/reference:4.1.4 sh /sp/build.sh`, where `<dir>` holds `probe.cc` and `build.sh`.

  `probe.cc`:
  ```cpp
  #include <iostream>
  #include <string_view>
  #include "libtransmission/variant.h"
  int main()
  {
      std::string_view const in = "d3:bari1e3:fooli1ei2eee";
      auto const v = tr_variant_serde::benc().parse(in);
      if (!v) { std::cerr << "parse failed\n"; return 1; }
      std::cout << tr_variant_serde::benc().to_string(*v) << "\n";
      return 0;
  }
  ```

  `build.sh` (paths relative to the image; `/sp` is the mounted directory):
  ```sh
  #!/bin/sh
  set -e
  B=/opt/transmission-build
  INC="-I/opt/transmission-src -I/opt/transmission-src/third-party/libutp/include -I/opt/transmission-src/third-party/libb64/include -I/opt/transmission-src/third-party/wildmat -I/opt/transmission-src/third-party/madler-crcany -isystem $B/third-party/libdeflate.bld/pfx/include -isystem /opt/transmission-src/third-party/fast_float/include -isystem $B/third-party/libpsl.bld/pfx/include -isystem $B/third-party/libnatpmp.bld/pfx/include -isystem $B/third-party/miniupnp/miniupnpc.bld/pfx/include -isystem $B/third-party/dht.bld/pfx/include -isystem /opt/transmission-src/third-party/rapidjson/include -isystem /opt/transmission-src/third-party/utfcpp/source -isystem /opt/transmission-src/third-party/wide-integer -isystem /opt/transmission-src/third-party/fmt/include -isystem /opt/transmission-src/third-party/small/include -isystem $B/third-party/libevent.bld/pfx/include"
  DEFS="-DFMT_HEADER_ONLY=1 -DFMT_USE_EXCEPTIONS=0 -DRAPIDJSON_HAS_STDSTRING=1 -DSMALL_DISABLE_EXCEPTIONS=1 -DWIDE_INTEGER_DISABLE_FLOAT_INTEROP -DWIDE_INTEGER_DISABLE_IOSTREAM -DWIDE_INTEGER_HAS_LIMB_TYPE_UINT64 -DWITH_OPENSSL -DWITH_UTP -DPOSIX -D__TRANSMISSION__ -DMINIUPNP_STATICLIB -DNATPMP_STATICLIB -DWITH_INOTIFY"
  c++ $DEFS $INC -std=gnu++17 -O1 -g /sp/probe.cc -o /sp/probe \
    $B/libtransmission/libtransmission.a $B/third-party/libevent.bld/pfx/lib/libevent.a $B/third-party/libdeflate.bld/pfx/lib/libdeflate.a \
    -lcurl $B/third-party/libpsl.bld/pfx/lib/libpsl.a $B/third-party/libnatpmp.bld/pfx/lib/libnatpmp.a $B/third-party/miniupnp/miniupnpc.bld/pfx/lib/libminiupnpc.a $B/third-party/dht.bld/pfx/lib/libdht.a $B/third-party/libutp.bld/libutp.a $B/third-party/libb64.bld/src/libb64.a -lm $B/third-party/wildmat/libwildmat.a $B/third-party/madler-crcany/libMadlerCrcany.a -lssl -lcrypto -lpthread
  /sp/probe
  ```

  Link notes: libcurl, libssl and libcrypto are dynamic (`/usr/lib/aarch64-linux-gnu/*.so`). The rest are static. Compile with `-std=gnu++17`, as upstream does.

- **Daemon starts and answers RPC: yes.** Inside a container, `transmission-daemon -f -g /tmp/cfg -w /tmp/dl -p 9091 -T` started. A POST to `/transmission/rpc` without a session id returned 409 with `X-Transmission-Session-Id`. `session-get` with that id returned `result: success`, version `4.1.4 (0)`. SIGTERM shut it down cleanly ("Closing transmission session... done."). The web UI was not checked.
- **python3 in the reference image: yes**, `/usr/bin/python3` 3.13.5.

## 2. Daemon run check (method)

Probe: one `docker run --rm` that started the daemon in the foreground of a `sh` script, waited 4 s, ran a `python3 -I` script (urllib, 409 then `session-get`), sent TERM and printed the log tail. No container was left behind.

## 3. Dev image `rusty-transmission/dev:latest`

- **Toolchain.** `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`, `rustup 1.29.3`. One toolchain: `1.100.0-aarch64-unknown-linux-gnu` (default). Installed components: cargo, clippy, rust-std, rustc, rustfmt. clang 19.1.7, python3 3.13.5 (`/usr/bin/python3`), cmake and ninja from apt.
- **Nightly: no.** `rustup toolchain list` shows only 1.100.0.
- **miri: no.** `cargo miri --version` fails with "the 'miri' component ... is not available for the '1.100.0' toolchain".
- **rust-src: no** (not in the installed component list).
- **ASan (`-Zsanitizer=address`): not usable** on the installed stable toolchain. It needs nightly (or the `RUSTC_BOOTSTRAP` hack, which is not recommended).
- **Network.** The container reaches `https://static.rust-lang.org` (HTTP 200 for `channel-rust-nightly.toml.sha256`). I did not install anything. Side effect to note: `cargo +nightly -V` made rustup try to sync a nightly channel; the toolchain list was unchanged afterwards, so nothing was installed. Installing nightly with miri and rust-src is therefore possible, but it is a deliberate step the COORD must take.
- **python3: yes** in both images (3.13.5).

## 4. Rust binaries and the smoke script

- **Crates and bins.**
  - `crates/daemon` (package `daemon`): bin `transmission-daemon` (`crates/daemon/src/bin/transmission-daemon.rs`).
  - `crates/utils` (package `utils`): bins `transmission-create`, `transmission-edit`, `transmission-show`, `transmission-remote` (`crates/utils/src/bin/*.rs`). Also test target `run_transmission_show`.
  - `crates/libtransmission` has one extra bin, `subprocess-test`.
- **Build and run in `scripts/smoke-webui.sh`.** The script re-executes itself in the dev container via `scripts/dev.sh env IN_CONTAINER=1 PROFILE=... bash /w/scripts/smoke-webui.sh`. Inside:
  - build: `cargo build [--release] -p daemon -p utils` (`timeout 3000`; output piped to `tail -3 || true`, so a build failure does not stop the script; it then fails on the missing binaries).
  - run: `$B/transmission-daemon -f -g $W/cfg -w $W/dl -p 9091 -T --no-auth`, with `TRANSMISSION_WEB_HOME=$W/web` (a copy of `upstream/web/public_html`), and `$B/transmission-remote` for the CLI checks. `$B` is `/w/target/linux/$PROFILE`.
- **Where binaries land.** `CARGO_TARGET_DIR=/w/target/linux` is set by `scripts/dev.sh`, so on the host: `<repo>/target/linux/debug/` (default) or `<repo>/target/linux/release/` (`PROFILE=release`). `transmission-create`, `-edit` and `-show` are built by the same `-p utils` but the smoke script does not run them.
- **Build lock.** `scripts/dev.sh` takes no lock. The D-064 lock (`cargo.lock`, D-104) is a COORD convention outside the scripts.

## 5. Docker

- **`docker compose version`: yes** on the host, v5.1.2.
- **Bridge networking: yes.** A user-defined network; a container from the reference image ran `python3 -m http.server 8765`; a `debian:stable-slim` container on the same network resolved it by name and got `HTTP/1.0 200 OK` over `/dev/tcp`. Container and network were removed afterwards.

## 6. Upstream test assets (`upstream/tests/`)

| Kind | Count | Where |
| --- | --- | --- |
| `.torrent` | 26 | 19 in `tests/libtransmission/assets/`, 7 in `tests/utils/assets/` |
| `.magnet` | 1 | `tests/libtransmission/assets/archlinux-2025.05.01-x86_64.iso.magnet` |
| `.show` (transmission-show expected output) | 7 | `tests/utils/assets/` |
| `.added`, `.dirs`, `.cmd` | 1 each | `tests/libtransmission/assets/` (`.torrent.added`, `user-dirs.dirs`), `subprocess-test-script.cmd` |
| `.benc` files | 0 | none |
| `.json` files | 0 | none under `upstream/tests/` (the `.json` files under `upstream/macosx` are Xcode metadata) |
| Inline benc/JSON corpora | in sources | `tests/libtransmission/benc-test.cc`, `json-test.cc` (9 `TEST` lines), `variant-test.cc` (32 `TEST` lines); `tests/assets/benc2cpp.py` converts benc to C++ literals |

Useful parser corpora: the 26 `.torrent` files (including the bad cases `bad-pieces-key`, `bad-utf8-path`, `dup-files`, `invalid-pieces-length`, `too-few-pieces`, `too-many-pieces`, and the v2 hybrid files in `utils/assets`), the magnet file, and the `.show` files for the show output. Benc and JSON corpora are inline in the test sources, so a fuzz or differential harness must extract them (or write new ones).

## Verification log

- `ls`/`find` on both images, `ninja -t commands`, `grep` on `upstream/tests/`, `rustup`/`cargo` version and component queries, one daemon RPC run, one bridge-network run, one C++ compile-and-run. All on the images named above. No file in the repo was edited except the two new `docs/phase4/` files.
