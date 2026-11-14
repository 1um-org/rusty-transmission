// [deviation: subprocess_test_program.001]
use libtransmission::*;
use std::ffi::OsStr;
//@ upstream: tests/libtransmission/subprocess-test-program.cc
//| // This file Copyright (C) 2017-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <libtransmission/file.h> // tr_sys_dir_get_current()
// [deviation: subprocess_test_program.001]
use libtransmission::file::*;
//| #include <libtransmission/utils.h> // tr_env_get_string()
// [deviation: subprocess_test_program.001]
use libtransmission::utils::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
// [deviation: subprocess_test_program.001]
use libtransmission::shim::*;
//| #include <fmt/ostream.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <fstream>
// [no-equivalent: #include of C++ standard library]
use std::fs::File;
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| int main(int argc, char** argv)
//| {
// [gap: C main() returns int; RULEBOOK has no row for a test-tree helper program entry point (1.3 covers utils binaries only). Body is main_body, wrapped by pub fn main below]
fn main_body(argv: &[Vec<u8>]) -> i32 {
//|     if (argc < 3)
//|     {
    if argv.len() < 3 {
//|         return 1;
        return 1;
//|     }
    }
//|
//|     auto const result_path = std::string{ argv[1] };
    let result_path: Vec<u8> = argv[1].clone();
//|     auto const test_action = std::string{ argv[2] };
    let test_action: Vec<u8> = argv[2].clone();
//|     auto const tmp_result_path = result_path + ".tmp";
    let tmp_result_path: Vec<u8> = [result_path.clone(), b".tmp".to_vec()].concat();
//|
//|     auto out = std::ofstream(tmp_result_path.c_str(), std::ios::out | std::ios::trunc | std::ios::binary);
// [gap: std::ofstream with out|trunc|binary; no rule row for C++ file streams. File::create truncates; binary is a no-op on POSIX]
    let mut out: Option<File> = File::create(OsStr::from_bytes(&tmp_result_path)).ok();
//|     if (!out)
//|     {
    if out.is_none() {
//|         return 1;
        return 1;
//|     }
    }
//|
//|     if (test_action == "--dump-args")
//|     {
    if test_action == b"--dump-args" {
//|         for (int i = 3; i < argc; ++i)
//|         {
        {
            let mut i: usize = 3;
            while i < argv.len() {
//|             fmt::print(out, "{:s}\n", argv[i]);
                let _ = out.as_mut().unwrap().write_all(&bformat!("{}\n", B(&argv[i])));
//|         }
                i += 1;
            }
        }
//|     }
//|     else if (test_action == "--dump-env")
//|     {
    } else if test_action == b"--dump-env" {
//|         for (int i = 3; i < argc; ++i)
//|         {
        {
            let mut i: usize = 3;
            while i < argv.len() {
//|             fmt::print(out, "{:s}\n", tr_env_get_string(argv[i], "<null>"));
                let _ = out.as_mut().unwrap().write_all(&bformat!("{}\n", B(&tr_env_get_string(&argv[i], b"<null>"))));
//|         }
                i += 1;
            }
        }
//|     }
//|     else if (test_action == "--dump-cwd")
//|     {
    } else if test_action == b"--dump-cwd" {
//|         auto cwd = tr_sys_dir_get_current(nullptr);
        let mut cwd: Vec<u8> = tr_sys_dir_get_current(None);
//|
//|         if (std::empty(cwd))
//|         {
        if cwd.is_empty() {
//|             cwd = "<null>";
            cwd = b"<null>".to_vec();
//|         }
        }
//|
//|         fmt::print(out, "{:s}\n", cwd);
        let _ = out.as_mut().unwrap().write_all(&bformat!("{}\n", B(&cwd)));
//|     }
//|     else
//|     {
    } else {
//|         out.close();
        drop(out.take());
//|         (void)std::remove(tmp_result_path.c_str());
        let tmp_c = shim::c_str(&tmp_result_path);
        // SAFETY: tmp_c is NUL-terminated and alive for the duration of the call.
        let _ = unsafe { libc::remove(tmp_c.as_ptr()) };
//|         return 1;
        return 1;
//|     }
    }
//|
//|     out.close();
    drop(out.take());
//|     tr_sys_path_rename(tmp_result_path.c_str(), result_path.c_str());
    let tmp_c2 = shim::c_str(&tmp_result_path);
    let res_c = shim::c_str(&result_path);
    tr_sys_path_rename(tmp_c2.as_ptr(), res_c.as_ptr(), None);
//|     return 0;
    return 0;
//| }
}
// [gap: no rule row for a test-tree helper program entry point; process exit code carries main_body's return value]
pub fn main() {
    let argv: Vec<Vec<u8>> = std::env::args_os().map(OsStringExt::into_vec).collect();
    std::process::exit(main_body(&argv));
}
