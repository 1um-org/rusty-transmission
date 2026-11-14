use crate::*;
//@ upstream: libtransmission/subprocess.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//|
//| bool tr_spawn_async(
//|     char const* const* cmd,
//|     std::map<std::string_view, std::string_view> const& env,
//|     std::string_view work_dir,
//|     tr_error* error);
pub use crate::subprocess_posix::tr_spawn_async;
