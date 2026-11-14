# Configuration macros for libtransmission (reference build 4.1.4)

Reference: `rusty-transmission/reference:4.1.4` (C++ build in `/opt/transmission-build`, sources in `/opt/transmission-src`). Generator: Ninja (`build.ninja`); the build tree has no `flags.make` or `compile_commands.json`, so the `-D` set is read from the `DEFINES` lines of `build.ninja`. Values were checked with `g++ -std=gnu++17 -E -dM` using each target's own flags. Libtransmission's own objects are built with `FLAGS = -O2 -g -DNDEBUG ...`, so `NDEBUG` is defined for both targets.

## 1. Compile definitions (`-D`)

### 1.1 `libtransmission` static library (`libtransmission/libtransmission.a`)

Objects `libtransmission/CMakeFiles/transmission.dir/*.o`. Extra `LANGUAGE_COMPILE_FLAGS = -O2 -g -DNDEBUG`.

```
-DFMT_HEADER_ONLY=1 -DFMT_USE_EXCEPTIONS=0 -DHAVE_COPY_FILE_RANGE -DHAVE_FALLOCATE64 -DHAVE_FLOCK -DHAVE_GETMNTENT -DHAVE_MKDTEMP -DHAVE_POSIX_FADVISE -DHAVE_POSIX_FALLOCATE -DHAVE_PREAD -DHAVE_PWRITE -DHAVE_SENDFILE64 -DHAVE_SO_REUSEPORT=1 -DHAVE_STATVFS -DHAVE_SYS_STATVFS_H -DMINIUPNP_STATICLIB -DNATPMP_STATICLIB -DPACKAGE_DATA_DIR="/usr/local/share" -DPOSIX -DRAPIDJSON_HAS_STDSTRING=1 -DSMALL_DISABLE_EXCEPTIONS=1 -DWIDE_INTEGER_DISABLE_FLOAT_INTEROP -DWIDE_INTEGER_DISABLE_IOSTREAM -DWIDE_INTEGER_HAS_LIMB_TYPE_UINT64 -DWITH_INOTIFY -DWITH_OPENSSL -DWITH_UTP -D__TRANSMISSION__
```

Note: `-DMINIUPNP_STATICLIB` and `-DNATPMP_STATICLIB` are listed as definitions of the library objects. `-D__TRANSMISSION__` is set by the build and is not a feature switch.

### 1.2 `libtransmission-test` (`tests/libtransmission/libtransmission-test`)

Objects `tests/libtransmission/CMakeFiles/libtransmission-test.dir/*.o`. Only these definitions reach the test objects; the `HAVE_*`, `WITH_INOTIFY` and `WITH_UTP` definitions above are not passed to the test target.

```
-DFMT_HEADER_ONLY=1 -DFMT_USE_EXCEPTIONS=0 -DLIBTRANSMISSION_TEST_ASSETS_DIR="/opt/transmission-src/tests/libtransmission/assets" -DSMALL_DISABLE_EXCEPTIONS=1 -DWIDE_INTEGER_HAS_LIMB_TYPE_UINT64 -DWITH_OPENSSL -D__TRANSMISSION__
```

## 2. Macros in generated config headers

A search of the build tree for generated headers finds two that the libtransmission build includes:

- `/opt/transmission-build/libtransmission/version.h` (the libtransmission sources include it). Written by CMake; `TR_BETA_RELEASE` and `TR_NIGHTLY_RELEASE` are `#undef`'d as commented-out lines.
- `/opt/transmission-build/third-party/libevent.bld/pfx/include/event2/event-config.h` (on the `-isystem` path of libtransmission, reached through `event2/*.h`). The copy `evconfig-private.h` in `src/event-build/include` is not on that path and is not listed.

There is no `config.h` in the build tree. The other `*.h` generated under `third-party/*.bld` are not included by libtransmission.

### 2.1 `libtransmission/version.h`

| Macro | Value |
|---|---|
| `PEERID_PREFIX` | `"-TR4140-"` |
| `USERAGENT_PREFIX` | `"4.1.4"` |
| `VCS_REVISION` | `"0"` |
| `VCS_REVISION_NUM` | `0` |
| `SHORT_VERSION_STRING` | `"4.1.4"` |
| `LONG_VERSION_STRING` | `"4.1.4 (0)"` |
| `VERSION_STRING_INFOPLIST` | `4.1.4` |
| `BUILD_STRING_INFOPLIST` | `14718.1.499` |
| `MAJOR_VERSION` | `4` |
| `MINOR_VERSION` | `1` |
| `PATCH_VERSION` | `4` |
| `TR_BETA_RELEASE` | undefined (`#undef`) |
| `TR_NIGHTLY_RELEASE` | undefined (`#undef`) |
| `TR_STABLE_RELEASE` | `1` |

