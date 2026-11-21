#![cfg_attr(rustfmt, rustfmt::skip)]
//@ upstream: tests/utils/run_transmission_show.cmake
//| # compare the output of transmission-show to a reference file.
//| # returns 0 if the files match, nonzero otherwise.
//| ##
//|
// The `-P` script body: its `-D` script variables are the `&str` parameters (D-143). `working_dir` is the
// WORKING_DIRECTORY of the registration; it is passed to the child process, never a process-wide chdir.
fn run_transmission_show(transmission_show: &str, torrent_file: &str, reference_file: &str, working_dir: &str) {
//| if(CMAKE_VERSION VERSION_LESS 3.14)
// [deviation: run_transmission_show.001]
//|     # --ignore-eol was introduced in CMake 3.14
//|     message(STATUS "skipping transmission-show test; cmake version too old")
// [deviation: run_transmission_show.001]
//| else()
// [no-equivalent: CMake version gate; the else branch is the Rust body]
//|     get_filename_component(torrent_basename "${torrent_file}" NAME)
    let torrent_basename = std::path::Path::new(torrent_file).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
//|     set(output_file ${CMAKE_CURRENT_BINARY_DIR}/${torrent_basename}.out)
    // [deviation: run_transmission_show.003] CMAKE_CURRENT_BINARY_DIR becomes CARGO_TARGET_TMPDIR, the scratch directory of an integration test.
    let output_file = format!("{}/{}.out", env!("CARGO_TARGET_TMPDIR"), torrent_basename);
//|
//|     message(STATUS "transmission_show ${transmission_show}")
    // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln! (CMake messages go to stderr; the test harness captures them).
    eprintln!("transmission_show {}", transmission_show);
//|     message(STATUS "       input_file ${torrent_file}")
    // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln!.
    eprintln!("       input_file {}", torrent_file);
//|     message(STATUS "      output_file ${output_file}")
    // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln!.
    eprintln!("      output_file {}", output_file);
//|     message(STATUS "   reference_file ${reference_file}")
    // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln!.
    eprintln!("   reference_file {}", reference_file);
//|
//|     # We want UTF-8
//|     set(ENV{LC_ALL} "en_US.UTF-8")
    // [deviation: run_transmission_show.002] set(ENV{...}) becomes the environment of the child Command below.
    let env_lc_all = "en_US.UTF-8";
//|
//|     # The app's output includes timestamps, so fake our TZ to ensure
//|     # the test doesn't depend on the physical TZ of the test machine
//|     set(ENV{TZ} "UTC")
    // [deviation: run_transmission_show.002] set(ENV{...}) becomes the environment of the child Command below.
    let env_tz = "UTC";
//|
//|     execute_process(
//|         COMMAND ${transmission_show} ${torrent_file}
//|         OUTPUT_FILE ${output_file}
//|         ERROR_FILE ${output_file})
    // execute_process has no RESULT_VARIABLE here and never aborts; the Rust test is stricter (RS-15): a failure to create the file or spawn the child panics with its cause instead of surfacing as a bare compare failure.
    let out = std::fs::File::create(&output_file).expect("create the output file");
    let err = out.try_clone().expect("clone the output file handle");
    std::process::Command::new(transmission_show)
        .arg(torrent_file)
        .current_dir(working_dir)
        .env("LC_ALL", env_lc_all)
        .env("TZ", env_tz)
        .stdout(out)
        .stderr(err)
        .status()
        .expect("spawn transmission-show");
//|
//|     execute_process(
//|         COMMAND ${CMAKE_COMMAND} -E compare_files --ignore-eol ${reference_file} ${output_file}
//|         RESULT_VARIABLE STATUS)
    // [deviation: run_transmission_show.005] `${CMAKE_COMMAND} -E compare_files --ignore-eol` is emulated in-process by compare_files_ignore_eol (line endings ignored, nothing else).
    let status: i32 = if compare_files_ignore_eol(reference_file, &output_file) { 0 } else { 1 };
//|
//|     if(STATUS AND NOT STATUS EQUAL 0)
    if status != 0 {
//|         file(READ ${reference_file} CONTENTS)
        let contents = String::from_utf8_lossy(&std::fs::read(reference_file).unwrap_or_default()).into_owned();
//|         message(STATUS "EXPECTED CONTENTS (${reference_file}):")
        // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln!.
        eprintln!("EXPECTED CONTENTS ({}):", reference_file);
//|         message("${CONTENTS}")
        // [deviation: run_transmission_show.004] message(...) becomes eprintln!.
        eprintln!("{}", contents);
//|
//|         file(READ ${output_file} CONTENTS)
        let contents = String::from_utf8_lossy(&std::fs::read(&output_file).unwrap_or_default()).into_owned();
//|         message(STATUS "RECEIVED CONTENTS (${output_file}):")
        // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln!.
        eprintln!("RECEIVED CONTENTS ({}):", output_file);
//|         message("${CONTENTS}")
        // [deviation: run_transmission_show.004] message(...) becomes eprintln!.
        eprintln!("{}", contents);
//|
//|         find_program(DIFF_EXEC diff)
        // [deviation: run_transmission_show.006] find_program is a PATH probe: a program that starts with --version is found.
        let mut diff_exec: Option<(&str, Vec<&str>)> = if program_found("diff") { Some(("diff", Vec::new())) } else { None };
//|         if(NOT DIFF_EXEC)
        if diff_exec.is_none() {
//|             find_program(GIT_EXEC git)
            // [deviation: run_transmission_show.006] find_program is a PATH probe (see above).
            let git_exec = program_found("git");
//|             if(GIT_EXEC)
            if git_exec {
//|                 set(DIFF_EXEC "${GIT_EXEC}" diff --no-index)
                // [deviation: run_transmission_show.006] the DIFF_EXEC command list is ("git", "diff", "--no-index").
                diff_exec = Some(("git", vec!["diff", "--no-index"]));
//|             endif()
            }
//|         endif()
        }
//|         if(DIFF_EXEC)
        if let Some((diff_prog, diff_args)) = diff_exec {
//|             message(STATUS "DIFF:")
            // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln!.
            eprintln!("DIFF:");
//|             execute_process(COMMAND ${DIFF_EXEC} --unified ${reference_file} ${output_file})
            let _ = std::process::Command::new(diff_prog)
                .args(diff_args)
                .arg("--unified")
                .arg(reference_file)
                .arg(&output_file)
                .status();
//|         endif()
        }
//|
//|         file(REMOVE ${output_file})
        let _ = std::fs::remove_file(&output_file);
//|         message(FATAL_ERROR "failed: files '${reference_file}' and '${output_file}' do not match")
        panic!("failed: files '{}' and '{}' do not match", reference_file, output_file);
//|     else()
    } else {
//|         file(REMOVE ${output_file})
        let _ = std::fs::remove_file(&output_file);
//|         message(STATUS "passed")
        // [deviation: run_transmission_show.004] message(STATUS ...) becomes eprintln!.
        eprintln!("passed");
//|     endif()
    }
//| endif()
// [no-equivalent: CMake version gate; see the if at the top of the script]
}

