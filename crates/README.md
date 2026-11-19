# `*-sys` crate template

Only `tr-<lib>-sys` crates may contain `extern "C"` (D-008); they hold bindings and nothing else.
Reference implementations: `tr-libb64-sys`, `tr-wildmat-sys`, `tr-crcany-sys`.

## Layout

```
crates/tr-<lib>-sys/
  Cargo.toml      links = "<lib>", build = "build.rs", [build-dependencies] bindgen.workspace, cc.workspace
  build.rs        compile vendored C + generate bindings
  src/lib.rs      allow-lints + include!(concat!(env!("OUT_DIR"), "/bindings.rs")); no other code
  tests/link.rs   smoke test calling real functions
```

Shared versions live in root `[workspace.dependencies]` (`bindgen`, `cc`, `cmake`, `pkg-config`).

## build.rs pattern

1. Sources come from `$CARGO_MANIFEST_DIR/../../upstream/third-party/<lib>` (D-009). Never write into `upstream/`; everything is built in `OUT_DIR`.
2. Find what upstream compiles: the library's `CMakeLists.txt` (source list, include dirs, defines), the top-level `upstream/CMakeLists.txt` (`tr_add_external_auto_library`, `CMAKE_C_STANDARD 11`, `-D` options) and `upstream/libtransmission/CMakeLists.txt`. Compile exactly those files with the same defines via `cc::Build` (`.std("c11")`, `.define(..)`), `.warnings(false)`. For libraries that need CMake/autotools-style config, use the `cmake` crate with the same `-D` options as upstream, building into OUT_DIR.
3. `println!("cargo:rerun-if-changed=...")` for each source/header.
4. OpenSSL and libcurl are not vendored: use `pkg-config` (Debian system packages) and emit link flags; still set `links`.
5. Bindings: `bindgen::Builder::default().header_contents("wrapper.h", "#include ...")` with the same `-I` and defines, then
   `.allowlist_function(..)`, `.allowlist_type(..)`, `.allowlist_var(..)` restricted to what libtransmission uses. Find them with
   `grep -rn '<symbol prefix>' upstream/libtransmission upstream/daemon upstream/utils`. Add to the allowlist only on demand; types reachable from allowed functions are pulled in automatically.
6. `src/lib.rs` carries `#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]` and `#![allow(clippy::all, dead_code, unsafe_op_in_unsafe_fn)]`.

## Smoke test

`tests/link.rs` calls real library functions and asserts a known result (base64 of a known string, wildmat match/no-match, crc32c("123456789") == 0xE3069283). It is the evidence the crate builds and links on Linux.

## Running (always in the dev container)

```
scripts/dev.sh cargo test -p tr-libb64-sys
scripts/dev.sh cargo clippy -p tr-libb64-sys --all-targets -- -D warnings
scripts/dev.sh cargo fmt -p tr-libb64-sys --check
```

`scripts/dev.sh` builds `rusty-transmission/dev:latest` (from `docker/dev/Dockerfile`) if missing, mounts the repo at `/w`, uses `CARGO_TARGET_DIR=/w/target/linux` and `CARGO_BUILD_JOBS=4` (override via env).

## tr-libdeflate-sys

libdeflate v1.20 (`upstream/third-party/libdeflate`), `links = "deflate"`. Compiles the same `.c` list as its CMakeLists.txt with all features ON (upstream only passes `BUILD_SHARED_LIB=OFF`, `BUILD_GZIP=OFF`), `-std=c99 -O2 -DNDEBUG`.
Bindings: `libdeflate_alloc_compressor`, `libdeflate_free_compressor`, `libdeflate_deflate_compress_bound`, `libdeflate_gzip_compress`, `libdeflate_alloc_decompressor`, `libdeflate_free_decompressor`, `libdeflate_gzip_decompress` (rpc-server.cc, tr-web/`session.cc` users), enum `libdeflate_result` (rustified), plus `libdeflate_crc32` for the smoke test only.

## tr-libpsl-sys

libpsl 0.21.1 sources (submodule commit f88562a, `0.21.5-30`; upstream CMake still declares 0.21.1), `links = "psl"`. build.rs mirrors upstream's embedded CMakeLists.txt: runs `python3 src/psl-make-dafsa --output-format=cxx+ list/public_suffix_list.dat $OUT_DIR/suffixes_dafsa.h`, fills `libpsl.h` from `libpsl.h.in` (version 0.21.1 / 0x001501), compiles `lookup_string_in_fixed_set.c` + `psl.c` with `ENABLE_BUILTIN=1 PSL_STATIC=1 BUILDING_PSL=1` (no libicu/libidn).
Embedded data: `list/public_suffix_list.dat` from the vendored libpsl submodule, sha256 `8a99ee70...5c6f` (git-tracked in the submodule; no separate version string in the file).
Bindings (web-utils.cc): `psl_builtin`, `psl_registrable_domain`, `psl_str_to_utf8lower`, `psl_free_string`, enum `psl_error_t` (rustified, for `PSL_SUCCESS`), `psl_ctx_t`; `psl_is_public_suffix` for the smoke test only.

