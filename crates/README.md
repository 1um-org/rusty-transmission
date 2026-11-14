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
