//! Builds the vendored `upstream/third-party/libpsl` into OUT_DIR the way upstream's
//! embedded CMakeLists.txt does: generate `suffixes_dafsa.h` from
//! `list/public_suffix_list.dat` with `src/psl-make-dafsa --output-format=cxx+`,
//! configure `libpsl.h` from `libpsl.h.in`, compile `lookup_string_in_fixed_set.c`
//! and `psl.c` with ENABLE_BUILTIN=1 (no libicu/libidn).
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../upstream/third-party/libpsl");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    // The version comes from the vendored tree, as upstream's own version.txt says (not the stale
    // CMakeLists.txt values). LIBPSL_VERSION_NUMBER packs major<<16 | minor<<8 | patch.
    let version_file = root.join("version.txt");
    println!("cargo:rerun-if-changed={}", version_file.display());
    let version = fs::read_to_string(&version_file)
        .expect("read libpsl version.txt")
        .trim()
        .to_string();
    let parts: Vec<u32> = version
        .split('.')
        .map(|p| p.parse().expect("libpsl version.txt: numeric parts"))
        .collect();
    assert_eq!(
        parts.len(),
        3,
        "libpsl version.txt: expected major.minor.patch"
    );
    // [deviation: tr_libpsl_sys.001]
    let version_number = format!("0x{:06x}", (parts[0] << 16) | (parts[1] << 8) | parts[2]);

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
    let header = fs::read_to_string(&header_in)
        .unwrap()
        .replace("@LIBPSL_VERSION_NUMBER@", &version_number)
        .replace("@LIBPSL_VERSION_MAJOR@", &parts[0].to_string())
        .replace("@LIBPSL_VERSION_MINOR@", &parts[1].to_string())
        .replace("@LIBPSL_VERSION_PATCH@", &parts[2].to_string())
        .replace("@LIBPSL_VERSION@", &version);
    fs::write(out.join("libpsl.h"), header).unwrap();

    // written once: cc gets the macro, bindgen the matching -D flag
    let (psl_static, psl_static_value) = ("PSL_STATIC", "1");
    let mut build = cc::Build::new();
    build
        .std("c11")
        .include(&out)
        .define("PACKAGE_VERSION", format!("\"{version}\"").as_str())
        .define("BUILDING_PSL", "1")
        .define(psl_static, psl_static_value)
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
        .clang_arg(format!("-D{psl_static}={psl_static_value}"))
        // web-utils.cc
        .allowlist_function("psl_builtin")
        .allowlist_function("psl_get_version")
        .allowlist_function("psl_registrable_domain")
        .allowlist_function("psl_str_to_utf8lower")
        .allowlist_function("psl_free_string")
        // smoke test only
        .allowlist_function("psl_is_public_suffix")
        .allowlist_type("psl_error_t")
        .allowlist_type("psl_ctx_t")
        .rustified_enum("psl_error_t")
        // The header is generated into OUT_DIR above on every run; letting bindgen register it
        // (rerun-if-changed) makes the package dirty on every cargo invocation. Its inputs
        // (libpsl.h.in, version.txt) are already registered explicitly.
        .parse_callbacks(Box::new(
            bindgen::CargoCallbacks::new().rerun_on_header_files(false),
        ))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
