use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/platform.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| struct tr_session;
// [no-equivalent: forward declaration]
//|
//| /** @brief return the directory where the Web Client's web ui files are kept */
//| [[nodiscard]] std::string tr_getWebClientDir(tr_session const* session);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @brief return the directory where session id lock files are stored */
//| [[nodiscard]] std::string tr_getSessionIdDir();
// [no-equivalent: declaration; definition in source section]

//@ upstream: libtransmission/platform.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <list>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef __HAIKU__
// [no-equivalent-block: out-of-scope platform]
//| #include <limits.h> /* PATH_MAX */
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <process.h> /* _beginthreadex(), _endthreadex() */
//| #include <windows.h>
//| #include <shlobj.h> /* SHGetKnownFolderPath(), FOLDERID_... */
//| #ifdef small // workaround name collision between libsmall and rpcndr.h
//| #undef small
//| #endif
//| #else
// [no-equivalent: preprocessor directive]
//| #include <pwd.h>
use libc;
//| #include <unistd.h> /* getuid() */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
// [gap: unknown configuration macro BUILD_MAC_CLIENT]
//| #ifdef BUILD_MAC_CLIENT
// [no-equivalent-block: inactive configuration (BUILD_MAC_CLIENT)]
//| #include <CoreFoundation/CoreFoundation.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __HAIKU__
// [no-equivalent-block: out-of-scope platform]
//| #include <FindDirectory.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/platform.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
use crate::tr_strbuf::tr_strbuf;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| std::string win32_get_known_folder_ex(REFKNOWNFOLDERID folder_id, DWORD flags)
//| {
//|     if (PWSTR path = nullptr; SHGetKnownFolderPath(folder_id, flags | KF_FLAG_DONT_UNEXPAND, nullptr, &path) == S_OK)
//|     {
//|         auto ret = tr_win32_native_to_utf8(path);
//|         CoTaskMemFree(path);
//|         return ret;
//|     }
//|
//|     return {};
//| }
//|
//| auto win32_get_known_folder(REFKNOWNFOLDERID folder_id)
//| {
//|     return win32_get_known_folder_ex(folder_id, KF_FLAG_DONT_VERIFY);
//| }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| std::string getHomeDir()
//| {
fn getHomeDir() -> Vec<u8> {
//|     if (auto dir = tr_env_get_string("HOME"sv); !std::empty(dir))
//|     {
let dir = tr_env_get_string(sv!("HOME"), &[]);
if !dir.is_empty() {
//|         return dir;
return dir;
//|     }
// [deviation: platform.009]
}
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|
//|     if (auto dir = win32_get_known_folder(FOLDERID_Profile); !std::empty(dir))
//|     {
//|         return dir;
//|     }
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     struct passwd pwent = {};
// SAFETY: an all-zero struct passwd is a valid initial value that getpwuid_r overwrites.
let mut pwent: libc::passwd = unsafe { std::mem::zeroed() };
//|     struct passwd* pw = nullptr;
let mut pw: *mut libc::passwd = std::ptr::null_mut();
//|     auto buf = std::array<char, 4096>{};
let mut buf: [u8; 4096] = [0; 4096];
//|     getpwuid_r(getuid(), &pwent, std::data(buf), std::size(buf), &pw);
// SAFETY: pwent, buf and pw are live locals, and buf.len() is the buffer size passed to getpwuid_r.
unsafe { libc::getpwuid_r(libc::getuid(), &mut pwent, buf.as_mut_ptr() as *mut c_char, buf.len(), &mut pw) };
//|     if (pw != nullptr)
//|     {
if !pw.is_null() {
//|         return pw->pw_dir;
// SAFETY: pw is non-null and pw_dir is a NUL-terminated string owned by the passwd entry.
return unsafe { shim::cstr_to_sv((*pw).pw_dir).to_vec() };
//|     }
}
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return {};
return Vec::new();
//| }
}
//|
//| std::string xdgConfigHome()
//| {
fn xdgConfigHome() -> Vec<u8> {
//|     if (auto dir = tr_env_get_string("XDG_CONFIG_HOME"sv); !std::empty(dir))
//|     {
let dir = tr_env_get_string(sv!("XDG_CONFIG_HOME"), &[]);
if !dir.is_empty() {
//|         return dir;
return dir;
//|     }
// [deviation: platform.009]
}
//|
//|     return fmt::format("{:s}/.config"sv, getHomeDir());
// [deviation: platform.001]
return bformat!("{}/.config", shim::B(&getHomeDir()));
//| }
}
//|
//| std::string getXdgEntryFromUserDirs(std::string_view key)
//| {
fn getXdgEntryFromUserDirs(key: &[u8]) -> Vec<u8> {
//|     auto content = std::vector<char>{};
let mut content: Vec<u8> = Vec::new();
//|     if (auto const filename = fmt::format("{:s}/{:s}"sv, xdgConfigHome(), "user-dirs.dirs"sv);
//|         !tr_sys_path_exists(filename) || !tr_file_read(filename, content) || std::empty(content))
//|     {
// [deviation: platform.002]
let filename = bformat!("{}/{}", shim::B(&xdgConfigHome()), shim::B(sv!("user-dirs.dirs")));
if !tr_sys_path_exists__2(&filename, None) || !tr_file_read(&filename, &mut content, None) || content.is_empty() {
//|         return {};
return Vec::new();
//|     }
// [deviation: platform.009]
}
//|
//|     // search for key="val" and extract val
//|     auto const search = fmt::format("{:s}=\"", key);
// [deviation: platform.003]
let search = bformat!("{}=\"", shim::B(key));
//|     auto begin = std::search(std::begin(content), std::end(content), std::begin(search), std::end(search));
// [gap: stl search]
let mut begin: usize = content.windows(search.len()).position(|w| w == search.as_slice()).unwrap_or(content.len());
//|     if (begin == std::end(content))
//|     {
if begin == content.len() {
//|         return {};
return Vec::new();
//|     }
}
//|     std::advance(begin, std::size(search));
// [gap: stl advance]
begin += search.len();
//|     auto const end = std::find(begin, std::end(content), '"');
let end: usize = content[begin..].iter().position(|c| *c == b'"').map_or(content.len(), |i| begin + i);
//|     if (end == std::end(content))
//|     {
if end == content.len() {
//|         return {};
return Vec::new();
//|     }
}
//|     auto val = std::string{ begin, end };
let mut val: Vec<u8> = content[begin..end].to_vec();
//|
//|     // if val contains "$HOME", replace that with getHomeDir()
//|     auto constexpr Home = "$HOME"sv;
let Home: &[u8] = sv!("$HOME");
//|     if (auto const it = std::search(std::begin(val), std::end(val), std::begin(Home), std::end(Home)); it != std::end(val))
//|     {
// [gap: stl search]
let it: usize = val.windows(Home.len()).position(|w| w == Home).unwrap_or(val.len());
if it != val.len() {
//|         val.replace(it, it + std::size(Home), getHomeDir());
val.splice(it..it + Home.len(), getHomeDir());
//|     }
// [deviation: platform.009]
}
//|
//|     return val;
return val;
//| }
}
//|
//| [[nodiscard]] bool isWebClientDir(std::string_view path)
//| {
fn isWebClientDir(path: &[u8]) -> bool {
//|     auto const filename = tr_pathbuf{ path, '/', "index.html"sv };
let filename = tr_pathbuf::new__2((&path, &b'/', &sv!("index.html")));
//|     bool const found = tr_sys_path_exists(filename);
let found: bool = tr_sys_path_exists__2(&filename, None);
//|     tr_logAddTrace(fmt::format("Searching for web interface file '{:s}'", filename));
// [deviation: platform.004]
tr_logAddTrace!(bformat!("Searching for web interface file '{}'", shim::B(filename.sv())));
//|     return found;
return found;
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| std::string tr_getDefaultConfigDir(std::string_view appname)
//| {
pub fn tr_getDefaultConfigDir(mut appname: &[u8]) -> Vec<u8> {
//|     if (std::empty(appname))
//|     {
if appname.is_empty() {
//|         appname = "Transmission"sv;
appname = sv!("Transmission");
//|     }
}
//|
//|     if (auto dir = tr_env_get_string("TRANSMISSION_HOME"sv); !std::empty(dir))
//|     {
let dir = tr_env_get_string(sv!("TRANSMISSION_HOME"), &[]);
if !dir.is_empty() {
//|         return dir;
return dir;
//|     }
// [deviation: platform.009]
}
//|
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//|
//|     return fmt::format("{:s}/Library/Application Support/{:s}"sv, getHomeDir(), appname);
//|
//| #elif defined(_WIN32)
// [no-equivalent-block: out-of-scope platform]
//|
//|     auto const appdata = win32_get_known_folder(FOLDERID_LocalAppData);
//|     return fmt::format("{:s}/{:s}"sv, appdata, appname);
//|
//| #elif defined(__HAIKU__)
// [no-equivalent-block: out-of-scope platform]
//|
//|     char buf[PATH_MAX];
//|     find_directory(B_USER_SETTINGS_DIRECTORY, -1, true, buf, sizeof(buf));
//|     return fmt::format("{:s}/{:s}"sv, buf, appname);
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     return fmt::format("{:s}/{:s}"sv, xdgConfigHome(), appname);
// [deviation: platform.005]
return bformat!("{}/{}", shim::B(&xdgConfigHome()), shim::B(appname));
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| size_t tr_getDefaultConfigDirToBuf(char const* appname, char* buf, size_t buflen)
//| {
pub fn tr_getDefaultConfigDirToBuf(appname: *const c_char, buf: *mut u8, buflen: usize) -> usize {
//|     return tr_strv_to_buf(tr_getDefaultConfigDir(appname != nullptr ? appname : ""), buf, buflen);
// SAFETY: appname is either null (checked first) or a NUL-terminated C string supplied by the caller.
return tr_strv_to_buf(&tr_getDefaultConfigDir(if !appname.is_null() { unsafe { shim::cstr_to_sv(appname) } } else { sv!("") }), buf, buflen);
//| }
}
//|
//| std::string tr_getDefaultDownloadDir()
//| {
pub fn tr_getDefaultDownloadDir() -> Vec<u8> {
//|     if (auto dir = getXdgEntryFromUserDirs("XDG_DOWNLOAD_DIR"sv); !std::empty(dir))
//|     {
let dir = getXdgEntryFromUserDirs(sv!("XDG_DOWNLOAD_DIR"));
if !dir.is_empty() {
//|         return dir;
return dir;
//|     }
// [deviation: platform.009]
}
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     if (auto dir = win32_get_known_folder(FOLDERID_Downloads); !std::empty(dir))
//|     {
//|         return dir;
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __HAIKU__
// [no-equivalent-block: out-of-scope platform]
//|     return fmt::format("{:s}/Desktop"sv, getHomeDir());
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return fmt::format("{:s}/Downloads"sv, getHomeDir());
// [deviation: platform.006]
return bformat!("{}/Downloads", shim::B(&getHomeDir()));
//| }
}
//|
//| size_t tr_getDefaultDownloadDirToBuf(char* buf, size_t buflen)
//| {
pub fn tr_getDefaultDownloadDirToBuf(buf: *mut u8, buflen: usize) -> usize {
//|     return tr_strv_to_buf(tr_getDefaultDownloadDir(), buf, buflen);
return tr_strv_to_buf(&tr_getDefaultDownloadDir(), buf, buflen);
//| }
}
//|
//| // ---
//|
//| std::string tr_getWebClientDir([[maybe_unused]] tr_session const* session)
//| {
pub fn tr_getWebClientDir(session: *const tr_session) -> Vec<u8> {
//|     if (auto dir = tr_env_get_string("CLUTCH_HOME"sv); !std::empty(dir))
//|     {
let dir = tr_env_get_string(sv!("CLUTCH_HOME"), &[]);
if !dir.is_empty() {
//|         return dir;
return dir;
//|     }
// [deviation: platform.009]
}
//|
//|     if (auto dir = tr_env_get_string("TRANSMISSION_WEB_HOME"sv); !std::empty(dir))
//|     {
let dir = tr_env_get_string(sv!("TRANSMISSION_WEB_HOME"), &[]);
if !dir.is_empty() {
//|         return dir;
return dir;
//|     }
// [deviation: platform.009]
}
//|
// [gap: unknown configuration macro BUILD_MAC_CLIENT]
//| #ifdef BUILD_MAC_CLIENT
// [no-equivalent-block: inactive configuration (BUILD_MAC_CLIENT)]
//|
//|     // look in the Application Support folder
//|     if (auto path = tr_pathbuf{ session->configDir(), "/public_html"sv }; isWebClientDir(path))
//|     {
//|         return std::string{ path };
//|     }
//|
//|     // look in the resource bundle
//|     auto app_url = CFBundleCopyBundleURL(CFBundleGetMainBundle());
//|     auto app_ref = CFURLCopyFileSystemPath(app_url, kCFURLPOSIXPathStyle);
//|     auto const buflen = CFStringGetMaximumSizeOfFileSystemRepresentation(app_ref);
//|     auto buf = std::vector<char>(buflen, '\0');
//|     bool const success = CFStringGetFileSystemRepresentation(app_ref, std::data(buf), std::size(buf));
//|     TR_ASSERT(success);
//|     CFRelease(app_url);
//|     CFRelease(app_ref);
//|     if (auto const path = tr_pathbuf{ std::string_view{ std::data(buf) }, "/Contents/Resources/public_html"sv };
//|         isWebClientDir(path))
//|     {
//|         return std::string{ path };
//|     }
//|
//| #elif defined(_WIN32)
// [no-equivalent-block: out-of-scope platform]
//|
//|     /* Generally, Web interface should be stored in a Web subdir of
//|      * calling executable dir. */
//|
//|     static auto constexpr KnownFolderIds = std::array<KNOWNFOLDERID const* const, 3>{
//|         &FOLDERID_LocalAppData,
//|         &FOLDERID_RoamingAppData,
//|         &FOLDERID_ProgramData,
//|     };
//|
//|     for (auto const* const folder_id : KnownFolderIds)
//|     {
//|         auto const dir = win32_get_known_folder(*folder_id);
//|
//|         if (auto const path = tr_pathbuf{ dir, "/Transmission/public_html"sv }; isWebClientDir(path))
//|         {
//|             return std::string{ path };
//|         }
//|     }
//|
//|     /* check calling module place */
//|     auto wide_module_path = std::array<wchar_t, MAX_PATH>{};
//|     GetModuleFileNameW(nullptr, std::data(wide_module_path), std::size(wide_module_path));
//|     auto const module_path = tr_win32_native_to_utf8({ std::data(wide_module_path) });
//|     if (auto const dir = tr_sys_path_dirname(module_path); !std::empty(dir))
//|     {
//|         if (auto const path = tr_pathbuf{ dir, "/public_html"sv }; isWebClientDir(path))
//|         {
//|             return std::string{ path };
//|         }
//|     }
//|
//| #else // everyone else, follow the XDG spec
// [no-equivalent: preprocessor directive]
//|
//|     auto candidates = std::list<std::string>{};
let mut candidates = std::collections::LinkedList::<Vec<u8>>::new();
//|
//|     /* XDG_DATA_HOME should be the first in the list of candidates */
//|     if (auto tmp = tr_env_get_string("XDG_DATA_HOME"sv); !std::empty(tmp))
//|     {
let tmp = tr_env_get_string(sv!("XDG_DATA_HOME"), &[]);
if !tmp.is_empty() {
//|         candidates.emplace_back(std::move(tmp));
candidates.push_back(tmp);
//|     }
//|     else
//|     {
} else {
//|         candidates.emplace_back(fmt::format("{:s}/.local/share"sv, getHomeDir()));
// [deviation: platform.007]
candidates.push_back(bformat!("{}/.local/share", shim::B(&getHomeDir())));
//|     }
// [deviation: platform.009]
}
//|
//|     /* XDG_DATA_DIRS are the backup directories */
//|     {
{
//|         char const* const pkg = PACKAGE_DATA_DIR;
let pkg: *const c_char = c"/usr/local/share".as_ptr();
//|         auto const xdg = tr_env_get_string("XDG_DATA_DIRS"sv);
let xdg = tr_env_get_string(sv!("XDG_DATA_DIRS"), &[]);
//|         auto const buf = fmt::format("{:s}:{:s}:/usr/local/share:/usr/share", pkg, xdg);
// [deviation: platform.008]
// SAFETY: pkg is a NUL-terminated string literal that lives for the whole program.
let buf = bformat!("{}:{}:/usr/local/share:/usr/share", shim::B(unsafe { shim::cstr_to_sv(pkg) }), shim::B(&xdg));
//|
//|         auto sv = std::string_view{ buf };
let mut sv: &[u8] = &buf;
//|         auto token = std::string_view{};
let mut token: &[u8] = &[];
//|         while (tr_strv_sep(&sv, &token, ':'))
//|         {
while tr_strv_sep__4(&mut sv, &mut token, b':') {
//|             token = tr_strv_strip(token);
token = tr_strv_strip(token);
//|             if (!std::empty(token))
//|             {
if !token.is_empty() {
//|                 candidates.emplace_back(token);
candidates.push_back(token.to_vec());
//|             }
}
//|         }
}
//|     }
}
//|
//|     /* walk through the candidates & look for a match */
//|     for (auto const& dir : candidates)
//|     {
for dir in candidates.iter() {
//|         if (auto const path = tr_pathbuf{ dir, "/transmission/public_html"sv }; isWebClientDir(path))
//|         {
let path = tr_pathbuf::new__2((&dir, &sv!("/transmission/public_html")));
if isWebClientDir(path.sv()) {
//|             return std::string{ path };
return path.sv().to_vec();
//|         }
// [deviation: platform.009]
}
//|     }
}
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return {};
return Vec::new();
//| }
}
//|
//| std::string tr_getSessionIdDir()
//| {
pub fn tr_getSessionIdDir() -> Vec<u8> {
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|
//|     return std::string{ "/tmp"sv };
return sv!("/tmp").to_vec();
//|
//| #else
// [no-equivalent-block: out-of-scope platform]
//|
//|     auto const program_data_dir = win32_get_known_folder_ex(FOLDERID_ProgramData, KF_FLAG_CREATE);
//|     auto result = fmt::format("{:s}/Transmission"sv, program_data_dir);
//|     tr_sys_dir_create(result, 0, 0);
//|     return result;
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
