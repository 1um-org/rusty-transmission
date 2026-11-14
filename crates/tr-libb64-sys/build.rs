//! Builds the vendored C sources from `upstream/third-party/libb64` into OUT_DIR
//! (same files as upstream's CMake target, C11) and generates bindings.
use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let tp = manifest.join("../../upstream/third-party");
    let include = tp.join("libb64/include");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    let sources = ["libb64/src/cencode.c", "libb64/src/cdecode.c"];

    let mut build = cc::Build::new();
    build.std("c11").include(&include).warnings(false);
    for s in &sources {
        build.file(tp.join(s));
        println!("cargo:rerun-if-changed={}", tp.join(s).display());
    }
    build.compile("b64");

    let headers = [
        "libb64/include/b64/cencode.h",
        "libb64/include/b64/cdecode.h",
    ];
    let mut wrapper = String::new();
    for h in &headers {
        let p = tp.join(h);
        println!("cargo:rerun-if-changed={}", p.display());
        wrapper.push_str(&format!("#include \"{}\"\n", p.display()));
    }

    bindgen::Builder::default()
        .header_contents("wrapper.h", &wrapper)
        .clang_arg(format!("-I{}", include.display()))
        .clang_arg("-std=c11")
        .allowlist_function("base64_init_encodestate")
        .allowlist_function("base64_encode_block")
        .allowlist_function("base64_encode_blockend")
        .allowlist_function("base64_init_decodestate")
        .allowlist_function("base64_decode_block")
        .allowlist_type("base64_encodestate")
        .allowlist_type("base64_decodestate")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
