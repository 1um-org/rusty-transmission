# Survey of upstream Transmission 4.1.4

Baseline: tag `4.1.4`, commit `a6d907d9ea2313143af714d7830feb6c1b60b84c` (submodule `upstream/`, D-001). PLAN §1 surveyed `main` at `e024d47`.

Line counts are `wc -l` (newline count). "In scope" follows PLAN §1 plus D-002 (OpenSSL only).

## Reproduce

Everything below is produced by one script (Python 3 stdlib only, deterministic):

```
python3 -I tools/depgraph/depgraph.py survey      # the tables in this file
python3 -I tools/depgraph/depgraph.py graph       # DEPGRAPH.md, docs/depgraph.dot, LEDGER.csv
```

Cross-checks with plain shell (run in `upstream/`):

```
cat libtransmission/*.cc | wc -l                      # 46182   (84 files)
cat libtransmission/*.h  | wc -l                      # 19633   (84 files)
wc -l daemon/daemon.cc daemon/daemon-posix.cc daemon/daemon.h utils/*.cc   # 1401 + 4844
wc -l tests/libtransmission/*.cc tests/libtransmission/*.h tests/utils/run_transmission_show.cmake
find tests/libtransmission/assets tests/utils/assets -type f | wc -l       # 36
grep -hE '^\s*#\s*include\s*[<"]' <files> | sort | uniq -c | sort -rn      # include census
```

## Scope exclusions (listed with line counts in the "excluded files" table below)

- Windows-only: `file-win32.cc`, `subprocess-win32.cc`, `watchdir-win32.cc`, `daemon/daemon-win32.cc`, `tests/libtransmission/subprocess-test-script.cmd` (Windows batch script, used only in the `_WIN32` branch of `subprocess-test.cc`).
- Apple-only: `utils.mm`.
- BSD/macOS-only: `watchdir-kqueue.cc` (Linux uses `watchdir-inotify.cc`).
- Non-OpenSSL crypto backends (D-002): `crypto-utils-ccrypto.cc` (Apple), `crypto-utils-mbedtls.cc`, `crypto-utils-wolfssl.cc`.
- Not code: `CMakeLists.txt` (three), `libt.dox`, man pages, `my-valgrind.sh`, systemd unit template, `mime-types.js` (generator; its output `mime-types.h` is ported).
- `tests/libtransmission/dns-test.cc`: orphan. It is absent from `CMakeLists.txt` and includes `dns-ev.h`, `dns.h`, `trevent.h`, none of which exist in 4.1.4. It never builds, so it has no pass-list entry.
- Kept although unusual: `version.h.in` (template for the generated `version.h`, included by 6 files), `crypto-utils-fallback.cc` (meant to be `#include`d by the backend), `file-capacity.cc` (contains BSD/Solaris quota branches; keep Linux branch, others as out-of-scope comments), `subprocess-test-program.cc` (helper executable, kind `test-support`), `tests/utils/run_transmission_show.cmake` (test driver, kind `test-support`).
- Platform `#if` branches inside kept files (`utils.cc`, `platform.cc`, `net.cc`, `file-posix.cc`, ...) stay in the files and are handled by PLAN §1 (kept as comments, marked out of scope). That is why Windows headers (`windows.h`, `ws2tcpip.h`, ...) still show up in the include census.

## Script output

### libtransmission/ (files, lines)
| set | files | lines |
|---|---|---|
| every entry in directory (incl. dotfile .clang-tidy) | 174 | 67621 |
| all .cc | 84 | 46182 |
| all .h | 84 | 19633 |
| in scope .cc | 77 | 43509 |
| in scope .h (+version.h.in) | 85 | 19654 |
| in scope total | 162 | 63163 |

### other areas
| area | files | lines |
|---|---|---|
| daemon (all code files) | 4 | 1649 |
| daemon in scope | 3 | 1401 |
| utils in scope | 4 | 4844 |
| tests/libtransmission in scope .cc | 58 | 22628 |
| tests/libtransmission in scope .h | 1 | 559 |
| tests/libtransmission in scope total | 59 | 23187 |
| tests/utils in scope (driver script) | 1 | 60 |
| tests total in scope (libtransmission + utils) | 60 | 23247 |
| whole port scope | 229 | 92655 |

### assets (reused byte-for-byte, not ported)
| dir | files | bytes |
|---|---|---|
| tests/libtransmission/assets | 22 | 689591 |
| tests/utils/assets | 14 | 1014736 |

