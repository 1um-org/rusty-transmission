//! Builds the vendored C sources from `upstream/third-party/madler-crcany` into OUT_DIR
//! (same files as upstream's CMake target, C11) and generates bindings.
use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let tp = manifest.join("../../upstream/third-party");
    let include = tp.join("madler-crcany");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    let mut build = cc::Build::new();
    build.std("c11").include(&include).warnings(false);
    let source = tp.join("madler-crcany/crc32iscsi.c");
    build.file(&source);
    println!("cargo:rerun-if-changed={}", source.display());
    build.compile("crcany");

    let header = tp.join("madler-crcany/crc32iscsi.h");
    println!("cargo:rerun-if-changed={}", header.display());
    let wrapper = format!("#include \"{}\"\n", header.display());

    bindgen::Builder::default()
        .header_contents("wrapper.h", &wrapper)
        .clang_arg(format!("-I{}", include.display()))
        .clang_arg("-std=c11")
        .allowlist_function("crc32iscsi_byte")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
