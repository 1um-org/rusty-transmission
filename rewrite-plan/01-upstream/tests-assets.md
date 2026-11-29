# Upstream 4.1.4 Test Suites & Assets Inventory

Single source of truth for the upstream C++ test suites (`upstream/tests/libtransmission/`, `upstream/tests/utils/`)
and fixture assets (`upstream/tests/libtransmission/assets/`, `upstream/tests/utils/assets/`). For how the pure-Rust
rewrite maps and executes these suites, see [upstream-differential.md](../06-verification/upstream-differential.md).

## 1. Rollup (`58` Suites / `59` `.cc` Files, `544` `TEST*` Macros)

- **`upstream/tests/libtransmission/CMakeLists.txt`**: `59` `.cc` files total:
  - **`57` compiled test suites** (`CMakeLists.txt:7-65`, target `libtransmission-test`): **`540` `TEST*` macros**.
  - **`1` compiled helper binary** (`CMakeLists.txt:106-118`, `subprocess-test-program.cc`): `0` `TEST*` macros.
  - **`1` uncompiled suite** (`dns-test.cc`, omitted from `CMakeLists.txt`): **`4` `TEST*` macros**.
  - **Combined (`tests/libtransmission/`)**: `58` suites / `59` `.cc` files = **`544` `TEST*` macros** (`540 + 4`),
    including `10` `DISABLED_*` tests, `6` conditional `GTEST_SKIP()` sites, and `5` `INSTANTIATE_TEST_SUITE_P` suites.
- **`upstream/tests/utils/CMakeLists.txt`**: `0` `.cc` / `0` `TEST*` macros; defines `6` active `AddShowTest(...)`
  cases (`1` commented-out: `transmission-show-bittorrent-v2`) via `run_transmission_show.cmake` over `14` asset files.

