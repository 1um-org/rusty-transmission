//! Builds vendored libnatpmp (`natpmp.c`, `getgateway.c`) from `upstream/third-party/libnatpmp`
//! into OUT_DIR with `-DENABLE_STRNATPMPERR` (as upstream's CMake target) and generates bindings.
use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../upstream/third-party/libnatpmp");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let windows = env::var("CARGO_CFG_WINDOWS").is_ok();

    let mut sources = vec!["natpmp.c", "getgateway.c"];
    if windows {
        sources.push("wingettimeofday.c");
    }

    // each define is written once: cc gets the macro, bindgen the matching -D flag
    let defines = ["ENABLE_STRNATPMPERR", "NATPMP_STATICLIB"];
    let mut build = cc::Build::new();
    build.std("c11").include(&root).warnings(false);
    for d in defines {
        build.define(d, None);
    }
    for s in &sources {
        build.file(root.join(s));
        println!("cargo:rerun-if-changed={}", root.join(s).display());
    }
    build.compile("natpmp");
    for h in ["natpmp.h", "natpmp_declspec.h", "getgateway.h"] {
        println!("cargo:rerun-if-changed={}", root.join(h).display());
    }
    if windows {
        println!("cargo:rustc-link-lib=ws2_32");
        println!("cargo:rustc-link-lib=iphlpapi");
    }

    let header = root.join("natpmp.h");
    let mut b = bindgen::Builder::default()
        .header_contents("wrapper.h", &format!("#include \"{}\"\n", header.display()))
        .clang_arg(format!("-I{}", root.display()));
    for d in defines {
        b = b.clang_arg(format!("-D{d}"));
    }
    for f in [
        "initnatpmp",
        "closenatpmp",
        "sendpublicaddressrequest",
        "sendnewportmappingrequest",
        "readnatpmpresponseorretry",
        "strnatpmperr",
    ] {
        b = b.allowlist_function(f);
    }
    b.allowlist_type("natpmp_t")
        .allowlist_type("natpmpresp_t")
        .allowlist_var("NATPMP_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