// `cmake -E compare_files --ignore-eol`: equal when the lines match with CR/LF line endings ignored.
fn compare_files_ignore_eol(a: &str, b: &str) -> bool {
    fn lines(bytes: &[u8]) -> Vec<&[u8]> {
        bytes.split(|&c| c == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).collect()
    }
    let x = std::fs::read(a).unwrap_or_else(|e| panic!("read {a}: {e}"));
    let y = std::fs::read(b).unwrap_or_else(|e| panic!("read {b}: {e}"));
    lines(&x) == lines(&y)
}

// `find_program`: the program is found when it can be started from PATH.
fn program_found(prog: &str) -> bool {
    std::process::Command::new(prog)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

//@ upstream: tests/utils/CMakeLists.txt
//| function(AddShowTest name file_basename)
//|     add_test(
//|         NAME ${name}
//|         COMMAND
//|             ${CMAKE_COMMAND}
//|             -D transmission_show:string=$<TARGET_FILE:transmission-show>
//|             -D torrent_file:string=assets/${file_basename}.torrent
//|             -D reference_file:string=${CMAKE_CURRENT_SOURCE_DIR}/assets/${file_basename}.show
//|             -P "${CMAKE_CURRENT_SOURCE_DIR}/run_transmission_show.cmake"
//|         WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR})
// [no-equivalent: add_test registration; the #[test] fn is emitted by the macro below]
//| endfunction()
// [no-equivalent: function end; the macro_rules! AddShowTest below is the translation]
// AddShowTest(name file_basename) expands to a #[test] fn named `name` that runs the script with the registration's
// -D variables. $<TARGET_FILE:transmission-show> is the cargo bin path; ${CMAKE_CURRENT_SOURCE_DIR} is the upstream dir.
macro_rules! AddShowTest {
    ($name:ident, $file_basename:literal) => {
        #[test]
        fn $name() {
            run_transmission_show(
                env!("CARGO_BIN_EXE_transmission-show"),
                concat!("assets/", $file_basename, ".torrent"),
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../upstream/tests/utils/assets/", $file_basename, ".show"),
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../upstream/tests/utils"),
            );
        }
    };
}
//|
//| # disabled AddShowTest(transmission-show-bittorrent-v2 bittorrent-v2-test)
//| AddShowTest(transmission-show-bittorrent-v2-hybrid-test bittorrent-v2-hybrid-test)
AddShowTest!(transmission_show_bittorrent_v2_hybrid_test, "bittorrent-v2-hybrid-test");
//| AddShowTest(transmission-show-inner-sanctum Inner_Sanctum_movie_archive)
AddShowTest!(transmission_show_inner_sanctum, "Inner_Sanctum_movie_archive");
//| AddShowTest(transmission-show-thor Thor_and_the_Amazon_Women.avi)
AddShowTest!(transmission_show_thor, "Thor_and_the_Amazon_Women.avi");
//| AddShowTest(transmission-show-ubuntu ubuntu-20.04.3-desktop-amd64.iso)
AddShowTest!(transmission_show_ubuntu, "ubuntu-20.04.3-desktop-amd64.iso");
//| AddShowTest(transmission-show-ubuntu-hybrid hybrid-single-ubuntu-20.04.3-desktop-amd64.iso)
AddShowTest!(transmission_show_ubuntu_hybrid, "hybrid-single-ubuntu-20.04.3-desktop-amd64.iso");
//| AddShowTest(transmission-show-bitcomet-path.utf8 bitcomet.utf-8.special)
AddShowTest!(transmission_show_bitcomet_path_utf8, "bitcomet.utf-8.special");