| File (`upstream/tests/libtransmission/`) | Status | `TEST*` | Kind(s) | Notes (`DISABLED_*` / `GTEST_SKIP` / Param) |
|---|---|---:|---|---|
| `announce-list-test.cc` | compiled | 33 | `TEST_F` | — |
| `announcer-test.cc` | compiled | 7 | `TEST_F` | — |
| `announcer-udp-test.cc` | compiled | 13 | `TEST_F` | — |
| `api-compat-test.cc` | compiled | 3 | `TEST_F` | — |
| `benc-test.cc` | compiled | 2 | `TEST_F` | — |
| `bitfield-test.cc` | compiled | 9 | `TEST` | — |
| `block-info-test.cc` | compiled | 9 | `TEST_F` | — |
| `blocklist-test.cc` | compiled | 2 | `TEST_F` | — |
| `buffer-test.cc` | compiled | 3 | `TEST_F` | — |
| `clients-test.cc` | compiled | 3 | `TEST` | — |
| `completion-test.cc` | compiled | 16 | `TEST_F` | — |
| `config-dir-lock-test.cc` | compiled | 7 | `TEST_F` | — |
| `copy-test.cc` | compiled | 1 | `TEST_F` | — |
| `crypto-test.cc` | compiled | 9 | `TEST`, `TEST_P` | `CryptoRandBufferTest` x`4` sizes |
| `dht-test.cc` | compiled | 12 | `TEST_F` | — |
| `dns-test.cc` | uncompiled | 4 | `TEST_F` | Not in `CMakeLists.txt` |
| `error-test.cc` | compiled | 1 | `TEST` | — |
| `file-piece-map-test.cc` | compiled | 5 | `TEST_F` | — |
| `file-test.cc` | compiled | 19 | `TEST_F` | — |
| `getopt-test.cc` | compiled | 20 | `TEST_F` | — |
| `handshake-test.cc` | compiled | 6 | `TEST_F` | — |
| `history-test.cc` | compiled | 1 | `TEST` | — |
| `ip-cache-test.cc` | compiled | 5 | `TEST_F` | `2` `GTEST_SKIP()` (no v4/v6 source IP) |
| `json-test.cc` | compiled | 7 | `TEST_P` | `JSONTest` x`4` locales; `1` `GTEST_SKIP()` |
| `lpd-test.cc` | compiled | 4 | `TEST_F` | `3` `DISABLED_*` |
| `magnet-metainfo-test.cc` | compiled | 3 | `TEST_F` | — |
| `makemeta-test.cc` | compiled | 13 | `TEST_F` | — |
| `move-test.cc` | compiled | 2 | `TEST_F`, `TEST_P` | `IncompleteDirTest` x`3` path pairs |
| `net-test.cc` | compiled | 31 | `TEST_F` | — |
| `open-files-test.cc` | compiled | 10 | `TEST_F` | — |
| `peer-mgr-wishlist-test.cc` | compiled | 41 | `TEST_F` | — |
| `peer-msgs-test.cc` | compiled | 1 | `TEST` | — |
| `platform-test.cc` | compiled | 8 | `TEST_F` | — |
| `quark-test.cc` | compiled | 2 | `TEST_F` | — |
| `remove-test.cc` | compiled | 6 | `TEST_F` | — |
| `rename-test.cc` | compiled | 3 | `TEST_F` | — |
| `resume-test.cc` | compiled | 13 | `TEST_F` | — |
| `rpc-test.cc` | compiled | 20 | `TEST_F` | `2` `DISABLED_*` |
| `serializer-tests.cc` | compiled | 15 | `TEST_F` | — |
| `session-alt-speeds-test.cc` | compiled | 3 | `TEST_F` | — |
| `session-test.cc` | compiled | 12 | `TEST_F` | `2` `GTEST_SKIP()` (`__sun` / setup copy) |
| `settings-test.cc` | compiled | 31 | `TEST_F` | — |
| `strbuf-test.cc` | compiled | 12 | `TEST_F` | — |
| `subprocess-test-program.cc` | helper | 0 | — | Helper binary `subprocess-test` |
| `subprocess-test.cc` | compiled | 6 | `TEST_P` | `SubprocessTest` (`1` POSIX / `2` Win32) |
| `timer-test.cc` | compiled | 11 | `TEST_F` | `4` `DISABLED_*` |
| `torrent-files-test.cc` | compiled | 8 | `TEST_F` | — |
| `torrent-magnet-test.cc` | compiled | 2 | `TEST_F` | — |
| `torrent-metainfo-test.cc` | compiled | 13 | `TEST_F` | `1` `GTEST_SKIP()` (Apple Clang UTF-8) |
| `torrent-queue-test.cc` | compiled | 3 | `TEST_F` | — |
| `torrent-test.cc` | compiled | 5 | `TEST_F` | — |
| `torrents-test.cc` | compiled | 5 | `TEST_F` | — |
| `tr-peer-info-test.cc` | compiled | 2 | `TEST_F` | — |
| `utils-test.cc` | compiled | 14 | `TEST_F` | — |
| `values-test.cc` | compiled | 4 | `TEST_F` | — |
| `variant-test.cc` | compiled | 32 | `TEST_F` | — |
| `watchdir-test.cc` | compiled | 4 | `TEST_P` | `WatchDirTest` x`2`; `1` `DISABLED_*` |
| `web-test.cc` | compiled | 3 | `TEST_F` | — |
| `web-utils-test.cc` | compiled | 5 | `TEST_F` | — |

- **`INSTANTIATE_TEST_SUITE_P` expansions (`5` suites)**: `CryptoRandBufferTest` (`32, 100, 1024, 3000`), `JSONTest`
  (`"C"`, `"da_DK.UTF-8"`, `"fr_FR.UTF-8"`, `"ru_RU.UTF-8"`), `IncompleteDirTest` (`3` subdir/sibling pairs),
  `SubprocessTest` (`subprocess-test` on POSIX; `.exe` + `.cmd` on Win32), `WatchDirTest` (`NATIVE`, `GENERIC`).

## 2. `DISABLED_*` (`10`) & `GTEST_SKIP()` (`6`) Sites

- **`DISABLED_*` (`10` cases)**:
  - `lpd-test.cc` (`3`): `DISABLED_CanAnnounceAndRead`, `DISABLED_canMultiAnnounce`,
    `DISABLED_DoesNotReannounceTooSoon`.
  - `rpc-test.cc` (`2`): `DISABLED_wellFormedFreeSpace`, `DISABLED_wellFormedLegacyFreeSpace`.
  - `timer-test.cc` (`4`): `DISABLED_restartWithDifferentInterval`, `DISABLED_restartWithSameInterval`,
    `DISABLED_repeatingThenSingleShot`, `DISABLED_singleShotStop`.
  - `watchdir-test.cc` (`1`): `DISABLED_retry`.