### 2.2 `event2/event-config.h` (libevent 2.1.12)

| Macro | Value |
|---|---|
| `EVENT2_EVENT_CONFIG_H_INCLUDED_` | defined (empty) |
| `EVENT__DISABLE_DEBUG_MODE` | undefined (`#undef`) |
| `EVENT__DISABLE_MM_REPLACEMENT` | undefined (`#undef`) |
| `EVENT__DISABLE_THREAD_SUPPORT` | undefined (`#undef`) |
| `EVENT__DNS_USE_CPU_CLOCK_FOR_ID` | `1` |
| `EVENT__DNS_USE_FTIME_FOR_ID` | undefined (`#undef`) |
| `EVENT__DNS_USE_GETTIMEOFDAY_FOR_ID` | undefined (`#undef`) |
| `EVENT__HAVE_ACCEPT4` | `1` |
| `EVENT__HAVE_AFUNIX_H` | undefined (`#undef`) |
| `EVENT__HAVE_ARC4RANDOM` | `1` |
| `EVENT__HAVE_ARC4RANDOM_ADDRANDOM` | undefined (`#undef`) |
| `EVENT__HAVE_ARC4RANDOM_BUF` | `1` |
| `EVENT__HAVE_ARPA_INET_H` | `1` |
| `EVENT__HAVE_CLOCK_GETTIME` | `1` |
| `EVENT__HAVE_DECL_CTL_KERN` | `0` |
| `EVENT__HAVE_DECL_KERN_ARND` | `0` |
| `EVENT__HAVE_DEVPOLL` | undefined (`#undef`) |
| `EVENT__HAVE_DLFCN_H` | `1` |
| `EVENT__HAVE_EPOLL` | `1` |
| `EVENT__HAVE_EPOLL_CREATE1` | `1` |
| `EVENT__HAVE_EPOLL_CTL` | `1` |
| `EVENT__HAVE_ERRNO_H` | `1` |
| `EVENT__HAVE_EVENTFD` | `1` |
| `EVENT__HAVE_EVENT_PORTS` | undefined (`#undef`) |
| `EVENT__HAVE_FCNTL` | `1` |
| `EVENT__HAVE_FCNTL_H` | `1` |
| `EVENT__HAVE_FD_MASK` | `1` |
| `EVENT__HAVE_GETADDRINFO` | `1` |
| `EVENT__HAVE_GETEGID` | `1` |
| `EVENT__HAVE_GETEUID` | `1` |
| `EVENT__HAVE_GETHOSTBYNAME_R` | `1` |
| `EVENT__HAVE_GETHOSTBYNAME_R_3_ARG` | undefined (`#undef`) |
| `EVENT__HAVE_GETHOSTBYNAME_R_5_ARG` | undefined (`#undef`) |
| `EVENT__HAVE_GETHOSTBYNAME_R_6_ARG` | `1` |
| `EVENT__HAVE_GETIFADDRS` | `1` |
| `EVENT__HAVE_GETNAMEINFO` | `1` |
| `EVENT__HAVE_GETPROTOBYNUMBER` | `1` |
| `EVENT__HAVE_GETRANDOM` | `1` |
| `EVENT__HAVE_GETSERVBYNAME` | `1` |
| `EVENT__HAVE_GETTIMEOFDAY` | `1` |
| `EVENT__HAVE_IFADDRS_H` | `1` |
| `EVENT__HAVE_INET_NTOP` | `1` |
| `EVENT__HAVE_INET_PTON` | `1` |
| `EVENT__HAVE_INTTYPES_H` | `1` |
| `EVENT__HAVE_ISSETUGID` | undefined (`#undef`) |
| `EVENT__HAVE_KQUEUE` | undefined (`#undef`) |
| `EVENT__HAVE_LIBZ` | undefined (`#undef`) |
| `EVENT__HAVE_MACH_ABSOLUTE_TIME` | undefined (`#undef`) |
| `EVENT__HAVE_MACH_MACH_H` | undefined (`#undef`) |
| `EVENT__HAVE_MACH_MACH_TIME_H` | undefined (`#undef`) |
| `EVENT__HAVE_MEMORY_H` | `1` |
| `EVENT__HAVE_MMAP` | `1` |
| `EVENT__HAVE_NANOSLEEP` | `1` |
| `EVENT__HAVE_NETDB_H` | `1` |
| `EVENT__HAVE_NETINET_IN6_H` | undefined (`#undef`) |
| `EVENT__HAVE_NETINET_IN_H` | `1` |
| `EVENT__HAVE_NETINET_TCP_H` | `1` |
| `EVENT__HAVE_OPENSSL` | undefined (`#undef`) |
| `EVENT__HAVE_PIPE` | `1` |
| `EVENT__HAVE_PIPE2` | `1` |
| `EVENT__HAVE_POLL` | `1` |
| `EVENT__HAVE_POLL_H` | `1` |
| `EVENT__HAVE_PORT_CREATE` | undefined (`#undef`) |
| `EVENT__HAVE_PORT_H` | undefined (`#undef`) |
| `EVENT__HAVE_PTHREADS` | `1` |
| `EVENT__HAVE_PUTENV` | `1` |
| `EVENT__HAVE_SA_FAMILY_T` | `1` |
| `EVENT__HAVE_SELECT` | `1` |
| `EVENT__HAVE_SENDFILE` | `1` |
| `EVENT__HAVE_SETENV` | `1` |
| `EVENT__HAVE_SETFD` | `1` |
| `EVENT__HAVE_SETRLIMIT` | `1` |
| `EVENT__HAVE_SIGACTION` | `1` |
| `EVENT__HAVE_SIGNAL` | `1` |
| `EVENT__HAVE_SPLICE` | `1` |
| `EVENT__HAVE_STDARG_H` | `1` |
| `EVENT__HAVE_STDDEF_H` | `1` |
| `EVENT__HAVE_STDINT_H` | `1` |
| `EVENT__HAVE_STDLIB_H` | `1` |
| `EVENT__HAVE_STRING_H` | `1` |
| `EVENT__HAVE_STRLCPY` | `1` |
| `EVENT__HAVE_STRSEP` | `1` |
| `EVENT__HAVE_STRTOK_R` | `1` |
| `EVENT__HAVE_STRTOLL` | `1` |
| `EVENT__HAVE_STRUCT_ADDRINFO` | `1` |
| `EVENT__HAVE_STRUCT_IN6_ADDR` | `1` |
| `EVENT__HAVE_STRUCT_IN6_ADDR_S6_ADDR16` | `1` |
| `EVENT__HAVE_STRUCT_IN6_ADDR_S6_ADDR32` | `1` |
| `EVENT__HAVE_STRUCT_LINGER` | `1` |
| `EVENT__HAVE_STRUCT_SOCKADDR_IN6` | `1` |
| `EVENT__HAVE_STRUCT_SOCKADDR_IN6_SIN6_LEN` | undefined (`#undef`) |
| `EVENT__HAVE_STRUCT_SOCKADDR_IN_SIN_LEN` | undefined (`#undef`) |
| `EVENT__HAVE_STRUCT_SOCKADDR_STORAGE` | `1` |
| `EVENT__HAVE_STRUCT_SOCKADDR_STORAGE_SS_FAMILY` | `1` |
| `EVENT__HAVE_STRUCT_SOCKADDR_STORAGE___SS_FAMILY` | undefined (`#undef`) |
| `EVENT__HAVE_STRUCT_SOCKADDR_UN` | `1` |
| `EVENT__HAVE_SYSCTL` | undefined (`#undef`) |
| `EVENT__HAVE_SYS_EPOLL_H` | `1` |
| `EVENT__HAVE_SYS_EVENTFD_H` | `1` |
| `EVENT__HAVE_SYS_EVENT_H` | undefined (`#undef`) |
| `EVENT__HAVE_SYS_IOCTL_H` | `1` |
| `EVENT__HAVE_SYS_MMAN_H` | `1` |
| `EVENT__HAVE_SYS_PARAM_H` | `1` |
| `EVENT__HAVE_SYS_QUEUE_H` | `1` |
| `EVENT__HAVE_SYS_RANDOM_H` | `1` |
| `EVENT__HAVE_SYS_RESOURCE_H` | `1` |
| `EVENT__HAVE_SYS_SELECT_H` | `1` |
| `EVENT__HAVE_SYS_SENDFILE_H` | `1` |
| `EVENT__HAVE_SYS_SOCKET_H` | `1` |
| `EVENT__HAVE_SYS_STAT_H` | `1` |
| `EVENT__HAVE_SYS_SYSCTL_H` | undefined (`#undef`) |
| `EVENT__HAVE_SYS_TIMERFD_H` | `1` |
| `EVENT__HAVE_SYS_TIME_H` | `1` |
| `EVENT__HAVE_SYS_TYPES_H` | `1` |
| `EVENT__HAVE_SYS_UIO_H` | `1` |
| `EVENT__HAVE_SYS_UN_H` | `1` |
| `EVENT__HAVE_SYS_WAIT_H` | `1` |
| `EVENT__HAVE_TAILQFOREACH` | `1` |
| `EVENT__HAVE_TAILQFOREACH` | `1` |
| `EVENT__HAVE_TIMERADD` | `1` |
| `EVENT__HAVE_TIMERCLEAR` | `1` |
| `EVENT__HAVE_TIMERCMP` | `1` |
| `EVENT__HAVE_TIMERFD_CREATE` | `1` |
| `EVENT__HAVE_TIMERISSET` | `1` |
| `EVENT__HAVE_UINT16_T` | `1` |
| `EVENT__HAVE_UINT32_T` | `1` |
| `EVENT__HAVE_UINT64_T` | `1` |
| `EVENT__HAVE_UINT8_T` | `1` |
| `EVENT__HAVE_UINTPTR_T` | `1` |
| `EVENT__HAVE_UMASK` | `1` |
| `EVENT__HAVE_UNISTD_H` | `1` |
| `EVENT__HAVE_UNSETENV` | `1` |
| `EVENT__HAVE_USLEEP` | `1` |
| `EVENT__HAVE_VASPRINTF` | `1` |
| `EVENT__HAVE_WORKING_KQUEUE` | undefined (`#undef`) |
| `EVENT__HAVE__GMTIME64` | undefined (`#undef`) |
| `EVENT__HAVE__GMTIME64_S` | undefined (`#undef`) |
| `EVENT__HAVE___FUNCTION__` | `1` |
| `EVENT__HAVE___func__` | `1` |
| `EVENT__NUMERIC_VERSION` | `0x02010c00` |
| `EVENT__PACKAGE` | `"libevent"` |
| `EVENT__PACKAGE_BUGREPORT` | `""` |
| `EVENT__PACKAGE_NAME` | `""` |
| `EVENT__PACKAGE_STRING` | `""` |
| `EVENT__PACKAGE_TARNAME` | `""` |
| `EVENT__PACKAGE_VERSION` | `"2.1.12"` |
| `EVENT__PTHREAD_CREATE_JOINABLE` | defined (empty) |
| `EVENT__SIZEOF_INT` | `4` |
| `EVENT__SIZEOF_LONG` | `8` |
| `EVENT__SIZEOF_LONG_LONG` | `8` |
| `EVENT__SIZEOF_OFF_T` | `8` |
| `EVENT__SIZEOF_PTHREAD_T` | `8` |
| `EVENT__SIZEOF_SHORT` | `2` |
| `EVENT__SIZEOF_SIZE_T` | `8` |
| `EVENT__SIZEOF_SOCKLEN_T` | `4` |
| `EVENT__SIZEOF_SSIZE_T` | `8` |
| `EVENT__SIZEOF_VOID_P` | `8` |
| `EVENT__TIME_WITH_SYS_TIME` | undefined (`#undef`) |
| `EVENT__VERSION` | `"2.1.12-stable"` |
| `EVENT__VERSION_MAJOR` | `2` |
| `EVENT__VERSION_MINOR` | `1` |
| `EVENT__VERSION_PATCH` | `12` |
| `EVENT__inline` | `inline` |
| `EVENT__size_t` | `size_t` |
| `EVENT__socklen_t` | `socklen_t` |
| `EVENT__ssize_t` | `ssize_t` |

