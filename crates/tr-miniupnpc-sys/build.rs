//! Builds vendored miniupnpc (static) from `upstream/third-party/miniupnp/miniupnpc` into
//! OUT_DIR with the sources/defines of upstream's CMake `libminiupnpc-static`, generating
//! `miniupnpcstrings.h` in OUT_DIR from `miniupnpcstrings.h.cmake` (as CMake's configure_file).
use std::env;
use std::fs;
use std::path::PathBuf;

/// CMake's `CMAKE_SYSTEM_NAME` for a Cargo `target_os`; it ends up in miniupnpc's OS_STRING (User-Agent).
fn cmake_system_name(os: &str) -> &str {
    match os {
        "linux" => "Linux",
        "macos" => "Darwin",
        "windows" => "Windows",
        "freebsd" => "FreeBSD",
        "openbsd" => "OpenBSD",
        "netbsd" => "NetBSD",
        "dragonfly" => "DragonFly",
        "solaris" | "illumos" => "SunOS",
        "android" => "Android",
        other => other,
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../upstream/third-party/miniupnp/miniupnpc");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let windows = env::var("CARGO_CFG_WINDOWS").is_ok();
    let apple = env::var("CARGO_CFG_TARGET_VENDOR").is_ok_and(|v| v == "apple");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();

    // configure_file(miniupnpcstrings.h.cmake): OS_STRING = CMAKE_SYSTEM_NAME, version = PROJECT_VERSION.
    let template = root.join("miniupnpcstrings.h.cmake");
    println!("cargo:rerun-if-changed={}", template.display());
    let system_name = cmake_system_name(&os);
    let strings = fs::read_to_string(&template)
        .expect("read miniupnpcstrings.h.cmake")
        .replace("${CMAKE_SYSTEM_NAME}", system_name)
        .replace("${PROJECT_VERSION}", "2.3.3"); // project(miniupnpc VERSION 2.3.3)
    fs::write(out.join("miniupnpcstrings.h"), strings).expect("write miniupnpcstrings.h");

    let sources = [
        "igd_desc_parse.c",
        "miniupnpc.c",
        "minixml.c",
        "minisoap.c",
        "minissdpc.c",
        "miniwget.c",
        "upnpcommands.c",
        "upnpdev.c",
        "upnpreplyparse.c",
        "upnperrors.c",
        "connecthostport.c",
        "portlistingparse.c",
        "receivedata.c",
        "addr_is_reserved.c",
    ];

    // each define is written once: cc gets the macro, bindgen the matching -D flag
    let defines = ["MINIUPNP_STATICLIB"];
    let mut build = cc::Build::new();
    build
        .include(root.join("include"))
        .include(&out)
        .warnings(false);
    for d in defines {
        build.define(d, None);
    }
    if windows {
        build.define("_WIN32_WINNT", "0x0501");
        build.define("_CRT_SECURE_NO_WARNINGS", None);
        build.define("_WINSOCK_DEPRECATED_NO_WARNINGS", None);
        println!("cargo:rustc-link-lib=ws2_32");
        println!("cargo:rustc-link-lib=iphlpapi");
    } else {
        build.define("MINIUPNPC_SET_SOCKET_TIMEOUT", None);
        build.define("MINIUPNPC_GET_SRC_ADDR", None);
        build.define("_BSD_SOURCE", None);
        build.define("_DEFAULT_SOURCE", None);
        if !apple && !os.contains("bsd") && os != "solaris" {
            build.define("_XOPEN_SOURCE", "600");
        }
        if apple {
            build.define("_DARWIN_C_SOURCE", None);
        }
    }
    for s in &sources {
        let p = root.join("src").join(s);
        build.file(&p);
        println!("cargo:rerun-if-changed={}", p.display());
    }
    build.compile("miniupnpc");

    let mut wrapper = String::new();
    for h in ["miniupnpc.h", "upnpcommands.h", "upnperrors.h"] {
        let p = root.join("include").join(h);
        println!("cargo:rerun-if-changed={}", p.display());
        wrapper.push_str(&format!("#include \"{}\"\n", p.display()));
    }

    let mut b = bindgen::Builder::default()
        .header_contents("wrapper.h", &wrapper)
        .clang_arg(format!("-I{}", root.join("include").display()))
        .clang_arg(format!("-I{}", out.display()));
    for d in defines {
        b = b.clang_arg(format!("-D{d}"));
    }
    for f in [
        "upnpDiscover",
        "freeUPNPDevlist",
        "UPNP_GetValidIGD",
        "FreeUPNPUrls",
        "UPNP_AddPortMapping",
        "UPNP_DeletePortMapping",
        "UPNP_GetSpecificPortMappingEntry",
        "strupnperror",
    ] {
        b = b.allowlist_function(f);
    }
    b.allowlist_type("UPNPDev")
        .allowlist_type("UPNPUrls")
        .allowlist_type("IGDdatas")
        .allowlist_var("MINIUPNPC_API_VERSION")
        .allowlist_var("UPNPCOMMAND_.*")
        .allowlist_var("UPNPDISCOVER_.*")
        .wrap_unsafe_ops(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}

#[cfg(test)]
mod tests {
    use super::cmake_system_name;

    #[test]
    fn maps_cargo_os_to_cmake_system_name() {
        assert_eq!(cmake_system_name("freebsd"), "FreeBSD");
        assert_eq!(cmake_system_name("openbsd"), "OpenBSD");
        assert_eq!(cmake_system_name("netbsd"), "NetBSD");
        assert_eq!(cmake_system_name("dragonfly"), "DragonFly");
        assert_eq!(cmake_system_name("solaris"), "SunOS");
        assert_eq!(cmake_system_name("android"), "Android");
        assert_eq!(cmake_system_name("linux"), "Linux");
    }
}