- **`GTEST_SKIP()` (`6` sites)**:
  - `ip-cache-test.cc:181,205`: skips `globalSourceIPv4`/`globalSourceIPv6` if host lacks a route/address.
  - `json-test.cc:39`: skips parameterized locale if `tr_locale_set_global(locale_str)` fails on host.
  - `session-test.cc:235` (`#ifdef __sun` in `sessionId`), `session-test.cc:368` (if asset copy to `torrents/` fails).
  - `torrent-metainfo-test.cc:259` (`#if defined(__APPLE__) && defined(__clang__)` in `utf8Test`).

## 3. Upstream Test Assets (`22` Core + `14` Utils)

### 3.1 `upstream/tests/libtransmission/assets/` (`22` Files)

| Asset Filename | Bytes | Role |
|---|---:|---|
| `Android-x86 8.1 r6 iso.torrent` | 69091 | Metainfo test fixture |
| `alice_in_wonderland_librivox_archive.torrent` | 38005 | Multi-file metainfo fixture |
| `archlinux-2025.05.01-x86_64.iso.magnet` | 95 | Magnet file fixture |
| `archlinux-2025.05.01-x86_64.iso.torrent` | 47567 | Metainfo fixture |
| `bad-pieces-key.torrent` | 1141 | Corrupt metainfo (`pieces` wrong type) |
| `bad-utf8-path.torrent` | 263 | Non-UTF-8 path sanitization fixture |
| `debian-11.2.0-amd64-DVD-1.iso.torrent` | 74904 | Metainfo fixture |
| `debian-11.2.0-amd64-DVD-1.iso.torrent.added` | 0 | Watchdir `.added` marker fixture |
| `dup-files.torrent` | 569 | Duplicate sanitized subpath fixture |
| `dup-pieces-key.torrent` | 600 | Duplicate bencode `pieces` key fixture |
| `empty-pieces-key.torrent` | 241 | Empty `pieces` key fixture |
| `gimp-2.10.32-1-arm64.dmg.torrent` | 2166 | Metainfo fixture |
| `invalid-pieces-length.torrent` | 568 | `pieces` length mod 20 != 0 fixture |
| `missing-pieces-key.torrent` | 1130 | Missing `pieces` key fixture |
| `perfect-pieces.torrent` | 569 | Valid synthetic `pieces` fixture |
| `too-few-pieces.torrent` | 569 | Short `pieces` fixture |
| `too-many-pieces.torrent` | 569 | Oversize `pieces` fixture |
| `ubuntu-18.04.6-desktop-amd64.iso.torrent` | 192178 | Metainfo fixture |
| `ubuntu-20.04.4-desktop-amd64.iso.torrent` | 258178 | Metainfo fixture |
| `user-dirs.dirs` | 641 | XDG `XDG_DOWNLOAD_DIR` platform fixture |
| `webseed-getright-list.torrent` | 287 | GetRight `url-list` list fixture |
| `webseed-getright-string.torrent` | 260 | GetRight `url-list` string fixture |

### 3.2 `upstream/tests/utils/assets/` (`14` Files = `7` `.torrent` + `7` `.show` Pairs)

`tests/utils/CMakeLists.txt:13-19` runs `transmission-show` (`LC_ALL=en_US.UTF-8`, `TZ=UTC` in
`run_transmission_show.cmake:17,21`) for `6` pairs below and comments out `bittorrent-v2-test`.

| Basename (`<name>.torrent` + `<name>.show`) | `.torrent` B | `.show` B | CMake `AddShowTest` Status |
|---|---:|---:|---|
| `Inner_Sanctum_movie_archive` | 26688 | 2880 | Active (`transmission-show-inner-sanctum`) |
| `Thor_and_the_Amazon_Women.avi` | 30239 | 478 | Active (`transmission-show-thor`) |
| `bitcomet.utf-8.special` | 638 | 500 | Active (`transmission-show-bitcomet-path.utf8`) |
| `bittorrent-v2-hybrid-test` | 91581 | 1504 | Active (`transmission-show-bittorrent-v2-hybrid-test`) |
| `bittorrent-v2-test` | 13592 | 1071 | Disabled (`# disabled AddShowTest(...)`) |
| `hybrid-single-ubuntu-20.04.3-desktop-amd64.iso` | 609737 | 527 | Active (`transmission-show-ubuntu-hybrid`) |
| `ubuntu-20.04.3-desktop-amd64.iso` | 234738 | 563 | Active (`transmission-show-ubuntu`) |
