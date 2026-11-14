//! Builds the vendored `upstream/third-party/libpsl` into OUT_DIR the way upstream's
//! embedded CMakeLists.txt does: generate `suffixes_dafsa.h` from
//! `list/public_suffix_list.dat` with `src/psl-make-dafsa --output-format=cxx+`,
//! configure `libpsl.h` from `libpsl.h.in`, compile `lookup_string_in_fixed_set.c`
//! and `psl.c` with ENABLE_BUILTIN=1 (no libicu/libidn).
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const VERSION: &str = "0.21.1";
const VERSION_NUMBER: &str = "0x001501";

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../upstream/third-party/libpsl");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    let list = root.join("list/public_suffix_list.dat");
    let script = root.join("src/psl-make-dafsa");
    let header_in = root.join("include/libpsl.h.in");
    for p in [&list, &script, &header_in] {
        println!("cargo:rerun-if-changed={}", p.display());
    }

    // suffixes_dafsa.h
    let dafsa = out.join("suffixes_dafsa.h");
    let status = Command::new("python3")
        .arg(&script)
        .arg("--output-format=cxx+")
        .arg(&list)
        .arg(&dafsa)
        .status()
        .expect("failed to run python3 (needed for psl-make-dafsa)");
    assert!(status.success(), "psl-make-dafsa failed");

    // libpsl.h (CMake configure_file)
    let mut parts = VERSION.split('.');
    let (maj, min, pat) = (
        parts.next().unwrap(),
        parts.next().unwrap(),
        parts.next().unwrap(),
    );
    let header = fs::read_to_string(&header_in)
        .unwrap()
        .replace("@LIBPSL_VERSION_NUMBER@", VERSION_NUMBER)
        .replace("@LIBPSL_VERSION_MAJOR@", maj)
        .replace("@LIBPSL_VERSION_MINOR@", min)
        .replace("@LIBPSL_VERSION_PATCH@", pat)
        .replace("@LIBPSL_VERSION@", VERSION);
    fs::write(out.join("libpsl.h"), header).unwrap();

    let mut build = cc::Build::new();
    build
        .std("c11")
        .include(&out)
        .define("PACKAGE_VERSION", "\"0.21.1\"")
        .define("BUILDING_PSL", "1")
        .define("PSL_STATIC", "1")
        .define("ENABLE_BUILTIN", "1")
        .warnings(false);
    for s in ["src/lookup_string_in_fixed_set.c", "src/psl.c"] {
        build.file(root.join(s));
        println!("cargo:rerun-if-changed={}", root.join(s).display());
    }
    build.compile("psl");

    bindgen::Builder::default()
        .header(out.join("libpsl.h").to_str().unwrap())
        .clang_arg(format!("-I{}", out.display()))
        .clang_arg("-DPSL_STATIC=1")
        // web-utils.cc
        .allowlist_function("psl_builtin")
        .allowlist_function("psl_registrable_domain")
        .allowlist_function("psl_str_to_utf8lower")
        .allowlist_function("psl_free_string")
        // smoke test only
        .allowlist_function("psl_is_public_suffix")
        .allowlist_type("psl_error_t")
        .allowlist_type("psl_ctx_t")
        .rustified_enum("psl_error_t")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