## tr-libevent-sys

Vendored libevent fork (`upstream/third-party/libevent`), `links = "event"`. Built by the `cmake` crate into OUT_DIR (Release) with upstream's options: `EVENT__DISABLE_OPENSSL/BENCHMARK/TESTS/REGRESS/SAMPLES=ON`, `EVENT__LIBRARY_TYPE=STATIC` (plus `EVENT__DISABLE_MBEDTLS=ON`). Links static `event` (core+extra incl. evhttp, same target as upstream's `libevent::event`); `event_pthreads` is not built into it and not needed (upstream uses `evthread_set_*_callbacks`, never `evthread_use_pthreads`).
Bindings: functions `event_{active,add,assign,base_dispatch,base_free,base_loop,base_loopexit,base_new,base_once,del,free,get_events,new}`, `evbuffer_{add,add_printf,commit_space,free,get_length,new,pullup,remove,reserve_space}`, `bufferevent_{disable,enable,free,read,setcb,setwatermark,socket_new}`, `evconnlistener_new_bind`, `evhttp_{accept_socket,add_header,bind_listener,bind_socket,connection_get_peer,find_header,free,new,request_get_{command,connection,host,input_buffer,input_headers,output_headers,uri},send_reply,set_allowed_methods,set_gencb}`, `evthread_set_{condition_callbacks,id_callback,lock_callbacks}`, `evutil_{closesocket,inet_ntop,make_listen_socket_reuseable,make_socket_nonblocking,parse_sockaddr_port,socketpair}`; types `event`, `event_base`, `event_callback_fn`, `evbuffer`, `evbuffer_iovec`, `bufferevent`, `evconnlistener`, `evhttp`, `evhttp_request`, `evhttp_connection`, `evhttp_cmd_type`, `evkeyvalq`, `evthread_*_callbacks`; consts `EV_{READ,WRITE,TIMEOUT,PERSIST,ET,CLEAR,SIGNAL}`, `EVLOOP_*`, `EVHTTP_REQ_*`, `LEV_OPT_*`, `BEV_*`, `EVTHREAD_*`, `EVENT_BASE_*`.
Notes: `evutil_socket_t` is a C macro (`int` on Linux), so it is not emitted; use `c_int`. `EV_SET`/`EV_ENABLE`/`EV_ADD` seen in grep are kqueue (BSD) names, not libevent API, and are out of scope.

## tr-openssl-sys

System OpenSSL 3 (`libcrypto` + `libssl`) via pkg-config, `links = "crypto"` (D-009). Bindings (crypto-utils-openssl.cc, crypto_utils_openssl.rs): `EVP_sha1`, `EVP_sha256`, `EVP_MD_CTX_new/free`, `EVP_DigestInit_ex/Update/Final_ex`, `RAND_bytes`, `ERR_get_error`, `ERR_error_string_n`, `OPENSSL_init_crypto`, `SSL_CTX_get_cert_store` (libssl), `X509_STORE_add_cert`, `d2i_X509`, `X509_free`; types `EVP_MD`, `EVP_MD_CTX`, `SSL_CTX`, `X509_STORE`, `X509`; consts `OPENSSL_VERSION_NUMBER`, `OPENSSL_INIT_LOAD_CRYPTO_STRINGS`, `EVP_MAX_MD_SIZE`.
Macros: `EVP_MD_CTX_create/destroy` and `ERR_load_crypto_strings` are function-like macros in C (aliases of `EVP_MD_CTX_new/free` and `OPENSSL_init_crypto(OPENSSL_INIT_LOAD_CRYPTO_STRINGS, NULL)`); bindgen cannot expose them, so call the underlying functions.
Smoke tests: SHA-1 of "abc", `RAND_bytes`, `X509_free(NULL)` no-op, `d2i_X509` on garbage returns null.

## tr-curl-sys

