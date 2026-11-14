# C++ reference (oracle): Transmission 4.1.4

Built from `upstream/` (commit a6d907d9ea2313143af714d7830feb6c1b60b84c, D-001). Do not delete or prune the image: Phase 4 uses it as the oracle.

## Image
- Tag: `rusty-transmission/reference:4.1.4`
- ID: `sha256:1c38d3cb4e968a8541c8ff1ad279aa19610aca89d480ffe7ef6c06679a15e08b` (3.35 GB; includes build tree, sources, debug info)
- Base: `debian:trixie-slim@sha256:a72b4433de1cf7d6bae0c4cee74d0547f58601a643b3375f070c51600d63b6b2` (Debian 13.7)
- Toolchain: gcc 14.2.0 (Debian 14.2.0-19), cmake/ninja from trixie; OpenSSL 3.5.7-1~deb13u3; libcurl 8.14.1-2+deb13u7
- Tarball: `artifacts/reference-4.1.4.tar.gz` (git-ignored, 929 MB): `docker save rusty-transmission/reference:4.1.4 | gzip > artifacts/reference-4.1.4.tar.gz`
- Layout inside: `/opt/transmission-src` (source), `/opt/transmission-build` (build tree, tests under `tests/`), binaries in `/usr/local/bin` (`transmission-daemon`, `-remote`, `-create`, `-edit`, `-show`), web UI in `/usr/local/share/transmission/public_html`.

## Build command (repo root)
    docker build -f docker/reference/Dockerfile -t rusty-transmission/reference:4.1.4 .
Build excludes: `docker/reference/Dockerfile.dockerignore`. Compile uses `-j4` (`--build-arg JOBS=N`).

CMake options: `-G Ninja -DCMAKE_BUILD_TYPE=RelWithDebInfo -DCMAKE_INSTALL_PREFIX=/usr/local -DENABLE_DAEMON=ON -DENABLE_UTILS=ON -DENABLE_TESTS=ON -DENABLE_GTK=OFF -DENABLE_QT=OFF -DENABLE_MAC=OFF -DENABLE_CLI=OFF -DENABLE_NLS=OFF -DINSTALL_DOC=OFF -DINSTALL_WEB=ON -DREBUILD_WEB=OFF -DWITH_CRYPTO=openssl -DWITH_SYSTEMD=OFF -DUSE_SYSTEM_{EVENT2,DEFLATE,DHT,MINIUPNPC,NATPMP,UTP,B64,PSL}=OFF`. Header-only libs (fmt, rapidjson, small, fast_float, utfcpp, wide-integer) and googletest come from `upstream/third-party` (no system option exists / used). The final Dockerfile layer installs locales da_DK, fr_FR, ru_RU (UTF-8) because upstream `JSONTest` skips cases without them; this is an environment fix only.

## Web UI
Upstream 4.1.4 ships prebuilt assets in tree (`upstream/web/public_html`, incl. `transmission-app.js`/`.css`). `REBUILD_WEB` (needs npm + network) is OFF; `INSTALL_WEB=ON` installs them. Smoke test: the daemon in the image serves `/transmission/web/` (HTTP 200) and `transmission-app.js` (113029 bytes).

## Test commands
    reference/run-tests.sh            # run1 + run2; writes reference/xml/<run>/*.xml and reference/logs/
Per run, in a plain `docker run --rm` (default bridge network, no special flags): each gtest binary (`libtransmission-test`, `libtransmission-app-test`) run from its build dir with `--gtest_output=xml:`, then `ctest --output-on-failure -j1 --timeout 300` in `/opt/transmission-build`. `subprocess-test` is a helper binary for `libtransmission-test`, not a test suite. ctest also covers 6 `transmission-show-*` script tests (recorded in results.tsv as binary `ctest-script`).

## Results (two runs)
- 629 ctest entries / rows in `results.tsv`: **617 PASS, 0 FAIL, 12 SKIP, 0 flaky** (identical in both runs; ctest: 100% passed of 618 runnable).
- `pass-list.txt`: 617 entries `binary:Suite.Test` (passed in both runs).
- Skips (all explained):
  - `IPCacheTest.globalSourceIPv6`: `GTEST_SKIP`, container has no global IPv6 route/address (verified also with `--sysctl net.ipv6.conf.all.disable_ipv6=0`: still no global source address). Environment; would need an IPv6-enabled docker network.
  - 11 `DISABLED_` tests upstream (LpdTest x3, RpcTest free-space x2, TimerTest x4, WatchDirTest.retry x2 parametrised): disabled in source, never run.
- Failures: none.
- Before adding locales in the image, 22 JSONTest locale cases skipped; now they run and pass.
