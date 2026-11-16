# Upstream watch: 4.1.4 -> origin/4.1.x

- From: `4.1.4` = `a6d907d9ea2313143af714d7830feb6c1b60b84c`
- To: `origin/4.1.x` = `53ae3d6a2e0738bb96948e1825bb947cb943ea9d` (commit date 2026-11-11)
- Generated: 2026-11-16 by `scripts/upstream-watch.py`
- Changed files: 50
- By status: applies 22, defer 0, new 0, out-of-scope 26, out-of-scope (not ported at baseline) 0, out-of-scope (build) 2, assets (reused in place from upstream/; verify tests still pass) 0
- Hunks in ledgered files: 82 (mapped 82, unmapped 0)

Hunk mapping uses the `//@ upstream:` and `//|` markers in each Rust file; `ins@N` means insert before Rust line N; `?` means no mapping (see note).

## Per-module work list

### `crates/daemon/src/daemon_posix.rs`

- `daemon/daemon-posix.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `daemon/daemon-posix.cc` | 29 | 29 | -1/+1 | 50-53 | `-    error.set(code, fmt::format("{:s}: {:s} ({:d}", message, tr_strerror(cod...` |
| `daemon/daemon-posix.cc` | 173-180 | (none, after 172) | -8/+0 | 304-311 | `-        /*` |

### `crates/libtransmission/src/announce_list.rs`

- `libtransmission/announce-list.cc` - **applies** (git M)
- `libtransmission/announce-list.h` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/announce-list.cc` | 16 | (none, after 15) | -1/+0 | 319-320 | `-#include "libtransmission/error.h"` |
| `libtransmission/announce-list.cc` | 273-306 | (none, after 271) | -34/+0 | 780-835 | `-bool tr_announce_list::save(std::string_view torrent_file, tr_error* error) ...` |
| `libtransmission/announce-list.h` | 21 | (none, after 20) | -1/+0 | 35-36 | `-struct tr_error;` |
| `libtransmission/announce-list.h` | 129-130 | (none, after 127) | -2/+0 | 250-252 | `-    bool save(std::string_view torrent_file, tr_error* error = nullptr) const;` |

### `crates/libtransmission/src/open_files.rs`

- `libtransmission/open-files.cc` - **applies** (git M)
- `libtransmission/open-files.h` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/open-files.cc` | 33 | 33 | -1/+1 | 223 | `-bool preallocate_file_sparse(tr_sys_file_t fd, uint64_t length, tr_error* er...` |
| `libtransmission/open-files.cc` | 42 | 42 | -1/+1 | 237 | `-    if (tr_sys_file_preallocate(fd, length, TR_SYS_FILE_PREALLOC_SPARSE, &lo...` |
| `libtransmission/open-files.cc` | (none, after 48) | 49-63 | -0/+15 | ins@249 | `+    if (!tr_error_is_enospc(local_error.code()))` |
| `libtransmission/open-files.cc` | 56-57 | 71 | -2/+1 | 259-260 | `-        if (tr_sys_file_write_at(fd, &Zero, 1, length - 1, nullptr, &local_e...` |
| `libtransmission/open-files.cc` | 73 | 87 | -1/+1 | 289 | `-bool preallocate_file_full(tr_sys_file_t fd, uint64_t length, tr_error* error)` |
| `libtransmission/open-files.cc` | 82 | 96 | -1/+1 | 303 | `-    if (tr_sys_file_preallocate(fd, length, 0, &local_error))` |
| `libtransmission/open-files.cc` | 208 | 222 | -1/+1 | 513-514 | `-            success = preallocate_file_full(fd, file_size, &error);` |
| `libtransmission/open-files.cc` | 213 | 227 | -1/+1 | 521-522 | `-            success = preallocate_file_sparse(fd, file_size, &error);` |
| `libtransmission/open-files.h` | (none, after 13) | 14 | -0/+1 | ins@23 | `+#include <functional>` |
| `libtransmission/open-files.h` | (none, after 33) | 35-41 | -0/+7 | ins@62 | `+    using Preallocate = std::function<bool(tr_sys_file_t, uint64_t, int, tr_...` |
| `libtransmission/open-files.h` | (none, after 77) | 86 | -0/+1 | ins@154 | `+    Preallocate const preallocate_;` |

### `crates/libtransmission/src/peer_mgr.rs`

- `libtransmission/peer-mgr.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/peer-mgr.cc` | 1936-1939 | (none, after 1935) | -4/+0 | 5112-5118 | `-    auto const peers = tor->swarm->peers;` |
| `libtransmission/peer-mgr.cc` | (none, after 1940) | 1937 | -0/+1 | ins@5122 | `+    auto const& peers = tor->swarm->peers;` |
| `libtransmission/peer-mgr.cc` | (none, after 1942) | 1940-1942 | -0/+3 | ins@5126 | `+` |
| `libtransmission/peer-mgr.cc` | 1947 | 1947 | -1/+1 | 5130-5132 | `-        [&now, &now_msec](auto const& peer) { return peer_stat_helpers::get_...` |

### `crates/libtransmission/src/rpcimpl.rs`

- `libtransmission/rpcimpl.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/rpcimpl.cc` | 1196 | 1196-1200 | -1/+5 | 2086-2087 | `-    tor->set_announce_list(std::move(ann));` |
| `libtransmission/rpcimpl.cc` | 1223 | 1227-1231 | -1/+5 | 2134-2135 | `-    tor->set_announce_list(std::move(ann));` |
| `libtransmission/rpcimpl.cc` | 1247 | 1255-1259 | -1/+5 | 2174-2175 | `-    tor->set_announce_list(std::move(ann));` |

### `crates/libtransmission/src/tests/announce_list_test.rs`

- `tests/libtransmission/announce-list-test.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `tests/libtransmission/announce-list-test.cc` | 6 | (none, after 5) | -1/+0 | 9-10 | `-#include <algorithm> // std::equal` |
| `tests/libtransmission/announce-list-test.cc` | 8 | (none, after 6) | -1/+0 | 13-15 | `-#include <cstdio>` |
| `tests/libtransmission/announce-list-test.cc` | 12 | (none, after 9) | -1/+0 | 22-23 | `-#include <vector>` |
| `tests/libtransmission/announce-list-test.cc` | 19-22 | (none, after 15) | -4/+0 | 34-41 | `-#include <libtransmission/error.h>` |
| `tests/libtransmission/announce-list-test.cc` | 353-414 | (none, after 345) | -62/+0 | 677-784 | `-TEST_F(AnnounceListTest, save)` |

### `crates/libtransmission/src/tests/open_files_test.rs`

- `tests/libtransmission/open-files-test.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `tests/libtransmission/open-files-test.cc` | (none, after 16) | 17 | -0/+1 | ins@28 | `+#include <libtransmission/error-types.h>` |
| `tests/libtransmission/open-files-test.cc` | (none, after 176) | 178-221 | -0/+44 | ins@342 | `+namespace` |

### `crates/libtransmission/src/tests/torrent_magnet_test.rs`

- `tests/libtransmission/torrent-magnet-test.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `tests/libtransmission/torrent-magnet-test.cc` | 6-7 | (none, after 5) | -2/+0 | 7-12 | `-#include <cstddef> // size_t` |
| `tests/libtransmission/torrent-magnet-test.cc` | (none, after 9) | 8 | -0/+1 | ins@16 | `+#include <libtransmission/crypto-utils.h> // tr_base64_decode(), tr_sha1` |
| `tests/libtransmission/torrent-magnet-test.cc` | (none, after 21) | 21-38 | -0/+18 | ins@41 | `+namespace` |
| `tests/libtransmission/torrent-magnet-test.cc` | (none, after 26) | 44-46 | -0/+3 | ins@49 | `+    auto const metadata = getMetadata(*tor);` |
| `tests/libtransmission/torrent-magnet-test.cc` | 30-44 | 50-51 | -15/+2 | 53-83 | `-    auto piece = 0;` |
| `tests/libtransmission/torrent-magnet-test.cc` | (none, after 53) | 61-73 | -0/+13 | ins@101 | `+TEST_F(TorrentMagnetTest, getMetadataPieceAfterTrackerEdit)` |

### `crates/libtransmission/src/tests/torrent_metainfo_test.rs`

- `tests/libtransmission/torrent-metainfo-test.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `tests/libtransmission/torrent-metainfo-test.cc` | (none, after 5) | 6 | -0/+1 | ins@8 | `+#include <algorithm> // std::equal` |
| `tests/libtransmission/torrent-metainfo-test.cc` | (none, after 13) | 15 | -0/+1 | ins@24 | `+#include <libtransmission/announce-list.h>` |
| `tests/libtransmission/torrent-metainfo-test.cc` | (none, after 171) | 174-239 | -0/+66 | ins@306 | `+TEST_F(TorrentMetainfoTest, saveAnnounceList)` |

### `crates/libtransmission/src/tests/torrent_test.rs`

- `tests/libtransmission/torrent-test.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `tests/libtransmission/torrent-test.cc` | (none, after 5) | 6 | -0/+1 | ins@8 | `+#include <algorithm>` |
| `tests/libtransmission/torrent-test.cc` | (none, after 6) | 8 | -0/+1 | ins@10 | `+#include <chrono>` |
| `tests/libtransmission/torrent-test.cc` | (none, after 7) | 10-14 | -0/+5 | ins@12 | `+#include <future>` |
| `tests/libtransmission/torrent-test.cc` | (none, after 10) | 18 | -0/+1 | ins@16 | `+#include <libtransmission/error.h>` |
| `tests/libtransmission/torrent-test.cc` | (none, after 11) | 20 | -0/+1 | ins@19 | `+#include <libtransmission/utils.h>` |
| `tests/libtransmission/torrent-test.cc` | (none, after 26) | 36-74 | -0/+39 | ins@46 | `+TEST_F(TorrentTest, peersAsyncCallsBackOnTheSessionThread)` |
| `tests/libtransmission/torrent-test.cc` | (none, after 150) | 199-211 | -0/+13 | ins@278 | `+` |

### `crates/libtransmission/src/tests/variant_test.rs`

- `tests/libtransmission/variant-test.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `tests/libtransmission/variant-test.cc` | (none, after 481) | 482-494 | -0/+13 | ins@905 | `+TEST_F(VariantTest, assignmentFromOwnString)` |
| `tests/libtransmission/variant-test.cc` | 794 | 807 | -1/+1 | 1462-1463 | `-    auto benc_serde = tr_variant_serde::json();` |

### `crates/libtransmission/src/torrent.rs`

- `libtransmission/torrent.cc` - **applies** (git M)
- `libtransmission/torrent.h` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/torrent.cc` | (none, after 1517) | 1518-1543 | -0/+26 | ins@5753 | `+void tr_torrentPeersAsync(tr_torrent const* const tor, tr_torrent_peers_func...` |
| `libtransmission/torrent.cc` | 2013-2015 | 2039 | -3/+1 | 6682-6685 | `-    auto& tgt = metainfo_.announce_list();` |
| `libtransmission/torrent.cc` | (none, after 2019) | 2044 | -0/+1 | ins@6692 | `+    auto saved = false;` |
| `libtransmission/torrent.cc` | 2023 | 2048 | -1/+1 | 6697-6698 | `-        tgt.save(filename, &save_error);` |
| `libtransmission/torrent.cc` | 2028 | 2053 | -1/+1 | 6705-6706 | `-        tr_file_save(filename, magnet(), &save_error);` |
| `libtransmission/torrent.cc` | 2033 | 2058 | -1/+1 | 6713 | `-    if (save_error.has_value())` |
| `libtransmission/torrent.h` | 508 | 508 | -1/+1 | 1046-1047 | `-    bool set_announce_list(tr_announce_list announce_list);` |
| `libtransmission/torrent.h` | 510 | 510 | -1/+1 | 1049-1050 | `-    bool set_announce_list(std::string_view announce_list_str);` |

### `crates/libtransmission/src/torrent_magnet.rs`

- `libtransmission/torrent-magnet.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/torrent-magnet.cc` | (none, after 6) | 7 | -0/+1 | ins@167 | `+#include <cerrno> // EINVAL` |
| `libtransmission/torrent-magnet.cc` | (none, after 204) | 206-210 | -0/+5 | ins@529 | `+        if (error != nullptr)` |
| `libtransmission/torrent-magnet.cc` | 229 | 235 | -1/+1 | 570 | `-    if (!metainfo.parse_benc(benc))` |
| `libtransmission/torrent-magnet.cc` | 259 | (none, after 264) | -1/+0 | 618-619 | `-        auto msg = std::string_view{ error && !std::empty(error.message()) ?...` |
| `libtransmission/torrent-magnet.cc` | 262 | 267-269 | -1/+3 | 622-624 | `-            fmt::format("Couldn't parse magnet metainfo: '{error}'. Redownlo...` |

### `crates/libtransmission/src/torrent_metainfo.rs`

- `libtransmission/torrent-metainfo.cc` - **applies** (git M)
- `libtransmission/torrent-metainfo.h` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/torrent-metainfo.cc` | (none, after 9) | 10 | -0/+1 | ins@502 | `+#include <optional>` |
| `libtransmission/torrent-metainfo.cc` | (none, after 11) | 13 | -0/+1 | ins@506 | `+#include <utility>` |
| `libtransmission/torrent-metainfo.cc` | (none, after 28) | 31 | -0/+1 | ins@539 | `+#include "libtransmission/variant.h"` |
| `libtransmission/torrent-metainfo.cc` | (none, after 649) | 653-673 | -0/+21 | ins@1871 | `+namespace` |
| `libtransmission/torrent-metainfo.cc` | (none, after 666) | 691-696 | -0/+6 | ins@1901 | `+    // a handler that rejects the input doesn't always say why` |
| `libtransmission/torrent-metainfo.cc` | (none, after 696) | 727-773 | -0/+47 | ins@1955 | `+bool tr_torrent_metainfo::save_announce_list(std::string_view const benc_fil...` |
| `libtransmission/torrent-metainfo.h` | (none, after 38) | 39-43 | -0/+5 | ins@61 | +    // Writes announce_list() into `benc_filename`, this torrent's .torrent ... |

### `crates/libtransmission/src/tr_buffer.rs`

- `libtransmission/tr-buffer.h` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/tr-buffer.h` | 114 | 114-119 | -1/+6 | 202-203 | `-        if (auto const n_sent = send(sockfd, reinterpret_cast<char const*>(d...` |

### `crates/libtransmission/src/transmission.rs`

- `libtransmission/transmission.h` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/transmission.h` | (none, after 21) | 22 | -0/+1 | ins@37 | `+#include <vector>` |
| `libtransmission/transmission.h` | (none, after 1262) | 1264-1271 | -0/+8 | ins@1807 | `+using tr_torrent_peers_func = std::function<void(std::vector<tr_peer_stat>)>;` |

### `crates/libtransmission/src/variant.rs`

- `libtransmission/variant.h` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `libtransmission/variant.h` | 276 | 276-277 | -1/+2 | 578-579 | `-            val_.emplace<std::string>(value);` |
| `libtransmission/variant.h` | 280 | 281 | -1/+1 | 587-589 | `-            val_.emplace<std::string>(value != nullptr ? value : "");` |

### `crates/utils/src/show.rs`

- `utils/show.cc` - **applies** (git M)

| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |
|---|---|---|---|---|---|
| `utils/show.cc` | 8 | (none, after 7) | -1/+0 | 13-14 | `-#include <condition_variable>` |
| `utils/show.cc` | (none, after 13) | 13 | -0/+1 | ins@31 | `+#include <future>` |
| `utils/show.cc` | 15 | (none, after 14) | -1/+0 | 33-34 | `-#include <mutex>` |
| `utils/show.cc` | 189 | 188 | -1/+1 | 390-391 | `-    return l.substr(lpos) <= r.substr(rpos);` |
| `utils/show.cc` | 343-347 | 342-346 | -5/+5 | 670-682 | `-        // execute the http scrape` |
| `utils/show.cc` | 350-354 | 349 | -5/+1 | 685-695 | `-              [&response, &response_cv](tr_web::FetchResponse const& resp)` |
| `utils/show.cc` | 357 | 352 | -1/+1 | 701-702 | `-        response_cv.wait(lock);` |
| `utils/show.cc` | 368 | 363 | -1/+1 | 722 | `-        if (!!otop)` |

## Upstream commits touching in-scope files

```
53ae3d6a2 perf(mac): refresh the peers tab asynchronously (#9212)
42e27dcd1 fix: false negative on `send(2)` error (#9085)
a10457487 fix: lock before reading peers in tr_peerMgrPeerStats() (#9208)
5b2c079f4 fix: serve valid metadata after editing trackers (#9213)
08122fa64 perf: grow sparse-preallocated files with truncate (#9209)
d1d752341 fix: transmission-show --scrape errors (#9202)
44443f5b5 fix: `variantFromBufFuzz` never fuzzed the benc parser (#9197)
a0dd46756 fix: assigning a `tr_variant` from its own string read freed memory (#9195)
6ac9a40b6 fix(daemon): system error message missing `)` on posix (#9190)
```

## New files (in-scope directory, no ledger row)

None.

## Assets (reused in place from upstream/; verify tests still pass)

None.

## Out-of-scope (build)

| path | git | note |
|---|---|---|
| `tests/interop/CMakeLists.txt` | M | build file, not ported |
| `tests/qt/CMakeLists.txt` | M | build file, not ported |

## Out-of-scope

| path | git | note |
|---|---|---|
| `docs/Configuration-Files.md` | M |  |
| `gtk/DBusTransport.cc` | M |  |
| `gtk/Utils.h` | M |  |
| `libtransmission-app/dbus-peer-record.cc` | M |  |
| `libtransmission-app/dbus-peer-record.h` | M |  |
| `libtransmission-app/interop.h` | M |  |
| `libtransmission-app/startup-coordinator.cc` | M |  |
| `macosx/Controller.mm` | M |  |
| `macosx/InfoPeersViewController.mm` | M |  |
| `macosx/Torrent.h` | M |  |
| `macosx/Torrent.mm` | M |  |
| `macosx/TorrentTableView.mm` | M |  |
| `qt/DBusTransport.cc` | M |  |
| `qt/FilterBar.cc` | M |  |
| `tests/interop/busy-test.sh` | M |  |
| `tests/interop/delegation-test.sh` | M |  |
| `tests/interop/mock-instance.py` | M |  |
| `tests/interop/mock-lib.sh` | A | git A |
| `tests/libtransmission-app/dbus-peer-record-test.cc` | M |  |
| `tests/libtransmission-app/interop-test.cc` | M |  |
| `tests/qt/dbus-interop-test.cc` | M |  |
| `tests/qt/filterbar-test.cc` | A | git A |
| `web/src/labels-dialog.js` | M |  |
| `web/src/open-dialog.js` | M |  |
| `web/src/remote.js` | M |  |
| `web/src/rename-dialog.js` | M |  |

## Out-of-scope (not ported at baseline)

None.