## 3. Feature macros from RULEBOOK R4.27 and the extra list

"R4.27" is the RULEBOOK value. "Reference" is the value in the reference build for the `libtransmission` static library and for the `libtransmission-test` executable. Values marked *(system header)* come from the system headers (glibc/OpenSSL) in the probe, not from `-D`. Macros not listed in R4.27 are marked "not in R4.27".

| Macro | R4.27 | Reference lib | Reference test |
|---|---|---|---|
| `_WIN32` | undefined | undefined | undefined |
| `__APPLE__` | undefined | undefined | undefined |
| `__ANDROID__` | undefined | undefined | undefined |
| `__FreeBSD__` | undefined | undefined | undefined |
| `__OpenBSD__` | undefined | undefined | undefined |
| `__NetBSD__` | undefined | undefined | undefined |
| `__DragonFly__` | undefined | undefined | undefined |
| `__sun` | undefined | undefined | undefined |
| `__UCLIBC__` | undefined | undefined | undefined |
| `__MINGW32__` | undefined | undefined | undefined |
| `_MSC_VER` | undefined | undefined | undefined |
| `__linux__` | defined | `1` | `1` |
| `__GNUC__` | defined | `14` | `14` |
| `WITH_OPENSSL` | defined | `1` | `1` |
| `WITH_CCRYPTO` | undefined | undefined | undefined |
| `WITH_MBEDTLS` | undefined | undefined | undefined |
| `WITH_WOLFSSL` | undefined | undefined | undefined |
| `TR_CRYPTO_X509_FALLBACK` | undefined | undefined | undefined |
| `WITH_UTP` | defined | `1` | undefined |
| `USE_SYSTEM_B64` | undefined | undefined | undefined |
| `HAVE_FLOCK` | defined | `1` | undefined |
| `HAVE_POSIX_FADVISE` | defined | `1` | undefined |
| `HAVE_PREAD` | defined | `1` | undefined |
| `HAVE_PWRITE` | defined | `1` | undefined |
| `HAVE_FALLOCATE64` | defined | `1` | undefined |
| `HAVE_POSIX_FALLOCATE` | defined | `1` | undefined |
| `HAVE_MKDTEMP` | defined | `1` | undefined |
| `HAVE_GETMNTENT` | defined | `1` | undefined |
| `HAVE_SYS_STATVFS_H` | defined | `1` | undefined |
| `HAVE_COPY_FILE_RANGE` | defined | `1` | undefined |
| `USE_COPY_FILE_RANGE` | defined (if the file's condition is met) | undefined | undefined |
| `USE_SENDFILE64` | defined (if the file's condition is met) | undefined | undefined |
| `F_OFD_SETLK` | defined | `37` (system header) | `37` (system header) |
| `HAVE_MKDIRP` | undefined | undefined | undefined |
| `HAVE_XFS_XFS_H` | undefined | undefined | undefined |
| `HAVE_XQM` | undefined | undefined | undefined |
| `USE_COPYFILE` | undefined | undefined | undefined |
| `OPENSSL_VERSION_NUMBER` | true (OpenSSL 3) | `0x30500070` (OpenSSL 3.5.7, system header) | `0x30500070` (system header) |
| `WIDE_INTEGER_HAS_LIMB_TYPE_UINT64` | defined | `1` | `1` |
| `__cplusplus` | not in R4.27 | `201703L` | `201703L` |
| `HAVE_HTONLL` | not in R4.27 | undefined | undefined |
| `HAVE_NTOHLL` | not in R4.27 | undefined | undefined |
| `HAVE_STRCASESTR` | not in R4.27 | undefined | undefined |
| `HAVE_ICONV` | not in R4.27 | undefined | undefined |
| `HAVE_SYS_SIGNALFD_H` | not in R4.27 | undefined | undefined |
| `TR_ENABLE_ASSERTS` | not in R4.27 | undefined | undefined |
| `NDEBUG` | not in R4.27 | `1` | `1` |
| `TR_FORCE_ASSERTIONS` | not in R4.27 | undefined | undefined |

## 4. Macros used in upstream `#if`/`#ifdef`/`#ifndef`/`#elif`

Names from `upstream/libtransmission/*.{h,cc}` (host copy), sorted. Values are for the libtransmission library and for the test executable.

| Macro | Reference lib | Reference test |
|---|---|---|
| `COPYFILE_CLONE` | undefined | undefined |
| `EBADMSG` | `74` (system header) | `74` (system header) |
| `ENABLE_GETTEXT` | undefined | undefined |
| `ERROR_DIRECTORY_NOT_SUPPORTED` | undefined | undefined |
| `F_OFD_SETLK` | `37` (system header) | `37` (system header) |
| `HAVE_COPYFILE` | undefined | undefined |
| `HAVE_COPY_FILE_RANGE` | `1` | undefined |
| `HAVE_FALLOCATE64` | `1` | undefined |
| `HAVE_FLOCK` | `1` | undefined |
| `HAVE_GETMNTENT` | `1` | undefined |
| `HAVE_HTONLL` | undefined | undefined |
| `HAVE_MKDIRP` | undefined | undefined |
| `HAVE_MKDTEMP` | `1` | undefined |
| `HAVE_NTOHLL` | undefined | undefined |
| `HAVE_POSIX_FADVISE` | `1` | undefined |
| `HAVE_POSIX_FALLOCATE` | `1` | undefined |
| `HAVE_PREAD` | `1` | undefined |
| `HAVE_PWRITE` | `1` | undefined |
| `HAVE_SENDFILE64` | `1` | undefined |
| `HAVE_SO_REUSEPORT` | `1` | undefined |
| `HAVE_STATVFS` | `1` | undefined |
| `HAVE_SYS_STATVFS_H` | `1` | undefined |
| `HAVE_XFS_XFS_H` | undefined | undefined |
| `HAVE_XQM` | undefined | undefined |
| `IPV6_TCLASS` | `67` (system header) | `67` (system header) |
| `IPV6_V6ONLY` | `26` (system header) | `26` (system header) |
| `IP_TOS` | `1` (system header) | `1` (system header) |
| `KERNEL_VERSION` | function-like macro | function-like macro |
| `LIBCURL_VERSION_NUM` | undefined | undefined |
| `LIBEVENT_VERSION_NUMBER` | undefined | undefined |
| `LIBRESSL_VERSION_NUMBER` | undefined | undefined |
| `LIBTRANSMISSION_ANNOUNCER_MODULE` | undefined | undefined |
| `LIBTRANSMISSION_PEER_MODULE` | undefined (defined only by `peer-mgr-wishlist.cc`) | undefined |
| `LIBTRANSMISSION_PORT_FORWARDING_MODULE` | undefined | undefined |
| `LIBTRANSMISSION_WATCHDIR_MODULE` | undefined | undefined |
| `LIBWOLFSSL_VERSION_HEX` | undefined | undefined |
| `LINUX_VERSION_CODE` | `396405` (system header) | `396405` (system header) |
| `MBEDTLS_VERSION_NUMBER` | undefined | undefined |
| `MINIUPNPC_API_VERSION` | undefined | undefined |
| `NDEBUG` | `1` | `1` |
| `OPENSSL_VERSION_NUMBER` | `0x30500070` (OpenSSL 3.5.7, system header) | `0x30500070` (system header) |
| `O_BINARY` | undefined | undefined |
| `O_CLOEXEC` | defined (expands to `__O_CLOEXEC`, system header) | defined (system header) |
| `O_EVTONLY` | undefined | undefined |
| `O_LARGEFILE` | defined (expands to `__O_LARGEFILE`, system header) | defined (system header) |
| `O_SEQUENTIAL` | undefined | undefined |
| `PATH_MAX` | `4096` (system header) | `4096` (system header) |
| `QIF_DQBLKSIZE_BITS` | `10` (system header) | `10` (system header) |
| `REQUIRE_SESSION_ID` | undefined | undefined |
| `SOL_TCP` | `6` (system header) | `6` (system header) |
| `TCP_CONGESTION` | `13` (system header) | `13` (system header) |
| `TCP_FASTOPEN` | `23` (system header) | `23` (system header) |
| `TR_CRYPTO_UTILS_H` | undefined (include guard of its own header) | undefined (include guard) |
| `TR_CRYPTO_X509_FALLBACK` | undefined | undefined |
| `TR_ENABLE_ASSERTS` | undefined | undefined |
| `BUILD_MAC_CLIENT` | undefined | undefined |
| `TR_ENCRYPTION_H` | undefined (include guard of its own header) | undefined (include guard) |
| `TR_FORCE_ASSERTIONS` | undefined | undefined |
| `TR_HAVE_STD_POPCOUNT` | undefined (set in `tr-popcount.h`, not by `-D`) | undefined |
| `TR_POPCNT_H` | undefined (include guard of its own header) | undefined (include guard) |
| `TR_UCLIBC_CHECK_VERSION` | function-like macro | function-like macro |
| `TR_UTP_TRACE` | undefined | undefined |
| `USE_COPYFILE` | undefined | undefined |
| `USE_COPY_FILE_RANGE` | defined by `file-posix.cc` itself (`#define`, active: `HAVE_COPY_FILE_RANGE` and `LINUX_VERSION_CODE` >= 5.3) | defined by `file-posix.cc` itself (same condition) |
| `USE_SENDFILE64` | undefined (inactive `#elif` branch, see below) | undefined (inactive `#elif` branch) |
| `USE_SYSTEM_B64` | undefined | undefined |
| `WIDE_INTEGER_HAS_LIMB_TYPE_UINT64` | `1` | `1` |
| `WITH_CCRYPTO` | undefined | undefined |
| `WITH_INOTIFY` | `1` | undefined |
| `WITH_KQUEUE` | undefined | undefined |
| `WITH_MBEDTLS` | undefined | undefined |
| `WITH_OPENSSL` | `1` | `1` |
| `WITH_UTP` | `1` | undefined |
| `WITH_WOLFSSL` | undefined | undefined |
| `WORKAROUND_CLANG_TIDY_GH44701` | undefined | undefined |
| `WORKAROUND_CLANG_TIDY_GH98823` | undefined | undefined |
| `_LINUX_QUOTA_VERSION` | undefined | undefined |
| `_MSVC_LANG` | undefined | undefined |
| `_WIN32` | undefined | undefined |
| `__ANDROID__` | undefined | undefined |
| `__APPLE__` | undefined | undefined |
| `__DragonFly__` | undefined | undefined |
| `__FreeBSD__` | undefined | undefined |
| `__GNUC_MINOR__` | `2` | `2` |
| `__GNUC__` | `14` | `14` |
| `__HAIKU__` | undefined | undefined |
| `__MINGW32__` | undefined | undefined |
| `__NetBSD_Version__` | undefined | undefined |
| `__NetBSD__` | undefined | undefined |
| `__OpenBSD__` | undefined | undefined |
| `__TRANSMISSION__` | `1` | `1` |
| `__UCLIBC__` | undefined | undefined |
| `__clang__` | undefined | undefined |
| `__clang_analyzer__` | undefined | undefined |
| `__cplusplus` | `201703L` | `201703L` |
| `__has_include` | undefined (compiler operator, not a macro) | undefined (operator) |
| `__linux__` | `1` | `1` |
| `__sun` | undefined | undefined |

## 5. Differences from the RULEBOOK R4.27 table

Everything in the R4.27 table matches the reference build except these:

- `USE_COPY_FILE_RANGE`, `USE_SENDFILE64`: neither is a `-D` flag and neither is in any target's compile definitions. They are defined, or not, by `file-posix.cc` itself. On Linux, `#if defined(HAVE_COPY_FILE_RANGE) && LINUX_VERSION_CODE >= KERNEL_VERSION(5, 3, 0)` (`file-posix.cc:38-42`) defines `USE_COPY_FILE_RANGE`, which is active in the reference build (`HAVE_COPY_FILE_RANGE` is defined; the kernel headers are at least 5.3). `USE_SENDFILE64` is in the `#elif defined(HAVE_SENDFILE64)` branch that the `__linux__` branch above excludes, so it is inactive. A translator follows the file's `#define` and `#if`, not the `-D` list.
- `BUILD_MAC_CLIENT`: used by `platform.cc` (`#if`/`#ifdef`); undefined in the reference build (macOS client not built), so the inactive branch is taken.
- `WITH_UTP`: defined for `libtransmission.a`, undefined for `libtransmission-test`.
- `HAVE_FLOCK`, `HAVE_POSIX_FADVISE`, `HAVE_PREAD`, `HAVE_PWRITE`, `HAVE_FALLOCATE64`, `HAVE_POSIX_FALLOCATE`, `HAVE_MKDTEMP`, `HAVE_GETMNTENT`, `HAVE_SYS_STATVFS_H`, `HAVE_COPY_FILE_RANGE`: defined for `libtransmission.a`, undefined for `libtransmission-test` (the test objects do not get these `-D` flags).
- `HAVE_SYS_SIGNALFD_H` (not in the R4.27 table): undefined for both targets. It is defined only for the daemon and CLI targets.
- `HAVE_HTONLL`, `HAVE_NTOHLL`: undefined. Their CMake cache entries are empty. `HAVE_STRCASESTR` and `HAVE_ICONV` have no CMake cache entry, so they are undefined.