### excluded files
| file | lines | reason |
|---|---|---|
| daemon/CMakeLists.txt | 61 | build script |
| daemon/daemon-win32.cc | 248 | Windows-only (PLAN §1) |
| daemon/my-valgrind.sh | 6 | dev helper script |
| daemon/transmission-daemon.1 | 175 | man page |
| daemon/transmission-daemon.service.in | 38 | systemd unit template (packaging) |
| libtransmission/CMakeLists.txt | 338 | build script (replaced by cargo) |
| libtransmission/crypto-utils-ccrypto.cc | 176 | Apple CommonCrypto backend; OpenSSL only (D-002) |
| libtransmission/crypto-utils-mbedtls.cc | 229 | mbedTLS backend; OpenSSL only (D-002) |
| libtransmission/crypto-utils-wolfssl.cc | 166 | wolfSSL backend; OpenSSL only (D-002) |
| libtransmission/file-win32.cc | 1231 | Windows-only (PLAN §1) |
| libtransmission/libt.dox | 1252 | doxygen config, not code |
| libtransmission/mime-types.js | 84 | JS generator for mime-types.h (the generated header is ported) |
| libtransmission/subprocess-win32.cc | 335 | Windows-only (PLAN §1) |
| libtransmission/utils.mm | 53 | Apple/Objective-C++ only (PLAN §1) |
| libtransmission/watchdir-kqueue.cc | 178 | kqueue is BSD/macOS-only; Linux uses inotify |
| libtransmission/watchdir-win32.cc | 358 | Windows-only (PLAN §1) |
| tests/libtransmission/CMakeLists.txt | 121 | build script |
| tests/libtransmission/dns-test.cc | 174 | orphan: not in CMakeLists, includes nonexistent dns-ev.h/dns.h/trevent.h |
| tests/libtransmission/subprocess-test-script.cmd | 48 | Windows batch script, only used in the _WIN32 test branch |
| tests/utils/CMakeLists.txt | 19 | build script |

### largest in-scope files
| lines | file |
|---|---|
| 3650 (>1500) | utils/remote.cc |
| 2986 (>1500) | libtransmission/rpcimpl.cc |
| 2856 (>1500) | libtransmission/peer-mgr.cc |
| 2718 (>1500) | libtransmission/torrent.cc |
| 2625 (>1500) | tests/libtransmission/peer-mgr-wishlist-test.cc |
| 2321 (>1500) | libtransmission/session.cc |
| 2210 (>1500) | libtransmission/peer-msgs.cc |
| 1834 (>1500) | libtransmission/announcer.cc |
| 1649 (>1500) | libtransmission/transmission.h |
| 1509 (>1500) | libtransmission/session.h |
| 1453 | libtransmission/torrent.h |
| 1394 | tests/libtransmission/file-test.cc |
| 1364 | tests/libtransmission/api-compat-test.cc |
| 1264 | libtransmission/mime-types.h |
| 1253 | tests/libtransmission/announcer-udp-test.cc |
| 1188 | libtransmission/file-posix.cc |
| 1144 | daemon/daemon.cc |
| 1126 | libtransmission/resume.cc |
| 1045 | libtransmission/rpc-server.cc |
| 1035 | libtransmission/api-compat.cc |
| 977 | tests/libtransmission/net-test.cc |
| 941 | tests/libtransmission/rpc-test.cc |
| 934 | libtransmission/utils.cc |
| 912 | libtransmission/announcer-udp.cc |
| 898 | libtransmission/web.cc |

### C++-only library includes (in-scope files; excluded files shown separately)
| library | include lines (in scope) | files (in scope) | include lines in out-of-scope files |
|---|---|---|---|
| fmt | 79 | 72 | 9 |
| small | 21 | 18 | 0 |
| rapidjson | 8 | 1 | 0 |
| sigslot | 0 | 0 | 0 |
| fast_float | 1 | 1 | 0 |
| utfcpp | 1 | 1 | 0 |
| wide-integer | 1 | 1 | 0 |
| googletest | 30 | 30 | 0 |

### other non-std, non-libtransmission includes in scope
Angle/quoted includes that are not libtransmission, C++/C standard library, POSIX/Linux system headers, or PLAN §2 libraries.
| include | files |
|---|---|
| `CommonCrypto/CommonDigest.h` | libtransmission/crypto-utils.h |
| `CoreFoundation/CoreFoundation.h` | libtransmission/platform.cc |
| `FindDirectory.h` | libtransmission/platform.cc |
| `android/log.h` | libtransmission/log.cc |
| `copyfile.h` | libtransmission/file-posix.cc |
| `iphlpapi.h` | libtransmission/net.cc |
| `libintl.h` | libtransmission/utils.h |
| `mbedtls/sha1.h` | libtransmission/crypto-utils.h |
| `mbedtls/sha256.h` | libtransmission/crypto-utils.h |
| `process.h` | daemon/daemon.cc, libtransmission/platform.cc |
| `share.h` | libtransmission/variant.cc |
| `shellapi.h` | libtransmission/utils.cc |
| `shlobj.h` | libtransmission/platform.cc |
| `systemd/sd-daemon.h` | daemon/daemon.cc |
| `ufs/ufs/quota.h` | libtransmission/file-capacity.cc |
| `vfs/ufs/quota.h` | libtransmission/file-capacity.cc |
| `wincrypt.h` | libtransmission/web.cc |
| `windows.h` | libtransmission/error-types.h, libtransmission/file.h, libtransmission/log.cc, libtransmission/platform.cc, libtransmission/utils.cc, libtransmission/web.cc ... |
| `winsock2.h` | libtransmission/net.cc, libtransmission/session-thread.cc |
| `wolfssl/options.h` | libtransmission/crypto-utils.h |
| `wolfssl/wolfcrypt/sha.h` | libtransmission/crypto-utils.h |
| `wolfssl/wolfcrypt/sha256.h` | libtransmission/crypto-utils.h |
| `ws2tcpip.h` | libtransmission/announcer-udp.cc, libtransmission/announcer.h, libtransmission/blocklist.cc, libtransmission/ip-cache.cc, libtransmission/net.cc, libtransmission/net.h ... |

