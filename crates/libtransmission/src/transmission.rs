use crate::*;
use crate::error::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/transmission.h
//| // This file Copyright © Transmission authors and contributors.
//| // It may be used under the 3-Clause BSD (SPDX: BSD-3-Clause),
//| // GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| // This file defines the public API for the libtransmission library.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| // --- Basic Types
//|
//| #include <stddef.h> // size_t
use crate::session::tr_session;
use crate::torrent::tr_torrent;
//| #include <stdint.h> // uintN_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <time.h> // time_t
// [no-equivalent: #include of C/C++ standard library]
//|
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #else
// [no-equivalent-block: inactive configuration (__cplusplus)]
//| #include <stdbool.h> // bool
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| using tr_file_index_t = size_t;
pub type tr_file_index_t = usize;
//| using tr_piece_index_t = uint32_t;
pub type tr_piece_index_t = u32;
//| /* Assuming a 16 KiB block (tr_block_info::BlockSize), a 32-bit block index gives us a maximum torrent size of 64 TiB.
//|  * When we ever need to grow past that, change tr_block_index_t and  tr_piece_index_t to uint64_t. */
//| using tr_block_index_t = uint32_t;
pub type tr_block_index_t = u32;
//| using tr_byte_index_t = uint64_t;
pub type tr_byte_index_t = u64;
//| using tr_tracker_tier_t = uint32_t;
pub type tr_tracker_tier_t = u32;
//| using tr_tracker_id_t = uint32_t;
pub type tr_tracker_id_t = u32;
//| using tr_torrent_id_t = int;
pub type tr_torrent_id_t = i32;
//| using tr_mode_t = uint16_t;
pub type tr_mode_t = u16;
//|
//| struct tr_block_span_t
//| {
//|     tr_block_index_t begin;
// [no-equivalent: field; see struct tr_block_span_t below]
//|     tr_block_index_t end;
// [no-equivalent: field; see struct tr_block_span_t below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_block_span_t {
    pub begin: tr_block_index_t,
    pub end: tr_block_index_t,
}
impl tr_block_span_t {
    pub fn new() -> Self {
        Self { begin: 0, end: 0 }
    }
}
impl Default for tr_block_span_t {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| struct tr_byte_span_t
//| {
//|     uint64_t begin;
// [no-equivalent: field; see struct tr_byte_span_t below]
//|     uint64_t end;
// [no-equivalent: field; see struct tr_byte_span_t below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_byte_span_t {
    pub begin: u64,
    pub end: u64,
}
//|
//| struct tr_ctor;
// [no-equivalent: forward declaration]
//| struct tr_error;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//| struct tr_torrent_metainfo;
// [no-equivalent: forward declaration]
//| struct tr_variant;
// [no-equivalent: forward declaration]
//|
//| // Interop contract, shared with separately-built clients. A third-party RPC client works
//| // against all of them only while they spell these the same way.
//| // `libtransmission-app/interop-names.h` inventories every such name, in that header and this one.
//| #define TR_RPC_SESSION_ID_HEADER "X-Transmission-Session-Id"
pub const TR_RPC_SESSION_ID_HEADER: &[u8] = b"X-Transmission-Session-Id";
//| #define TR_RPC_RPC_VERSION_HEADER "X-Transmission-Rpc-Version"
pub const TR_RPC_RPC_VERSION_HEADER: &[u8] = b"X-Transmission-Rpc-Version";
//|
//| enum tr_verify_added_mode : uint8_t
//| {
//|     // See discussion @ https://github.com/transmission/transmission/pull/2626
//|     // Let newly-added torrents skip upfront verify do it on-demand later.
//|     TR_VERIFY_ADDED_FAST = 0,
pub const TR_VERIFY_ADDED_FAST: tr_verify_added_mode = tr_verify_added_mode(0);
//|
//|     // Force torrents to be fully verified as they are added.
//|     TR_VERIFY_ADDED_FULL = 1
pub const TR_VERIFY_ADDED_FULL: tr_verify_added_mode = tr_verify_added_mode(1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_verify_added_mode(pub u8);
//|
//| enum tr_encryption_mode : uint8_t
//| {
//|     TR_CLEAR_PREFERRED,
pub const TR_CLEAR_PREFERRED: tr_encryption_mode = tr_encryption_mode(0);
//|     TR_ENCRYPTION_PREFERRED,
pub const TR_ENCRYPTION_PREFERRED: tr_encryption_mode = tr_encryption_mode(TR_CLEAR_PREFERRED.0 + 1);
//|     TR_ENCRYPTION_REQUIRED
pub const TR_ENCRYPTION_REQUIRED: tr_encryption_mode = tr_encryption_mode(TR_ENCRYPTION_PREFERRED.0 + 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_encryption_mode(pub u8);
//|
//| enum tr_priority_t : int8_t
//| {
//|     TR_PRI_LOW = -1,
pub const TR_PRI_LOW: tr_priority_t = tr_priority_t(-1);
//|     TR_PRI_NORMAL = 0, /* since Normal is 0, memset initializes nicely */
pub const TR_PRI_NORMAL: tr_priority_t = tr_priority_t(0);
//|     TR_PRI_HIGH = 1
pub const TR_PRI_HIGH: tr_priority_t = tr_priority_t(1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_priority_t(pub i8);
//|
//| enum : int8_t
//| {
//|     TR_RATIO_NA = -1,
pub const TR_RATIO_NA: i8 = -1;
//|     TR_RATIO_INF = -2
pub const TR_RATIO_INF: i8 = -2;
//| };
//|
//| // --- Startup & Shutdown
//|
//| /**
//|  * @addtogroup tr_session Session
//|  *
//|  * A libtransmission session is created by calling `tr_sessionInit()`.
//|  * libtransmission creates a thread for itself so that it can operate
//|  * independently of the caller's event loop. The session will continue
//|  * until `tr_sessionClose()` is called.
//|  *
//|  * @{
//|  */
//|
//| /**
//|  * @brief get Transmission's default configuration file directory.
//|  *
//|  * The default configuration directory is determined this way:
//|  * -# If the `TRANSMISSION_HOME` environment variable is set, its value is used.
//|  * -# On Darwin, `"${HOME}/Library/Application Support/${appname}"` is used.
//|  * -# On Windows, `"${CSIDL_APPDATA}/${appname}"` is used.
//|  * -# If `XDG_CONFIG_HOME` is set, `"${XDG_CONFIG_HOME}/${appname}"` is used.
//|  * -# `"${HOME}/.config/${appname}"` is used as a last resort.
//|  */
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] std::string tr_getDefaultConfigDir(std::string_view appname);
pub use crate::platform::tr_getDefaultConfigDir;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @brief buffer variant of `tr_getDefaultConfigDir()`. See `tr_strv_to_buf()`. */
//| size_t tr_getDefaultConfigDirToBuf(char const* appname, char* buf, size_t buflen);
pub use crate::platform::tr_getDefaultConfigDirToBuf;
//|
//| // The appname the interactive clients pass to `tr_getDefaultConfigDir()`.
//| // Interop contract, shared with separately-built clients. It lets a user's settings
//| // and torrents survive replacing one client with another.
//| // The daemon deliberately does not use it, and defaults to its own dir.
//| #define TR_CONFIG_DIR_NAME "transmission"
pub const TR_CONFIG_DIR_NAME: &[u8] = b"transmission";
//|
//| /**
//|  * @brief returns Transmission's default download directory.
//|  *
//|  * The default download directory is determined this way:
//|  * -# If the `HOME` environment variable is set, `"${HOME}/Downloads"` is used.
//|  * -# On Windows, `"${CSIDL_MYDOCUMENTS}/Downloads"` is used.
//|  * -# Otherwise, `getpwuid(getuid())->pw_dir + "/Downloads"` is used.
//|  */
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] std::string tr_getDefaultDownloadDir();
pub use crate::platform::tr_getDefaultDownloadDir;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @brief buffer variant of `tr_getDefaultDownloadDir()`. See `tr_strv_to_buf()`. */
//| size_t tr_getDefaultDownloadDirToBuf(char* buf, size_t buflen);
pub use crate::platform::tr_getDefaultDownloadDirToBuf;
//|
//| #define TR_DEFAULT_RPC_WHITELIST "127.0.0.1,::1"
pub const TR_DEFAULT_RPC_WHITELIST: &[u8] = b"127.0.0.1,::1";
//| #define TR_DEFAULT_RPC_PORT_STR "9091"
pub const TR_DEFAULT_RPC_PORT_STR: &[u8] = b"9091";
//| inline auto constexpr TrDefaultRpcPort = 9091U;
pub const TrDefaultRpcPort: u32 = 9091;
//| #define TR_DEFAULT_RPC_URL_STR "/transmission/"
pub const TR_DEFAULT_RPC_URL_STR: &[u8] = b"/transmission/";
//| #define TR_DEFAULT_PEER_PORT_STR "51413"
pub const TR_DEFAULT_PEER_PORT_STR: &[u8] = b"51413";
//| inline auto constexpr TrDefaultPeerPort = 51413U;
pub const TrDefaultPeerPort: u32 = 51413;
//| #define TR_DEFAULT_PEER_SOCKET_TOS_STR "le"
pub const TR_DEFAULT_PEER_SOCKET_TOS_STR: &[u8] = b"le";
//| #define TR_DEFAULT_PEER_LIMIT_GLOBAL_STR "200"
pub const TR_DEFAULT_PEER_LIMIT_GLOBAL_STR: &[u8] = b"200";
//| inline auto constexpr TrDefaultPeerLimitGlobal = 200U;
pub const TrDefaultPeerLimitGlobal: u32 = 200;
//| #define TR_DEFAULT_PEER_LIMIT_TORRENT_STR "50"
pub const TR_DEFAULT_PEER_LIMIT_TORRENT_STR: &[u8] = b"50";
//| inline auto constexpr TrDefaultPeerLimitTorrent = 50U;
pub const TrDefaultPeerLimitTorrent: u32 = 50;
//|
//| // Interop contract, shared with separately-built clients. These three make up the RPC
//| // URL a user gives a third-party client. See TR_RPC_SESSION_ID_HEADER above.
//| inline auto constexpr TrHttpServerDefaultBasePath = std::string_view{ TR_DEFAULT_RPC_URL_STR };
pub const TrHttpServerDefaultBasePath: &[u8] = TR_DEFAULT_RPC_URL_STR;
//| inline auto constexpr TrHttpServerRpcRelativePath = std::string_view{ "rpc" };
pub const TrHttpServerRpcRelativePath: &[u8] = b"rpc";
//| inline auto constexpr TrHttpServerWebRelativePath = std::string_view{ "web/" };
pub const TrHttpServerWebRelativePath: &[u8] = b"web/";
//|
//| std::unique_lock<std::recursive_mutex> tr_sessionLock(tr_session const* session);
pub use crate::session::tr_sessionLock;
//|
//| /**
//|  * Add libtransmission's default settings to the benc dictionary.
//|  *
//|  * Example:
//|  * @code
//|  *     int64_t i;
//|  *
//|  *     auto settings = tr_sessionGetDefaultSettings();
//|  *     if (tr_variantDictFindInt(&settings, TR_PREFS_KEY_PEER_PORT, &i))
//|  *         fprintf(stderr, "the default peer port is %d\n", (int)i);
//|  * @endcode
//|  *
//|  * @return a variant map of the default settinggs
//|  * @see `tr_sessionLoadSettings()`
//|  * @see `tr_sessionInit()`
//|  * @see `tr_getDefaultConfigDir()`
//|  */
//| tr_variant tr_sessionGetDefaultSettings();
pub use crate::session::tr_sessionGetDefaultSettings;
//|
//| /**
//|  * Add the session's current configuration settings to the benc dictionary.
//|  *
//|  * TODO: if we ever make libtransmissionapp, this would go there.
//|  *
//|  * @return a variant map of the session's current settings
//|  * @param session the session to query
//|  * @see `tr_sessionGetDefaultSettings()`
//|  */
//| tr_variant tr_sessionGetSettings(tr_session const* session);
pub use crate::session::tr_sessionGetSettings;
//|
//| /**
//|  * Load settings from the configuration directory's settings.json file,
//|  * using libtransmission's default settings as fallbacks for missing keys.
//|  *
//|  * TODO: if we ever make libtransmissionapp, this would go there.
//|  *
//|  * @param config_dir the configuration directory to find settings.json
//|  * @param app_defaults optional tr_variant containing the app-specific defaults
//|  * @return the loaded settings
//|  * @see `tr_sessionGetDefaultSettings()`
//|  * @see `tr_sessionInit()`
//|  * @see `tr_sessionSaveSettings()`
//|  */
//| [[nodiscard]] tr_variant tr_sessionLoadSettings(std::string_view config_dir, tr_variant const* app_defaults = nullptr);
pub use crate::session::tr_sessionLoadSettings;
//|
//| /**
//|  * Add the session's configuration settings to the benc dictionary
//|  * and save it to the configuration directory's settings.json file.
//|  *
//|  * TODO: if we ever make libtransmissionapp, this would go there.
//|  *
//|  * @param session    the session to save
//|  * @param config_dir  the directory to write to
//|  * @param client_settings the dictionary to save
//|  * @see `tr_sessionLoadSettings()`
//|  */
//| void tr_sessionSaveSettings(tr_session* session, char const* config_dir, tr_variant const& client_settings);
pub use crate::session::tr_sessionSaveSettings;
//|
//| /**
//|  * @brief Initialize a libtransmission session.
//|  *
//|  * For example, this will instantiate a session with all the default values:
//|  * @code
//|  *     auto settings = tr_sessionGetDefaultSettings();
//|  *     char const* const configDir = tr_getDefaultConfigDir("Transmission");
//|  *     tr_session* const session = tr_sessionInit(configDir, true, &settings);
//|  * @endcode
//|  *
//|  * @param config_dir where Transmission will look for resume files, blocklists, etc.
//|  * @param message_queueing_enabled if false, messages will be dumped to stderr
//|  * @param settings libtransmission settings
//|  * @see `tr_sessionGetDefaultSettings()`
//|  * @see `tr_sessionLoadSettings()`
//|  * @see `tr_getDefaultConfigDir()`
//|  */
//| tr_session* tr_sessionInit(std::string_view config_dir, bool message_queueing_enabled, tr_variant const& settings);
pub use crate::session::tr_sessionInit;
//|
//| /** @brief Update a session's settings from a benc dictionary
//|            like to the one used in `tr_sessionInit()` */
//| void tr_sessionSet(tr_session* session, tr_variant const& settings);
pub use crate::session::tr_sessionSet;
//|
//| /** @brief Rescan the blocklists directory and
//|            reload whatever blocklist files are found there */
//| void tr_sessionReloadBlocklists(tr_session* session);
pub use crate::session::tr_sessionReloadBlocklists;
//|
//| /**
//|  * @brief End a libtransmission session.
//|  * @see `tr_sessionInit()`
//|  *
//|  * This may take some time while &event=stopped announces are sent to trackers.
//|  *
//|  * @param timeout_secs specifies how long to wait on these announces.
//|  */
//| void tr_sessionClose(tr_session* session, size_t timeout_secs = 15);
pub use crate::session::tr_sessionClose;
//|
//| /**
//|  * @brief Return the session's configuration directory.
//|  *
//|  * This is where transmission stores its torrent files, .resume files,
//|  * blocklists, etc. It's set in `tr_transmissionInit()` and is immutable
//|  * during the session.
//|  */
//| char const* tr_sessionGetConfigDir(tr_session const* session);
pub use crate::session::tr_sessionGetConfigDir;
//|
//| /**
//|  * @brief Return whether another session holds the lock on this session's config dir.
//|  *
//|  * True does not stop the session. It keeps running, but never writes the config dir,
//|  * so nothing it does is saved.
//|  *
//|  * False means either this session acquired the lock or locking was unavailable.
//|  * It does not prove that this session has exclusive ownership of the directory.
//|  */
//| [[nodiscard]] bool tr_sessionConfigDirIsContended(tr_session const* session);
pub use crate::session::tr_sessionConfigDirIsContended;
//|
//| /**
//|  * @brief Return whether another process holds the lock on `config_dir` right now.
//|  *
//|  * Asks without starting a session, for a caller deciding whether to start one at all.
//|  * The answer describes the instant it was taken. A caller that goes on to start a session
//|  * should still check `tr_sessionConfigDirIsContended()`. That is the answer that counts.
//|  */
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] bool tr_configDirIsContended(std::string_view config_dir);
pub use crate::config_dir_lock::tr_configDirIsContended;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /**
//|  * @brief Get the default download folder for new torrents.
//|  *
//|  * This is set by `tr_sessionInit()` or `tr_sessionSetDownloadDir()`,
//|  * and can be overridden on a per-torrent basis by `tr_ctorSetDownloadDir()`.
//|  */
//| char const* tr_sessionGetDownloadDir(tr_session const* session);
pub use crate::session::tr_sessionGetDownloadDir;
//|
//| /**
//|  * @brief Set the per-session default download folder for new torrents.
//|  * @see `tr_sessionInit()`
//|  * @see `tr_sessionGetDownloadDir()`
//|  * @see `tr_ctorSetDownloadDir()`
//|  */
//| void tr_sessionSetDownloadDir(tr_session* session, char const* download_dir);
pub use crate::session::tr_sessionSetDownloadDir;
//|
//| /** @brief get the per-session incomplete download folder */
//| char const* tr_sessionGetIncompleteDir(tr_session const* session);
pub use crate::session::tr_sessionGetIncompleteDir;
//|
//| /**
//|  * @brief set the per-session incomplete download folder.
//|  *
//|  * When you add a new torrent and the session's incomplete directory is enabled,
//|  * the new torrent will start downloading into that directory, and then be moved
//|  * to `tr_torrent.downloadDir` when the torrent is finished downloading.
//|  *
//|  * Torrents aren't moved as a result of changing the session's incomplete dir --
//|  * it's applied to new torrents, not existing ones.
//|  *
//|  * `tr_torrentSetLocation()` overrules the incomplete dir: when a user specifies
//|  * a new location, that becomes the torrent's new `download_dir` and the torrent
//|  * is moved there immediately regardless of whether or not it's complete.
//|  *
//|  * @see `tr_sessionInit()`
//|  * @see `tr_sessionGetIncompleteDir()`
//|  * @see `tr_sessionSetIncompleteDirEnabled()`
//|  * @see `tr_sessionGetIncompleteDirEnabled()`
//|  */
//| void tr_sessionSetIncompleteDir(tr_session* session, char const* dir);
pub use crate::session::tr_sessionSetIncompleteDir;
//|
//| /** @brief get whether or not the incomplete download folder is enabled */
//| bool tr_sessionIsIncompleteDirEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsIncompleteDirEnabled;
//|
//| /** @brief enable or disable use of the incomplete download folder */
//| void tr_sessionSetIncompleteDirEnabled(tr_session* session, bool enabled);
pub use crate::session::tr_sessionSetIncompleteDirEnabled;
//|
//| /** @brief return true if files will end in ".part" until they're complete */
//| bool tr_sessionIsIncompleteFileNamingEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsIncompleteFileNamingEnabled;
//|
//| /**
//|  * @brief When enabled, newly-created files will have ".part" appended
//|  *        to their filename until the file is fully downloaded
//|  *
//|  * This is not retroactive -- toggling this will not rename existing files.
//|  * It only applies to new files created by Transmission after this API call.
//|  *
//|  * @see `tr_sessionIsIncompleteFileNamingEnabled()`
//|  */
//| void tr_sessionSetIncompleteFileNamingEnabled(tr_session* session, bool enabled);
pub use crate::session::tr_sessionSetIncompleteFileNamingEnabled;
//|
//| /** @brief Get whether or not RPC calls are allowed in this session.
//|     @see `tr_sessionInit()`
//|     @see `tr_sessionSetRPCEnabled()` */
//| bool tr_sessionIsRPCEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsRPCEnabled;
//|
//| /**
//|  * @brief Set whether or not RPC calls are allowed in this session.
//|  *
//|  * @details If true, libtransmission will open a server socket to listen
//|  * for incoming http RPC requests as described in docs/rpc-spec.md.
//|  *
//|  * This is initially set by `tr_sessionInit()` and can be
//|  * queried by `tr_sessionIsRPCEnabled()`.
//|  */
//| void tr_sessionSetRPCEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_sessionSetRPCEnabled;
//|
//| /** @brief Get which port to listen for RPC requests on.
//|     @see `tr_sessionInit()`
//|     @see `tr_sessionSetRPCPort` */
//| uint16_t tr_sessionGetRPCPort(tr_session const* session);
pub use crate::session::tr_sessionGetRPCPort;
//|
//| /** @brief Specify which port to listen for RPC requests on.
//|     @see `tr_sessionInit()`
//|     @see `tr_sessionGetRPCPort` */
//| void tr_sessionSetRPCPort(tr_session* session, uint16_t port);
pub use crate::session::tr_sessionSetRPCPort;
//|
//| /** @brief get the Access Control List for allowing/denying RPC requests.
//|     @return a comma-separated string of whitelist domains.
//|     @see `tr_sessionInit`
//|     @see `tr_sessionSetRPCWhitelist` */
//| char const* tr_sessionGetRPCWhitelist(tr_session const* session);
pub use crate::session::tr_sessionGetRPCWhitelist;
//|
//| /**
//|  * @brief Specify a whitelist for remote RPC access
//|  *
//|  * The whitelist is a comma-separated list of dotted-quad IP addresses
//|  * to be allowed. Wildmat notation is supported, meaning that
//|  * `'?'` is interpreted as a single-character wildcard and
//|  * `'*'` is interpreted as a multi-character wildcard.
//|  */
//| void tr_sessionSetRPCWhitelist(tr_session* session, char const* whitelist);
pub use crate::session::tr_sessionSetRPCWhitelist;
//|
//| bool tr_sessionGetRPCWhitelistEnabled(tr_session const* session);
pub use crate::session::tr_sessionGetRPCWhitelistEnabled;
//| void tr_sessionSetRPCWhitelistEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_sessionSetRPCWhitelistEnabled;
//|
//| // TODO(ckerr): rename function to indicate it returns the salted value
//| /** @brief get the salted version of the password used to restrict RPC requests.
//|     @return the password string.
//|     @see `tr_sessionInit()`
//|     @see `tr_sessionSetRPCPassword()` */
//| char const* tr_sessionGetRPCPassword(tr_session const* session);
pub use crate::session::tr_sessionGetRPCPassword;
//| void tr_sessionSetRPCPassword(tr_session* session, char const* password);
pub use crate::session::tr_sessionSetRPCPassword;
//|
//| char const* tr_sessionGetRPCUsername(tr_session const* session);
pub use crate::session::tr_sessionGetRPCUsername;
//| void tr_sessionSetRPCUsername(tr_session* session, char const* username);
pub use crate::session::tr_sessionSetRPCUsername;
//|
//| bool tr_sessionIsRPCPasswordEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsRPCPasswordEnabled;
//| void tr_sessionSetRPCPasswordEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_sessionSetRPCPasswordEnabled;
//|
//| void tr_sessionSetDefaultTrackers(tr_session* session, char const* trackers);
pub use crate::session::tr_sessionSetDefaultTrackers;
//|
//| enum tr_rpc_callback_type : uint8_t
//| {
//|     TR_RPC_TORRENT_ADDED,
pub const TR_RPC_TORRENT_ADDED: tr_rpc_callback_type = tr_rpc_callback_type(0);
//|     TR_RPC_TORRENT_STARTED,
pub const TR_RPC_TORRENT_STARTED: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_TORRENT_ADDED.0 + 1);
//|     TR_RPC_TORRENT_STOPPED,
pub const TR_RPC_TORRENT_STOPPED: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_TORRENT_STARTED.0 + 1);
//|     TR_RPC_TORRENT_REMOVING,
pub const TR_RPC_TORRENT_REMOVING: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_TORRENT_STOPPED.0 + 1);
//|     TR_RPC_TORRENT_TRASHING, /* _REMOVING + delete local data */
pub const TR_RPC_TORRENT_TRASHING: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_TORRENT_REMOVING.0 + 1);
//|     TR_RPC_TORRENT_CHANGED, /* catch-all for the "torrent_set" rpc method */
pub const TR_RPC_TORRENT_CHANGED: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_TORRENT_TRASHING.0 + 1);
//|     TR_RPC_TORRENT_MOVED,
pub const TR_RPC_TORRENT_MOVED: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_TORRENT_CHANGED.0 + 1);
//|     TR_RPC_SESSION_CHANGED,
pub const TR_RPC_SESSION_CHANGED: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_TORRENT_MOVED.0 + 1);
//|     TR_RPC_SESSION_QUEUE_POSITIONS_CHANGED, /* catch potentially multiple torrents being moved in the queue */
pub const TR_RPC_SESSION_QUEUE_POSITIONS_CHANGED: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_SESSION_CHANGED.0 + 1);
//|     TR_RPC_SESSION_CLOSE
pub const TR_RPC_SESSION_CLOSE: tr_rpc_callback_type = tr_rpc_callback_type(TR_RPC_SESSION_QUEUE_POSITIONS_CHANGED.0 + 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_rpc_callback_type(pub u8);
//|
//| enum tr_rpc_callback_status : uint8_t
//| {
//|     /* no special handling is needed by the caller */
//|     TR_RPC_OK = 0,
pub const TR_RPC_OK: tr_rpc_callback_status = tr_rpc_callback_status(0);
//|     /* indicates to the caller that the client will take care of
//|      * removing the torrent itself. For example the client may
//|      * need to keep the torrent alive long enough to cleanly close
//|      * some resources in another thread. */
//|     TR_RPC_NOREMOVE = (1 << 1)
pub const TR_RPC_NOREMOVE: tr_rpc_callback_status = tr_rpc_callback_status(1 << 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_rpc_callback_status(pub u8);
//|
//| using tr_rpc_func = tr_rpc_callback_status (*)( //
//|     tr_session* session,
//|     tr_rpc_callback_type type,
//|     struct tr_torrent* tor_or_null,
//|     void* user_data);
pub type tr_rpc_func = Option<fn(*mut tr_session, tr_rpc_callback_type, *mut tr_torrent, *mut c_void) -> tr_rpc_callback_status>;
//|
//| /**
//|  * Register to be notified whenever something is changed via RPC,
//|  * such as a torrent being added, removed, started, stopped, etc.
//|  *
//|  * func is invoked FROM LIBTRANSMISSION'S THREAD!
//|  * This means func must be fast (to avoid blocking peers),
//|  * shouldn't call libtransmission functions (to avoid deadlock),
//|  * and shouldn't modify client-level memory without using a mutex!
//|  */
//| void tr_sessionSetRPCCallback(tr_session* session, tr_rpc_func func, void* user_data);
pub use crate::session::tr_sessionSetRPCCallback;
//|
//| // ---
//|
//| /** @brief Used by `tr_sessionGetStats()` and `tr_sessionGetCumulativeStats()` */
//| struct tr_session_stats
//| {
//|     float ratio; /* TR_RATIO_INF, TR_RATIO_NA, or total up/down */
// [no-equivalent: field; see struct tr_session_stats below]
//|     uint64_t uploadedBytes; /* total up */
// [no-equivalent: field; see struct tr_session_stats below]
//|     uint64_t downloadedBytes; /* total down */
// [no-equivalent: field; see struct tr_session_stats below]
//|     uint64_t filesAdded; /* number of files added */
// [no-equivalent: field; see struct tr_session_stats below]
//|     uint64_t sessionCount; /* program started N times */
// [no-equivalent: field; see struct tr_session_stats below]
//|     uint64_t secondsActive; /* how long Transmission's been running */
// [no-equivalent: field; see struct tr_session_stats below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_session_stats {
    pub ratio: f32,
    pub uploadedBytes: u64,
    pub downloadedBytes: u64,
    pub filesAdded: u64,
    pub sessionCount: u64,
    pub secondsActive: u64,
}
//|
//| /** @brief Get bandwidth use statistics for the current session */
//| tr_session_stats tr_sessionGetStats(tr_session const* session);
pub use crate::session::tr_sessionGetStats;
//|
//| /** @brief Get cumulative bandwidth statistics for current and past sessions */
//| tr_session_stats tr_sessionGetCumulativeStats(tr_session const* session);
pub use crate::session::tr_sessionGetCumulativeStats;
//|
//| void tr_sessionClearStats(tr_session* session);
pub use crate::session::tr_sessionClearStats;
//|
//| /**
//|  * @brief Set whether or not torrents are allowed to do peer exchanges.
//|  *
//|  * PEX is always disabled in private torrents regardless of this.
//|  * In public torrents, PEX is enabled by default.
//|  */
//| bool tr_sessionIsPexEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsPexEnabled;
//| void tr_sessionSetPexEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_sessionSetPexEnabled;
//|
//| bool tr_sessionIsDHTEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsDHTEnabled;
//| void tr_sessionSetDHTEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_sessionSetDHTEnabled;
//|
//| bool tr_sessionIsUTPEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsUTPEnabled;
//| void tr_sessionSetUTPEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_sessionSetUTPEnabled;
//|
//| bool tr_sessionIsLPDEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsLPDEnabled;
//| void tr_sessionSetLPDEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_sessionSetLPDEnabled;
//|
//| size_t tr_sessionGetCacheLimit_MB(tr_session const* session);
pub use crate::session::tr_sessionGetCacheLimit_MB;
//| void tr_sessionSetCacheLimit_MB(tr_session* session, size_t mbytes);
pub use crate::session::tr_sessionSetCacheLimit_MB;
//|
//| tr_encryption_mode tr_sessionGetEncryption(tr_session const* session);
pub use crate::session::tr_sessionGetEncryption;
//| void tr_sessionSetEncryption(tr_session* session, tr_encryption_mode mode);
pub use crate::session::tr_sessionSetEncryption;
//|
//| // --- Incoming Peer Connections Port
//|
//| bool tr_sessionIsPortForwardingEnabled(tr_session const* session);
pub use crate::session::tr_sessionIsPortForwardingEnabled;
//| void tr_sessionSetPortForwardingEnabled(tr_session* session, bool enabled);
pub use crate::session::tr_sessionSetPortForwardingEnabled;
//|
//| uint16_t tr_sessionGetPeerPort(tr_session const* session);
pub use crate::session::tr_sessionGetPeerPort;
//| void tr_sessionSetPeerPort(tr_session* session, uint16_t port);
pub use crate::session::tr_sessionSetPeerPort;
//|
//| uint16_t tr_sessionSetPeerPortRandom(tr_session* session);
pub use crate::session::tr_sessionSetPeerPortRandom;
//|
//| bool tr_sessionGetPeerPortRandomOnStart(tr_session const* session);
pub use crate::session::tr_sessionGetPeerPortRandomOnStart;
//| void tr_sessionSetPeerPortRandomOnStart(tr_session* session, bool random);
pub use crate::session::tr_sessionSetPeerPortRandomOnStart;
//|
//| enum tr_port_forwarding_state : uint8_t
//| {
//|     TR_PORT_ERROR,
pub const TR_PORT_ERROR: tr_port_forwarding_state = tr_port_forwarding_state(0);
//|     TR_PORT_UNMAPPED,
pub const TR_PORT_UNMAPPED: tr_port_forwarding_state = tr_port_forwarding_state(TR_PORT_ERROR.0 + 1);
//|     TR_PORT_UNMAPPING,
pub const TR_PORT_UNMAPPING: tr_port_forwarding_state = tr_port_forwarding_state(TR_PORT_UNMAPPED.0 + 1);
//|     TR_PORT_MAPPING,
pub const TR_PORT_MAPPING: tr_port_forwarding_state = tr_port_forwarding_state(TR_PORT_UNMAPPING.0 + 1);
//|     TR_PORT_MAPPED
pub const TR_PORT_MAPPED: tr_port_forwarding_state = tr_port_forwarding_state(TR_PORT_MAPPING.0 + 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_port_forwarding_state(pub u8);
//|
//| tr_port_forwarding_state tr_sessionGetPortForwarding(tr_session const* session);
pub use crate::session::tr_sessionGetPortForwarding;
//|
//| enum tr_direction : uint8_t
//| {
//|     TR_CLIENT_TO_PEER = 0,
pub const TR_CLIENT_TO_PEER: tr_direction = tr_direction::Up;
//|     TR_UP = 0,
pub const TR_UP: tr_direction = tr_direction::Up;
//|     TR_PEER_TO_CLIENT = 1,
pub const TR_PEER_TO_CLIENT: tr_direction = tr_direction::Down;
//|     TR_DOWN = 1
pub const TR_DOWN: tr_direction = tr_direction::Down;
//| };
// [deviation: transmission.002] a real enum (was a u8 newtype); the C enumerator names stay as consts that resolve to the variants.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum tr_direction {
    #[default]
    Up = 0,
    Down = 1,
}
//|
//| // --- Session primary speed limits
//|
//| size_t tr_sessionGetSpeedLimit_KBps(tr_session const* session, tr_direction dir);
pub use crate::session::tr_sessionGetSpeedLimit_KBps;
//| void tr_sessionSetSpeedLimit_KBps(tr_session* session, tr_direction dir, size_t limit_kbyps);
pub use crate::session::tr_sessionSetSpeedLimit_KBps;
//|
//| bool tr_sessionIsSpeedLimited(tr_session const* session, tr_direction dir);
pub use crate::session::tr_sessionIsSpeedLimited;
//| void tr_sessionLimitSpeed(tr_session* session, tr_direction dir, bool limited);
pub use crate::session::tr_sessionLimitSpeed;
//|
//| // --- Session alt speed limits
//|
//| size_t tr_sessionGetAltSpeed_KBps(tr_session const* session, tr_direction dir);
pub use crate::session::tr_sessionGetAltSpeed_KBps;
//| void tr_sessionSetAltSpeed_KBps(tr_session* session, tr_direction dir, size_t limit_kbyps);
pub use crate::session::tr_sessionSetAltSpeed_KBps;
//|
//| bool tr_sessionUsesAltSpeed(tr_session const* session);
pub use crate::session::tr_sessionUsesAltSpeed;
//| void tr_sessionUseAltSpeed(tr_session* session, bool enabled);
pub use crate::session::tr_sessionUseAltSpeed;
//|
//| bool tr_sessionUsesAltSpeedTime(tr_session const* session);
pub use crate::session::tr_sessionUsesAltSpeedTime;
//| void tr_sessionUseAltSpeedTime(tr_session* session, bool enabled);
pub use crate::session::tr_sessionUseAltSpeedTime;
//|
//| size_t tr_sessionGetAltSpeedBegin(tr_session const* session);
pub use crate::session::tr_sessionGetAltSpeedBegin;
//| void tr_sessionSetAltSpeedBegin(tr_session* session, size_t minutes_since_midnight);
pub use crate::session::tr_sessionSetAltSpeedBegin;
//|
//| size_t tr_sessionGetAltSpeedEnd(tr_session const* session);
pub use crate::session::tr_sessionGetAltSpeedEnd;
//| void tr_sessionSetAltSpeedEnd(tr_session* session, size_t minutes_since_midnight);
pub use crate::session::tr_sessionSetAltSpeedEnd;
//|
//| enum tr_sched_day : uint8_t
//| {
//|     TR_SCHED_SUN = (1 << 0),
pub const TR_SCHED_SUN: tr_sched_day = tr_sched_day(1 << 0);
//|     TR_SCHED_MON = (1 << 1),
pub const TR_SCHED_MON: tr_sched_day = tr_sched_day(1 << 1);
//|     TR_SCHED_TUES = (1 << 2),
pub const TR_SCHED_TUES: tr_sched_day = tr_sched_day(1 << 2);
//|     TR_SCHED_WED = (1 << 3),
pub const TR_SCHED_WED: tr_sched_day = tr_sched_day(1 << 3);
//|     TR_SCHED_THURS = (1 << 4),
pub const TR_SCHED_THURS: tr_sched_day = tr_sched_day(1 << 4);
//|     TR_SCHED_FRI = (1 << 5),
pub const TR_SCHED_FRI: tr_sched_day = tr_sched_day(1 << 5);
//|     TR_SCHED_SAT = (1 << 6),
pub const TR_SCHED_SAT: tr_sched_day = tr_sched_day(1 << 6);
//|     TR_SCHED_WEEKDAY = (TR_SCHED_MON | TR_SCHED_TUES | TR_SCHED_WED | TR_SCHED_THURS | TR_SCHED_FRI),
pub const TR_SCHED_WEEKDAY: tr_sched_day = tr_sched_day(TR_SCHED_MON.0 | TR_SCHED_TUES.0 | TR_SCHED_WED.0 | TR_SCHED_THURS.0 | TR_SCHED_FRI.0);
//|     TR_SCHED_WEEKEND = (TR_SCHED_SUN | TR_SCHED_SAT),
pub const TR_SCHED_WEEKEND: tr_sched_day = tr_sched_day(TR_SCHED_SUN.0 | TR_SCHED_SAT.0);
//|     TR_SCHED_ALL = (TR_SCHED_WEEKDAY | TR_SCHED_WEEKEND)
pub const TR_SCHED_ALL: tr_sched_day = tr_sched_day(TR_SCHED_WEEKDAY.0 | TR_SCHED_WEEKEND.0);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_sched_day(pub u8);
//|
//| tr_sched_day tr_sessionGetAltSpeedDay(tr_session const* session);
pub use crate::session::tr_sessionGetAltSpeedDay;
//| void tr_sessionSetAltSpeedDay(tr_session* session, tr_sched_day day);
pub use crate::session::tr_sessionSetAltSpeedDay;
//|
//| using tr_altSpeedFunc = void (*)(tr_session* session, bool active, bool user_driven, void*);
pub type tr_altSpeedFunc = Option<fn(*mut tr_session, bool, bool, *mut c_void)>;
//|
//| void tr_sessionSetAltSpeedFunc(tr_session* session, tr_altSpeedFunc func, void* user_data);
pub use crate::session::tr_sessionSetAltSpeedFunc;
//|
//| // ---
//|
//| double tr_sessionGetRawSpeed_KBps(tr_session const* session, tr_direction dir);
pub use crate::session::tr_sessionGetRawSpeed_KBps;
//|
//| bool tr_sessionIsRatioLimited(tr_session const* session);
pub use crate::session::tr_sessionIsRatioLimited;
//| void tr_sessionSetRatioLimited(tr_session* session, bool is_limited);
pub use crate::session::tr_sessionSetRatioLimited;
//|
//| double tr_sessionGetRatioLimit(tr_session const* session);
pub use crate::session::tr_sessionGetRatioLimit;
//| void tr_sessionSetRatioLimit(tr_session* session, double desired_ratio);
pub use crate::session::tr_sessionSetRatioLimit;
//|
//| bool tr_sessionIsIdleLimited(tr_session const* session);
pub use crate::session::tr_sessionIsIdleLimited;
//| void tr_sessionSetIdleLimited(tr_session* session, bool is_limited);
pub use crate::session::tr_sessionSetIdleLimited;
//|
//| uint16_t tr_sessionGetIdleLimit(tr_session const* session);
pub use crate::session::tr_sessionGetIdleLimit;
//| void tr_sessionSetIdleLimit(tr_session* session, uint16_t idle_minutes);
pub use crate::session::tr_sessionSetIdleLimit;
//|
//| uint16_t tr_sessionGetPeerLimit(tr_session const* session);
pub use crate::session::tr_sessionGetPeerLimit;
//| void tr_sessionSetPeerLimit(tr_session* session, uint16_t max_global_peers);
pub use crate::session::tr_sessionSetPeerLimit;
//|
//| uint16_t tr_sessionGetPeerLimitPerTorrent(tr_session const* session);
pub use crate::session::tr_sessionGetPeerLimitPerTorrent;
//| void tr_sessionSetPeerLimitPerTorrent(tr_session* session, uint16_t max_peers);
pub use crate::session::tr_sessionSetPeerLimitPerTorrent;
//|
//| bool tr_sessionGetPaused(tr_session const* session);
pub use crate::session::tr_sessionGetPaused;
//| void tr_sessionSetPaused(tr_session* session, bool is_paused);
pub use crate::session::tr_sessionSetPaused;
//|
//| void tr_sessionSetDeleteSource(tr_session* session, bool delete_source);
pub use crate::session::tr_sessionSetDeleteSource;
//|
//| tr_priority_t tr_torrentGetPriority(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetPriority;
//| void tr_torrentSetPriority(tr_torrent* tor, tr_priority_t priority);
pub use crate::torrent::tr_torrentSetPriority;
//|
//| int tr_sessionGetAntiBruteForceThreshold(tr_session const* session);
pub use crate::session::tr_sessionGetAntiBruteForceThreshold;
//| void tr_sessionSetAntiBruteForceThreshold(tr_session* session, int max_bad_requests);
pub use crate::session::tr_sessionSetAntiBruteForceThreshold;
//|
//| bool tr_sessionGetAntiBruteForceEnabled(tr_session const* session);
pub use crate::session::tr_sessionGetAntiBruteForceEnabled;
//| void tr_sessionSetAntiBruteForceEnabled(tr_session* session, bool enabled);
pub use crate::session::tr_sessionSetAntiBruteForceEnabled;
//|
//| // ---
//|
//| /**
//|  * Torrent Queueing
//|  *
//|  * There are independent queues for seeding (`TR_UP`) and leeching (`TR_DOWN`).
//|  *
//|  * If the session already has enough non-stalled seeds/leeches when
//|  * `tr_torrentStart()` is called, the torrent will be moved into the
//|  * appropriate queue and its state will be `TR_STATUS_{DOWNLOAD,SEED}_WAIT`.
//|  *
//|  * To bypass the queue and unconditionally start the torrent use
//|  * `tr_torrentStartNow()`.
//|  *
//|  * Torrents can be moved in the queue using the simple functions
//|  * `tr_torrentQueueMove{Top,Up,Down,Bottom}`. They can be moved to
//|  * arbitrary points in the queue with `tr_torrentSetQueuePosition()`.
//|  */
//|
//| /** @brief Like `tr_torrentStart()`, but resumes right away regardless of the queues. */
//| void tr_torrentStartNow(tr_torrent* tor);
pub use crate::torrent::tr_torrentStartNow;
//|
//| /** @brief Return the queued torrent's position in the queue it's in. [0...n) */
//| size_t tr_torrentGetQueuePosition(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetQueuePosition;
//|
//| /** @brief Set the queued torrent's position in the queue it's in.
//|  * Edge cases: `pos <= 0` moves to the front; `pos >= queue's length` moves to the back */
//| void tr_torrentSetQueuePosition(tr_torrent* tor, size_t queue_position);
pub use crate::torrent::tr_torrentSetQueuePosition;
//|
//| // ---
//|
//| /** @brief Convenience function for moving a batch of torrents to the front of their queue(s) */
//| void tr_torrentsQueueMoveTop(tr_torrent* const* torrents, size_t torrent_count);
pub use crate::torrent::tr_torrentsQueueMoveTop;
//|
//| /** @brief Convenience function for moving a batch of torrents ahead one step in their queue(s) */
//| void tr_torrentsQueueMoveUp(tr_torrent* const* torrents, size_t torrent_count);
pub use crate::torrent::tr_torrentsQueueMoveUp;
//|
//| /** @brief Convenience function for moving a batch of torrents back one step in their queue(s) */
//| void tr_torrentsQueueMoveDown(tr_torrent* const* torrents, size_t torrent_count);
pub use crate::torrent::tr_torrentsQueueMoveDown;
//|
//| /** @brief Convenience function for moving a batch of torrents to the back of their queue(s) */
//| void tr_torrentsQueueMoveBottom(tr_torrent* const* torrents, size_t torrent_count);
pub use crate::torrent::tr_torrentsQueueMoveBottom;
//|
//| // ---
//|
//| /** @brief Return the number of torrents allowed to download (if direction is `TR_DOWN`) or seed (if direction is `TR_UP`) at the same time */
//| size_t tr_sessionGetQueueSize(tr_session const* session, tr_direction dir);
pub use crate::session::tr_sessionGetQueueSize;
//|
//| /** @brief Set the number of torrents allowed to download (if direction is `TR_DOWN`) or seed (if direction is `TR_UP`) at the same time */
//| void tr_sessionSetQueueSize(tr_session* session, tr_direction dir, size_t max_simultaneous_torrents);
pub use crate::session::tr_sessionSetQueueSize;
//|
//| /** @brief Return true if we're limiting how many torrents can concurrently download (`TR_DOWN`) or seed (`TR_UP`) at the same time */
//| bool tr_sessionGetQueueEnabled(tr_session const* session, tr_direction dir);
pub use crate::session::tr_sessionGetQueueEnabled;
//|
//| /** @brief Set whether or not to limit how many torrents can download (`TR_DOWN`) or seed (`TR_UP`) at the same time */
//| void tr_sessionSetQueueEnabled(tr_session* session, tr_direction dir, bool do_limit_simultaneous_torrents);
pub use crate::session::tr_sessionSetQueueEnabled;
//|
//| // ---
//|
//| /** @return the number of minutes a torrent can be idle before being considered as stalled */
//| size_t tr_sessionGetQueueStalledMinutes(tr_session const* session);
pub use crate::session::tr_sessionGetQueueStalledMinutes;
//|
//| /** @brief Consider torrent as 'stalled' when it's been inactive for N minutes.
//|     Stalled torrents are left running but are not counted by `tr_sessionGetQueueSize()`. */
//| void tr_sessionSetQueueStalledMinutes(tr_session* session, int minutes);
pub use crate::session::tr_sessionSetQueueStalledMinutes;
//|
//| /** @return true if torrents idle for over N minutes will be flagged as 'stalled' */
//| bool tr_sessionGetQueueStalledEnabled(tr_session const* session);
pub use crate::session::tr_sessionGetQueueStalledEnabled;
//|
//| /** @brief Set whether or not to count torrents idle for over N minutes as 'stalled' */
//| void tr_sessionSetQueueStalledEnabled(tr_session* session, bool enabled);
pub use crate::session::tr_sessionSetQueueStalledEnabled;
//|
//| /** @brief Set a callback that is invoked when the queue starts a torrent */
//| void tr_sessionSetQueueStartCallback(tr_session* session, void (*callback)(tr_session*, tr_torrent*, void*), void* user_data);
pub use crate::session::tr_sessionSetQueueStartCallback;
//|
//| // ---
//|
//| /** @brief Set whether or not to verify data when torrent download is complete */
//| void tr_sessionSetCompleteVerifyEnabled(tr_session* session, bool enabled);
pub use crate::session::tr_sessionSetCompleteVerifyEnabled;
//|
//| // ---
//|
//| /**
//|  * Load all the torrents in the session's torrent folder.
//|  * This can be used at startup to kickstart all the torrents from the previous session.
//|  *
//|  * @return the number of torrents in the session
//|  */
//| size_t tr_sessionLoadTorrents(tr_session* session, tr_ctor* ctor);
pub use crate::session::tr_sessionLoadTorrents;
//|
//| /**
//|  * Get pointers to all the torrents in a session.
//|  *
//|  * Iff `buflen` is large enough to hold the torrents pointers,
//|  * then all of them are copied into `buf`.
//|  *
//|  * @return the number of torrents in the session
//|  */
//| size_t tr_sessionGetAllTorrents(tr_session* session, tr_torrent** buf, size_t buflen);
pub use crate::session::tr_sessionGetAllTorrents;
//|
//| // ---
//|
//| enum TrScript : uint8_t
//| {
//|     TR_SCRIPT_ON_TORRENT_ADDED,
//|     TR_SCRIPT_ON_TORRENT_DONE,
//|     TR_SCRIPT_ON_TORRENT_DONE_SEEDING,
//|
//|     TR_SCRIPT_N_TYPES
//| };
// [deviation: transmission.001] a real enum (was a u8 newtype); the C enumerator names stay as consts that resolve to the variants.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum TrScript {
    #[default]
    OnTorrentAdded = 0,
    OnTorrentDone = 1,
    OnTorrentDoneSeeding = 2,
}
pub const TR_SCRIPT_ON_TORRENT_ADDED: TrScript = TrScript::OnTorrentAdded;
pub const TR_SCRIPT_ON_TORRENT_DONE: TrScript = TrScript::OnTorrentDone;
pub const TR_SCRIPT_ON_TORRENT_DONE_SEEDING: TrScript = TrScript::OnTorrentDoneSeeding;
/// The number of `TrScript` variants (the C `TR_SCRIPT_N_TYPES`).
pub const TR_SCRIPT_N_TYPES: usize = 3;
//|
//| char const* tr_sessionGetScript(tr_session const* session, TrScript type);
pub use crate::session::tr_sessionGetScript;
//|
//| void tr_sessionSetScript(tr_session* session, TrScript type, char const* script_filename);
pub use crate::session::tr_sessionSetScript;
//|
//| bool tr_sessionIsScriptEnabled(tr_session const* session, TrScript type);
pub use crate::session::tr_sessionIsScriptEnabled;
//|
//| void tr_sessionSetScriptEnabled(tr_session* session, TrScript type, bool enabled);
pub use crate::session::tr_sessionSetScriptEnabled;
//|
//| /** @} */
//|
//| // ---
//|
//| /** @addtogroup Blocklists
//|     @{ */
//|
//| /**
//|  * Specify a range of IPs for Transmission to block.
//|  *
//|  * Filename must be an uncompressed ascii file.
//|  *
//|  * libtransmission does not keep a handle to `filename`
//|  * after this call returns, so the caller is free to
//|  * keep or delete `filename` as it wishes.
//|  * libtransmission makes its own copy of the file
//|  * massaged into a binary format easier to search.
//|  *
//|  * The caller only needs to invoke this when the blocklist
//|  * has changed.
//|  *
//|  * Passing nullptr for a filename will clear the blocklist.
//|  */
//| size_t tr_blocklistSetContent(tr_session* session, char const* content_filename);
pub use crate::session::tr_blocklistSetContent;
//|
//| size_t tr_blocklistGetRuleCount(tr_session const* session);
pub use crate::session::tr_blocklistGetRuleCount;
//|
//| bool tr_blocklistExists(tr_session const* session);
pub use crate::session::tr_blocklistExists;
//|
//| bool tr_blocklistIsEnabled(tr_session const* session);
pub use crate::session::tr_blocklistIsEnabled;
//|
//| void tr_blocklistSetEnabled(tr_session* session, bool is_enabled);
pub use crate::session::tr_blocklistSetEnabled;
//|
//| char const* tr_blocklistGetURL(tr_session const* session);
pub use crate::session::tr_blocklistGetURL;
//|
//| /** @brief The blocklist that gets updated when an RPC client
//|            invokes the "blocklist_update" method */
//| void tr_blocklistSetURL(tr_session* session, char const* url);
pub use crate::session::tr_blocklistSetURL;
//|
//| /** @brief the file in the $config/blocklists/ directory that's
//|            used by `tr_blocklistSetContent()` and "blocklist_update" */
//| #define DEFAULT_BLOCKLIST_FILENAME "blocklist.bin"
pub const DEFAULT_BLOCKLIST_FILENAME: &[u8] = b"blocklist.bin";
//|
//| /** @} */
//|
//| /**
//|  * Instantiating tr_torrents and wrangling torrent file metadata
//|  *
//|  * 1. Torrent metadata is handled in the `tr_torrent_metadata` class.
//|  *
//|  * 2. Torrents should be instantiated using a torrent builder (`tr_ctor`).
//|  * Calling one of the `tr_ctorSetMetainfo*()` functions is required.
//|  * Other settings, e.g. torrent priority, are optional.
//|  * When ready, pass the builder object to `tr_torrentNew()`.
//|  */
//|
//| enum tr_ctorMode : uint8_t
// [no-equivalent: enumerator or enum header; see tr_ctorMode below]
//| {
// [no-equivalent: enumerator or enum header; see tr_ctorMode below]
//|     TR_FALLBACK, /* indicates the ctor value should be used only in case of missing resume settings */
// [no-equivalent: enumerator or enum header; see tr_ctorMode below]
//|     TR_FORCE /* indicates the ctor value should be used regardless of what's in the resume settings */
// [no-equivalent: enumerator or enum header; see tr_ctorMode below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_ctorMode(pub u8);
pub const TR_FALLBACK: tr_ctorMode = tr_ctorMode(0);
pub const TR_FORCE: tr_ctorMode = tr_ctorMode(TR_FALLBACK.0 + 1);
//|
//| /** @brief Create a torrent constructor object used to instantiate a `tr_torrent`
//|     @param session the tr_session. */
//| tr_ctor* tr_ctorNew(tr_session* session);
pub use crate::torrent_ctor::tr_ctorNew;
//|
//| /** @brief Free a torrent constructor object */
//| void tr_ctorFree(tr_ctor* ctor);
pub use crate::torrent_ctor::tr_ctorFree;
//|
//| /** @brief Get the "delete torrent file" flag from this peer constructor */
//| bool tr_ctorGetDeleteSource(tr_ctor const* ctor, bool* setme_do_delete);
pub use crate::torrent_ctor::tr_ctorGetDeleteSource;
//|
//| /** @brief Set whether or not to delete the source torrent file
//|            when the torrent is added. (Default: False) */
//| void tr_ctorSetDeleteSource(tr_ctor* ctor, bool delete_source);
pub use crate::torrent_ctor::tr_ctorSetDeleteSource;
//|
//| /** @brief Set the constructor's metainfo from a magnet link */
//| bool tr_ctorSetMetainfoFromMagnetLink(tr_ctor* ctor, char const* magnet, tr_error* error);
pub use crate::torrent_ctor::tr_ctorSetMetainfoFromMagnetLink;
//|
//| tr_torrent_metainfo const* tr_ctorGetMetainfo(tr_ctor const* ctor);
pub use crate::torrent_ctor::tr_ctorGetMetainfo;
//|
//| /** @brief Set the constructor's metainfo from a raw benc already in memory */
//| bool tr_ctorSetMetainfo(tr_ctor* ctor, char const* metainfo, size_t len, tr_error* error);
pub use crate::torrent_ctor::tr_ctorSetMetainfo;
//|
//| /** @brief Set the constructor's metainfo from a local torrent file */
//| bool tr_ctorSetMetainfoFromFile(tr_ctor* ctor, char const* filename, tr_error* error);
pub use crate::torrent_ctor::tr_ctorSetMetainfoFromFile;
//|
//| /** @brief Get this peer constructor's peer limit */
//| bool tr_ctorGetPeerLimit(tr_ctor const* ctor, tr_ctorMode mode, uint16_t* setme_count);
pub use crate::torrent_ctor::tr_ctorGetPeerLimit;
//|
//| /** @brief Set how many peers this torrent can connect to. (Default: 50) */
//| void tr_ctorSetPeerLimit(tr_ctor* ctor, tr_ctorMode mode, uint16_t limit);
pub use crate::torrent_ctor::tr_ctorSetPeerLimit;
//|
//| /** @brief Get the download path from this peer constructor */
//| bool tr_ctorGetDownloadDir(tr_ctor const* ctor, tr_ctorMode mode, char const** setme_download_dir);
pub use crate::torrent_ctor::tr_ctorGetDownloadDir;
//|
//| /** @brief Set the download folder for the torrent being added with this ctor.
//|     @see `tr_ctorSetDownloadDir()`
//|     @see `tr_sessionInit()` */
//| void tr_ctorSetDownloadDir(tr_ctor* ctor, tr_ctorMode mode, char const* directory);
pub use crate::torrent_ctor::tr_ctorSetDownloadDir;
//|
//| /**
//|  * @brief Set the incompleteDir for this torrent.
//|  *
//|  * This is not a supported API call.
//|  * It only exists so the mac client can migrate
//|  * its older incompleteDir settings, and that's
//|  * the only place where it should be used.
//|  */
//| void tr_ctorSetIncompleteDir(tr_ctor* ctor, char const* directory);
pub use crate::torrent_ctor::tr_ctorSetIncompleteDir;
//|
//| /** @brief Get the "isPaused" flag from this peer constructor */
//| bool tr_ctorGetPaused(tr_ctor const* ctor, tr_ctorMode mode, bool* setme_is_paused);
pub use crate::torrent_ctor::tr_ctorGetPaused;
//|
//| /** Set whether or not the torrent begins downloading/seeding when created.
//|   (Default: not paused) */
//| void tr_ctorSetPaused(tr_ctor* ctor, tr_ctorMode mode, bool is_paused);
pub use crate::torrent_ctor::tr_ctorSetPaused;
//|
//| /** @brief Set the priorities for files in a torrent */
//| void tr_ctorSetFilePriorities(tr_ctor* ctor, tr_file_index_t const* files, tr_file_index_t n_files, tr_priority_t priority);
pub use crate::torrent_ctor::tr_ctorSetFilePriorities;
//|
//| /** @brief Set the download flag for files in a torrent */
//| void tr_ctorSetFilesWanted(tr_ctor* ctor, tr_file_index_t const* files, tr_file_index_t n_files, bool wanted);
pub use crate::torrent_ctor::tr_ctorSetFilesWanted;
//|
//| /** @brief Get the torrent file that this ctor's metainfo came from,
//|            or nullptr if `tr_ctorSetMetainfoFromFile()` wasn't used */
//| char const* tr_ctorGetSourceFile(tr_ctor const* ctor);
pub use crate::torrent_ctor::tr_ctorGetSourceFile;
//|
//| /**
//|  * Instantiate a single torrent.
//|  *
//|  * Returns a pointer to the torrent on success, or nullptr on failure.
//|  *
//|  * @param ctor               the builder struct
//|  * @param setme_duplicate_of If the torrent couldn't be created because it's a duplicate,
//|  *                           this is set to point to the original torrent.
//|  */
//| tr_torrent* tr_torrentNew(tr_ctor* ctor, tr_torrent** setme_duplicate_of);
pub use crate::torrent::tr_torrentNew;
//|
//| /** @} */
//|
//| // --- Torrents
//|
//| /** @addtogroup tr_torrent Torrents
//|     @{ */
//|
//| using tr_fileFunc = bool (*)(char const* filename, void* user_data, tr_error* error);
pub type tr_fileFunc = Option<fn(*const c_char, *mut c_void, Option<&mut tr_error>) -> bool>;
//|
//| /** @brief Removes our torrent and .resume files for this torrent */
//| void tr_torrentRemove(tr_torrent* torrent, bool delete_flag, tr_fileFunc delete_func, void* delete_user_data);
pub use crate::torrent::tr_torrentRemove;
//|
//| /** @brief Start a torrent */
//| void tr_torrentStart(tr_torrent* torrent);
pub use crate::torrent::tr_torrentStart;
//|
//| /** @brief Stop (pause) a torrent */
//| void tr_torrentStop(tr_torrent* torrent);
pub use crate::torrent::tr_torrentStop;
//|
//| using tr_torrent_rename_done_func = std::function<
// [no-equivalent: alias continues; see Rust below]
//|     void(tr_torrent* torrent, char const* oldpath, char const* newname, int error, void* user_data)>;
// [deviation: torrent.595] the C `void* user_data` is gone: the closure carries its own state; `+ Send` because it runs on the session thread.
pub type tr_torrent_rename_done_func = Option<Box<dyn FnMut(*mut tr_torrent, *const c_char, *const c_char, i32) + Send>>;
//|
//| /**
//|  * @brief Rename a file or directory in a torrent.
//|  *
//|  * @param tor           the torrent whose path will be renamed
//|  * @param oldpath       the path to the file or folder that will be renamed
//|  * @param newname       the file or folder's new name
//|  * @param callback      the callback invoked when the renaming finishes, or nullptr
//|  * @param callback_user_data the pointer to pass in the callback's user_data arg
//|  *
//|  * As a special case, renaming the root file in a torrent will also
//|  * update tr_torrentName().
//|  *
//|  * EXAMPLES
//|  *
//|  *   Consider a tr_torrent where its
//|  *   tr_torrentFile(tor, 0).name is "frobnitz-linux/checksum" and
//|  *   tr_torrentFile(tor, 1).name is "frobnitz-linux/frobnitz.iso".
//|  *
//|  *   1. tr_torrentRenamePath(tor, "frobnitz-linux", "foo") will rename
//|  *      the "frotbnitz-linux" folder as "foo", and update both
//|  *      tr_torrentName(tor) and tr_torrentFile(tor, *).name.
//|  *
//|  *   2. tr_torrentRenamePath(tor, "frobnitz-linux/checksum", "foo") will
//|  *      rename the "frobnitz-linux/checksum" file as "foo" and update
//|  *      files[0].name to "frobnitz-linux/foo".
//|  *
//|  * RETURN
//|  *
//|  *   Changing the torrent's internal fields requires a session thread lock,
//|  *   so this function returns asynchronously to avoid blocking. If you don't
//|  *   want to be notified when the function has finished, you can pass nullptr
//|  *   as the callback arg.
//|  *
//|  *   On success, the callback's error argument will be 0.
//|  *
//|  *   If oldpath can't be found in files[*].name, or if newname is already
//|  *   in files[*].name, or contains a directory separator, or is nullptr, "",
//|  *   ".", or "..", the error argument will be EINVAL.
//|  *
//|  *   If the path exists on disk but can't be renamed, the error argument
//|  *   will be the errno set by rename().
//|  */
//| void tr_torrentRenamePath(
// [no-equivalent: declaration; see pub use below]
//|     tr_torrent* tor,
// [no-equivalent: declaration; see pub use below]
//|     char const* oldpath,
// [no-equivalent: declaration; see pub use below]
//|     char const* newname,
// [no-equivalent: declaration; see pub use below]
//|     tr_torrent_rename_done_func callback,
// [no-equivalent: declaration; see pub use below]
//|     void* callback_user_data);
pub use crate::torrent::tr_torrentRenamePath;
//|
//| enum : uint8_t
// [no-equivalent: enumerator or enum header; see anon below]
//| {
// [no-equivalent: enumerator or enum header; see anon below]
//|     TR_LOC_MOVING,
// [no-equivalent: enumerator or enum header; see anon below]
//|     TR_LOC_DONE,
// [no-equivalent: enumerator or enum header; see anon below]
//|     TR_LOC_ERROR
// [no-equivalent: enumerator or enum header; see anon below]
//| };
pub const TR_LOC_MOVING: u8 = 0;
pub const TR_LOC_DONE: u8 = TR_LOC_MOVING + 1;
pub const TR_LOC_ERROR: u8 = TR_LOC_DONE + 1;
//|
//| /**
//|  * @brief Tell transmission where to find this torrent's local data.
//|  *
//|  * if `move_from_old_path` is `true`, the torrent's incompleteDir
//|  * will be clobbered s.t. additional files being added will be saved
//|  * to the torrent's downloadDir.
//|  */
//| void tr_torrentSetLocation(tr_torrent* torrent, char const* location, bool move_from_old_path, int volatile* setme_state);
pub use crate::torrent::tr_torrentSetLocation;
//|
//| uint64_t tr_torrentGetBytesLeftToAllocate(tr_torrent const* torrent);
pub use crate::torrent::tr_torrentGetBytesLeftToAllocate;
//|
//| /**
//|  * @brief Returns this torrent's unique ID.
//|  *
//|  * IDs are fast lookup keys, but are not persistent between sessions.
//|  * If you need that, use `tr_torrentView().hash_string`.
//|  */
//| tr_torrent_id_t tr_torrentId(tr_torrent const* torrent);
pub use crate::torrent::tr_torrentId;
//|
//| tr_torrent* tr_torrentFindFromId(tr_session* session, tr_torrent_id_t id);
pub use crate::torrent::tr_torrentFindFromId;
//|
//| tr_torrent* tr_torrentFindFromMetainfo(tr_session* session, tr_torrent_metainfo const* metainfo);
pub use crate::torrent::tr_torrentFindFromMetainfo;
//|
//| tr_torrent* tr_torrentFindFromMagnetLink(tr_session* session, char const* link);
pub use crate::torrent::tr_torrentFindFromMagnetLink;
//|
//| /**
//|  * @brief Set metainfo if possible.
//|  * @return True if given metainfo was set.
//|  *
//|  */
//| bool tr_torrentSetMetainfoFromFile(tr_torrent* torrent, tr_torrent_metainfo const* metainfo, char const* filename);
pub use crate::torrent::tr_torrentSetMetainfoFromFile;
//|
//| /**
//|  * @return this torrent's name.
//|  */
//| char const* tr_torrentName(tr_torrent const* tor);
pub use crate::torrent::tr_torrentName;
//|
//| /**
//|  * @brief find the location of a torrent's file by looking with and without
//|  *        the ".part" suffix, looking in downloadDir and incompleteDir, etc.
//|  * @return the path of this file, or an empty string if no file exists yet.
//|  * @param tor the torrent whose file we're looking for
//|  * @param file_num the fileIndex, in [0...tr_torrentFileCount())
//|  */
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] std::string tr_torrentFindFile(tr_torrent const* tor, tr_file_index_t file_num);
pub use crate::torrent::tr_torrentFindFile;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @brief buffer variant of `tr_torrentFindFile()`. See `tr_strv_to_buf()`. */
//| size_t tr_torrentFindFileToBuf(tr_torrent const* tor, tr_file_index_t file_num, char* buf, size_t buflen);
pub use crate::torrent::tr_torrentFindFileToBuf;
//|
//| // --- Torrent speed limits
//|
//| size_t tr_torrentGetSpeedLimit_KBps(tr_torrent const* tor, tr_direction dir);
pub use crate::torrent::tr_torrentGetSpeedLimit_KBps;
//| void tr_torrentSetSpeedLimit_KBps(tr_torrent* tor, tr_direction dir, size_t limit_kbyps);
pub use crate::torrent::tr_torrentSetSpeedLimit_KBps;
//|
//| bool tr_torrentUsesSpeedLimit(tr_torrent const* tor, tr_direction dir);
pub use crate::torrent::tr_torrentUsesSpeedLimit;
//| void tr_torrentUseSpeedLimit(tr_torrent* tor, tr_direction dir, bool enabled);
pub use crate::torrent::tr_torrentUseSpeedLimit;
//|
//| bool tr_torrentUsesSessionLimits(tr_torrent const* tor);
pub use crate::torrent::tr_torrentUsesSessionLimits;
//| void tr_torrentUseSessionLimits(tr_torrent* tor, bool enabled);
pub use crate::torrent::tr_torrentUseSessionLimits;
//|
//| // --- Ratio Limits
//|
//| enum tr_ratiolimit : uint8_t
// [no-equivalent: enumerator or enum header; see tr_ratiolimit below]
//| {
// [no-equivalent: enumerator or enum header; see tr_ratiolimit below]
//|     /* follow the global settings */
//|     TR_RATIOLIMIT_GLOBAL = 0,
// [no-equivalent: enumerator or enum header; see tr_ratiolimit below]
//|     /* override the global settings, seeding until a certain ratio */
//|     TR_RATIOLIMIT_SINGLE = 1,
// [no-equivalent: enumerator or enum header; see tr_ratiolimit below]
//|     /* override the global settings, seeding regardless of ratio */
//|     TR_RATIOLIMIT_UNLIMITED = 2
// [no-equivalent: enumerator or enum header; see tr_ratiolimit below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_ratiolimit(pub u8);
pub const TR_RATIOLIMIT_GLOBAL: tr_ratiolimit = tr_ratiolimit(0);
pub const TR_RATIOLIMIT_SINGLE: tr_ratiolimit = tr_ratiolimit(1);
pub const TR_RATIOLIMIT_UNLIMITED: tr_ratiolimit = tr_ratiolimit(2);
//|
//| tr_ratiolimit tr_torrentGetRatioMode(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetRatioMode;
//| void tr_torrentSetRatioMode(tr_torrent* tor, tr_ratiolimit mode);
pub use crate::torrent::tr_torrentSetRatioMode;
//|
//| double tr_torrentGetRatioLimit(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetRatioLimit;
//| void tr_torrentSetRatioLimit(tr_torrent* tor, double desired_ratio);
pub use crate::torrent::tr_torrentSetRatioLimit;
//|
//| bool tr_torrentGetSeedRatio(tr_torrent const* tor, double* ratio);
pub use crate::torrent::tr_torrentGetSeedRatio;
//|
//| // --- Idle Time Limits
//|
//| enum tr_idlelimit : uint8_t
// [no-equivalent: enumerator or enum header; see tr_idlelimit below]
//| {
// [no-equivalent: enumerator or enum header; see tr_idlelimit below]
//|     /* follow the global settings */
//|     TR_IDLELIMIT_GLOBAL = 0,
// [no-equivalent: enumerator or enum header; see tr_idlelimit below]
//|     /* override the global settings, seeding until a certain idle time */
//|     TR_IDLELIMIT_SINGLE = 1,
// [no-equivalent: enumerator or enum header; see tr_idlelimit below]
//|     /* override the global settings, seeding regardless of activity */
//|     TR_IDLELIMIT_UNLIMITED = 2
// [no-equivalent: enumerator or enum header; see tr_idlelimit below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_idlelimit(pub u8);
pub const TR_IDLELIMIT_GLOBAL: tr_idlelimit = tr_idlelimit(0);
pub const TR_IDLELIMIT_SINGLE: tr_idlelimit = tr_idlelimit(1);
pub const TR_IDLELIMIT_UNLIMITED: tr_idlelimit = tr_idlelimit(2);
//|
//| tr_idlelimit tr_torrentGetIdleMode(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetIdleMode;
//| void tr_torrentSetIdleMode(tr_torrent* tor, tr_idlelimit mode);
pub use crate::torrent::tr_torrentSetIdleMode;
//|
//| uint16_t tr_torrentGetIdleLimit(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetIdleLimit;
//| void tr_torrentSetIdleLimit(tr_torrent* tor, uint16_t idle_minutes);
pub use crate::torrent::tr_torrentSetIdleLimit;
//|
//| // --- Peer Limits
//|
//| uint16_t tr_torrentGetPeerLimit(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetPeerLimit;
//| void tr_torrentSetPeerLimit(tr_torrent* tor, uint16_t max_connected_peers);
pub use crate::torrent::tr_torrentSetPeerLimit;
//|
//| // --- File Priorities
//|
//| /**
//|  * @brief Set a batch of files to a particular priority.
//|  *
//|  * @param priority must be one of TR_PRI_NORMAL, _HIGH, or _LOW
//|  */
//| void tr_torrentSetFilePriorities(
// [no-equivalent: declaration; see pub use below]
//|     tr_torrent* torrent,
// [no-equivalent: declaration; see pub use below]
//|     tr_file_index_t const* files,
// [no-equivalent: declaration; see pub use below]
//|     tr_file_index_t file_count,
// [no-equivalent: declaration; see pub use below]
//|     tr_priority_t priority);
pub use crate::torrent::tr_torrentSetFilePriorities;
//|
//| /** @brief Set a batch of files to be downloaded or not. */
//| void tr_torrentSetFileDLs(tr_torrent* torrent, tr_file_index_t const* files, tr_file_index_t n_files, bool wanted);
pub use crate::torrent::tr_torrentSetFileDLs;
//|
//| char const* tr_torrentGetDownloadDir(tr_torrent const* torrent);
pub use crate::torrent::tr_torrentGetDownloadDir;
//|
//| /* Raw function to change the torrent's downloadDir field.
//|    This should only be used by libtransmission or to bootstrap
//|    a newly-instantiated tr_torrent object. */
//| void tr_torrentSetDownloadDir(tr_torrent* torrent, char const* path);
pub use crate::torrent::tr_torrentSetDownloadDir;
//|
//| /**
//|  * Returns the root directory of where the torrent is.
//|  *
//|  * This will usually be the downloadDir. However if the torrent
//|  * has an incompleteDir enabled and hasn't finished downloading
//|  * yet, that will be returned instead.
//|  */
//| char const* tr_torrentGetCurrentDir(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetCurrentDir;
//|
//| /**
//|  * Returns a the magnet link to the torrent.
//|  */
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] std::string tr_torrentGetMagnetLink(tr_torrent const* tor);
pub use crate::torrent_magnet::tr_torrentGetMagnetLink;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @brief buffer variant of `tr_torrentGetMagnetLink()`. See `tr_strv_to_buf()`. */
//| size_t tr_torrentGetMagnetLinkToBuf(tr_torrent const* tor, char* buf, size_t buflen);
pub use crate::torrent_magnet::tr_torrentGetMagnetLinkToBuf;
//|
//| // ---
//|
//| /**
//|  * Returns a string listing its tracker's announce URLs.
//|  * One URL per line, with a blank line between tiers.
//|  *
//|  * NOTE: this only includes the trackers included in the torrent and,
//|  * along with `tr_torrentSetTrackerList()`, is intended for import/export
//|  * and user editing. It does *not* include the "default trackers" that
//|  * are applied to all public torrents. If you want a full display of all
//|  * trackers, use `tr_torrentTracker()` and `tr_torrentTrackerCount()`
//|  */
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] std::string tr_torrentGetTrackerList(tr_torrent const* tor);
pub use crate::torrent::tr_torrentGetTrackerList;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @brief buffer variant of `tr_torrentGetTrackerList()`. See `tr_strv_to_buf()`. */
//| size_t tr_torrentGetTrackerListToBuf(tr_torrent const* tor, char* buf, size_t buflen);
pub use crate::torrent::tr_torrentGetTrackerListToBuf;
//|
//| /**
//|  * Sets a torrent's tracker list from a list of announce URLs with one
//|  * URL per line and a blank line between tiers.
//|  *
//|  * This updates both the `torrent` object's tracker list
//|  * and the metainfo file in `tr_sessionGetConfigDir()`'s torrent subdirectory.
//|  */
//| bool tr_torrentSetTrackerList(tr_torrent* tor, char const* text);
pub use crate::torrent::tr_torrentSetTrackerList;
//|
//| // ---
//|
//| enum tr_completeness : uint8_t
// [no-equivalent: enumerator or enum header; see tr_completeness below]
//| {
// [no-equivalent: enumerator or enum header; see tr_completeness below]
//|     TR_LEECH, /* doesn't have all the desired pieces */
// [no-equivalent: enumerator or enum header; see tr_completeness below]
//|     TR_SEED, /* has the entire torrent */
// [no-equivalent: enumerator or enum header; see tr_completeness below]
//|     TR_PARTIAL_SEED /* has the desired pieces, but not the entire torrent */
// [no-equivalent: enumerator or enum header; see tr_completeness below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_completeness(pub u8);
pub const TR_LEECH: tr_completeness = tr_completeness(0);
pub const TR_SEED: tr_completeness = tr_completeness(TR_LEECH.0 + 1);
pub const TR_PARTIAL_SEED: tr_completeness = tr_completeness(TR_SEED.0 + 1);
//|
//| /**
//|  * @param was_running whether or not the torrent was running when
//|  *                    it changed its completeness state
//|  */
//| using tr_torrent_completeness_func = void (*)( //
// [no-equivalent: alias continues; see Rust below]
//|     tr_torrent* torrent,
// [no-equivalent: alias continues; see Rust below]
//|     tr_completeness completeness,
// [no-equivalent: alias continues; see Rust below]
//|     bool was_running,
// [no-equivalent: alias continues; see Rust below]
//|     void* user_data);
pub type tr_torrent_completeness_func = Option<fn(*mut tr_torrent, tr_completeness, bool, *mut c_void)>;
//|
//| using tr_session_ratio_limit_hit_func = void (*)(tr_session*, tr_torrent* torrent, void* user_data);
pub type tr_session_ratio_limit_hit_func = Option<fn(*mut tr_session, *mut tr_torrent, *mut c_void)>;
//|
//| using tr_session_idle_limit_hit_func = void (*)(tr_session*, tr_torrent* torrent, void* user_data);
pub type tr_session_idle_limit_hit_func = Option<fn(*mut tr_session, *mut tr_torrent, *mut c_void)>;
//|
//| /**
//|  * Register to be notified whenever a torrent's "completeness"
//|  * changes. This will be called, for example, when a torrent
//|  * finishes downloading and changes from `TR_LEECH` to
//|  * either `TR_SEED` or `TR_PARTIAL_SEED`.
//|  *
//|  * callback is invoked FROM LIBTRANSMISSION'S THREAD!
//|  * This means callback must be fast (to avoid blocking peers),
//|  * shouldn't call libtransmission functions (to avoid deadlock),
//|  * and shouldn't modify client-level memory without using a mutex!
//|  *
//|  * @see `tr_completeness`
//|  */
//| void tr_sessionSetCompletenessCallback(tr_session* session, tr_torrent_completeness_func callback, void* user_data);
pub use crate::session::tr_sessionSetCompletenessCallback;
//|
//| using tr_session_metadata_func = void (*)(tr_session* session, tr_torrent* torrent, void* user_data);
pub type tr_session_metadata_func = Option<fn(*mut tr_session, *mut tr_torrent, *mut c_void)>;
//|
//| /**
//|  * Register to be notified whenever a torrent changes from
//|  * having incomplete metadata to having complete metadata.
//|  * This happens when a magnet link finishes downloading
//|  * metadata from its peers.
//|  */
//| void tr_sessionSetMetadataCallback(tr_session* session, tr_session_metadata_func callback, void* user_data);
pub use crate::session::tr_sessionSetMetadataCallback;
//|
//| /**
//|  * Register to be notified whenever a torrent's ratio limit
//|  * has been hit. This will be called when the torrent's
//|  * ul/dl ratio has met or exceeded the designated ratio limit.
//|  *
//|  * Has the same restrictions as `tr_sessionSetCompletenessCallback`
//|  */
//| void tr_sessionSetRatioLimitHitCallback(tr_session* session, tr_session_ratio_limit_hit_func callback, void* user_data);
pub use crate::session::tr_sessionSetRatioLimitHitCallback;
//|
//| /**
//|  * Register to be notified whenever a torrent's idle limit
//|  * has been hit. This will be called when the seeding torrent's
//|  * idle time has met or exceeded the designated idle limit.
//|  *
//|  * Has the same restrictions as `tr_sessionSetCompletenessCallback`
//|  */
//| void tr_sessionSetIdleLimitHitCallback(tr_session* session, tr_session_idle_limit_hit_func callback, void* user_data);
pub use crate::session::tr_sessionSetIdleLimitHitCallback;
//|
//| /**
//|  * MANUAL ANNOUNCE
//|  *
//|  * Trackers usually set an announce interval of 15 or 30 minutes.
//|  * Users can send one-time announce requests that override this
//|  * interval by calling `tr_torrentManualUpdate()`.
//|  *
//|  * The wait interval for `tr_torrentManualUpdate()` is much smaller.
//|  * You can test whether or not a manual update is possible
//|  * (for example, to desensitize the button) by calling
//|  * `tr_torrentCanManualUpdate()`.
//|  */
//|
//| void tr_torrentManualUpdate(tr_torrent* torrent);
pub use crate::torrent::tr_torrentManualUpdate;
//|
//| bool tr_torrentCanManualUpdate(tr_torrent const* torrent);
pub use crate::torrent::tr_torrentCanManualUpdate;
//|
//| // --- tr_peer_stat
//|
//| // NOLINTBEGIN(modernize-avoid-c-arrays)
//| struct tr_peer_stat
// [no-equivalent: field; see struct tr_peer_stat below]
//| {
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool isUTP;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     bool isEncrypted;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool isDownloadingFrom;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool isUploadingTo;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool isSeed;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     bool peerIsChoked;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool peerIsInterested;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool clientIsChoked;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool clientIsInterested;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     bool isIncoming;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     uint8_t from;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     uint16_t port;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     char addr[TrInet6AddrStrlen];
// [no-equivalent: field; see struct tr_peer_stat below]
//|     char flagStr[32];
// [no-equivalent: field; see struct tr_peer_stat below]
//|     char const* client;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     tr_peer_id_t peer_id;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     float progress;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     double rateToPeer_KBps;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     double rateToClient_KBps;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     // THESE NEXT FOUR FIELDS ARE EXPERIMENTAL.
//|     // Don't rely on them; they'll probably go away
//|     /* how many blocks we've sent to this peer in the last 120 seconds */
//|     uint32_t blocksToPeer;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     /* how many blocks this client's sent to us in the last 120 seconds */
//|     uint32_t blocksToClient;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     /* how many requests to this peer that we've cancelled in the last 120 seconds */
//|     uint32_t cancelsToPeer;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     /* how many requests this peer made of us, then cancelled, in the last 120 seconds */
//|     uint32_t cancelsToClient;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     /* how many requests the peer has made that we haven't responded to yet */
//|     size_t activeReqsToClient;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     /* how many requests we've made and are currently awaiting a response for */
//|     size_t activeReqsToPeer;
// [no-equivalent: field; see struct tr_peer_stat below]
//|
//|     size_t bytes_to_peer;
// [no-equivalent: field; see struct tr_peer_stat below]
//|     size_t bytes_to_client;
// [no-equivalent: field; see struct tr_peer_stat below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_peer_stat {
    pub isUTP: bool,
    pub isEncrypted: bool,
    pub isDownloadingFrom: bool,
    pub isUploadingTo: bool,
    pub isSeed: bool,
    pub peerIsChoked: bool,
    pub peerIsInterested: bool,
    pub clientIsChoked: bool,
    pub clientIsInterested: bool,
    pub isIncoming: bool,
    pub from: u8,
    pub port: u16,
    pub addr: [u8; TrInet6AddrStrlen as usize],
    pub flagStr: [u8; 32],
    pub client: *const c_char,
    pub peer_id: tr_peer_id_t,
    pub progress: f32,
    pub rateToPeer_KBps: f64,
    pub rateToClient_KBps: f64,
    pub blocksToPeer: u32,
    pub blocksToClient: u32,
    pub cancelsToPeer: u32,
    pub cancelsToClient: u32,
    pub activeReqsToClient: usize,
    pub activeReqsToPeer: usize,
    pub bytes_to_peer: usize,
    pub bytes_to_client: usize,
}
impl tr_peer_stat {
    pub fn new() -> Self {
        Self {
            isUTP: false,
            isEncrypted: false,
            isDownloadingFrom: false,
            isUploadingTo: false,
            isSeed: false,
            peerIsChoked: false,
            peerIsInterested: false,
            clientIsChoked: false,
            clientIsInterested: false,
            isIncoming: false,
            from: 0,
            port: 0,
            addr: [0; TrInet6AddrStrlen as usize],
            flagStr: [0; 32],
            client: std::ptr::null(),
            peer_id: Default::default(),
            progress: 0.0,
            rateToPeer_KBps: 0.0,
            rateToClient_KBps: 0.0,
            blocksToPeer: 0,
            blocksToClient: 0,
            cancelsToPeer: 0,
            cancelsToClient: 0,
            activeReqsToClient: 0,
            activeReqsToPeer: 0,
            bytes_to_peer: 0,
            bytes_to_client: 0,
        }
    }
}
impl Default for tr_peer_stat {
    fn default() -> Self { Self::new() }
}
//| // NOLINTEND(modernize-avoid-c-arrays)
//|
//| tr_peer_stat* tr_torrentPeers(tr_torrent const* torrent, size_t* peer_count);
pub use crate::torrent::tr_torrentPeers;
//|
//| void tr_torrentPeersFree(tr_peer_stat* peer_stats, size_t peer_count);
pub use crate::torrent::tr_torrentPeersFree;
//|
//| // --- tr_tracker_stat
//|
//| enum tr_tracker_state : uint8_t
// [no-equivalent: enumerator or enum header; see tr_tracker_state below]
//| {
// [no-equivalent: enumerator or enum header; see tr_tracker_state below]
//|     /* we won't (announce,scrape) this torrent to this tracker because
//|      * the torrent is stopped, or because of an error, or whatever */
//|     TR_TRACKER_INACTIVE = 0,
// [no-equivalent: enumerator or enum header; see tr_tracker_state below]
//|     /* we will (announce,scrape) this torrent to this tracker, and are
//|      * waiting for enough time to pass to satisfy the tracker's interval */
//|     TR_TRACKER_WAITING = 1,
// [no-equivalent: enumerator or enum header; see tr_tracker_state below]
//|     /* it's time to (announce,scrape) this torrent, and we're waiting on a
//|      * free slot to open up in the announce manager */
//|     TR_TRACKER_QUEUED = 2,
// [no-equivalent: enumerator or enum header; see tr_tracker_state below]
//|     /* we're (announcing,scraping) this torrent right now */
//|     TR_TRACKER_ACTIVE = 3
// [no-equivalent: enumerator or enum header; see tr_tracker_state below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_tracker_state(pub u8);
pub const TR_TRACKER_INACTIVE: tr_tracker_state = tr_tracker_state(0);
pub const TR_TRACKER_WAITING: tr_tracker_state = tr_tracker_state(1);
pub const TR_TRACKER_QUEUED: tr_tracker_state = tr_tracker_state(2);
pub const TR_TRACKER_ACTIVE: tr_tracker_state = tr_tracker_state(3);
//|
//| // NOLINTBEGIN(modernize-avoid-c-arrays)
//| /*
//|  * Unlike other _view structs, it is safe to keep a tr_tracker_view copy.
//|  * The announce and scrape strings are interned & never go out-of-scope.
//|  */
//| struct tr_tracker_view
// [no-equivalent: field; see struct tr_tracker_view below]
//| {
// [no-equivalent: field; see struct tr_tracker_view below]
//|     char const* announce = ""; // full announce URL
// [no-equivalent: field; see struct tr_tracker_view below]
//|     char const* scrape = ""; // full scrape URL
// [no-equivalent: field; see struct tr_tracker_view below]
//|     char host_and_port[72] = {}; // uniquely-identifying tracker name (`${host}:${port}`)
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     // The tracker site's name. Uses the first label before the public suffix
//|     // (https://publicsuffix.org/) in the announce URL's host.
//|     // e.g. "https://www.example.co.uk/announce/"'s sitename is "example"
//|     // RFC 1034 says labels must be less than 64 chars
//|     char sitename[64] = {};
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     char lastAnnounceResult[128] = {}; // if hasAnnounced, the human-readable result of latest announce
// [no-equivalent: field; see struct tr_tracker_view below]
//|     char lastScrapeResult[128] = {}; // if hasScraped, the human-readable result of the latest scrape
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     time_t lastAnnounceStartTime = {}; // if hasAnnounced, when the latest announce request was sent
// [no-equivalent: field; see struct tr_tracker_view below]
//|     time_t lastAnnounceTime = {}; // if hasAnnounced, when the latest announce reply was received
// [no-equivalent: field; see struct tr_tracker_view below]
//|     time_t nextAnnounceTime = {}; // if announceState == TR_TRACKER_WAITING, time of next announce
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     time_t lastScrapeStartTime = {}; // if hasScraped, when the latest scrape request was sent
// [no-equivalent: field; see struct tr_tracker_view below]
//|     time_t lastScrapeTime = {}; // if hasScraped, when the latest scrape reply was received
// [no-equivalent: field; see struct tr_tracker_view below]
//|     time_t nextScrapeTime = {}; // if scrapeState == TR_TRACKER_WAITING, time of next scrape
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     int downloadCount = {}; // number of times this torrent's been downloaded, or -1 if unknown
// [no-equivalent: field; see struct tr_tracker_view below]
//|     int lastAnnouncePeerCount = {}; // if hasAnnounced, the number of peers the tracker gave us
// [no-equivalent: field; see struct tr_tracker_view below]
//|     int leecherCount = {}; // number of leechers the tracker knows of, or -1 if unknown
// [no-equivalent: field; see struct tr_tracker_view below]
//|     int seederCount = {}; // number of seeders the tracker knows of, or -1 if unknown
// [no-equivalent: field; see struct tr_tracker_view below]
//|     int downloader_count = {}; // number of downloaders (BEP-21) the tracker knows of, or -1 if unknown
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     size_t tier = {}; // which tier this tracker is in
// [no-equivalent: field; see struct tr_tracker_view below]
//|     tr_tracker_id_t id = {}; // unique transmission-generated ID for use in libtransmission API
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     tr_tracker_state announceState = {}; // whether we're announcing, waiting to announce, etc.
// [no-equivalent: field; see struct tr_tracker_view below]
//|     tr_tracker_state scrapeState = {}; // whether we're scraping, waiting to scrape, etc.
// [no-equivalent: field; see struct tr_tracker_view below]
//|
//|     bool hasAnnounced = {}; // true iff we've announced to this tracker during this session
// [no-equivalent: field; see struct tr_tracker_view below]
//|     bool hasScraped = {}; // true iff we've scraped this tracker during this session
// [no-equivalent: field; see struct tr_tracker_view below]
//|     bool isBackup = {}; // only one tracker per tier is used; the others are kept as backups
// [no-equivalent: field; see struct tr_tracker_view below]
//|     bool lastAnnounceSucceeded = {}; // if hasAnnounced, whether or not the latest announce succeeded
// [no-equivalent: field; see struct tr_tracker_view below]
//|     bool lastAnnounceTimedOut = {}; // true iff the latest announce request timed out
// [no-equivalent: field; see struct tr_tracker_view below]
//|     bool lastScrapeSucceeded = {}; // if hasScraped, whether or not the latest scrape succeeded
// [no-equivalent: field; see struct tr_tracker_view below]
//|     bool lastScrapeTimedOut = {}; // true iff the latest scrape request timed out
// [no-equivalent: field; see struct tr_tracker_view below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_tracker_view {
    pub announce: *const c_char,
    pub scrape: *const c_char,
    pub host_and_port: [u8; 72],
    pub sitename: [u8; 64],
    pub lastAnnounceResult: [u8; 128],
    pub lastScrapeResult: [u8; 128],
    pub lastAnnounceStartTime: i64,
    pub lastAnnounceTime: i64,
    pub nextAnnounceTime: i64,
    pub lastScrapeStartTime: i64,
    pub lastScrapeTime: i64,
    pub nextScrapeTime: i64,
    pub downloadCount: Option<i32>,
    pub lastAnnouncePeerCount: i32,
    pub leecherCount: Option<i32>,
    pub seederCount: Option<i32>,
    pub downloader_count: Option<i32>,
    pub tier: usize,
    pub id: tr_tracker_id_t,
    pub announceState: tr_tracker_state,
    pub scrapeState: tr_tracker_state,
    pub hasAnnounced: bool,
    pub hasScraped: bool,
    pub isBackup: bool,
    pub lastAnnounceSucceeded: bool,
    pub lastAnnounceTimedOut: bool,
    pub lastScrapeSucceeded: bool,
    pub lastScrapeTimedOut: bool,
}
impl tr_tracker_view {
    pub fn new() -> Self {
        Self {
            announce: c"".as_ptr(),
            scrape: c"".as_ptr(),
            host_and_port: [0; 72],
            sitename: [0; 64],
            lastAnnounceResult: [0; 128],
            lastScrapeResult: [0; 128],
            lastAnnounceStartTime: 0,
            lastAnnounceTime: 0,
            nextAnnounceTime: 0,
            lastScrapeStartTime: 0,
            lastScrapeTime: 0,
            nextScrapeTime: 0,
            downloadCount: Some(0),
            lastAnnouncePeerCount: 0,
            leecherCount: Some(0),
            seederCount: Some(0),
            downloader_count: Some(0),
            tier: 0,
            id: Default::default(),
            announceState: Default::default(),
            scrapeState: Default::default(),
            hasAnnounced: false,
            hasScraped: false,
            isBackup: false,
            lastAnnounceSucceeded: false,
            lastAnnounceTimedOut: false,
            lastScrapeSucceeded: false,
            lastScrapeTimedOut: false,
        }
    }
}
impl Default for tr_tracker_view {
    fn default() -> Self { Self::new() }
}
//| // NOLINTEND(modernize-avoid-c-arrays)
//|
//| struct tr_tracker_view tr_torrentTracker(tr_torrent const* torrent, size_t i);
pub use crate::torrent::tr_torrentTracker;
//|
//| /**
//|  * Count all the trackers (both active and backup) this torrent is using.
//|  *
//|  * NOTE: this is for a status display only and may include trackers from
//|  * the default tracker list if this is a public torrent. If you want a
//|  * list of trackers the  user can edit, see `tr_torrentGetTrackerList()`.
//|  */
//| size_t tr_torrentTrackerCount(tr_torrent const* torrent);
pub use crate::torrent::tr_torrentTrackerCount;
//|
//| /*
//|  * This view structure is intended for short-term use. Its pointers are owned
//|  * by the torrent and may be invalidated if the torrent is edited or removed.
//|  */
//| struct tr_file_view
// [no-equivalent: field; see struct tr_file_view below]
//| {
// [no-equivalent: field; see struct tr_file_view below]
//|     char const* name = ""; // This file's name. Includes the full subpath in the torrent.
// [no-equivalent: field; see struct tr_file_view below]
//|     uint64_t have = {}; // the current size of the file, i.e. how much we've downloaded
// [no-equivalent: field; see struct tr_file_view below]
//|     uint64_t length = {}; // the total size of the file
// [no-equivalent: field; see struct tr_file_view below]
//|     double progress = {}; // have / length
// [no-equivalent: field; see struct tr_file_view below]
//|     tr_piece_index_t beginPiece = {}; // piece index where this file starts
// [no-equivalent: field; see struct tr_file_view below]
//|     tr_piece_index_t endPiece = {}; // piece index where this file ends (exclusive)
// [no-equivalent: field; see struct tr_file_view below]
//|     tr_priority_t priority = {}; // the file's priority
// [no-equivalent: field; see struct tr_file_view below]
//|     bool wanted = {}; // do we want to download this file?
// [no-equivalent: field; see struct tr_file_view below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_file_view {
    pub name: *const c_char,
    pub have: u64,
    pub length: u64,
    pub progress: f64,
    pub beginPiece: tr_piece_index_t,
    pub endPiece: tr_piece_index_t,
    pub priority: tr_priority_t,
    pub wanted: bool,
}
//| tr_file_view tr_torrentFile(tr_torrent const* torrent, tr_file_index_t file);
pub use crate::torrent::tr_torrentFile;
//|
//| size_t tr_torrentFileCount(tr_torrent const* torrent);
pub use crate::torrent::tr_torrentFileCount;
//|
//| /*
//|  * This view structure is intended for short-term use. Its pointers are owned
//|  * by the torrent and may be invalidated if the torrent is edited or removed.
//|  */
//| struct tr_webseed_view
// [no-equivalent: field; see struct tr_webseed_view below]
//| {
// [no-equivalent: field; see struct tr_webseed_view below]
//|     char const* url = ""; // the url to download from
// [no-equivalent: field; see struct tr_webseed_view below]
//|     bool is_downloading = {}; // can be true even if speed is 0, e.g. slow download
// [no-equivalent: field; see struct tr_webseed_view below]
//|     uint64_t download_bytes_per_second = {}; // current download speed
// [no-equivalent: field; see struct tr_webseed_view below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_webseed_view {
    pub url: *const c_char,
    pub is_downloading: bool,
    pub download_bytes_per_second: u64,
}
impl tr_webseed_view {
    pub fn new() -> Self {
        Self {
            url: c"".as_ptr(),
            is_downloading: false,
            download_bytes_per_second: 0,
        }
    }
}
impl Default for tr_webseed_view {
    fn default() -> Self { Self::new() }
}
//|
//| struct tr_webseed_view tr_torrentWebseed(tr_torrent const* torrent, size_t nth);
pub use crate::torrent::tr_torrentWebseed;
//|
//| size_t tr_torrentWebseedCount(tr_torrent const* torrent);
pub use crate::torrent::tr_torrentWebseedCount;
//|
//| /*
//|  * This view structure is intended for short-term use. Its pointers are owned
//|  * by the torrent and may be invalidated if the torrent is edited or removed.
//|  */
//| struct tr_torrent_view
// [no-equivalent: field; see struct tr_torrent_view below]
//| {
// [no-equivalent: field; see struct tr_torrent_view below]
//|     char const* name = "";
// [no-equivalent: field; see struct tr_torrent_view below]
//|     char const* hash_string = "";
// [no-equivalent: field; see struct tr_torrent_view below]
//|
//|     char const* comment = ""; // optional; may be nullptr
// [no-equivalent: field; see struct tr_torrent_view below]
//|     char const* creator = ""; // optional; may be nullptr
// [no-equivalent: field; see struct tr_torrent_view below]
//|     char const* source = ""; // optional; may be nullptr
// [no-equivalent: field; see struct tr_torrent_view below]
//|
//|     uint64_t total_size = {}; // total size of the torrent, in bytes
// [no-equivalent: field; see struct tr_torrent_view below]
//|
//|     time_t date_created = {};
// [no-equivalent: field; see struct tr_torrent_view below]
//|
//|     uint32_t piece_size = {};
// [no-equivalent: field; see struct tr_torrent_view below]
//|     tr_piece_index_t n_pieces = {};
// [no-equivalent: field; see struct tr_torrent_view below]
//|
//|     bool is_private = {};
// [no-equivalent: field; see struct tr_torrent_view below]
//|     bool is_folder = {};
// [no-equivalent: field; see struct tr_torrent_view below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_torrent_view {
    pub name: *const c_char,
    pub hash_string: *const c_char,
    pub comment: *const c_char,
    pub creator: *const c_char,
    pub source: *const c_char,
    pub total_size: u64,
    pub date_created: i64,
    pub piece_size: u32,
    pub n_pieces: tr_piece_index_t,
    pub is_private: bool,
    pub is_folder: bool,
}
impl tr_torrent_view {
    pub fn new() -> Self {
        Self {
            name: c"".as_ptr(),
            hash_string: c"".as_ptr(),
            comment: c"".as_ptr(),
            creator: c"".as_ptr(),
            source: c"".as_ptr(),
            total_size: 0,
            date_created: 0,
            piece_size: 0,
            n_pieces: Default::default(),
            is_private: false,
            is_folder: false,
        }
    }
}
impl Default for tr_torrent_view {
    fn default() -> Self { Self::new() }
}
//|
//| struct tr_torrent_view tr_torrentView(tr_torrent const* tor);
pub use crate::torrent::tr_torrentView;
//|
//| /*
//|  * Get the filename of Transmission's internal copy of the torrent file.
//|  */
//| #ifdef __cplusplus
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] std::string tr_torrentFilename(tr_torrent const* tor);
pub use crate::torrent::tr_torrentFilename;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @brief buffer variant of `tr_torrentFilename()`. See `tr_strv_to_buf()`. */
//| size_t tr_torrentFilenameToBuf(tr_torrent const* tor, char* buf, size_t buflen);
pub use crate::torrent::tr_torrentFilenameToBuf;
//|
//| /**
//|  * Use this to draw an advanced progress bar which is 'size' pixels
//|  * wide. Fills 'tab' which you must have allocated: each byte is set
//|  * to either -1 if we have the piece, otherwise it is set to the number
//|  * of connected peers who have the piece.
//|  */
//| void tr_torrentAvailability(tr_torrent const* torrent, int8_t* tab, int size);
pub use crate::torrent::tr_torrentAvailability;
//|
//| void tr_torrentAmountFinished(tr_torrent const* torrent, float* tab, int n_tabs);
pub use crate::torrent::tr_torrentAmountFinished;
//|
//| /**
//|  * Queue a torrent for verification.
//|  */
//| void tr_torrentVerify(tr_torrent* torrent);
pub use crate::torrent::tr_torrentVerify;
//|
//| bool tr_torrentHasMetadata(tr_torrent const* tor);
pub use crate::torrent::tr_torrentHasMetadata;
//|
//| /**
//|  * What the torrent is doing right now.
//|  *
//|  * Note: these values will become a straight enum at some point in the future.
//|  * Do not rely on their current `bitfield` implementation
//|  */
//| enum tr_torrent_activity : uint8_t
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//| {
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//|     TR_STATUS_STOPPED = 0, /* Torrent is stopped */
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//|     TR_STATUS_CHECK_WAIT = 1, /* Queued to check files */
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//|     TR_STATUS_CHECK = 2, /* Checking files */
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//|     TR_STATUS_DOWNLOAD_WAIT = 3, /* Queued to download */
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//|     TR_STATUS_DOWNLOAD = 4, /* Downloading */
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//|     TR_STATUS_SEED_WAIT = 5, /* Queued to seed */
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//|     TR_STATUS_SEED = 6 /* Seeding */
// [no-equivalent: enumerator or enum header; see tr_torrent_activity below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_torrent_activity(pub u8);
pub const TR_STATUS_STOPPED: tr_torrent_activity = tr_torrent_activity(0);
pub const TR_STATUS_CHECK_WAIT: tr_torrent_activity = tr_torrent_activity(1);
pub const TR_STATUS_CHECK: tr_torrent_activity = tr_torrent_activity(2);
pub const TR_STATUS_DOWNLOAD_WAIT: tr_torrent_activity = tr_torrent_activity(3);
pub const TR_STATUS_DOWNLOAD: tr_torrent_activity = tr_torrent_activity(4);
pub const TR_STATUS_SEED_WAIT: tr_torrent_activity = tr_torrent_activity(5);
pub const TR_STATUS_SEED: tr_torrent_activity = tr_torrent_activity(6);
//| enum tr_peer_from : uint8_t
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//| {
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_INCOMING = 0, /* connections made to the listening port */
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_LPD, /* peers found by local announcements */
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_TRACKER, /* peers found from a tracker */
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_DHT, /* peers found from the DHT */
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_PEX, /* peers found from PEX */
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_RESUME, /* peers found in the .resume file */
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_LTEP, /* peer address provided in an LTEP handshake */
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//|     TR_PEER_FROM_N_TYPES
// [no-equivalent: enumerator or enum header; see tr_peer_from below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_peer_from(pub u8);
pub const TR_PEER_FROM_INCOMING: tr_peer_from = tr_peer_from(0);
pub const TR_PEER_FROM_LPD: tr_peer_from = tr_peer_from(TR_PEER_FROM_INCOMING.0 + 1);
pub const TR_PEER_FROM_TRACKER: tr_peer_from = tr_peer_from(TR_PEER_FROM_LPD.0 + 1);
pub const TR_PEER_FROM_DHT: tr_peer_from = tr_peer_from(TR_PEER_FROM_TRACKER.0 + 1);
pub const TR_PEER_FROM_PEX: tr_peer_from = tr_peer_from(TR_PEER_FROM_DHT.0 + 1);
pub const TR_PEER_FROM_RESUME: tr_peer_from = tr_peer_from(TR_PEER_FROM_PEX.0 + 1);
pub const TR_PEER_FROM_LTEP: tr_peer_from = tr_peer_from(TR_PEER_FROM_RESUME.0 + 1);
pub const TR_PEER_FROM_N_TYPES: tr_peer_from = tr_peer_from(TR_PEER_FROM_LTEP.0 + 1);
//| enum tr_eta : time_t // NOLINT(performance-enum-size)
// [no-equivalent: enumerator or enum header; see tr_eta below]
//| {
// [no-equivalent: enumerator or enum header; see tr_eta below]
//|     TR_ETA_NOT_AVAIL = -1,
// [no-equivalent: enumerator or enum header; see tr_eta below]
//|     TR_ETA_UNKNOWN = -2,
// [no-equivalent: enumerator or enum header; see tr_eta below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_eta(pub i64);
pub const TR_ETA_NOT_AVAIL: tr_eta = tr_eta(-1);
pub const TR_ETA_UNKNOWN: tr_eta = tr_eta(-2);
//|
//| enum tr_stat_errtype : uint8_t
// [no-equivalent: enumerator or enum header; see tr_stat_errtype below]
//| {
// [no-equivalent: enumerator or enum header; see tr_stat_errtype below]
//|     /* everything's fine */
//|     TR_STAT_OK = 0,
// [no-equivalent: enumerator or enum header; see tr_stat_errtype below]
//|     /* when we announced to the tracker, we got a warning in the response */
//|     TR_STAT_TRACKER_WARNING = 1,
// [no-equivalent: enumerator or enum header; see tr_stat_errtype below]
//|     /* when we announced to the tracker, we got an error in the response */
//|     TR_STAT_TRACKER_ERROR = 2,
// [no-equivalent: enumerator or enum header; see tr_stat_errtype below]
//|     /* local trouble, such as disk full or permissions error */
//|     TR_STAT_LOCAL_ERROR = 3
// [no-equivalent: enumerator or enum header; see tr_stat_errtype below]
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_stat_errtype(pub u8);
pub const TR_STAT_OK: tr_stat_errtype = tr_stat_errtype(0);
pub const TR_STAT_TRACKER_WARNING: tr_stat_errtype = tr_stat_errtype(1);
pub const TR_STAT_TRACKER_ERROR: tr_stat_errtype = tr_stat_errtype(2);
pub const TR_STAT_LOCAL_ERROR: tr_stat_errtype = tr_stat_errtype(3);
//|
//| // NOLINTBEGIN(modernize-avoid-c-arrays)
//| /** @brief Used by `tr_torrentStat()` to tell clients about a torrent's state and statistics */
//| struct tr_stat
// [no-equivalent: field; see struct tr_stat below]
//| {
// [no-equivalent: field; see struct tr_stat below]
//|     /** A warning or error message regarding the torrent.
//|         @see error */
//|     char const* errorString;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of all the piece data we'll have downloaded when we're done,
//|         whether or not we have it yet. If we only want some of the files,
//|         this may be less than `tr_torrent_view.total_size`.
//|         [0...tr_torrent_view.total_size] */
//|     uint64_t sizeWhenDone;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of how much data is left to be downloaded until we've got
//|         all the pieces that we want. [0...tr_stat.sizeWhenDone] */
//|     uint64_t leftUntilDone;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of all the piece data we want and don't have yet,
//|         but that a connected peer does have. [0...leftUntilDone] */
//|     uint64_t desiredAvailable;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of all the corrupt data you've ever downloaded for
//|         this torrent. If you're on a poisoned torrent, this number can
//|         grow very large. */
//|     uint64_t corruptEver;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of all data you've ever uploaded for this torrent. */
//|     uint64_t uploadedEver;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of all the non-corrupt data you've ever downloaded
//|         for this torrent. If you deleted the files and downloaded a second
//|         time, this will be `2*totalSize`.. */
//|     uint64_t downloadedEver;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of all the checksum-verified data we have for this torrent.
//|       */
//|     uint64_t haveValid;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Byte count of all the partial piece data we have for this torrent.
//|         As pieces become complete, this value may decrease as portions of it
//|         are moved to `corrupt` or `haveValid`. */
//|     uint64_t haveUnchecked;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** When the torrent was first added. */
//|     time_t addedDate;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** When the torrent finished downloading. */
//|     time_t doneDate;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** When the torrent was last started. */
//|     time_t startDate;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** The last time we uploaded or downloaded piece data on this torrent. */
//|     time_t activityDate;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** The last time during this session that a rarely-changing field
//|         changed -- e.g. any `tr_torrent_metainfo` field (trackers, filenames, name)
//|         or download directory. RPC clients can monitor this to know when
//|         to reload fields that rarely change. */
//|     time_t editDate;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** When `tr_stat.activity` is `TR_STATUS_CHECK` or `TR_STATUS_CHECK_WAIT`,
//|         this is the percentage of how much of the files has been
//|         verified. When it gets to 1, the verify process is done.
//|         Range is [0..1]
//|         @see `tr_stat.activity` */
//|     float recheckProgress;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** How much has been downloaded of the entire torrent.
//|         Range is [0..1] */
//|     float percentComplete;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** How much of the metadata the torrent has.
//|         For torrents added from a torrent this will always be 1.
//|         For magnet links, this number will from from 0 to 1 as the metadata is downloaded.
//|         Range is [0..1] */
//|     float metadataPercentComplete;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** How much has been downloaded of the files the user wants. This differs
//|         from percentComplete if the user wants only some of the torrent's files.
//|         Range is [0..1]
//|         @see tr_stat.leftUntilDone */
//|     float percentDone;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** How much has been uploaded to satisfy the seed ratio.
//|         This is 1 if the ratio is reached or the torrent is set to seed forever.
//|         Range is [0..1] */
//|     float seedRatioPercentDone;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Speed all piece being sent for this torrent.
//|         This ONLY counts piece data. */
//|     float pieceUploadSpeed_KBps;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Speed all piece being received for this torrent.
//|         This ONLY counts piece data. */
//|     float pieceDownloadSpeed_KBps;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Total uploaded bytes / sizeWhenDone.
//|         NB: In Transmission 3.00 and earlier, this was total upload / download,
//|         which caused edge cases when total download was less than sizeWhenDone. */
//|     float ratio;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** The torrent's unique Id.
//|         @see `tr_torrentId()` */
//|     tr_torrent_id_t id;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Number of seconds since the last activity (or since started).
//|         -1 if activity is not seeding or downloading. */
//|     time_t idleSecs;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Cumulative seconds the torrent's ever spent downloading */
//|     time_t secondsDownloading;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Cumulative seconds the torrent's ever spent seeding */
//|     time_t secondsSeeding;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** This torrent's queue position.
//|         All torrents have a queue position, even if it's not queued. */
//|     size_t queuePosition;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** If downloading, estimated number of seconds left until the torrent is done.
//|         If seeding, estimated number of seconds left until seed ratio is reached. */
//|     time_t eta;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** If seeding, number of seconds left until the idle time limit is reached. */
//|     time_t etaIdle;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** What is this torrent doing right now? */
//|     tr_torrent_activity activity;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Defines what kind of text is in errorString.
//|         @see errorString */
//|     tr_stat_errtype error;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Number of peers that we're connected to */
//|     uint16_t peersConnected;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** How many connected peers we found out about from the tracker, or from pex,
//|         or from incoming connections, or from our resume file. */
//|     uint16_t peersFrom[TR_PEER_FROM_N_TYPES];
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** How many known peers we found out about from the tracker, or from pex,
//|         or from incoming connections, or from our resume file. */
//|     uint16_t knownPeersFrom[TR_PEER_FROM_N_TYPES];
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Number of peers that are sending data to us. */
//|     uint16_t peersSendingToUs;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Number of peers that we're sending data to */
//|     uint16_t peersGettingFromUs;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** Number of webseeds that are sending data to us. */
//|     uint16_t webseedsSendingToUs;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** A torrent is considered finished if it has met its seed ratio.
//|         As a result, only paused torrents can be finished. */
//|     bool finished;
// [no-equivalent: field; see struct tr_stat below]
//|
//|     /** True if the torrent is running, but has been idle for long enough
//|         to be considered stalled.  @see `tr_sessionGetQueueStalledMinutes()` */
//|     bool isStalled;
// [no-equivalent: field; see struct tr_stat below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_stat {
    pub errorString: *const c_char,
    pub sizeWhenDone: u64,
    pub leftUntilDone: u64,
    pub desiredAvailable: u64,
    pub corruptEver: u64,
    pub uploadedEver: u64,
    pub downloadedEver: u64,
    pub haveValid: u64,
    pub haveUnchecked: u64,
    pub addedDate: i64,
    pub doneDate: i64,
    pub startDate: i64,
    pub activityDate: i64,
    pub editDate: i64,
    pub recheckProgress: f32,
    pub percentComplete: f32,
    pub metadataPercentComplete: f32,
    pub percentDone: f32,
    pub seedRatioPercentDone: f32,
    pub pieceUploadSpeed_KBps: f32,
    pub pieceDownloadSpeed_KBps: f32,
    pub ratio: f32,
    pub id: tr_torrent_id_t,
    pub idleSecs: i64,
    pub secondsDownloading: i64,
    pub secondsSeeding: i64,
    pub queuePosition: usize,
    pub eta: i64,
    pub etaIdle: i64,
    pub activity: tr_torrent_activity,
    pub error: tr_stat_errtype,
    pub peersConnected: u16,
    pub peersFrom: [u16; TR_PEER_FROM_N_TYPES.0 as usize],
    pub knownPeersFrom: [u16; TR_PEER_FROM_N_TYPES.0 as usize],
    pub peersSendingToUs: u16,
    pub peersGettingFromUs: u16,
    pub webseedsSendingToUs: u16,
    pub finished: bool,
    pub isStalled: bool,
}
impl tr_stat {
    pub fn new() -> Self {
        Self {
            errorString: std::ptr::null(),
            sizeWhenDone: 0,
            leftUntilDone: 0,
            desiredAvailable: 0,
            corruptEver: 0,
            uploadedEver: 0,
            downloadedEver: 0,
            haveValid: 0,
            haveUnchecked: 0,
            addedDate: 0,
            doneDate: 0,
            startDate: 0,
            activityDate: 0,
            editDate: 0,
            recheckProgress: 0.0,
            percentComplete: 0.0,
            metadataPercentComplete: 0.0,
            percentDone: 0.0,
            seedRatioPercentDone: 0.0,
            pieceUploadSpeed_KBps: 0.0,
            pieceDownloadSpeed_KBps: 0.0,
            ratio: 0.0,
            id: 0,
            idleSecs: 0,
            secondsDownloading: 0,
            secondsSeeding: 0,
            queuePosition: 0,
            eta: 0,
            etaIdle: 0,
            activity: Default::default(),
            error: Default::default(),
            peersConnected: 0,
            peersFrom: [0; TR_PEER_FROM_N_TYPES.0 as usize],
            knownPeersFrom: [0; TR_PEER_FROM_N_TYPES.0 as usize],
            peersSendingToUs: 0,
            peersGettingFromUs: 0,
            webseedsSendingToUs: 0,
            finished: false,
            isStalled: false,
        }
    }
}
impl Default for tr_stat {
    fn default() -> Self { Self::new() }
}
//| // NOLINTEND(modernize-avoid-c-arrays)
//|
//| /** Return a pointer to an `tr_stat` structure with updated information
//|     on the torrent. This is typically called by the GUI clients every
//|     second or so to get a new snapshot of the torrent's status. */
//| tr_stat const* tr_torrentStat(tr_torrent* torrent);
pub use crate::torrent::tr_torrentStat;
//|
//| /** @} */
//|
//| /** @brief Sanity checker to test that the direction is `TR_UP` or `TR_DOWN` */
//| constexpr bool tr_isDirection(tr_direction d)
// [no-equivalent: function head; see Rust after the opening brace]
//| {
pub fn tr_isDirection(d: tr_direction) -> bool {
//|     return d == TR_UP || d == TR_DOWN;
return d == TR_UP || d == TR_DOWN;
//| }
}
