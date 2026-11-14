//! Builds the vendored `upstream/third-party/libdeflate` into OUT_DIR with the same
//! source list as its CMakeLists.txt (static lib; compression, decompression, zlib and
//! gzip all ON, as upstream passes only BUILD_SHARED_LIB=OFF, BUILD_GZIP=OFF) and
//! generates bindings.
use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../upstream/third-party/libdeflate");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    // CMake LIB_SOURCES (.c files). The arch-specific cpu_features files are
    // guarded internally by architecture #ifs.
    let sources = [
        "lib/arm/cpu_features.c",
        "lib/utils.c",
        "lib/x86/cpu_features.c",
        "lib/deflate_compress.c",
        "lib/deflate_decompress.c",
        "lib/adler32.c",
        "lib/zlib_compress.c",
        "lib/zlib_decompress.c",
        "lib/crc32.c",
        "lib/gzip_compress.c",
        "lib/gzip_decompress.c",
    ];

    let mut build = cc::Build::new();
    // CMake: CMAKE_C_STANDARD 99, CMAKE_C_FLAGS_RELEASE "-O2 -DNDEBUG".
    build
        .std("c99")
        .include(&root)
        .define("NDEBUG", None)
        .opt_level(2)
        .warnings(false);
    for s in &sources {
        build.file(root.join(s));
    }
    build.compile("deflate");

    // Rebuild on any change to the vendored tree.
    println!("cargo:rerun-if-changed={}", root.join("lib").display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("libdeflate.h").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        root.join("common_defs.h").display()
    );

    bindgen::Builder::default()
        .header(root.join("libdeflate.h").to_str().unwrap())
        .clang_arg(format!("-I{}", root.display()))
        .clang_arg("-std=c99")
        // Used by upstream: rpc-server.cc, tr-web / blocklist (gzip), see README.
        .allowlist_function("libdeflate_alloc_compressor")
        .allowlist_function("libdeflate_free_compressor")
        .allowlist_function("libdeflate_deflate_compress_bound")
        .allowlist_function("libdeflate_gzip_compress")
        .allowlist_function("libdeflate_alloc_decompressor")
        .allowlist_function("libdeflate_free_decompressor")
        .allowlist_function("libdeflate_gzip_decompress")
        // Not used by libtransmission; added for the smoke test.
        .allowlist_function("libdeflate_crc32")
        .allowlist_type("libdeflate_result")
        .allowlist_type("libdeflate_compressor")
        .allowlist_type("libdeflate_decompressor")
        .rustified_enum("libdeflate_result")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