sigslot: no `sigslot` include or third-party directory exists in 4.1.4; signals are provided by the in-tree `libtransmission/observable.h`, included by 4 in-scope files (it is ported as an ordinary module).

### PLAN §2 kept C libraries used by in-scope code
| library | include lines |
|---|---|
| OpenSSL | 9 |
| crcany (crc32c) | 1 |
| dht | 2 |
| libb64 | 2 |
| libcurl | 4 |
| libdeflate | 2 |
| libevent | 27 |
| libnatpmp | 4 |
| libpsl | 1 |
| libutp | 3 |
| miniupnpc | 2 |
| wildmat | 1 |

## Differences versus PLAN §1 (survey of `main` at `e024d47`)

| Item | PLAN (main e024d47) | 4.1.4 | Note |
|---|---|---|---|
| libtransmission files | 181 | 174 directory entries (173 + `.clang-tidy`): 84 `.cc` + 84 `.h` + 6 other; in scope 162 | PLAN's 181 does not reproduce on 4.1.4 even before exclusions; main has moved |
| libtransmission lines | ~66k (~46k cc, ~20k h) | 67,621 whole directory (46,182 cc, 19,633 h); in scope 63,163 (43,509 cc, 19,654 h) | `.cc` and `.h` totals match the PLAN's split; 4.1.4 in-scope is ~2.8k lines smaller than the PLAN's whole-directory figure after exclusions |
| daemon | ~1.6k | 1,649 all code files; in scope 1,401 (daemon.cc 1,144, daemon-posix.cc 195, daemon.h 62) | matches |
| utils | ~4.9k | 4,844 | matches |
| tests | 68 files, ~25k lines + assets | in scope 60 files, 23,247 lines (59 libtransmission incl. `test-fixtures.h`, 1 utils driver); 62 candidate files before exclusions (excl. CMake files) | PLAN's 68 does not reproduce (maybe counted CMake files or assets); assets: 36 files (22 + 14), about 1.7 MB, not ported |
| fmt includes | 81 | 79 in scope (72 files) + 9 in excluded Windows/Apple files | |
| small | 21 | 21 | matches |
| rapidjson | 8 | 8 (all in `variant-json.cc`) | matches |
| sigslot | 3 | 0 | 4.1.4 has no sigslot; signals come from in-tree `observable.h` (a normal module to port, not a third-party replacement) |
| fast_float / utfcpp / wide-integer | 1 each | 1 each | matches |
| googletest | tests | 30 test files include gtest | |
| Largest files | peer-mgr 3.1k, rpcimpl 3.0k, torrent 2.7k, peer-msgs 2.4k, session 2.2k, announcer 1.8k | rpcimpl.cc 2,986, peer-mgr.cc 2,856, torrent.cc 2,718, session.cc 2,321, peer-msgs.cc 2,210, announcer.cc 1,834 | same six; sizes differ slightly (peer-mgr -250, peer-msgs -190) |
| Extra files >1,500 lines | not listed | `utils/remote.cc` 3,650; `tests/.../peer-mgr-wishlist-test.cc` 2,625; `transmission.h` 1,649; `session.h` 1,509 | `remote.cc` is the largest file in scope; the two headers are borderline |

Libraries not in PLAN §2 that in-scope code references (all optional or platform-bound, none needs porting):

- `systemd/sd-daemon.h` (`daemon.cc`, `WITH_SYSTEMD` only): libsystemd is optional; the daemon builds without it. Decision: do not link it; keep the branch as a comment.
- `libintl.h` (`utils.h`): gettext/libc; no equivalent needed (`_()`-style macros are identity in the daemon).
- `android/log.h`, `CoreFoundation`, `FindDirectory.h` (Haiku), Windows and BSD quota headers: platform-specific branches only.
- `mbedtls/*`, `wolfssl/*`, `CommonCrypto`: referenced from `crypto-utils.h` under backend `#if`s; dropped by D-002.
- crc32c: `crc32iscsi.h` is crcany (PLAN §2 lists it); `dht/dht.h` is the PLAN §2 dht library.

No third-party library that PLAN §2 omits is needed on Linux with OpenSSL.