System libcurl (OpenSSL flavour) via pkg-config; it has no `links` key since RW-09 (B60): the `curl` crate's `curl-sys` declares `links = "curl"` and cargo allows one per graph, both link the same system libcurl. libtransmission's web layer now uses the `curl` crate; this crate stays for the `tr_net_init_mgr` global init (utils.rs) and `crates/utils/src/remote.rs` until RW-24. Enums are bound as plain consts without enum-name prefix (`CURLE_OK`, `CURLOPT_URL`, ...; `CURLOPT_*` are `CURLoption` u32 values, cast with `as _` for the variadic `curl_easy_setopt`). Bindings: `curl_easy_{cleanup,getinfo,init,pause,perform,reset,setopt,strerror}`, `curl_global_{init,cleanup}`, `curl_multi_{add_handle,cleanup,info_read,init,perform,remove_handle,wait}`, `curl_share_{init,cleanup,setopt}`, `curl_slist_{append,free_all}`, `curl_version`, `curl_version_info`; types `CURL`, `CURLM`, `CURLSH`, `CURLcode`, `CURLMcode`, `CURLSHcode`, `CURLMsg`, `curl_slist`, `curl_socket_t`, `curl_version_info_data`, callbacks; consts `CURLE_*`, `CURLOPT_*`, `CURLINFO_*`, `CURLM_OK`, `CURLMSG_DONE`, `CURLPAUSE_CONT`, `CURLSHE_OK`, `CURLSHOPT_SHARE`, `CURL_GLOBAL_*`, `CURL_LOCK_DATA_*`, `CURL_IPRESOLVE_*`, `CURL_HTTP_VERSION_1_1`, `CURL_NETRC_OPTIONAL`, `CURL_WRITEFUNC_PAUSE`, `CURLVERSION_NOW`, `CURLAUTH_ANY`. `curl_easy_setopt/getinfo` are variadic; bindgen emits `extern "C" fn(.., ...)`, callable directly.

## tr-libutp-sys, tr-dht-sys, tr-libnatpmp-sys, tr-miniupnpc-sys

All four build from `upstream/third-party/` in OUT_DIR with the files/defines of upstream's CMake targets; they contain no logic.

- **tr-libutp-sys** (`links = "utp"`): C++17 via `cc` `.cpp(true)` (C++ runtime linked by `cc`), sources `utp_{api,callbacks,hash,internal,packedsockaddr,utils}.cpp`, `-DPOSIX` (`WIN32` + `libutp_inet_ntop.cpp` on Windows). Bindings allowlist: `utp_init utp_destroy utp_set_callback utp_context_set_option utp_context_{set,get}_userdata utp_{set,get}_userdata utp_create_socket utp_connect utp_write utp_read_drained utp_close utp_getpeername utp_process_udp utp_check_timeouts utp_issue_deferred_acks`; types `utp_context utp_socket utp_callback_arguments utp_callback_t`; vars `UTP_*`, `utp_error_code_names`.
- **tr-dht-sys** (`links = "dht"`): `dht.c`, C11. `dht.c` needs the embedder to define `dht_hash`, `dht_random_bytes`, `dht_sendto`, `dht_blacklisted` (and `dht_gettimeofday` on Windows/MSVC); tr-dht.cc provides them, so the translated libtransmission must. `tests/link.rs` defines minimal test-only versions. Allowlist: `dht_init dht_uninit dht_periodic dht_ping_node dht_search dht_nodes dht_get_nodes` + the four callback declarations, `dht_callback_t`, `DHT_EVENT_*`. dht.h needs `<stdio.h> <time.h> <sys/socket.h> <netinet/in.h>` before it; build.rs's bindgen wrapper adds them.
- **tr-libnatpmp-sys** (`links = "natpmp"`): `natpmp.c getgateway.c`, `-DENABLE_STRNATPMPERR -DNATPMP_STATICLIB`. Allowlist: `initnatpmp closenatpmp sendpublicaddressrequest sendnewportmappingrequest readnatpmpresponseorretry strnatpmperr`, `natpmp_t natpmpresp_t`, `NATPMP_*`.
- **tr-miniupnpc-sys** (`links = "miniupnpc"`): the 14 sources of `libminiupnpc-static`, defines `MINIUPNP_STATICLIB MINIUPNPC_SET_SOCKET_TIMEOUT MINIUPNPC_GET_SRC_ADDR _BSD_SOURCE _DEFAULT_SOURCE _XOPEN_SOURCE=600`. `miniupnpcstrings.h` is generated into OUT_DIR from `miniupnpcstrings.h.cmake` (OS_STRING from target OS, version 2.3.3 = `project(VERSION)`). Allowlist: `upnpDiscover freeUPNPDevlist UPNP_GetValidIGD FreeUPNPUrls UPNP_AddPortMapping UPNP_DeletePortMapping UPNP_GetSpecificPortMappingEntry strupnperror`, `UPNPDev UPNPUrls IGDdatas`, `MINIUPNPC_API_VERSION UPNPCOMMAND_* UPNPDISCOVER_*`.
