use crate::*;
//@ upstream: libtransmission/rpc-server.h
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
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/serializer.h"
use crate::serializer::*;
//| #include "libtransmission/utils-ev.h"
use crate::utils_ev::*;
//|
//| class tr_rpc_address;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
//| struct tr_variant;
// [no-equivalent: forward declaration]
//| struct libdeflate_compressor;
// [no-equivalent: forward declaration]
//|
//| namespace libtransmission
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| class Timer;
// [no-equivalent: forward declaration]
//| }
// [no-equivalent: anonymous namespace; items are private]
//|
//| class tr_rpc_server
//| {
//| public:
// [no-equivalent: access specifier]
//|     class Settings final
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         Settings() = default;
impl tr_rpc_server__Settings {
    pub fn new() -> Self {
        let mut this = Self {
            authentication_required: false,
            is_anti_brute_force_enabled: false,
            is_enabled: false,
            is_host_whitelist_enabled: true,
            is_whitelist_enabled: true,
            anti_brute_force_limit: 100,
            bind_address_str: b"0.0.0.0".to_vec(),
            host_whitelist_str: Vec::new(),
            salted_password: Vec::new(),
            url: TR_DEFAULT_RPC_URL_STR.to_vec(),
            username: Vec::new(),
            whitelist_str: TR_DEFAULT_RPC_WHITELIST.to_vec(),
            socket_mode: 0o750,
            port: tr_port::from_host(TrDefaultRpcPort as u16),
        };
        this
    }
}
//|
//|         explicit Settings(tr_variant const& src)
//|         {
impl tr_rpc_server__Settings {
    pub fn new__2(src: &tr_variant) -> Self {
        // RS-06: the defaults are written once, in `new`
        let mut this = Self::new();
//|             load(src);
        this.load(src);
//|         }
        this
    }
}
//|
//|         void load(tr_variant const& src)
//|         {
impl tr_rpc_server__Settings {
    pub fn load(&mut self, src: &tr_variant) {
//|             libtransmission::serializer::load(*this, Fields, src);
        load(self, &tr_rpc_server__Settings::Fields, src);
//|         }
    }
}
//|
//|         [[nodiscard]] tr_variant::Map save() const
//|         {
impl tr_rpc_server__Settings {
    pub fn save(&self) -> tr_variant__Map {
//|             return libtransmission::serializer::save(*this, Fields);
        return save(self, &tr_rpc_server__Settings::Fields);
//|         }
    }
}
//|
//|         // NB: When adding a field here, you must also add it to
//|         // `fields` if you want it to be in session-settings.json
//|         bool authentication_required = false;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         bool is_anti_brute_force_enabled = false;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         bool is_enabled = false;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         bool is_host_whitelist_enabled = true;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         bool is_whitelist_enabled = true;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         size_t anti_brute_force_limit = 100U;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         std::string bind_address_str = "0.0.0.0";
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         std::string host_whitelist_str;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         std::string salted_password;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         std::string url = TR_DEFAULT_RPC_URL_STR;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         std::string username;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         std::string whitelist_str = TR_DEFAULT_RPC_WHITELIST;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         tr_mode_t socket_mode = 0750;
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|         tr_port port = tr_port::from_host(TrDefaultRpcPort);
// [no-equivalent: field; see struct tr_rpc_server__Settings below]
//|
//|     private:
// [no-equivalent: access specifier]
//|         template<auto MemberPtr>
//|         using Field = libtransmission::serializer::Field<MemberPtr>;
pub type tr_rpc_server__Settings__Field<MemberPtr> = Field<MemberPtr>;
//|
//|         static constexpr auto Fields = std::tuple{
//|             Field<&Settings::is_anti_brute_force_enabled>{ TR_KEY_anti_brute_force_enabled },
//|             Field<&Settings::anti_brute_force_limit>{ TR_KEY_anti_brute_force_threshold },
//|             Field<&Settings::authentication_required>{ TR_KEY_rpc_authentication_required },
//|             Field<&Settings::bind_address_str>{ TR_KEY_rpc_bind_address },
//|             Field<&Settings::is_enabled>{ TR_KEY_rpc_enabled },
//|             Field<&Settings::host_whitelist_str>{ TR_KEY_rpc_host_whitelist },
//|             Field<&Settings::is_host_whitelist_enabled>{ TR_KEY_rpc_host_whitelist_enabled },
//|             Field<&Settings::port>{ TR_KEY_rpc_port },
//|             Field<&Settings::salted_password>{ TR_KEY_rpc_password },
//|             Field<&Settings::socket_mode>{ TR_KEY_rpc_socket_mode },
//|             Field<&Settings::url>{ TR_KEY_rpc_url },
//|             Field<&Settings::username>{ TR_KEY_rpc_username },
//|             Field<&Settings::whitelist_str>{ TR_KEY_rpc_whitelist },
//|             Field<&Settings::is_whitelist_enabled>{ TR_KEY_rpc_whitelist_enabled },
//|         };
// [deviation: rpc_server.010]
impl tr_rpc_server__Settings {
    const Fields: (
        Field<tr_rpc_server__Settings__is_anti_brute_force_enabled>,
        Field<tr_rpc_server__Settings__anti_brute_force_limit>,
        Field<tr_rpc_server__Settings__authentication_required>,
        Field<tr_rpc_server__Settings__bind_address_str>,
        Field<tr_rpc_server__Settings__is_enabled>,
        Field<tr_rpc_server__Settings__host_whitelist_str>,
        Field<tr_rpc_server__Settings__is_host_whitelist_enabled>,
        Field<tr_rpc_server__Settings__port>,
        Field<tr_rpc_server__Settings__salted_password>,
        Field<tr_rpc_server__Settings__socket_mode>,
        Field<tr_rpc_server__Settings__url>,
        Field<tr_rpc_server__Settings__username>,
        Field<tr_rpc_server__Settings__whitelist_str>,
        Field<tr_rpc_server__Settings__is_whitelist_enabled>,
    ) = (
        Field { key: TR_KEY_anti_brute_force_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_anti_brute_force_threshold, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_authentication_required, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_bind_address, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_host_whitelist, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_host_whitelist_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_port, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_password, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_socket_mode, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_url, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_username, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_whitelist, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_rpc_whitelist_enabled, _phantom: std::marker::PhantomData },
    );
}
// RS-06: the 14 `Field__MemberPtr` impls of the settings, one macro row each (struct name `tr_rpc_server__Settings__<member>`)
macro_rules! settings_member_ptr {
    ($($member:ident: $ty:ty => $name:ident),* $(,)?) => {$(
        struct $name;
        impl Field__MemberPtr for $name {
            type Owner = tr_rpc_server__Settings;
            type T = $ty;
            fn member(owner: &tr_rpc_server__Settings) -> &$ty {
                &owner.$member
            }
            fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut $ty {
                &mut owner.$member
            }
        }
    )*};
}
settings_member_ptr! {
    is_anti_brute_force_enabled: bool => tr_rpc_server__Settings__is_anti_brute_force_enabled,
    anti_brute_force_limit: usize => tr_rpc_server__Settings__anti_brute_force_limit,
    authentication_required: bool => tr_rpc_server__Settings__authentication_required,
    bind_address_str: Vec<u8> => tr_rpc_server__Settings__bind_address_str,
    is_enabled: bool => tr_rpc_server__Settings__is_enabled,
    host_whitelist_str: Vec<u8> => tr_rpc_server__Settings__host_whitelist_str,
    is_host_whitelist_enabled: bool => tr_rpc_server__Settings__is_host_whitelist_enabled,
    port: tr_port => tr_rpc_server__Settings__port,
    salted_password: Vec<u8> => tr_rpc_server__Settings__salted_password,
    socket_mode: tr_mode_t => tr_rpc_server__Settings__socket_mode,
    url: Vec<u8> => tr_rpc_server__Settings__url,
    username: Vec<u8> => tr_rpc_server__Settings__username,
    whitelist_str: Vec<u8> => tr_rpc_server__Settings__whitelist_str,
    is_whitelist_enabled: bool => tr_rpc_server__Settings__is_whitelist_enabled,
}
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_rpc_server__Settings {
    pub authentication_required: bool,
    pub is_anti_brute_force_enabled: bool,
    pub is_enabled: bool,
    pub is_host_whitelist_enabled: bool,
    pub is_whitelist_enabled: bool,
    pub anti_brute_force_limit: usize,
    pub bind_address_str: Vec<u8>,
    pub host_whitelist_str: Vec<u8>,
    pub salted_password: Vec<u8>,
    pub url: Vec<u8>,
    pub username: Vec<u8>,
    pub whitelist_str: Vec<u8>,
    pub socket_mode: tr_mode_t,
    pub port: tr_port,
}
impl Default for tr_rpc_server__Settings {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     tr_rpc_server(tr_session* session, Settings&& settings);
// [no-equivalent: declaration; definition in source section]
//|     ~tr_rpc_server();
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_rpc_server(tr_rpc_server&) = delete;
// [no-equivalent: deleted special member]
//|     tr_rpc_server(tr_rpc_server&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_rpc_server& operator=(tr_rpc_server&) = delete;
// [no-equivalent: deleted special member]
//|     tr_rpc_server& operator=(tr_rpc_server&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     void load(Settings&& settings);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr Settings const& settings() const
//|     {
impl tr_rpc_server {
    pub fn settings(&self) -> tr_rpc_server__Settings {
//|         return settings_;
        return self.inner.cfg().settings_.clone();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_port port() const noexcept
//|     {
#[cfg(test)]
impl tr_rpc_server {
    /// Test hook (BUG-80): runs `f` while this thread holds the settings guard, as a session-thread HTTP handler does.
    pub(crate) fn hold_cfg_for_test(&self, f: impl FnOnce()) {
        let _guard = self.inner.cfg();
        f();
    }

    /// Test hook (BUG-80b): clones (and drops) the server's `Weak` on the calling thread.
    pub(crate) fn clone_weak_for_test(&self) {
        drop(self.inner.weak());
    }

    /// Test hook (BUG-80b): upgrades the server's `SessionWeak` on the calling thread.
    pub(crate) fn upgrade_weak_for_test(&self) -> bool {
        self.inner.weak_self.upgrade().is_some()
    }

    /// Test hook (BUG-80 round 2): the server's `Weak` count; a call from another thread must leave it unchanged (read it only while the session thread is parked).
    pub(crate) fn weak_count_for_test(&self) -> usize {
        Weak::weak_count(&self.inner.weak_self.0)
    }
}
impl tr_rpc_server {
    pub fn port(&self) -> tr_port {
//|         return settings_.port;
        return self.inner.cfg().settings_.port;
//|     }
    }
}
//|
//|     void set_port(tr_port port) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto is_enabled() const noexcept
//|     {
impl tr_rpc_server {
    pub fn is_enabled(&self) -> bool {
//|         return settings_.is_enabled;
        return self.inner.cfg().settings_.is_enabled;
//|     }
    }
}
//|
//|     void set_enabled(bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto is_whitelist_enabled() const noexcept
//|     {
impl tr_rpc_server {
    pub fn is_whitelist_enabled(&self) -> bool {
//|         return settings_.is_whitelist_enabled;
        return self.inner.cfg().settings_.is_whitelist_enabled;
//|     }
    }
}
//|
//|     constexpr void set_whitelist_enabled(bool is_whitelist_enabled) noexcept
//|     {
impl tr_rpc_server {
    pub fn set_whitelist_enabled(&mut self, is_whitelist_enabled: bool) {
//|         settings_.is_whitelist_enabled = is_whitelist_enabled;
        self.inner.cfg().settings_.is_whitelist_enabled = is_whitelist_enabled;
//|     }
    }
}
// [deviation: rpc_server.251] the `.c_str()` getters of D-106(b): one NUL-terminated copy per string, refreshed in its setter
fn nul_terminated_copy(v: &[u8]) -> Vec<u8> {
    let mut c = v.to_vec();
    c.push(0);
    c
}
impl tr_rpc_server {
    /// The pointers of the three `*_c_str` getters point into the NUL-terminated copy owned by the server: valid until the next set_whitelist/set_username/set_password (as before; the lock is not held after return).
    pub fn whitelist_c_str(&self) -> *const c_char {
        self.inner.cfg().whitelist_c_.as_ptr() as *const c_char
    }
    pub fn username_c_str(&self) -> *const c_char {
        self.inner.cfg().username_c_.as_ptr() as *const c_char
    }
    pub fn get_salted_password_c_str(&self) -> *const c_char {
        self.inner.cfg().salted_password_c_.as_ptr() as *const c_char
    }
}
//|
//|     [[nodiscard]] constexpr auto const& whitelist() const noexcept
//|     {
impl tr_rpc_server {
    pub fn whitelist(&self) -> Vec<u8> {
//|         return settings_.whitelist_str;
        return self.inner.cfg().settings_.whitelist_str.clone();
//|     }
    }
}
//|
//|     void set_whitelist(std::string_view whitelist);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto const& username() const noexcept
//|     {
impl tr_rpc_server {
    pub fn username(&self) -> Vec<u8> {
//|         return settings_.username;
        return self.inner.cfg().settings_.username.clone();
//|     }
    }
}
//|
//|     void set_username(std::string_view username);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto is_password_enabled() const noexcept
//|     {
impl tr_rpc_server {
    pub fn is_password_enabled(&self) -> bool {
//|         return settings_.authentication_required;
        return self.inner.cfg().settings_.authentication_required;
//|     }
    }
}
//|
//|     void set_password_enabled(bool enabled);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto const& get_salted_password() const noexcept
//|     {
impl tr_rpc_server {
    pub fn get_salted_password(&self) -> Vec<u8> {
//|         return settings_.salted_password;
        return self.inner.cfg().settings_.salted_password.clone();
//|     }
    }
}
//|
//|     void set_password(std::string_view password) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto is_anti_brute_force_enabled() const noexcept
//|     {
impl tr_rpc_server {
    pub fn is_anti_brute_force_enabled(&self) -> bool {
//|         return settings_.is_anti_brute_force_enabled;
        return self.inner.cfg().settings_.is_anti_brute_force_enabled;
//|     }
    }
}
//|
//|     void set_anti_brute_force_enabled(bool enabled) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto get_anti_brute_force_limit() const noexcept
//|     {
impl tr_rpc_server {
    pub fn get_anti_brute_force_limit(&self) -> usize {
//|         return settings_.anti_brute_force_limit;
        return self.inner.cfg().settings_.anti_brute_force_limit;
//|     }
    }
}
//|
//|     constexpr void set_anti_brute_force_limit(int limit) noexcept
//|     {
impl tr_rpc_server {
    // [deviation: rpc_server.267] takes usize: the callers validate the int (> 0), so no `as usize` narrowing wraps a negative.
    pub fn set_anti_brute_force_limit(&mut self, limit: usize) {
//|         settings_.anti_brute_force_limit = limit;
        self.inner.cfg().settings_.anti_brute_force_limit = limit;
//|     }
    }
}
//|
//|     std::unique_ptr<libdeflate_compressor, void (*)(libdeflate_compressor*)> compressor;
// [no-equivalent: field; see struct tr_rpc_server below]
//|
//|     [[nodiscard]] constexpr auto const& url() const noexcept
//|     {
impl tr_rpc_server {
    pub fn url(&self) -> Vec<u8> {
//|         return settings_.url;
        return self.inner.cfg().settings_.url.clone();
//|     }
    }
}
//|
//|     void set_url(std::string_view url);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::string get_bind_address() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto socket_mode() const noexcept
//|     {
impl tr_rpc_server {
    pub fn socket_mode(&self) -> tr_mode_t {
//|         return settings_.socket_mode;
        return self.inner.cfg().settings_.socket_mode;
//|     }
    }
}
//|
//|     Settings settings_;
// [no-equivalent: field; see struct tr_rpc_server below]
//|
//|     std::vector<std::string> host_whitelist_;
// [no-equivalent: field; see struct tr_rpc_server below]
//|     std::vector<std::string> whitelist_;
// [no-equivalent: field; see struct tr_rpc_server below]
//|     std::string const web_client_dir_;
// [no-equivalent: field; see struct tr_rpc_server below]
//|
//|     std::unique_ptr<tr_rpc_address> bind_address_;
// [no-equivalent: field; see struct tr_rpc_server below]
//|
//|     std::unique_ptr<libtransmission::Timer> start_retry_timer;
// [no-equivalent: field; see struct tr_rpc_server below]
//|     libtransmission::evhelpers::evhttp_unique_ptr httpd;
// [no-equivalent: field; see struct tr_rpc_server below]
//|     tr_session* const session;
// [no-equivalent: field; see struct tr_rpc_server below]
//|
//|     size_t login_attempts_ = 0U;
// [no-equivalent: field; see struct tr_rpc_server below]
//|     int start_retry_counter = 0;
// [no-equivalent: field; see struct tr_rpc_server below]
//| };
// [gap: ownership] RW-23: `tr_rpc_server` is the session-owned handle around an `Rc<Inner>`. The configuration and the evhttp state live in
// `RefCell`s that are never borrowed across a libevent call; the counters are `Cell`s. The only pointer libevent holds is the
// `Box<GencbArg>` (`Box::into_raw`) trampoline argument of `evhttp_set_gencb`, and the reply closures and the retry timer capture a `Weak`, so none of them
// can touch a server that was stopped or dropped. C++'s `this` is `Inner`.
pub struct tr_rpc_server {
    inner: Rc<Inner>,
}

/// Everything the setters, the getters and the request handlers read: the settings and what is derived from them.
struct Config {
    // [deviation: rpc_server.251]
    salted_password_c_: Vec<u8>,
    username_c_: Vec<u8>,
    whitelist_c_: Vec<u8>,
    bind_address_: tr_rpc_address,
    web_client_dir_: Vec<u8>,
    whitelist_: Vec<Vec<u8>>,
    host_whitelist_: Vec<Vec<u8>>,
    settings_: tr_rpc_server__Settings,
}

impl Config {
    fn bind_address(&self) -> Vec<u8> {
        self.bind_address_.to_string(tr_port::default())
    }
}

/// The libevent side: the listener, the pointer libevent holds, and the retry timer.
struct EvState {
    httpd: evhttp_unique_ptr,
    /// the `Box<GencbArg>` (`Box::into_raw`) argument registered with `evhttp_set_gencb` (null while there is no listener); stop_server frees the evhttp, then reclaims it with `Box::from_raw`
    gencb_arg: *const GencbArg,
    start_retry_timer: Option<Box<dyn Timer>>,
}

struct Inner {
    session: *mut tr_session,
    /// BUG-80 round 2: the server's one `Weak`, owned through an Arc. `run_in_session` (any thread) clones only the Arc (atomic count); the Weak inside is cloned (`weak()`), upgraded and dropped on the session thread only
    weak_self: Arc<SessionWeak>,
    // [deviation: rpc_server.266] BUG-80: a Mutex, not a RefCell: the setters and getters of `tr_rpc_server` run on any thread (tr_sessionSetRPC*, tr_sessionGetSettings, the daemon's save), the HTTP handlers and start_server on the session thread. Locks are short and never held across a libevent call or start_server/stop_server.
    cfg: Mutex<Config>,
    ev: RefCell<EvState>,
    // [deviation: rpc_server.266] BUG-80: an atomic, not a Cell: set_anti_brute_force_enabled(false) resets it from any thread
    login_attempts_: AtomicUsize,
    start_retry_counter: Cell<i32>,
    // [deviation: rpc_server.265] BUG-21 (A05-B6): bumped by every start and stop; a reply closure holds the generation of the start that accepted its request, so a reply to a request of an earlier start is dropped (session thread only)
    generation: Cell<u64>,
}

/// A `Weak<Inner>` that is shared with the session thread through an `Arc`. Other threads (tr_sessionSetRPCEnabled/Port) only clone and drop the `Arc`, whose count is atomic; the `Weak` itself is only upgraded on the session thread. Its own drop happens with the last `Arc`: on the session thread when a queued closure holds the last one, otherwise when the server is destroyed (no closure pending, no reply token alive). A closure still queued when the session thread shuts down is dropped by `tr_session_thread_impl::drop` (session_thread.rs ~532-537) on the closing thread, after `thread_.join()`, so nothing runs concurrently. The test hook `weak_count_for_test` (~:443) reads the count off-thread only while the session thread is parked behind an mpsc handshake.
struct SessionWeak(Weak<Inner>, *mut tr_session);
// SAFETY: a thread that is not the session thread never calls a method of the Weak (no clone, upgrade or count change through it); the only access is the session thread's `upgrade`, which, like the raw server pointer the old code queued, runs where the server's non-atomic state lives. A shared reference is therefore only used on one thread.
unsafe impl Send for SessionWeak {}
// SAFETY: see Send: `&SessionWeak` is only dereferenced on the session thread.
unsafe impl Sync for SessionWeak {}
impl SessionWeak {
    // A method (not a field read) so that a closure captures the whole `SessionWeak`, which is `Send`.
    fn upgrade(&self) -> Option<Rc<Inner>> {
        // BUG-80b: checked before the upgrade (it changes the non-atomic strong count), with the session pointer stored next to the Weak
        debug_assert_session_thread(self.1);
        self.0.upgrade()
    }
}

/// What a reply closure holds instead of the server: it cannot reach the request or the server once either is gone.
struct ReplyToken {
    server: Weak<Inner>,
    /// BUG-80b: for the check before the upgrade (debug builds)
    session: *mut tr_session,
    generation: u64,
}

impl ReplyToken {
    /// The server, when it is still alive and still in the start that accepted the request.
    fn server(&self) -> Option<Rc<Inner>> {
        debug_assert_session_thread(self.session);
        let server = self.server.upgrade()?;
        (server.generation.get() == self.generation).then_some(server)
    }
}

/// BUG-80b: run-time check (debug builds only) of the invariant behind `unsafe impl Sync for SessionWeak`: the server's `Weak` is cloned and upgraded only on the session thread. It takes the session pointer, so it runs BEFORE the count-changing call. Checked only when `session` is non-null (a server without a session, in unit tests, is not) and the session's `session_thread_` is `Some`. It is never `None` in practice (the field is only dropped with the session), so after the join at shutdown it is still `Some` and the check would fail there: no code that clones or upgrades the `Weak` runs after the join (see the BUG-80b note).
#[inline]
fn debug_assert_session_thread(session: *mut tr_session) {
    #[cfg(debug_assertions)]
    {
        if session.is_null() {
            return;
        }
        // SAFETY: the session owns the server and outlives every holder of this pointer on the session thread; only the `session_thread_` field is read, through a shared place
        let thread = unsafe { (*session).session_thread_.as_deref() };
        if let Some(thread) = thread {
            debug_assert!(thread.am_in_session_thread(), "BUG-80b: the rpc server's Weak was used off the session thread");
        }
    }
    #[cfg(not(debug_assertions))]
    let _ = session;
}

/// What `evhttp_set_gencb` holds (leaked `Box`, reclaimed by stop_server): the `Weak` and the session pointer for the check before the upgrade.
struct GencbArg {
    weak: Weak<Inner>,
    session: *mut tr_session,
}

impl Inner {
    /// A server that is constructed and configured but not started; `start_server` runs on the session thread afterwards.
    fn new(session: *mut tr_session, web_client_dir: Vec<u8>) -> Rc<Inner> {
        Rc::new_cyclic(|weak| Inner {
            session,
            weak_self: Arc::new(SessionWeak(weak.clone(), session)),
            cfg: Mutex::new(Config {
                salted_password_c_: vec![0],
                username_c_: vec![0],
                whitelist_c_: vec![0],
                bind_address_: tr_rpc_address::new(),
                web_client_dir_: web_client_dir,
                whitelist_: Vec::new(),
                host_whitelist_: Vec::new(),
                settings_: Default::default(),
            }),
            ev: RefCell::new(EvState { httpd: evhttp_unique_ptr::default(), gencb_arg: std::ptr::null(), start_retry_timer: None }),
            login_attempts_: AtomicUsize::new(0),
            start_retry_counter: Cell::new(0),
            generation: Cell::new(0),
        })
    }

    /// The settings guard. A poisoned lock is used as is: every critical section is a plain field update.
    fn cfg(&self) -> MutexGuard<'_, Config> {
        self.cfg.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A new `Weak` of the server (session thread only: it changes the non-atomic weak count).
    fn weak(&self) -> Weak<Inner> {
        debug_assert_session_thread(self.session);
        self.weak_self.0.clone()
    }

    fn reply_token(&self) -> ReplyToken {
        ReplyToken { server: self.weak(), session: self.session, generation: self.generation.get() }
    }

    fn invalidate_replies(&self) {
        self.generation.set(self.generation.get().wrapping_add(1));
    }

    fn session_id(&self) -> Vec<u8> {
        // SAFETY: the session owns the server and is live while it runs; sessionId() is read and copied
        unsafe { (*self.session).sessionId() }.to_vec()
    }

    /// `session->run_in_session_thread(f, this)`: `f` runs on the session thread (now, when already there) if the server is still alive.
    fn run_in_session(&self, f: fn(&Inner)) {
        // only the Arc is cloned here, on the caller's thread: no Rc/Weak count is touched off the session thread
        let weak = Arc::clone(&self.weak_self);
        // SAFETY: session is live; the closure holds only a Weak and runs on the session thread (D-111(a))
        unsafe {
            tr_session::run_in_session_thread(
                self.session,
                move || {
                    if let Some(server) = weak.upgrade() {
                        f(&server);
                    }
                },
                (),
            )
        };
    }

    /// Runs `f` on the retry timer, if there is one. The timer is out of the RefCell during `f`: no borrow is held across a libevent call.
    fn with_retry_timer(&self, f: impl FnOnce(&mut dyn Timer)) {
        let taken = self.ev.borrow_mut().start_retry_timer.take();
        if let Some(mut timer) = taken {
            f(timer.as_mut());
            self.ev.borrow_mut().start_retry_timer = Some(timer);
        }
    }
}
/// gzip of `content` at `DeflateLevel` (flate2, miniz_oxide backend); empty on an encoder error, which the
/// caller treats like "not smaller" and sends the content plain.
pub fn rpc_gzip(content: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(DeflateLevel as u32));
    if enc.write_all(content).is_err() {
        return Vec::new();
    }
    enc.finish().unwrap_or_default()
}
//@ upstream: libtransmission/rpc-server.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::ffi::{c_char, c_void, CStr};
use std::rc::{Rc, Weak};
use std::fmt::Display;
use crate::shim;
use crate::shim::time::*;
use crate::utils_ev::evhelpers::evhttp_unique_ptr;
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring> /* for strcspn() */
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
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
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h>
use libc;
//| #include <sys/stat.h>
// [no-equivalent: already imported]
//| #include <sys/un.h>
// [no-equivalent: already imported]
//| #include <unistd.h>
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/buffer.h>
use tr_libevent_sys::*;
//| #include <event2/http.h>
// [no-equivalent: already imported]
//| #include <event2/listener.h>
// [no-equivalent: already imported]
//|
//| #include <fmt/chrono.h>
// [no-equivalent: replaced library fmt]
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <libdeflate.h>
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/crypto-utils.h" /* tr_ssha1_matches() */
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/platform.h" /* tr_getWebClientDir() */
use crate::platform::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/rpc-server.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/rpcimpl.h"
use crate::rpcimpl::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//|
//| struct evbuffer;
// [no-equivalent: forward declaration]
//|
//| /* session_id is used to make cross-site request forgery attacks difficult.
//|  * Don't disable this feature unless you really know what you're doing!
//|  * https://en.wikipedia.org/wiki/Cross-site_request_forgery
//|  * https://shiflett.org/articles/cross-site-request-forgeries
//|  * http://www.webappsec.org/lists/websecurity/archive/2008-04/msg00037.html */
//| #define REQUIRE_SESSION_ID
// [no-equivalent: preprocessor directive]
//|
//| #define MY_REALM "Transmission"
pub const MY_REALM: &[u8] = b"Transmission";
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| auto constexpr TrUnixSocketPrefix = "unix:"sv;
const TrUnixSocketPrefix: &[u8] = sv!("unix:");
//|
//| /* The maximum size of a unix socket path is defined per-platform based on sockaddr_un.sun_path.
//|  * On Windows the fallback is the length of an ipv6 address. Subtracting one at the end is for
//|  * double counting null terminators from sun_path and TrUnixSocketPrefix. */
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| auto inline constexpr TrUnixAddrStrLen = size_t{ INET6_ADDRSTRLEN };
//| #else
// [no-equivalent: preprocessor directive]
//| auto inline constexpr TrUnixAddrStrLen = size_t{ sizeof(std::declval<struct sockaddr_un>().sun_path) +
//|                                                  std::size(TrUnixSocketPrefix) };
// [deviation: rpc_server.104] sizeof of a member of a not-yet-built sockaddr_un is size_of minus offset_of (const context; sun_path is the last field).
const TrUnixAddrStrLen: usize = std::mem::size_of::<libc::sockaddr_un>().wrapping_sub(std::mem::offset_of!(libc::sockaddr_un, sun_path)).wrapping_add(TrUnixSocketPrefix.len());
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| enum tr_rpc_address_type : uint8_t
//| {
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u8)]
pub enum tr_rpc_address_type {
//|     TR_RPC_INET_ADDR,
    #[default]
    TR_RPC_INET_ADDR,
//|     TR_RPC_UNIX_ADDR
    TR_RPC_UNIX_ADDR,
//| };
}
pub use tr_rpc_address_type::{TR_RPC_INET_ADDR, TR_RPC_UNIX_ADDR};
//|
//| class tr_unix_addr
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] std::string to_string() const
//|     {
impl tr_unix_addr {
pub fn to_string(&self) -> Vec<u8> {
//|         return std::empty(unix_socket_path_) ? std::string(TrUnixSocketPrefix) : unix_socket_path_;
return if self.unix_socket_path_.is_empty() { TrUnixSocketPrefix.to_vec() } else { self.unix_socket_path_.clone() };
//|     }
} }
//|
//|     [[nodiscard]] bool from_string(std::string_view src)
//|     {
impl tr_unix_addr {
pub fn from_string(&mut self, src: &[u8]) -> bool {
//|         if (!tr_strv_starts_with(src, TrUnixSocketPrefix))
//|         {
if !tr_strv_starts_with__2(src, TrUnixSocketPrefix) {
//|             return false;
return false;
//|         }
}
//|
//|         if (std::size(src) >= TrUnixAddrStrLen)
//|         {
if src.len() >= TrUnixAddrStrLen {
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Unix socket path must be fewer than {count} characters (including '{prefix}' prefix)")),
//|                     fmt::arg("count", TrUnixAddrStrLen - 1),
//|                     fmt::arg("prefix", TrUnixSocketPrefix)));
// [deviation: rpc_server.101] fmt::format(fmt::runtime(_(..)), named args) becomes shim::fmt_runtime with the `__!` NLS identity; the named args are passed as a slice of (name, &dyn Display).
tr_logAddError!(shim::fmt_runtime(__!(b"Unix socket path must be fewer than {count} characters (including '{prefix}' prefix)"), &[("count", &(TrUnixAddrStrLen.wrapping_sub(1))), ("prefix", &shim::B(TrUnixSocketPrefix))]));
//|             return false;
return false;
//|         }
}
//|         unix_socket_path_ = src;
self.unix_socket_path_ = src.to_vec();
//|         return true;
return true;
//|     }
} }
//|
//| private:
// [no-equivalent: access specifier]
//|     std::string unix_socket_path_;
// [no-equivalent: field; see struct tr_unix_addr below]
//| };
#[derive(Clone, Debug, Default)]
struct tr_unix_addr {
    unix_socket_path_: Vec<u8>,
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| class tr_rpc_address
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_rpc_address()
//|         : inet_addr_{ tr_address::any(TR_AF_INET) }
//|     {
impl tr_rpc_address {
pub fn new() -> Self {
let mut this = Self { type_: TR_RPC_INET_ADDR, inet_addr_: tr_address::any(TR_AF_INET), unix_addr_: tr_unix_addr::default() };
//|     }
this
} }
//|
//|     [[nodiscard]] constexpr auto is_unix_addr() const noexcept
//|     {
impl tr_rpc_address {
pub fn is_unix_addr(&self) -> bool {
//|         return type_ == TR_RPC_UNIX_ADDR;
return self.type_ == TR_RPC_UNIX_ADDR;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto is_inet_addr() const noexcept
//|     {
impl tr_rpc_address {
pub fn is_inet_addr(&self) -> bool {
//|         return type_ == TR_RPC_INET_ADDR;
return self.type_ == TR_RPC_INET_ADDR;
//|     }
} }
//|
//|     bool from_string(std::string_view src)
//|     {
impl tr_rpc_address {
pub fn from_string(&mut self, src: &[u8]) -> bool {
//|         if (auto address = tr_address::from_string(src); address.has_value())
//|         {
{ let address = tr_address::from_string(src); if address.is_some() {
//|             type_ = TR_RPC_INET_ADDR;
self.type_ = TR_RPC_INET_ADDR;
//|             inet_addr_ = address.value();
self.inet_addr_ = address.unwrap();
//|             return true;
return true;
//|         }
} }
//|
//|         if (unix_addr_.from_string(src))
//|         {
if self.unix_addr_.from_string(src) {
//|             type_ = TR_RPC_UNIX_ADDR;
self.type_ = TR_RPC_UNIX_ADDR;
//|             return true;
return true;
//|         }
}
//|
//|         return false;
return false;
//|     }
} }
//|
//|     [[nodiscard]] std::string to_string(tr_port port = {}) const
//|     {
impl tr_rpc_address {
pub fn to_string(&self, port: tr_port) -> Vec<u8> {
//|         if (type_ == TR_RPC_UNIX_ADDR)
//|         {
if self.type_ == TR_RPC_UNIX_ADDR {
//|             return unix_addr_.to_string();
return self.unix_addr_.to_string();
//|         }
}
//|
//|         if (std::empty(port))
//|         {
if port.empty() {
//|             return inet_addr_.display_name();
return self.inet_addr_.display_name__2();
//|         }
}
//|         return tr_socket_address::display_name(inet_addr_, port);
return tr_socket_address::display_name(&self.inet_addr_, port);
//|     }
} }
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_rpc_address_type type_ = TR_RPC_INET_ADDR;
// [no-equivalent: field; see struct tr_rpc_address below]
//|     struct tr_address inet_addr_;
// [no-equivalent: field; see struct tr_rpc_address below]
//|     class tr_unix_addr unix_addr_;
// [no-equivalent: field; see struct tr_rpc_address below]
//| };
#[repr(C)]
#[derive(Clone)]
pub struct tr_rpc_address {
    type_: tr_rpc_address_type,
    inet_addr_: tr_address,
    unix_addr_: tr_unix_addr,
}
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| int constexpr DeflateLevel = 6; // medium / default
const DeflateLevel: i32 = 6;
//|
// [gap: EvRequest] RW-23: the libevent request seam. One wrapper holds the null check; every accessor copies what it returns or takes a
// borrowed value only for the call, so no libevent pointer escapes a handler. It is also the seam the mio replacement (RW-31d) plugs into.
#[derive(Clone, Copy)]
struct EvRequest(std::ptr::NonNull<evhttp_request>);

impl EvRequest {
    fn new(req: *mut evhttp_request) -> Option<Self> {
        std::ptr::NonNull::new(req).map(EvRequest)
    }

    fn has_connection(self) -> bool {
        // SAFETY: self.0 is the live request of the running callback; the connection is owned by it
        !unsafe { evhttp_request_get_connection(self.0.as_ptr()) }.is_null()
    }

    /// Peer address text and port of the request's connection; None without a connection.
    fn peer(self) -> Option<(Vec<u8>, u16)> {
        // SAFETY: self.0 is the live request of the running callback
        let con = unsafe { evhttp_request_get_connection(self.0.as_ptr()) };
        if con.is_null() {
            return None;
        }
        let mut host: *const c_char = std::ptr::null();
        let mut port: u16 = 0;
        // SAFETY: con is the live connection of the request; host and port are live locals that the call fills in; the `*mut *mut c_char` cast only changes the declared constness of the libevent out-parameter (R4.13 pointer cast)
        unsafe { evhttp_connection_get_peer(con, &mut host as *mut *const c_char as *mut *mut c_char, &mut port) };
        // SAFETY: host is null or the NUL-terminated address string owned by the connection, alive for this call; it is copied
        let host = if host.is_null() { Vec::new() } else { unsafe { CStr::from_ptr(host) }.to_bytes().to_vec() };
        Some((host, port))
    }

    /// Adds an output header; the value is cut at its first NUL, as a C string would be.
    fn add_header(self, key: &CStr, value: &[u8]) {
        // SAFETY: self.0 is the live request being answered; its output headers are owned by it
        let headers = unsafe { evhttp_request_get_output_headers(self.0.as_ptr()) };
        if headers.is_null() {
            return;
        }
        let value = &value[..value.iter().position(|&b| b == 0).unwrap_or(value.len())];
        let Ok(value) = std::ffi::CString::new(value) else {
            return;
        };
        // SAFETY: headers is the live output header table of the request; key and value are NUL-terminated and libevent copies them
        unsafe { evhttp_add_header(headers, key.as_ptr(), value.as_ptr()) };
    }

    fn input_header(self, key: &CStr) -> Option<Vec<u8>> {
        // SAFETY: self.0 is the live request of the running callback; its input headers are owned by it
        let headers = unsafe { evhttp_request_get_input_headers(self.0.as_ptr()) };
        if headers.is_null() {
            return None;
        }
        // SAFETY: headers is the live input header table of the request; key is NUL-terminated
        let value = unsafe { evhttp_find_header(headers as *const evkeyvalq, key.as_ptr()) };
        if value.is_null() {
            return None;
        }
        // SAFETY: value is a NUL-terminated header value owned by the request, alive for this call; it is copied
        Some(unsafe { CStr::from_ptr(value) }.to_bytes().to_vec())
    }

    fn command(self) -> evhttp_cmd_type {
        // SAFETY: self.0 is the live request of the running callback; the call only reads its command
        unsafe { evhttp_request_get_command(self.0.as_ptr()) }
    }

    fn uri(self) -> Vec<u8> {
        // SAFETY: self.0 is the live request of the running callback
        let uri = unsafe { evhttp_request_get_uri(self.0.as_ptr()) };
        if uri.is_null() {
            return Vec::new();
        }
        // SAFETY: uri is the NUL-terminated request URI owned by the request, alive for this call; it is copied
        unsafe { CStr::from_ptr(uri) }.to_bytes().to_vec()
    }

    fn host(self) -> Option<Vec<u8>> {
        // SAFETY: self.0 is the live request of the running callback
        let host = unsafe { evhttp_request_get_host(self.0.as_ptr()) };
        if host.is_null() {
            return None;
        }
        // SAFETY: host is the NUL-terminated Host header value owned by the request, alive for this call; it is copied
        Some(unsafe { CStr::from_ptr(host as *const c_char) }.to_bytes().to_vec())
    }

    /// A copy of the request body.
    fn body(self) -> Vec<u8> {
        // SAFETY: self.0 is the live request of the running callback
        let input_buffer = unsafe { evhttp_request_get_input_buffer(self.0.as_ptr()) };
        if input_buffer.is_null() {
            return Vec::new();
        }
        // SAFETY: input_buffer is the live input buffer of the request
        let len = unsafe { evbuffer_get_length(input_buffer) };
        if len == 0 {
            return Vec::new();
        }
        // SAFETY: evbuffer_pullup makes the input buffer contiguous and returns its data, which holds `len` bytes; they are copied before anything else touches the buffer
        let data = unsafe { evbuffer_pullup(input_buffer, -1) } as *const u8;
        if data.is_null() {
            return Vec::new();
        }
        // SAFETY: data points at len contiguous bytes (see above)
        unsafe { std::slice::from_raw_parts(data, len) }.to_vec()
    }

    fn reply(self, code: i32, reason: &CStr, body: Option<&EvBuf>) {
        // SAFETY: self.0 is the live request being answered; reason is NUL-terminated and copied; body is a live evbuffer or null, whose contents the reply takes
        unsafe { evhttp_send_reply(self.0.as_ptr(), code, reason.as_ptr(), body.map_or(std::ptr::null_mut(), |b| b.0.as_ptr())) };
    }
}

/// An owned evbuffer.
struct EvBuf(std::ptr::NonNull<evbuffer>);

impl EvBuf {
    fn new() -> Option<Self> {
        // SAFETY: evbuffer_new has no preconditions; the buffer is freed by Drop
        std::ptr::NonNull::new(unsafe { evbuffer_new() }).map(EvBuf)
    }

    fn add(&self, data: &[u8]) {
        // SAFETY: self.0 is the live buffer; data is valid for data.len() bytes
        unsafe { evbuffer_add(self.0.as_ptr(), data.as_ptr() as *const c_void, data.len()) };
    }
}

impl Drop for EvBuf {
    fn drop(&mut self) {
        // SAFETY: the buffer was returned by evbuffer_new and is freed exactly once
        unsafe { evbuffer_free(self.0.as_ptr()) };
    }
}
//| // Prevent clickjacking on the browser-facing WebUI and RPC responses.
//| // https://github.com/transmission/transmission/issues/8726
//| // https://cheatsheetseries.owasp.org/cheatsheets/Clickjacking_Defense_Cheat_Sheet.html.
//| void add_clickjacking_prevention_headers(struct evkeyvalq* headers)
//| {
fn add_clickjacking_prevention_headers(req: EvRequest) {
//|     // Send X-Frame-Options for older browsers + CSP frame-ancestors for newer ones
//|     evhttp_add_header(headers, "X-Frame-Options", "SAMEORIGIN");
req.add_header(c"X-Frame-Options", b"SAMEORIGIN");
//|     evhttp_add_header(headers, "Content-Security-Policy", "frame-ancestors 'self'");
req.add_header(c"Content-Security-Policy", b"frame-ancestors 'self'");
//| }
}
//|
// [deviation: rpc_server.261] BUG-21 (A05-B10): the body of the simple (error) responses; the inserted part of `text` is HTML-escaped (BUG-90: the fixed markup of the 409, 421 and web-UI-missing 404 pages is not)
fn simple_response_body(code: i32, code_text: &[u8], text: &[u8]) -> Vec<u8> {
    let mut out = format!("<h1>{}: ", code).into_bytes();
    out.extend_from_slice(code_text);
    out.extend_from_slice(b"</h1>");
    // BUG-90: only the INSERTED text is escaped; the fixed markup of the 409 and 421 pages stays as in the reference.
    // 421: no inserted text. 409: the session id after "<code>X-Transmission-Session-Id: " (up to the closing "</code></p>"). Other codes: all of `text` is inserted (the request URI, the file name).
    const CODE409_OPEN: &[u8] = b"<code>X-Transmission-Session-Id: ";
    const CODE409_CLOSE: &[u8] = b"</code></p>";
    // the web-UI-missing 404 (upstream/libtransmission/rpc-server.cc:312): fixed markup, no inserted text; matched exactly, so a 404 with any other text is still all inserted
    const WEB_UI_MISSING: &[u8] = b"<p>Couldn't find Transmission's web interface files!</p><p>Users: to tell Transmission where to look, set the TRANSMISSION_WEB_HOME environment variable to the folder where the web interface's index.html is located.</p><p>Package Builders: to set a custom default at compile time, #define PACKAGE_DATA_DIR in libtransmission/platform.c or tweak tr_getClutchDir() by hand.</p>";
    let (head, inserted, tail): (&[u8], &[u8], &[u8]) = match code {
        421 => (text, b"", b""),
        404 if text == WEB_UI_MISSING => (text, b"", b""),
        409 => match text.windows(CODE409_OPEN.len()).position(|w| w == CODE409_OPEN) {
            Some(i) if text.ends_with(CODE409_CLOSE) => {
                let start = i + CODE409_OPEN.len();
                (&text[..start], &text[start..text.len() - CODE409_CLOSE.len()], CODE409_CLOSE)
            }
            _ => (text, b"", b""),
        },
        _ => (b"", text, b""),
    };
    out.extend_from_slice(head);
    for &b in inserted {
        match b {
            b'&' => out.extend_from_slice(b"&amp;"),
            b'<' => out.extend_from_slice(b"&lt;"),
            b'>' => out.extend_from_slice(b"&gt;"),
            b'"' => out.extend_from_slice(b"&quot;"),
            b'\'' => out.extend_from_slice(b"&#39;"),
            _ => out.push(b),
        }
    }
    out.extend_from_slice(tail);
    out
}
// RS-06: the "Rejected request" warning, one macro for the five reasons. A macro, not a function, so file!()/line!() of the log record stay at each call site; the message id stays a literal there for the NLS extraction.
macro_rules! log_rejected {
    ($message:expr, $remote_host:expr) => {
        tr_logAddWarn!(shim::fmt_runtime($message, &[("host", &shim::B($remote_host))]))
    };
}
// RS-06: the one place that reads the static phrase of tr_webGetResponseStr (used by send_simple_response and the tests)
fn response_text(code: i32) -> &'static CStr {
    tr_webGetResponseStr(code as i64)
}
//| void send_simple_response(struct evhttp_request* req, int code, char const* text = nullptr)
//| {
fn send_simple_response(req: EvRequest, status: HttpStatus, text: &[u8]) {
let code = status.code();
//|     char const* code_text = tr_webGetResponseStr(code);
let code_text = response_text(code);
//|     struct evbuffer* body = evbuffer_new();
let Some(body) = EvBuf::new() else {
    return;
};
// [deviation: rpc_server.252] BUG-20 (A05-B9): evbuffer_new null returns early; no reply is built
//|
//|     evbuffer_add_printf(body, "<h1>%d: %s</h1>", code, code_text);
//|
//|     if (text != nullptr)
//|     {
//|         evbuffer_add_printf(body, "%s", text);
//|     }
// [deviation: rpc_server.261] BUG-21 (A05-B10): the body is built by simple_response_body, which HTML-escapes the text (the request URI of a 404); the bytes are added without a format string
let text = &text[..text.iter().position(|&b| b == 0).unwrap_or(text.len())];
let body_bytes = simple_response_body(code, code_text.to_bytes(), text);
body.add(&body_bytes);
//|
//|     evhttp_send_reply(req, code, code_text, body);
req.reply(code, code_text, Some(&body));
//|
//|     evbuffer_free(body);
drop(body);
//| }
}
//|
//| // ---
//|
//| [[nodiscard]] constexpr char const* mimetype_guess(std::string_view path)
//| {
fn mimetype_guess(path: &[u8]) -> &'static CStr {
//|     // these are the ones we need for serving the web client's files...
//|     auto constexpr Types = std::array<std::pair<std::string_view, char const*>, 7>{ {
//|         { ".css"sv, "text/css" },
//|         { ".gif"sv, "image/gif" },
//|         { ".html"sv, "text/html" },
//|         { ".ico"sv, "image/vnd.microsoft.icon" },
//|         { ".js"sv, "application/javascript" },
//|         { ".png"sv, "image/png" },
//|         { ".svg"sv, "image/svg+xml" },
//|     } };
const Types: [(&[u8], &CStr); 7] = [
    (sv!(".css"), c"text/css"),
    (sv!(".gif"), c"image/gif"),
    (sv!(".html"), c"text/html"),
    (sv!(".ico"), c"image/vnd.microsoft.icon"),
    (sv!(".js"), c"application/javascript"),
    (sv!(".png"), c"image/png"),
    (sv!(".svg"), c"image/svg+xml"),
];
//|
//|     for (auto const& [suffix, mime_type] : Types)
//|     {
for &(suffix, mime_type) in Types.iter() {
//|         if (tr_strv_ends_with(path, suffix))
//|         {
if tr_strv_ends_with(path, suffix) {
//|             return mime_type;
return mime_type;
//|         }
}
//|     }
}
//|
//|     return "application/octet-stream";
return c"application/octet-stream";
//| }
}
//|
//| [[nodiscard]] evbuffer* make_response(struct evhttp_request* req, tr_rpc_server const* server, std::string_view content)
//| {
fn make_response(req: EvRequest, content: &[u8]) -> Option<EvBuf> {
//|     auto* const out = evbuffer_new();
let Some(out) = EvBuf::new() else {
    return None;
};
// [deviation: rpc_server.252] BUG-20 (A05-B9): evbuffer_new null returns null; the caller sends the reply with no body
//|     auto const* const input_headers = evhttp_request_get_input_headers(req);
//|     auto* const output_headers = evhttp_request_get_output_headers(req);
//|
//|     char const* encoding = evhttp_find_header(input_headers, "Accept-Encoding");
let encoding = req.input_header(c"Accept-Encoding");
//|
//|     if (bool const do_compress = encoding != nullptr && tr_strv_contains(encoding, "gzip"sv); !do_compress)
//|     {
{ let do_compress = encoding.as_deref().is_some_and(|e| tr_strv_contains(e, sv!("gzip"))); if !do_compress {
//|         evbuffer_add(out, std::data(content), std::size(content));
out.add(content);
//|     }
} else {
//|     else
//|     {
//|         auto const max_compressed_len = libdeflate_deflate_compress_bound(server->compressor.get(), std::size(content));
// [deviation: rpc_server.268] gzip with flate2 (miniz_oxide, level DeflateLevel) into a Vec, then evbuffer_add: no iovec reserve/commit
let gz = rpc_gzip(content);
//|
//|         auto iov = evbuffer_iovec{};
//|         evbuffer_reserve_space(out, std::max(std::size(content), max_compressed_len), &iov, 1);
//|
//|         auto const compressed_len = libdeflate_gzip_compress(
//|             server->compressor.get(),
//|             std::data(content),
//|             std::size(content),
//|             iov.iov_base,
//|             iov.iov_len);
//|         if (0 < compressed_len && compressed_len < std::size(content))
//|         {
if 0 < gz.len() && gz.len() < content.len() {
//|             iov.iov_len = compressed_len;
//|             evhttp_add_header(output_headers, "Content-Encoding", "gzip");
req.add_header(c"Content-Encoding", b"gzip");
out.add(&gz);
//|         }
} else {
//|         else
//|         {
//|             std::copy(std::begin(content), std::end(content), static_cast<char*>(iov.iov_base));
out.add(content);
//|             iov.iov_len = std::size(content);
//|         }
}
//|
//|         evbuffer_commit_space(out, &iov, 1);
//|     }
}
}
//|
//|     return out;
return Some(out);
//| }
}
//|
//| void add_time_header(struct evkeyvalq* headers, char const* key, time_t now)
//| {
fn add_time_header(req: EvRequest, key: &CStr, now: i64) {
//|     // RFC 2616 says this must follow RFC 1123's date format, so use gmtime instead of localtime
//|     evhttp_add_header(headers, key, fmt::format("{:%a %b %d %T %Y%n}", fmt::gmtime(now)).c_str());
// [deviation: rpc_server.100] fmt::format of a gmtime chrono spec becomes shim::fmt_strftime_gmt (the same strftime conversion, C locale); the date string is kept alive by the CStrTemp for the call.
req.add_header(key, &shim::fmt_strftime_gmt("%a %b %d %T %Y%n", now));
//| }
}
//|
//| void serve_file(struct evhttp_request* req, tr_rpc_server const* server, std::string_view filename)
//| {
fn serve_file(req: EvRequest, filename: &[u8]) {
//|     auto* const output_headers = evhttp_request_get_output_headers(req);
//|     if (auto const cmd = evhttp_request_get_command(req); cmd != EVHTTP_REQ_GET)
//|     {
{ let cmd = req.command(); if cmd != evhttp_cmd_type_EVHTTP_REQ_GET {
//|         evhttp_add_header(output_headers, "Allow", "GET");
req.add_header(c"Allow", b"GET");
//|         send_simple_response(req, HTTP_BADMETHOD);
send_simple_response(req, HttpStatus::BadMethod, b"");
//|         return;
return;
//|     }
} }
//|
//|     auto content = std::vector<char>{};
let mut content: Vec<u8> = Vec::new();
//|
//|     if (auto error = tr_error{}; !tr_file_read(filename, content, &error))
//|     {
{ let mut error = tr_error::new(); if !tr_file_read(filename, &mut content, Some(&mut error)) {
//|         send_simple_response(req, HTTP_NOTFOUND, fmt::format("{} ({})", filename, error.message()).c_str());
// [deviation: rpc_server.102] fmt::format("{} ({})") becomes bformat! with positional arguments (the filename and error text as shim::B).
send_simple_response(req, HttpStatus::NotFound, &bformat!("{} ({})", shim::B(filename), shim::B(error.message())));
//|         return;
return;
//|     }
} }
//|
//|     auto const now = tr_time();
let now = tr_time();
//|     add_time_header(output_headers, "Date", now);
add_time_header(req, c"Date", now);
//|     add_time_header(output_headers, "Expires", now + (24 * 60 * 60));
add_time_header(req, c"Expires", now + (24 * 60 * 60));
//|     evhttp_add_header(output_headers, "Content-Type", mimetype_guess(filename));
req.add_header(c"Content-Type", mimetype_guess(filename).to_bytes());
//|
//|     auto* const response = make_response(req, server, std::string_view{ std::data(content), std::size(content) });
let response = make_response(req, &content);
//|     evhttp_send_reply(req, HTTP_OK, "OK", response);
req.reply(HTTP_OK, c"OK", response.as_ref());
//|     evbuffer_free(response);
drop(response);
//| }
}
//|
//| void handle_web_client(struct evhttp_request* req, tr_rpc_server const* server)
//| {
fn handle_web_client(req: EvRequest, server: &Inner) {
let web_client_dir = server.cfg().web_client_dir_.clone();
//|     if (std::empty(server->web_client_dir_))
//|     {
if web_client_dir.is_empty() {
//|         send_simple_response(
//|             req,
//|             HTTP_NOTFOUND,
//|             "<p>Couldn't find Transmission's web interface files!</p>"
//|             "<p>Users: to tell Transmission where to look, "
//|             "set the TRANSMISSION_WEB_HOME environment "
//|             "variable to the folder where the web interface's "
//|             "index.html is located.</p>"
//|             "<p>Package Builders: to set a custom default at compile time, "
//|             "#define PACKAGE_DATA_DIR in libtransmission/platform.c "
//|             "or tweak tr_getClutchDir() by hand.</p>");
send_simple_response(req, HttpStatus::NotFound, c"<p>Couldn't find Transmission's web interface files!</p><p>Users: to tell Transmission where to look, set the TRANSMISSION_WEB_HOME environment variable to the folder where the web interface's index.html is located.</p><p>Package Builders: to set a custom default at compile time, #define PACKAGE_DATA_DIR in libtransmission/platform.c or tweak tr_getClutchDir() by hand.</p>".to_bytes());
//|         return;
return;
//|     }
}
//|
//|     // convert the URL path component (ex: "/transmission/web/images/favicon.png")
//|     // into a filesystem path (ex: "/usr/share/transmission/web/images/favicon.png")
//|
//|     // remove the "/transmission/web/" prefix
//|     static auto constexpr Web = "web/"sv;
const Web: &[u8] = sv!("web/");
//|     auto subpath = std::string_view{ evhttp_request_get_uri(req) }.substr(std::size(server->url()) + std::size(Web));
let uri = req.uri();
let url_len = server.cfg().settings_.url.len();
let mut subpath: &[u8] = &uri[url_len.wrapping_add(Web.len())..];
//|
//|     // remove any trailing query / fragment
//|     subpath = subpath.substr(0, subpath.find_first_of("?#"sv));
subpath = &subpath[..shim::sv_find_first_of(subpath, sv!("?#")).min(subpath.len())];
//|
//|     // if the query is empty, use the default
//|     if (std::empty(subpath))
//|     {
if subpath.is_empty() {
//|         static auto constexpr DefaultPage = "index.html"sv;
const DefaultPage: &[u8] = sv!("index.html");
//|         subpath = DefaultPage;
subpath = DefaultPage;
//|     }
}
//|
//|     if (tr_strv_contains(subpath, ".."sv))
//|     {
if tr_strv_contains(subpath, sv!("..")) {
//|         if (auto* const con = evhttp_request_get_connection(req); con != nullptr)
//|         {
{ if let Some((remote_host, _remote_port)) = req.peer() {
//| #if LIBEVENT_VERSION_NUMBER >= 0x02020001
// [no-equivalent: preprocessor directive]
//|             char const* remote_host = nullptr;
//| #else
// [no-equivalent-block: inactive configuration (LIBEVENT_VERSION_NUMBER)]
//|             char* remote_host = nullptr;
//| #endif
// [no-equivalent: preprocessor directive]
//|             auto remote_port = ev_uint16_t{};
//|             evhttp_connection_get_peer(con, &remote_host, &remote_port);
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Rejected request from {host} (possible directory traversal attack)")),
//|                     fmt::arg("host", remote_host)));
// [deviation: rpc_server.103] fmt::format(fmt::runtime(_(..)), named arg) becomes shim::fmt_runtime with the `__!` NLS identity; the C host string is shown through shim::B.
log_rejected!(__!(b"Rejected request from {host} (possible directory traversal attack)"), &remote_host);
//|         }
} }
//|         send_simple_response(req, HTTP_NOTFOUND);
send_simple_response(req, HttpStatus::NotFound, b"");
//|     }
} else {
//|     else
//|     {
//|         serve_file(req, server, tr_pathbuf{ server->web_client_dir_, '/', subpath });
serve_file(req, tr_pathbuf::new__2((&web_client_dir, &b'/', subpath)).sv());
//|     }
}
//| }
}
//|
//| void handle_rpc_from_json(struct evhttp_request* req, tr_rpc_server* server, std::string_view json)
//| {
fn handle_rpc_from_json(req: EvRequest, server: &Inner, json: &[u8]) {
//|     tr_rpc_request_exec(
//|         server->session,
//|         json,
//|         [req, server](tr_session* /*session*/, tr_variant&& content)
//|         {
// [deviation: rpc_server.265] BUG-21 (A05-B6): the reply closure holds the liveness flag of the server start that accepted the request
let token = server.reply_token();
tr_rpc_request_exec__2(server.session, json, Some(Box::new(move |_session: *mut tr_session, content: tr_variant| {
let Some(_server) = token.server() else {
    // the server was stopped or dropped (httpd freed, which freed req) before this async reply finished: drop the response
    return;
};
//|             if (!content.has_value())
//|             {
if !content.has_value() {
//|                 evhttp_send_reply(req, HTTP_NOCONTENT, "OK", nullptr);
req.reply(HTTP_NOCONTENT, c"OK", None);
//|                 return;
return;
//|             }
}
//|
//|             auto* const output_headers = evhttp_request_get_output_headers(req);
//|             auto* const response = make_response(req, server, tr_variant_serde::json().compact().to_string(content));
let response = make_response(req, &tr_variant_serde::json().compact().to_string(&content));
//|             evhttp_add_header(output_headers, "Content-Type", "application/json; charset=UTF-8");
req.add_header(c"Content-Type", b"application/json; charset=UTF-8");
//|             evhttp_send_reply(req, HTTP_OK, "OK", response);
req.reply(HTTP_OK, c"OK", response.as_ref());
//|             evbuffer_free(response);
drop(response);
//|         });
})));
//| }
}
//|
//| void handle_rpc(struct evhttp_request* req, tr_rpc_server* server)
//| {
fn handle_rpc(req: EvRequest, server: &Inner) {
//|     if (auto const cmd = evhttp_request_get_command(req); cmd == EVHTTP_REQ_POST)
//|     {
{ let cmd = req.command(); if cmd == evhttp_cmd_type_EVHTTP_REQ_POST {
//|         auto* const input_buffer = evhttp_request_get_input_buffer(req);
//|         auto json = std::string_view{ reinterpret_cast<char const*>(evbuffer_pullup(input_buffer, -1)),
//|                                       evbuffer_get_length(input_buffer) };
let json: Vec<u8> = req.body();
//|         handle_rpc_from_json(req, server, json);
handle_rpc_from_json(req, server, &json);
//|         return;
return;
//|     }
} }
//|
//|     send_simple_response(req, HTTP_BADMETHOD);
send_simple_response(req, HttpStatus::BadMethod, b"");
//| }
}
//|
// [deviation: rpc_server.250] the libevent HTTP_* status macros are not in the generated tr-libevent-sys bindings (they are #defines outside its VARS list), so the values used here are module constants
// RS-06: one enum names every status the server sends (the two literals 409 and 421 included); the `evhttp_send_reply` wrapper calls still take the number
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
enum HttpStatus {
    Ok = 200,
    NoContent = 204,
    MovePerm = 301,
    Unauthorized = 401,
    Forbidden = 403,
    NotFound = 404,
    BadMethod = 405,
    Conflict = 409,
    MisdirectedRequest = 421,
    ServiceUnavailable = 503,
}
impl HttpStatus {
    const fn code(self) -> i32 {
        self as i32
    }
}
const HTTP_OK: i32 = HttpStatus::Ok.code();
const HTTP_NOCONTENT: i32 = HttpStatus::NoContent.code();
//| bool is_address_allowed(tr_rpc_server const* server, char const* address)
//| {
fn is_address_allowed(server: &Inner, address: &[u8]) -> bool {
//|     if (!server->is_whitelist_enabled())
//|     {
//|         return true;
//|     }
if !server.cfg().settings_.is_whitelist_enabled {
    return true;
}
//|
//|     // Convert IPv4-mapped address to IPv4 address
//|     // so that it can match with IPv4 whitelist entries
//|     auto native = std::string{};
let mut native: Vec<u8> = Vec::new();
let address_bytes: &[u8] = address; // [deviation: rpc_server.150]
//|     if (auto ipv4_mapped = tr_address::from_string(address); ipv4_mapped)
//|     {
//|         if (auto addr = ipv4_mapped->from_ipv4_mapped(); addr)
//|         {
//|             native = addr->display_name();
//|         }
//|     }
if let Some(ipv4_mapped) = tr_address::from_string(address_bytes) {
    if let Some(addr) = ipv4_mapped.from_ipv4_mapped() {
        native = addr.display_name__2();
    }
}
//|     auto const* const addr = std::empty(native) ? address : native.c_str();
let mut addr: Vec<u8> = if native.is_empty() { address_bytes.to_vec() } else { native.clone() };
addr.push(0); // [deviation: rpc_server.153]
//|
//|     auto const& src = server->whitelist_;
let cfg = server.cfg();
let src = &cfg.whitelist_;
//|     return std::any_of(std::begin(src), std::end(src), [&addr](auto const& s) { return tr_wildmat(addr, s.c_str()); });
return src.iter().any(|s| {
    tr_wildmat(&addr, s)
});
//| }
}
//|
//| bool isIPAddressWithOptionalPort(char const* host)
//| {
pub(crate) fn isIPAddressWithOptionalPort(host: &[u8]) -> bool {
//|     auto address = sockaddr_storage{};
//|     int address_len = sizeof(address);
//|
//|     /* TODO: move to net.{c,h} */
//|     return evutil_parse_sockaddr_port(host, reinterpret_cast<sockaddr*>(&address), &address_len) != -1;
// RW-31a: the std-based port of evutil_parse_sockaddr_port (net.rs parse_sockaddr_port); it stops at the first NUL like the C string did
return crate::net::parse_sockaddr_port(host).is_some();
//| }
}
//|
//| bool isHostnameAllowed(tr_rpc_server const* server, evhttp_request* const req)
//| {
fn isHostnameAllowed(server: &Inner, req: EvRequest) -> bool {
//|     /* If password auth is enabled, any hostname is permitted. */
//|     if (server->is_password_enabled())
//|     {
//|         return true;
//|     }
if server.cfg().settings_.authentication_required {
    return true;
}
//|
//|     /* If whitelist is disabled, no restrictions. */
//|     if (!server->settings_.is_host_whitelist_enabled)
//|     {
//|         return true;
//|     }
if !server.cfg().settings_.is_host_whitelist_enabled {
    return true;
}
//|
//|     auto const* const host = evhttp_request_get_host(req);
let host_opt = req.host();
//|
//|     /* No host header, invalid request. */
//|     if (host == nullptr)
//|     {
//|         return false;
//|     }
let Some(host) = host_opt else {
    return false;
};
//|
//|     /* IP address is always acceptable. */
//|     if (isIPAddressWithOptionalPort(host))
//|     {
//|         return true;
//|     }
if isIPAddressWithOptionalPort(&host) {
    return true;
}
//|
//|     /* Host header might include the port. */
//|     auto const hostname = std::string_view{ host, strcspn(host, ":") };
let hostname: &[u8] = {
    let b: &[u8] = &host; // [deviation: rpc_server.150]
    &b[..b.iter().position(|&c| c == b':').unwrap_or(b.len())]
};
//|
//|     /* localhost is always acceptable. */
//|     if (hostname == "localhost"sv || hostname == "localhost."sv)
//|     {
//|         return true;
//|     }
if hostname == &b"localhost"[..] || hostname == &b"localhost."[..] {
    return true;
}
//|
//|     auto const& src = server->host_whitelist_;
let cfg = server.cfg();
let src = &cfg.host_whitelist_;
//|     auto const hostname_sz = tr_urlbuf{ hostname };
let hostname_sz = tr_urlbuf::new__2((hostname,));
//|     return std::any_of(
//|         std::begin(src),
//|         std::end(src),
//|         [&hostname_sz](auto const& str) { return tr_wildmat(hostname_sz, str.c_str()); });
return src.iter().any(|s| {
    tr_wildmat(hostname_sz.sv(), s)
});
//| }
}
//|
//| bool test_session_id(tr_rpc_server const* server, evhttp_request* const req)
//| {
fn test_session_id(server: &Inner, req: EvRequest) -> bool {
//|     auto const* const input_headers = evhttp_request_get_input_headers(req);
//|     char const* const session_id = evhttp_find_header(input_headers, TR_RPC_SESSION_ID_HEADER);
let session_id = req.input_header(c"X-Transmission-Session-Id");
//|     return session_id != nullptr && server->session->sessionId() == session_id;
return session_id.is_some_and(|id| id == server.session_id());
//| }
}
//|
//| bool is_authorized(tr_rpc_server const* server, char const* auth_header)
//| {
fn is_authorized(server: &Inner, auth_header: Option<&[u8]>) -> bool {
//|     if (!server->is_password_enabled())
//|     {
//|         return true;
//|     }
if !server.cfg().settings_.authentication_required {
    return true;
}
//|
//|     // https://datatracker.ietf.org/doc/html/rfc7617
//|     // `Basic ${base64(username)}:${base64(password)}`
//|
//|     auto constexpr Prefix = "Basic "sv;
const Prefix: &[u8] = b"Basic ";
//|     auto auth = std::string_view{ auth_header != nullptr ? auth_header : "" };
let mut auth: &[u8] = auth_header.unwrap_or(&[]); // [deviation: rpc_server.150]
//|     if (!tr_strv_starts_with(auth, Prefix))
//|     {
//|         return false;
//|     }
if !tr_strv_starts_with__2(auth, Prefix) {
    return false;
}
//|
//|     auth.remove_prefix(std::size(Prefix));
auth = &auth[Prefix.len()..];
//|     auto const decoded_str = tr_base64_decode(auth);
let decoded_str = tr_base64_decode(auth);
//|     auto decoded = std::string_view{ decoded_str };
let mut decoded: &[u8] = &decoded_str;
//|     auto const username = tr_strv_sep(&decoded, ':');
let username = tr_strv_sep__3(&mut decoded, b':');
//|     auto const password = decoded;
let password = decoded;
//|     return server->username() == username && tr_ssha1_matches(server->settings().salted_password, password);
let cfg = server.cfg();
return cfg.settings_.username.as_slice() == username && tr_ssha1_matches(&cfg.settings_.salted_password, password);
//| }
}
//|
//| void handle_request(struct evhttp_request* req, void* arg)
//| {
extern "C" fn handle_request(req_raw: *mut evhttp_request, arg: *mut c_void) {
//|     auto constexpr HttpErrorUnauthorized = 401;
//|     auto constexpr HttpErrorForbidden = 403;
const HttpErrorUnauthorized: HttpStatus = HttpStatus::Unauthorized;
//|
const HttpErrorForbidden: HttpStatus = HttpStatus::Forbidden;
//|     if (req == nullptr)
//|     {
//|         return;
//|     }
let Some(req) = EvRequest::new(req_raw) else {
    return;
};
//|
//|     auto* const con = evhttp_request_get_connection(req);
let peer = req.peer();
//|     if (con == nullptr)
//|     {
//|         return;
//|     }
let Some((remote_host, _remote_port)) = peer else {
    return;
};
//|
//|     auto* server = static_cast<tr_rpc_server*>(arg);
// [deviation: rpc_server.158] arg is the Box<GencbArg> that start_server leaked (Box::into_raw) into the evhttp callback (RW-23); it is borrowed, not consumed
// SAFETY: arg is the pointer Box::into_raw gave start_server (a GencbArg); it is only borrowed here, and stop_server reclaims it after the evhttp is freed
let gencb: &GencbArg = unsafe { &*(arg as *const GencbArg) };
debug_assert_session_thread(gencb.session);
let Some(server_rc) = gencb.weak.upgrade() else {
    send_simple_response(req, HttpStatus::ServiceUnavailable, b"");
    return;
};
let server: &Inner = &server_rc;
//|
//| #if LIBEVENT_VERSION_NUMBER >= 0x02020001
// [no-equivalent: #if LIBEVENT_VERSION_NUMBER >= 0x02020001 is taken; libevent here is newer]
//|     char const* remote_host = nullptr;
//| #else
// [no-equivalent: #else branch (char* remote_host) is inactive and dropped]
//|     char* remote_host = nullptr;
//| #endif
// [no-equivalent: #endif]
//|     auto remote_port = ev_uint16_t{};
//|     evhttp_connection_get_peer(con, &remote_host, &remote_port);
//|
//|     auto* const output_headers = evhttp_request_get_output_headers(req);
//|     evhttp_add_header(output_headers, "Server", MY_REALM);
req.add_header(c"Server", b"Transmission");
//|     add_clickjacking_prevention_headers(output_headers);
add_clickjacking_prevention_headers(req);
//|
//|     if (server->is_anti_brute_force_enabled() && server->login_attempts_ >= server->settings().anti_brute_force_limit)
//|     {
let (abf_enabled, abf_limit) = {
    let cfg = server.cfg();
    (cfg.settings_.is_anti_brute_force_enabled, cfg.settings_.anti_brute_force_limit)
};
if abf_enabled && server.login_attempts_.load(Ordering::Relaxed) >= abf_limit {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Rejected request from {host} (brute force protection active)")),
//|                 fmt::arg("host", remote_host)));
log_rejected!(__!(b"Rejected request from {host} (brute force protection active)"), &remote_host); // [deviation: rpc_server.151]
//|         send_simple_response(req, HttpErrorForbidden);
send_simple_response(req, HttpErrorForbidden, b"");
//|         return;
return;
//|     }
}
//|
//|     if (!is_address_allowed(server, remote_host))
//|     {
if !is_address_allowed(server, &remote_host) {
//|         tr_logAddWarn(
//|             fmt::format(fmt::runtime(_("Rejected request from {host} (IP not whitelisted)")), fmt::arg("host", remote_host)));
log_rejected!(__!(b"Rejected request from {host} (IP not whitelisted)"), &remote_host); // [deviation: rpc_server.151]
//|         send_simple_response(req, HttpErrorForbidden);
send_simple_response(req, HttpErrorForbidden, b"");
//|         return;
return;
//|     }
}
//|
//|     auto const* const input_headers = evhttp_request_get_input_headers(req);
//|     if (auto const cmd = evhttp_request_get_command(req); cmd == EVHTTP_REQ_OPTIONS)
let cmd = req.command();
//|     {
if cmd == evhttp_cmd_type_EVHTTP_REQ_OPTIONS {
//|         send_simple_response(req, HTTP_OK);
send_simple_response(req, HttpStatus::Ok, b"");
//|         return;
return;
//|     }
}
//|
//|     if (!is_authorized(server, evhttp_find_header(input_headers, "Authorization")))
//|     {
if !is_authorized(server, req.input_header(c"Authorization").as_deref()) {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Rejected request from {host} (failed authentication)")),
//|                 fmt::arg("host", remote_host)));
log_rejected!(__!(b"Rejected request from {host} (failed authentication)"), &remote_host); // [deviation: rpc_server.151]
//|         evhttp_add_header(output_headers, "WWW-Authenticate", "Basic realm=\"" MY_REALM "\"");
req.add_header(c"WWW-Authenticate", b"Basic realm=\"Transmission\"");
//|         if (server->is_anti_brute_force_enabled())
//|         {
if server.cfg().settings_.is_anti_brute_force_enabled {
//|             ++server->login_attempts_;
server.login_attempts_.fetch_add(1, Ordering::Relaxed);
//|         }
}
//|
//|         send_simple_response(req, HttpErrorUnauthorized);
send_simple_response(req, HttpErrorUnauthorized, b"");
//|         return;
return;
//|     }
}
//|
//|     server->login_attempts_ = 0;
server.login_attempts_.store(0, Ordering::Relaxed);
//|
//|     auto const* const uri = evhttp_request_get_uri(req);
let uri = req.uri();
//|     auto const uri_sv = std::string_view{ uri };
let uri_sv: &[u8] = &uri; // [deviation: rpc_server.150]
//|     auto const location = tr_strv_starts_with(uri_sv, server->url()) ? uri_sv.substr(std::size(server->url())) : ""sv;
let url = server.cfg().settings_.url.clone();
let location: &[u8] = if tr_strv_starts_with__2(uri_sv, url.as_slice()) { &uri_sv[url.len()..] } else { &[] };
//|
//|     if (std::empty(location) || location == "web"sv)
//|     {
if location.is_empty() || location == &b"web"[..] {
//|         auto const new_location = fmt::format("{:s}web/", server->url());
let mut new_location: Vec<u8> = url.clone();
new_location.extend_from_slice(b"web/"); // [deviation: rpc_server.152]
//|         evhttp_add_header(output_headers, "Location", new_location.c_str());
req.add_header(c"Location", &new_location);
//|         send_simple_response(req, HTTP_MOVEPERM, nullptr);
send_simple_response(req, HttpStatus::MovePerm, b"");
//|     }
//|     else if (tr_strv_starts_with(location, "web/"sv))
//|     {
} else if tr_strv_starts_with__2(location, b"web/") {
//|         handle_web_client(req, server);
handle_web_client(req, server);
//|     }
//|     else if (!isHostnameAllowed(server, req))
//|     {
} else if !isHostnameAllowed(server, req) {
//|         static auto constexpr Body =
//|             "<p>Transmission received your request, but the hostname was unrecognized.</p>"
//|             "<p>To fix this, choose one of the following options:"
//|             "<ul>"
//|             "<li>Enable password authentication, then any hostname is allowed.</li>"
//|             "<li>Add the hostname you want to use to the whitelist in settings.</li>"
//|             "</ul></p>"
//|             "<p>If you're editing settings.json, see the 'rpc_host_whitelist' and 'rpc_host_whitelist_enabled' entries.</p>"
//|             "<p>This requirement has been added to help prevent "
//|             "<a href=\"https://en.wikipedia.org/wiki/DNS_rebinding\">DNS Rebinding</a> "
//|             "attacks.</p>";
const Body: &std::ffi::CStr = c"<p>Transmission received your request, but the hostname was unrecognized.</p><p>To fix this, choose one of the following options:<ul><li>Enable password authentication, then any hostname is allowed.</li><li>Add the hostname you want to use to the whitelist in settings.</li></ul></p><p>If you're editing settings.json, see the 'rpc_host_whitelist' and 'rpc_host_whitelist_enabled' entries.</p><p>This requirement has been added to help prevent <a href=\"https://en.wikipedia.org/wiki/DNS_rebinding\">DNS Rebinding</a> attacks.</p>"; // [deviation: rpc_server.152]
//|         tr_logAddWarn(
//|             fmt::format(fmt::runtime(_("Rejected request from {host} (Host not whitelisted)")), fmt::arg("host", remote_host)));
log_rejected!(__!(b"Rejected request from {host} (Host not whitelisted)"), &remote_host); // [deviation: rpc_server.151]
//|         send_simple_response(req, 421, Body);
send_simple_response(req, HttpStatus::MisdirectedRequest, Body.to_bytes());
//|     }
//| #ifdef REQUIRE_SESSION_ID
// [no-equivalent: #ifdef REQUIRE_SESSION_ID (defined at upstream line 60): branch kept]
//|     else if (!test_session_id(server, req))
//|     {
} else if !test_session_id(server, req) {
//|         auto const session_id = std::string{ server->session->sessionId() };
let session_id: Vec<u8> = server.session_id();
//|         auto const body = fmt::format(
//|             "<p>Your request had an invalid session_id header.</p>"
//|             "<p>To fix this, follow these steps:"
//|             "<ol><li> When reading a response, get its " TR_RPC_SESSION_ID_HEADER
//|             " header and remember it"
//|             "<li> Add the updated header to your outgoing requests"
//|             "<li> When you get this 409 error message, resend your request with the updated header"
//|             "</ol></p>"
//|             "<p>This requirement has been added to help prevent "
//|             "<a href=\"https://en.wikipedia.org/wiki/Cross-site_request_forgery\">CSRF</a> "
//|             "attacks.</p>"
//|             "<p><code>{:s}: {:s}</code></p>",
//|             TR_RPC_SESSION_ID_HEADER,
//|             session_id);
let body: Vec<u8> = shim::fmt_runtime(__!(b"<p>Your request had an invalid session_id header.</p><p>To fix this, follow these steps:<ol><li> When reading a response, get its X-Transmission-Session-Id header and remember it<li> Add the updated header to your outgoing requests<li> When you get this 409 error message, resend your request with the updated header</ol></p><p>This requirement has been added to help prevent <a href=\"https://en.wikipedia.org/wiki/Cross-site_request_forgery\">CSRF</a> attacks.</p><p><code>{header}: {session_id}</code></p>"), &[("header", &shim::B(b"X-Transmission-Session-Id")), ("session_id", &shim::B(&session_id[..]))]); // [deviation: rpc_server.151]
//|         evhttp_add_header(output_headers, TR_RPC_SESSION_ID_HEADER, session_id.c_str());
req.add_header(c"X-Transmission-Session-Id", &session_id);
//|         evhttp_add_header(output_headers, TR_RPC_RPC_VERSION_HEADER, std::data(TrRpcVersionSemver));
req.add_header(c"X-Transmission-Rpc-Version", TrRpcVersionSemver.as_bytes());
//|         send_simple_response(req, 409, body.c_str());
send_simple_response(req, HttpStatus::Conflict, &body);
//|     }
//| #endif
// [no-equivalent: #endif]
//|     else if (tr_strv_starts_with(location, "rpc"sv))
//|     {
} else if tr_strv_starts_with__2(location, b"rpc") {
//|         handle_rpc(req, server);
handle_rpc(req, server);
//|     }
//|     else
//|     {
} else {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Unknown URI from {host}: '{uri}'")),
//|                 fmt::arg("host", remote_host),
//|                 fmt::arg("uri", uri_sv)));
tr_logAddWarn!(shim::fmt_runtime(__!(b"Unknown URI from {host}: '{uri}'"), &[("host", &shim::B(&remote_host)), ("uri", &shim::B(uri_sv))])); // [deviation: rpc_server.151]
//|         send_simple_response(req, HTTP_NOTFOUND, uri);
send_simple_response(req, HttpStatus::NotFound, uri_sv);
//|     }
}
//| }
}
//|
//| auto constexpr ServerStartRetryCount = 10;
const ServerStartRetryCount: i32 = 10;
//| auto constexpr ServerStartRetryDelayIncrement = 5s;
const ServerStartRetryDelayIncrement: milliseconds = milliseconds(5000); // [deviation: rpc_server.157]
//| auto constexpr ServerStartRetryMaxDelay = 60s;
const ServerStartRetryMaxDelay: milliseconds = milliseconds(60000); // [deviation: rpc_server.157]
//|
// [deviation: rpc_server.262] BUG-21 (A05-B13): the `{:#o}` text of a socket mode (mode 0 is "0", not "00")
fn rpc_socket_mode_text(mode: tr_mode_t) -> String {
    if mode == 0 {
        "0".to_string()
    } else {
        format!("0{:o}", mode)
    }
}
//| bool bindUnixSocket(
//|     [[maybe_unused]] struct event_base* base,
//|     [[maybe_unused]] struct evhttp* httpd,
//|     [[maybe_unused]] char const* path,
//|     [[maybe_unused]] tr_mode_t socket_mode)
//| {
pub fn bindUnixSocket(base: *mut event_base, httpd: *mut evhttp, path: *const c_char, socket_mode: tr_mode_t) -> bool {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     tr_logAddError(
//|         fmt::format(
//|             _("Unix sockets are unsupported on Windows. Please change '{key}' in your settings."),
//|             fmt::arg("key", tr_quark_get_string_view(TR_KEY_rpc_bind_address))));
//|     return false;
//| #else
// [no-equivalent: preprocessor directive]
//|     auto addr = sockaddr_un{};
// SAFETY: sockaddr_un is a plain C struct of integers and byte arrays; the all-zero bit pattern is a valid value
let mut addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
//|     addr.sun_family = AF_UNIX;
addr.sun_family = libc::AF_UNIX as libc::sa_family_t;
//|     *fmt::format_to_n(addr.sun_path, sizeof(addr.sun_path) - 1, "{:s}", path + std::size(TrUnixSocketPrefix)).out = '\0';
// SAFETY: path is the NUL-terminated socket path passed in by the caller, alive for this call; the slice is only read
let path_bytes: &[u8] = unsafe { CStr::from_ptr(path) }.to_bytes(); // [deviation: rpc_server.150]
let suffix = &path_bytes[TrUnixSocketPrefix.len()..];
// [deviation: rpc_server.264] BUG-21 (A05-B12): an over-long path is rejected like any bind failure instead of being silently truncated (unlink/bind/chmod would act on a different file)
if suffix.len() >= addr.sun_path.len() {
    tr_logAddWarn!(bformat!("RPC unix socket path is too long ({} bytes; the limit is {})", suffix.len(), addr.sun_path.len().wrapping_sub(1)));
    return false;
}
let n = std::cmp::min(suffix.len(), addr.sun_path.len().wrapping_sub(1));
for (dst, src) in addr.sun_path.iter_mut().zip(suffix[..n].iter()) {
    *dst = *src as c_char;
}
addr.sun_path[n] = 0; // [deviation: rpc_server.156]
//|
//|     unlink(addr.sun_path);
// SAFETY: addr.sun_path was NUL-terminated by the copy above (index n is below its length), so unlink reads a valid C string
unsafe { libc::unlink(addr.sun_path.as_ptr()) };
//|
//|     struct evconnlistener* lev = evconnlistener_new_bind(
//|         base,
//|         nullptr,
//|         nullptr,
//|         LEV_OPT_CLOSE_ON_FREE,
//|         -1,
//|         reinterpret_cast<sockaddr const*>(&addr),
//|         sizeof(addr));
// SAFETY: base and httpd are the live libevent objects passed by the caller; addr is a live sockaddr_un and the length passed is its size; the callback and its argument are null
let lev: *mut evconnlistener = unsafe { evconnlistener_new_bind(base, None, std::ptr::null_mut(), LEV_OPT_CLOSE_ON_FREE as _, -1, &addr as *const libc::sockaddr_un as *const tr_libevent_sys::sockaddr, std::mem::size_of::<libc::sockaddr_un>() as _) };
//|
//|     if (lev == nullptr)
//|     {
if lev.is_null() {
//|         return false;
return false;
//|     }
}
//|
//|     if (chmod(addr.sun_path, socket_mode) != 0)
//|     {
// SAFETY: addr.sun_path is NUL-terminated (see above), so chmod reads a valid C string
if unsafe { libc::chmod(addr.sun_path.as_ptr(), socket_mode as libc::mode_t) } != 0 {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't set RPC socket mode to {mode:#o}, defaulting to 0755")),
//|                 fmt::arg("mode", socket_mode)));
let mode_text = rpc_socket_mode_text(socket_mode); // [deviation: rpc_server.155]
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't set RPC socket mode to {mode}, defaulting to 0755"), &[("mode", &shim::B(mode_text.as_bytes()))])); // [deviation: rpc_server.151]
//|     }
}
//|
//|     return evhttp_bind_listener(httpd, lev) != nullptr;
// SAFETY: httpd is the live evhttp passed by the caller; lev was null-checked above and is the listener just created by evconnlistener_new_bind
return !unsafe { evhttp_bind_listener(httpd, lev) }.is_null();
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| void start_server(tr_rpc_server* server);
// [no-equivalent: forward declaration; start_server is defined in rpc-server.cc.03]
//|
//| auto rpc_server_start_retry(tr_rpc_server* server)
//| {
impl Inner {
fn start_retry(&self) -> milliseconds {
//|     if (!server->start_retry_timer)
//|     {
if self.ev.borrow().start_retry_timer.is_none() {
//|         server->start_retry_timer = server->session->timerMaker().create([server]() { start_server(server); });
let weak = self.weak();
let session = self.session;
// SAFETY: the session is live (it owns the server); the closure holds only a Weak, so it never reaches a stopped or dropped server
let timer = unsafe { (*self.session).timerMaker().create__2(Box::new(move || { debug_assert_session_thread(session); if let Some(server) = weak.upgrade() { server.start_server(); } })) };
self.ev.borrow_mut().start_retry_timer = timer;
//|     }
}
//|
//|     ++server->start_retry_counter;
self.start_retry_counter.set(self.start_retry_counter.get() + 1);
//|     auto const interval = std::min(ServerStartRetryDelayIncrement * server->start_retry_counter, ServerStartRetryMaxDelay);
let increment_ms: i64 = ServerStartRetryDelayIncrement.count() * i64::from(self.start_retry_counter.get());
let interval: milliseconds = milliseconds(std::cmp::min(increment_ms, ServerStartRetryMaxDelay.count())); // [deviation: rpc_server.157]
//|     server->start_retry_timer->start_single_shot(std::chrono::duration_cast<std::chrono::milliseconds>(interval));
self.with_retry_timer(|t| t.start_single_shot(duration_cast::<milliseconds>(interval)));
//|     return interval;
return interval;
//| }
}
}
//|
//| void rpc_server_start_retry_cancel(tr_rpc_server* server)
//| {
impl Inner {
fn start_retry_cancel(&self) {
//|     server->start_retry_timer.reset();
// [deviation: rpc_server.260] BUG-16a (A05-B7): the retry timer is stopped, not dropped: this runs inside that timer's own callback (start_server succeeded), and dropping the running timer would free the executing closure; the timer is dropped with the server
self.with_retry_timer(|t| t.stop());
//|     server->start_retry_counter = 0;
self.start_retry_counter.set(0);
//| }
}
}
//|
use crate::*;
use crate::shim::HasCStr;
//| int tr_evhttp_bind_socket(struct evhttp* httpd, char const* address, ev_uint16_t port)
//| {
fn tr_evhttp_bind_socket(httpd: *mut tr_libevent_sys::evhttp, address: *const c_char, port: u16) -> i32 {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     struct addrinfo* result = nullptr;
//|     struct addrinfo hints = {};
//|     ZeroMemory(&hints, sizeof(hints));
//|     hints.ai_family = AF_UNSPEC;
//|     hints.ai_socktype = SOCK_STREAM;
//|     hints.ai_protocol = IPPROTO_TCP;
//|     hints.ai_flags = AI_PASSIVE;
//|
//|     if (getaddrinfo(address, std::to_string(port).c_str(), &hints, &result) != 0)
//|     {
//|         return evhttp_bind_socket(httpd, address, port);
//|     }
//|
//|     auto const fd = socket(result->ai_family, result->ai_socktype, result->ai_protocol);
//|     if (!is_valid_socket(fd))
//|     {
//|         freeaddrinfo(result);
//|         return evhttp_bind_socket(httpd, address, port);
//|     }
//|     evutil_make_socket_nonblocking(fd);
//|     evutil_make_listen_socket_reuseable(fd);
//|
//|     // Making dual stack
//|     if (result->ai_family == AF_INET6)
//|     {
//|         int off = 0;
//|         setsockopt(fd, IPPROTO_IPV6, IPV6_V6ONLY, reinterpret_cast<char*>(&off), sizeof(off));
//|     }
//|     // Set keep alive
//|     int on = 1;
//|     setsockopt(fd, SOL_SOCKET, SO_KEEPALIVE, reinterpret_cast<char*>(&on), sizeof(on));
//|     if (bind(fd, result->ai_addr, result->ai_addrlen) != 0 || listen(fd, 128) == -1)
//|     {
//|         closesocket(fd);
//|         freeaddrinfo(result);
//|         return evhttp_bind_socket(httpd, address, port);
//|     }
//|     if (evhttp_accept_socket(httpd, fd) == 0)
//|     {
//|         freeaddrinfo(result);
//|         return 0;
//|     }
//|     // Fallback
//|     closesocket(fd);
//|     freeaddrinfo(result);
//| #endif
//|     return evhttp_bind_socket(httpd, address, port);
    // SAFETY: httpd is the live evhttp passed by the caller; address is the NUL-terminated string passed by the caller
    return unsafe { tr_libevent_sys::evhttp_bind_socket(httpd, address, port) };
//| }
}
//|
//| void start_server(tr_rpc_server* server)
//| {
impl Inner {
fn start_server(&self) {
//|     if (server->httpd)
//|     {
//|         return;
//|     }
    if !self.ev.borrow().httpd.get().is_null() {
        return;
    }
//|
    // [deviation: rpc_server.265] BUG-21 (A05-B6): a fresh reply generation per start; replies to requests of an earlier start stay dead
    self.invalidate_replies();
//|     auto* const base = server->session->event_base();
    // SAFETY: server and its session are live; event_base() returns the session's own event_base, which outlives the server
    let base = unsafe { (*self.session).event_base() };
//|     auto* const httpd = evhttp_new(base);
    // SAFETY: base is the session's live event_base; evhttp_new returns an owned evhttp (upstream does not check it for null either)
    let httpd = unsafe { tr_libevent_sys::evhttp_new(base) };
// [deviation: rpc_server.252] BUG-20 (A05-B9): evhttp_new null: do not start the server
if httpd.is_null() {
    return;
}
//|
//|     evhttp_set_allowed_methods(httpd, EVHTTP_REQ_GET | EVHTTP_REQ_POST | EVHTTP_REQ_OPTIONS);
    // SAFETY: httpd is the evhttp returned by evhttp_new just above; the flags are plain enum values
    unsafe { tr_libevent_sys::evhttp_set_allowed_methods(httpd, (tr_libevent_sys::evhttp_cmd_type_EVHTTP_REQ_GET | tr_libevent_sys::evhttp_cmd_type_EVHTTP_REQ_POST | tr_libevent_sys::evhttp_cmd_type_EVHTTP_REQ_OPTIONS) as u16) };
//|
//|     auto const address = server->get_bind_address();
    let address = self.cfg().bind_address();
//|     auto const port = server->port();
    let port = self.cfg().settings_.port;
//|
//|     bool const success = server->bind_address_->is_unix_addr() ?
//|         bindUnixSocket(base, httpd, address.c_str(), server->settings().socket_mode) :
//|         (tr_evhttp_bind_socket(httpd, address.c_str(), port.host()) != -1);
    let address_c = address.c_str();
    let (is_unix, socket_mode) = {
        let cfg = self.cfg();
        (cfg.bind_address_.is_unix_addr(), cfg.settings_.socket_mode)
    };
    let success = if is_unix {
        // SAFETY: base and httpd are live as above; address_c is a NUL-terminated Vec that outlives the call; server is live and only socket_mode is read
        unsafe { bindUnixSocket(base, httpd, address_c.as_ptr(), socket_mode) }
    } else {
        // SAFETY: httpd is live as above; address_c is a NUL-terminated Vec that outlives the call
        unsafe { tr_evhttp_bind_socket(httpd, address_c.as_ptr(), port.host()) != -1 }
    };
//|
//|     auto const addr_port_str = server->bind_address_->to_string(port);
    let addr_port_str = self.cfg().bind_address_.to_string(port);
//|
//|     if (!success)
//|     {
    if !success {
//|         evhttp_free(httpd);
        // SAFETY: httpd was created above and no owner holds it yet (the bind failed), so it is freed exactly once here
        unsafe { tr_libevent_sys::evhttp_free(httpd) };
//|
//|         if (server->start_retry_counter < ServerStartRetryCount)
//|         {
        if self.start_retry_counter.get() < ServerStartRetryCount {
//|             auto const retry_delay = rpc_server_start_retry(server);
            let retry_delay = self.start_retry();
//|             auto const seconds = std::chrono::duration_cast<std::chrono::seconds>(retry_delay).count();
            // [deviation: rpc_server.209] duration_cast<seconds>(retry_delay).count() becomes Duration::as_secs()
            let seconds_count = retry_delay.to_std().as_secs();
//|             tr_logAddDebug(fmt::format("Couldn't bind to {}, retrying in {} seconds", addr_port_str, seconds));
            // [deviation: rpc_server.201] fmt::format becomes bformat! with positional args
            tr_logAddDebug!(bformat!("Couldn't bind to {}, retrying in {} seconds", shim::B(&addr_port_str), seconds_count));
//|             return;
            return;
//|         }
        }
//|
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(tr_ngettext(
//|                     "Couldn't bind to {address} after {count} attempt, giving up",
//|                     "Couldn't bind to {address} after {count} attempts, giving up",
//|                     ServerStartRetryCount)),
//|                 fmt::arg("address", addr_port_str),
//|                 fmt::arg("count", ServerStartRetryCount)));
        // [deviation: rpc_server.200] tr_ngettext + fmt::format become bformat! with the plural picked by the count (session.352 form); gettext dropped
        let msg = if ServerStartRetryCount == 1 {
            bformat!("Couldn't bind to {} after {} attempt, giving up", shim::B(&addr_port_str), ServerStartRetryCount)
        } else {
            bformat!("Couldn't bind to {} after {} attempts, giving up", shim::B(&addr_port_str), ServerStartRetryCount)
        };
        tr_logAddError!(msg);
//|     }
    } else {
//|     else
//|     {
//|         evhttp_set_gencb(httpd, handle_request, server);
        let gencb_arg = Box::into_raw(Box::new(GencbArg { weak: self.weak(), session: self.session })) as *const GencbArg;
        // SAFETY: httpd is the live evhttp created above; handle_request has the generic-callback signature; gencb_arg is the Box::into_raw pointer, which self.ev keeps until stop_server frees the evhttp and reclaims it
        unsafe { tr_libevent_sys::evhttp_set_gencb(httpd, Some(handle_request), gencb_arg as *mut c_void) };
//|         server->httpd.reset(httpd);
        {
            let mut ev = self.ev.borrow_mut();
            ev.gencb_arg = gencb_arg;
            // SAFETY: httpd is the evhttp created above and is handed over to the state, which frees it exactly once through evhttp_unique_ptr; no other owner exists
            unsafe { ev.httpd.reset(httpd) };
        }
//|
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(_("Listening for RPC and Web requests on '{address}'")),
//|                 fmt::arg("address", addr_port_str)));
        tr_logAddInfo!(shim::fmt_runtime(__!(b"Listening for RPC and Web requests on '{address}'"), &[("address", &shim::B(&addr_port_str))])); // [deviation: rpc_server.151]
//|     }
    }
//|
//|     rpc_server_start_retry_cancel(server);
    self.start_retry_cancel();
//| }
}
}
//|
//| void stop_server(tr_rpc_server* server)
//| {
impl Inner {
fn stop_server(&self) {
//|     auto const lock = server->session->unique_lock();
    // SAFETY: server and its session are live; the returned lock guard holds the session mutex for this function's scope
    let lock = unsafe { tr_session::unique_lock(self.session) };
//|
    // [deviation: rpc_server.265] BUG-21 (A05-B6): pending reply closures must not touch the requests or the server freed below
    self.invalidate_replies();
//|     rpc_server_start_retry_cancel(server);
    self.start_retry_cancel();
//|
//|     auto& httpd = server->httpd;
//|     if (!httpd)
//|     {
//|         return;
//|     }
    // the evhttp leaves the RefCell before it is freed: no borrow is held across evhttp_free
    let (httpd, gencb_arg) = {
        let mut ev = self.ev.borrow_mut();
        (std::mem::take(&mut ev.httpd), std::mem::replace(&mut ev.gencb_arg, std::ptr::null()))
    };
    if httpd.get().is_null() {
        return;
    }
//|
//|     auto const address = server->get_bind_address();
    let address = self.cfg().bind_address();
//|
//|     httpd.reset();
    drop(httpd);
    if !gencb_arg.is_null() {
        // SAFETY: gencb_arg is the Box::into_raw pointer start_server registered with this evhttp, which is freed above, so libevent cannot call the trampoline with it again; it is reclaimed exactly once. This drop of the Weak is on the session thread (stop_server runs there) or after the join (server destroyed with the session)
        drop(unsafe { Box::from_raw(gencb_arg as *mut GencbArg) });
    }
//|
//|     if (server->bind_address_->is_unix_addr())
//|     {
    let is_unix = self.cfg().bind_address_.is_unix_addr();
    if is_unix {
//|         unlink(address.c_str() + std::size(TrUnixSocketPrefix));
        let address_c = address.c_str();
        // SAFETY: address_c is NUL-terminated and outlives the call (D-111(b))
        unsafe { libc::unlink(address_c.as_ptr().add(TrUnixSocketPrefix.len())) };
//|     }
    }
//|
//|     tr_logAddInfo(
//|         fmt::format(
//|             fmt::runtime(_("Stopped listening for RPC and Web requests on '{address}'")),
//|             fmt::arg("address", server->bind_address_->to_string(server->port()))));
    let addr_port_str = {
        let cfg = self.cfg();
        cfg.bind_address_.to_string(cfg.settings_.port)
    };
    tr_logAddInfo!(shim::fmt_runtime(__!(b"Stopped listening for RPC and Web requests on '{address}'"), &[("address", &shim::B(&addr_port_str))])); // [deviation: rpc_server.151]
//| }
}
}
//|
//| void restart_server(tr_rpc_server* const server)
//| {
impl Inner {
fn restart_server(&self) {
//|     if (server->is_enabled())
//|     {
    if self.cfg().settings_.is_enabled {
//|         stop_server(server);
        self.stop_server();
//|         start_server(server);
        self.start_server();
//|     }
    }
//| }
}
}
//|
//| auto parse_whitelist(std::string_view whitelist)
//| {
fn parse_whitelist(whitelist: &[u8]) -> Vec<Vec<u8>> {
    let mut whitelist = whitelist;
//|     auto list = std::vector<std::string>{};
    let mut list: Vec<Vec<u8>> = Vec::new();
//|
//|     auto item = std::string_view{};
    let mut item: &[u8] = &[];
//|     while (tr_strv_sep(&whitelist, &item, ",;"sv))
//|     {
    while tr_strv_sep__2(&mut whitelist, &mut item, b",;") {
//|         item = tr_strv_strip(item);
        item = tr_strv_strip(item);
//|         if (!std::empty(item))
//|         {
        if !item.is_empty() {
//|             list.emplace_back(item);
            list.push(item.to_vec());
//|             tr_logAddInfo(fmt::format(fmt::runtime(_("Added '{entry}' to host whitelist")), fmt::arg("entry", item)));
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Added '{entry}' to host whitelist"), &[("entry", &shim::B(item))])); // [deviation: rpc_server.151]
//|         }
        }
//|     }
    }
//|
//|     return list;
    return list;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace]
//|
//| void tr_rpc_server::set_enabled(bool is_enabled)
//| {
impl tr_rpc_server {
    pub fn set_enabled(&mut self, is_enabled: bool) {
//|     settings_.is_enabled = is_enabled;
        self.inner.cfg().settings_.is_enabled = is_enabled;
//|
//|     session->run_in_session_thread(
//|         [this]()
//|         {
//|             if (!settings_.is_enabled)
//|             {
//|                 stop_server(this);
//|             }
//|             else
//|             {
//|                 start_server(this);
//|             }
//|         });
        self.inner.run_in_session(|server| {
            let enabled = server.cfg().settings_.is_enabled;
            if !enabled {
                server.stop_server();
            } else {
                server.start_server();
            }
        });
    }
}
//| }
//|
//| void tr_rpc_server::set_port(tr_port port) noexcept
//| {
impl tr_rpc_server {
    pub fn set_port(&mut self, port: tr_port) {
//|     if (settings_.port == port)
//|     {
//|         return;
//|     }
        if self.inner.cfg().settings_.port == port {
            return;
        }
//|
//|     settings_.port = port;
        self.inner.cfg().settings_.port = port;
//|
//|     if (is_enabled())
//|     {
        if self.is_enabled() {
//|         session->run_in_session_thread(&restart_server, this);
            self.inner.run_in_session(Inner::restart_server);
//|     }
        }
//| }
    }
}
//|
//| void tr_rpc_server::set_url(std::string_view url)
//| {
impl tr_rpc_server {
    pub fn set_url(&mut self, url: &[u8]) {
//|     settings_.url = url;
        self.inner.cfg().settings_.url = url.to_vec();
//|     tr_logAddDebug(fmt::format("setting our URL to '{:s}'", url));
        // [deviation: rpc_server.202] fmt::format becomes bformat! with positional args
        tr_logAddDebug!(bformat!("setting our URL to '{}'", shim::B(url)));
//| }
    }
}
//|
//| void tr_rpc_server::set_whitelist(std::string_view whitelist)
//| {
impl tr_rpc_server {
    pub fn set_whitelist(&mut self, whitelist: &[u8]) {
//|     settings_.whitelist_str = whitelist;
        let mut guard = self.inner.cfg();
        let cfg = &mut *guard;
        cfg.settings_.whitelist_str = whitelist.to_vec();
        cfg.whitelist_c_ = nul_terminated_copy(&cfg.settings_.whitelist_str); // [deviation: rpc_server.251]
//|     whitelist_ = parse_whitelist(whitelist);
        cfg.whitelist_ = parse_whitelist(whitelist);
//| }
    }
}
//|
//| // --- PASSWORD
//|
//| void tr_rpc_server::set_username(std::string_view username)
//| {
impl tr_rpc_server {
    pub fn set_username(&mut self, username: &[u8]) {
//|     settings_.username = username;
        let mut guard = self.inner.cfg();
        let cfg = &mut *guard;
        cfg.settings_.username = username.to_vec();
        cfg.username_c_ = nul_terminated_copy(&cfg.settings_.username); // [deviation: rpc_server.251]
//|     tr_logAddDebug(fmt::format("setting our username to '{:s}'", username));
        // [deviation: rpc_server.203] fmt::format becomes bformat! with positional args
        tr_logAddDebug!(bformat!("setting our username to '{}'", shim::B(username)));
//| }
    }
}
//|
//| void tr_rpc_server::set_password(std::string_view password) noexcept
//| {
impl tr_rpc_server {
    pub fn set_password(&mut self, password: &[u8]) {
//|     auto const is_salted = tr_ssha1_test(password);
        let is_salted = tr_ssha1_test(password);
//|     settings_.salted_password = is_salted ? password : tr_ssha1(password);
        let mut guard = self.inner.cfg();
        let cfg = &mut *guard;
        cfg.settings_.salted_password = if is_salted { password.to_vec() } else { tr_ssha1(password) };
        cfg.salted_password_c_ = nul_terminated_copy(&cfg.settings_.salted_password); // [deviation: rpc_server.251]
//|     tr_logAddDebug(fmt::format("setting our salted password to '{:s}'", settings_.salted_password));
        // [deviation: rpc_server.204] fmt::format becomes bformat! with positional args
        // [deviation: rpc_server.263] BUG-21 (A05-B11): the salted password hash is no longer written to the log
        tr_logAddDebug!(bformat!("setting our salted password"));
//| }
    }
}
//|
//| void tr_rpc_server::set_password_enabled(bool enabled)
//| {
impl tr_rpc_server {
    pub fn set_password_enabled(&mut self, enabled: bool) {
//|     settings_.authentication_required = enabled;
        self.inner.cfg().settings_.authentication_required = enabled;
//|     tr_logAddDebug(fmt::format("setting password-enabled to '{}'", enabled));
        // [deviation: rpc_server.205] fmt::format becomes bformat! with positional args
        tr_logAddDebug!(bformat!("setting password-enabled to '{}'", enabled));
//| }
    }
}
//|
//| std::string tr_rpc_server::get_bind_address() const
//| {
impl tr_rpc_server {
    pub fn get_bind_address(&self) -> Vec<u8> {
//|     return bind_address_->to_string();
        return self.inner.cfg().bind_address();
//| }
    }
}
//|
//| void tr_rpc_server::set_anti_brute_force_enabled(bool enabled) noexcept
//| {
impl tr_rpc_server {
    pub fn set_anti_brute_force_enabled(&mut self, enabled: bool) {
//|     settings_.is_anti_brute_force_enabled = enabled;
        self.inner.cfg().settings_.is_anti_brute_force_enabled = enabled;
//|
//|     if (!enabled)
//|     {
        if !enabled {
//|         login_attempts_ = 0;
            self.inner.login_attempts_.store(0, Ordering::Relaxed);
//|     }
        }
//| }
    }
}
//|
//| // --- LIFECYCLE
//|
//| tr_rpc_server::tr_rpc_server(tr_session* session_in, Settings&& settings)
//|     : compressor{ libdeflate_alloc_compressor(DeflateLevel), libdeflate_free_compressor }
//|     , web_client_dir_{ tr_getWebClientDir(session_in) }
//|     , bind_address_{ std::make_unique<class tr_rpc_address>() }
//|     , session{ session_in }
//| {
impl tr_rpc_server {
    // [gap: construction] `Rc::new_cyclic` builds the server without a raw pointer; load() and start() run after construction on the finished handle
    pub fn new(session_in: *mut tr_session, settings: tr_rpc_server__Settings) -> Box<Self> {
        let mut this = Box::new(Self { inner: Inner::new(session_in, tr_getWebClientDir(session_in)) });
//|     load(std::move(settings));
        if this.load(settings) {
            this.start();
        }
        this
//| }
    }
}
//|
//| void tr_rpc_server::load(Settings&& settings)
//| {
impl tr_rpc_server {
    // [deviation: rpc_server.266] BUG-21 (A05-B8): load returns whether the server should be started; the caller starts it with start() (no `&mut self` of load is live while start_server writes through the raw pointer)
    #[must_use]
    pub fn load(&mut self, settings: tr_rpc_server__Settings) -> bool {
        let mut want_start = false;
//|     settings_ = std::move(settings);
        self.inner.cfg().settings_ = settings;
//|
//|     if (!tr_strv_ends_with(settings_.url, '/'))
//|     {
        let needs_slash = !tr_strv_ends_with__2(&self.inner.cfg().settings_.url, b'/');
        if needs_slash {
//|         settings_.url = fmt::format("{:s}/", settings_.url);
            // [deviation: rpc_server.206] fmt::format("{:s}/") becomes bformat!
            {
                let mut cfg = self.inner.cfg();
                let url = bformat!("{}/", shim::B(&cfg.settings_.url));
                cfg.settings_.url = url;
            }
//|     }
        }
//|
//|     host_whitelist_ = parse_whitelist(settings_.host_whitelist_str);
        {
            let mut cfg = self.inner.cfg();
            let parsed = parse_whitelist(&cfg.settings_.host_whitelist_str);
            cfg.host_whitelist_ = parsed;
        }
//|     set_password_enabled(settings_.authentication_required);
        let authentication_required = self.inner.cfg().settings_.authentication_required;
        self.set_password_enabled(authentication_required);
//|     set_whitelist(settings_.whitelist_str);
        // [deviation: rpc_server.207] the stored value is cloned before each setter call (the setter takes &mut self; the C++ view is copied)
        let whitelist_str = self.inner.cfg().settings_.whitelist_str.clone();
        self.set_whitelist(&whitelist_str);
//|     set_username(settings_.username);
        let username = self.inner.cfg().settings_.username.clone();
        self.set_username(&username);
//|     set_password(settings_.salted_password);
        let salted_password = self.inner.cfg().settings_.salted_password.clone();
        self.set_password(&salted_password);
//|
//|     if (!bind_address_->from_string(settings_.bind_address_str))
//|     {
        let bind_ok = {
            let mut guard = self.inner.cfg();
            let cfg = &mut *guard;
            cfg.bind_address_.from_string(&cfg.settings_.bind_address_str)
        };
        if !bind_ok {
//|         // NOTE: bind_address_ is default initialized to INADDR_ANY
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_(
//|                     "The '{key}' setting is '{value}' but must be an IPv4 or IPv6 address or a Unix socket path. Using default value '0.0.0.0'")),
//|                 fmt::arg("key", tr_quark_get_string_view(TR_KEY_rpc_bind_address)),
//|                 fmt::arg("value", settings_.bind_address_str)));
            tr_logAddWarn!(shim::fmt_runtime(__!(b"The '{key}' setting is '{value}' but must be an IPv4 or IPv6 address or a Unix socket path. Using default value '0.0.0.0'"), &[("key", &shim::B(tr_quark_get_string_view(TR_KEY_rpc_bind_address))), ("value", &shim::B(&self.inner.cfg().settings_.bind_address_str))])); // [deviation: rpc_server.151]
//|     }
        }
//|
//|     if (bind_address_->is_unix_addr())
//|     {
        let is_unix = self.inner.cfg().bind_address_.is_unix_addr();
        if is_unix {
//|         set_whitelist_enabled(false);
            self.set_whitelist_enabled(false);
//|         settings_.is_host_whitelist_enabled = false;
            self.inner.cfg().settings_.is_host_whitelist_enabled = false;
//|     }
        }
//|     if (this->is_enabled())
//|     {
        if self.is_enabled() {
//|         auto const rpc_uri = bind_address_->to_string(port()) + settings_.url;
            let mut rpc_uri = {
                let cfg = self.inner.cfg();
                cfg.bind_address_.to_string(cfg.settings_.port)
            };
            rpc_uri.extend_from_slice(&self.inner.cfg().settings_.url);
//|         tr_logAddInfo(fmt::format(fmt::runtime(_("Serving RPC and Web requests on {address}")), fmt::arg("address", rpc_uri)));
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Serving RPC and Web requests on {address}"), &[("address", &shim::B(&rpc_uri))])); // [deviation: rpc_server.151]
//|         session->run_in_session_thread(start_server, this);
            want_start = true;
//|
//|         if (this->is_whitelist_enabled())
//|         {
            if self.is_whitelist_enabled() {
//|             tr_logAddInfo(_("Whitelist enabled"));
                tr_logAddInfo!(__!(b"Whitelist enabled").to_vec());
//|         }
            }
//|
//|         if (this->is_password_enabled())
//|         {
            if self.is_password_enabled() {
//|             tr_logAddInfo(_("Password required"));
                tr_logAddInfo!(__!(b"Password required").to_vec());
//|         }
            } else if !self.is_whitelist_enabled() {
//|         else if (!this->is_whitelist_enabled())
//|         {
//|             tr_logAddWarn(
//|                 "The RPC server has no password and its IP whitelist is disabled. "
//|                 "Anyone who can reach it has full control. "
//|                 "Consider enabling 'rpc_whitelist_enabled' or "
//|                 "setting 'rpc_authentication_required' and 'rpc_password'.");
                tr_logAddWarn!(b"The RPC server has no password and its IP whitelist is disabled. Anyone who can reach it has full control. Consider enabling 'rpc_whitelist_enabled' or setting 'rpc_authentication_required' and 'rpc_password'.".to_vec());
//|         }
            }
//|     }
        }
//|
//|     if (!std::empty(web_client_dir_))
//|     {
        let web_client_dir = self.inner.cfg().web_client_dir_.clone();
        if !web_client_dir.is_empty() {
//|         tr_logAddInfo(
//|             fmt::format(fmt::runtime(_("Serving RPC and Web requests from '{path}'")), fmt::arg("path", web_client_dir_)));
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Serving RPC and Web requests from '{path}'"), &[("path", &shim::B(&web_client_dir))])); // [deviation: rpc_server.151]
//|     }
        }
        want_start
//| }
    }
}
impl tr_rpc_server {
    // [deviation: rpc_server.266] BUG-21 (A05-B8): the `session->run_in_session_thread(start_server, this)` of load, run by the caller after load returned true
    pub fn start(&mut self) {
        self.inner.run_in_session(Inner::start_server);
    }
}
//|
//| tr_rpc_server::~tr_rpc_server()
//| {
impl Drop for tr_rpc_server {
    fn drop(&mut self) {
//|     stop_server(this);
        // a server without a session (unit tests only) has nothing to stop
        if !self.inner.session.is_null() {
            self.inner.stop_server();
        }
//| }
    }
}

// RW-31d Q7 seam (D-19048): the in-file white-box tests below reach the HTTP layer only through these helpers, so their bodies stay
// unmodified when phase 2 replaces evhttp; phase 2 swaps the helper bodies (design note C90-D sec. 5.1 lists the replacements).
#[cfg(test)]
mod http_test_seam {
    use super::*;

    /// Binds a unix socket for `path` (with the `unix:` prefix) on a fresh listener, frees it, and returns whether the bind succeeded.
    pub(super) fn bind_unix_socket(path: &std::ffi::CStr, socket_mode: tr_mode_t) -> bool {
        // SAFETY: a fresh base and evhttp, freed below in the reverse order.
        let (base, httpd) = unsafe {
            let base = event_base_new();
            (base, evhttp_new(base))
        };
        let ok = bindUnixSocket(base, httpd, path.as_ptr(), socket_mode);
        // SAFETY: httpd and base are the objects created above and are freed once.
        unsafe {
            evhttp_free(httpd);
            event_base_free(base);
        }
        ok
    }

    /// The server has no listener.
    pub(super) fn has_no_listener(inner: &Inner) -> bool {
        inner.ev.borrow().httpd.get().is_null()
    }

    /// The server has no request handler registered with a listener.
    pub(super) fn has_no_request_handler(inner: &Inner) -> bool {
        inner.ev.borrow().gencb_arg.is_null()
    }

    /// A request handle for a request that has no live connection behind it (evhttp: a null request).
    pub(super) fn request_without_connection() -> Option<EvRequest> {
        EvRequest::new(std::ptr::null_mut())
    }

    /// Dispatches a request that has no live connection behind it (evhttp: the trampoline with a null request).
    pub(super) fn dispatch_request_without_connection() {
        handle_request(std::ptr::null_mut(), std::ptr::null_mut());
    }

    /// A new, empty reply buffer.
    pub(super) fn new_buf() -> Option<EvBuf> {
        EvBuf::new()
    }

    /// The number of bytes in `buf`.
    pub(super) fn buf_len(buf: &EvBuf) -> usize {
        // SAFETY: the buffer is live until buf drops.
        unsafe { evbuffer_get_length(buf.0.as_ptr()) }
    }
}

#[cfg(test)]
mod bug21_tests {
    use super::http_test_seam as seam;
    use super::*;

    // a server without a session or a listener: enough for the setters and the log
    fn bare_server() -> tr_rpc_server {
        tr_rpc_server { inner: Inner::new(std::ptr::null_mut(), Vec::new()) }
    }

    #[test]
    fn socket_mode_text_matches_alt_form_octal() {
        assert_eq!(rpc_socket_mode_text(0), "0");
        assert_eq!(rpc_socket_mode_text(0o755), "0755");
        assert_eq!(rpc_socket_mode_text(0o7777), "07777");
    }

    #[test]
    fn simple_response_body_escapes_the_text() {
        let body = simple_response_body(404, b"Not Found", b"/transmission/<script>alert(\"x\")&'</script>");
        let body = String::from_utf8(body).unwrap();
        assert!(!body.contains("<script>"), "{body}");
        assert!(body.contains("&lt;script&gt;"), "{body}");
        assert!(body.starts_with("<h1>404: Not Found</h1>"), "{body}");
    }

    #[test]
    fn set_password_does_not_log_the_salted_hash() {
        let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] the log level/queue are process-global
        tr_logSetLevel(TR_LOG_DEBUG);
        tr_logSetQueueEnabled(true);
        let mut server = bare_server();
        let _ = tr_logGetQueue_vec();
        server.set_password(b"hunter2-bug21");
        let hash = server.settings().salted_password.clone();
        assert!(!hash.is_empty());
        let queue = tr_logGetQueue_vec();
        let mut leaked = false;
        let mut seen = 0;
        for m in &queue {
            seen += 1;
            if m.message.windows(hash.len()).any(|w| w == hash.as_slice()) {
                leaked = true;
            }
        }
        tr_logSetQueueEnabled(false);
        tr_logSetLevel(TR_LOG_ERROR);
        assert!(seen > 0, "the debug line was not captured");
        assert!(!leaked, "the salted password hash was written to the log");
    }

    #[test]
    fn bind_unix_socket_rejects_an_over_long_path() {
        let dir = std::env::temp_dir().join(format!("tr-bug21-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let long_name = "a".repeat(200);
        let full = format!("{}/{}", dir.display(), long_name);
        let path = std::ffi::CString::new(format!("unix:{full}")).unwrap();
        // the path the old code silently truncated to (sun_path - 1 bytes)
        let sun_len = std::mem::size_of::<libc::sockaddr_un>() - std::mem::size_of::<libc::sa_family_t>();
        let truncated = std::path::PathBuf::from(&full[..sun_len - 1]);
        let ok = seam::bind_unix_socket(&path, 0o750);
        let truncated_exists = truncated.exists();
        let _ = std::fs::remove_file(&truncated);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!ok, "an over-long unix socket path was accepted");
        assert!(!truncated_exists, "a socket was bound at the truncated path");
    }
}

// RW-23 ownership tests: the hazards of the raw `*mut tr_rpc_server` design (a reply or a timer reaching a stopped or dropped server, a
// libevent argument that is not tied to the server's lifetime) cannot be written with `Rc<Inner>` / `Weak`.
#[cfg(test)]
mod rw23_tests {
    use super::http_test_seam as seam;
    use super::*;

    fn bare_inner() -> Rc<Inner> {
        Inner::new(std::ptr::null_mut(), Vec::new())
    }

    #[test]
    fn construction_starts_nothing() {
        let inner = bare_inner();
        assert!(seam::has_no_listener(&inner));
        assert!(seam::has_no_request_handler(&inner));
        assert!(inner.ev.borrow().start_retry_timer.is_none());
        assert_eq!(inner.start_retry_counter.get(), 0);
        assert_eq!(inner.login_attempts_.load(Ordering::Relaxed), 0);
        assert!(!inner.cfg().settings_.is_enabled);
    }

    #[test]
    fn reply_token_dies_with_the_server() {
        let inner = bare_inner();
        let token = inner.reply_token();
        assert!(token.server().is_some());
        drop(inner);
        assert!(token.server().is_none(), "a reply after the server was dropped must find nothing");
    }

    #[test]
    fn reply_token_does_not_keep_the_server_alive() {
        let inner = bare_inner();
        let token = inner.reply_token();
        assert_eq!(Rc::strong_count(&inner), 1);
        assert_eq!(Rc::weak_count(&inner), 2, "the server's own weak and the token's");
        drop(token);
    }

    #[test]
    fn reply_token_dies_when_the_server_is_stopped_or_restarted() {
        let inner = bare_inner();
        let token = inner.reply_token();
        // stop_server and start_server both do this
        inner.invalidate_replies();
        assert!(token.server().is_none(), "a reply to a request of an earlier start must be dropped");
        assert!(inner.reply_token().server().is_some(), "a request of the new start is answered");
    }

    #[test]
    fn handle_drop_without_a_session_does_nothing() {
        // the handle owns the Rc and only the handle's Drop stops the server
        let server = tr_rpc_server { inner: bare_inner() };
        let weak = Rc::downgrade(&server.inner);
        drop(server);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn with_retry_timer_is_a_no_op_without_a_timer() {
        let inner = bare_inner();
        let mut called = false;
        inner.with_retry_timer(|_| called = true);
        assert!(!called);
        assert!(inner.ev.borrow().start_retry_timer.is_none());
    }

    #[test]
    fn ev_request_rejects_a_null_request() {
        assert!(seam::request_without_connection().is_none());
    }

    #[test]
    fn the_trampoline_ignores_a_null_request() {
        seam::dispatch_request_without_connection();
    }

    #[test]
    fn ev_buf_owns_and_frees_its_buffer() {
        let buf = seam::new_buf().expect("evbuffer_new returned null");
        buf.add(b"abc");
        assert_eq!(seam::buf_len(&buf), 3);
    }
}

#[cfg(test)]
mod rs06_tests {
    use super::*;

    // RS-06b golden tests (B83), written against the unchanged code (port 25902279) and kept unmodified across the cleanup,
    // except `status_codes` (the one place that names the status constants).
    fn status_codes() -> [i32; 7] {
        [HttpStatus::Ok, HttpStatus::NoContent, HttpStatus::MovePerm, HttpStatus::NotFound, HttpStatus::BadMethod, HttpStatus::Conflict, HttpStatus::MisdirectedRequest].map(HttpStatus::code)
    }

    #[test]
    fn rs06_http_status_codes_and_phrases() {
        let want: [(i32, &str); 7] = [
            (200, "OK"),
            (204, "No Content"),
            (301, "Moved Permanently"),
            (404, "Not Found"),
            (405, "Method Not Allowed"),
            (409, "Conflict"),
            (421, "Misdirected Request"),
        ];
        let got = status_codes();
        for (i, &(code, phrase)) in want.iter().enumerate() {
            assert_eq!(got[i], code);
            let text = response_text(code as i32).to_bytes();
            assert_eq!(text, phrase.as_bytes(), "phrase of {code}");
            let body = simple_response_body(code, text, b"");
            assert_eq!(body, format!("<h1>{code}: {phrase}</h1>").into_bytes());
        }
    }

    // added with the HttpStatus enum (401 and 403 were function-local consts of handle_request): value and phrase
    #[test]
    fn rs06_http_status_unauthorized_and_forbidden() {
        for (status, code, phrase) in [(HttpStatus::Unauthorized, 401, "Unauthorized"), (HttpStatus::Forbidden, 403, "Forbidden")] {
            assert_eq!(status.code(), code);
            assert_eq!(response_text(code as i32).to_bytes(), phrase.as_bytes());
        }
        assert_eq!(HttpStatus::ServiceUnavailable.code(), 503);
    }

    #[test]
    fn rs06_address_type_round_trip() {
        let mut a = tr_rpc_address::new();
        assert!(a.is_inet_addr() && !a.is_unix_addr());
        assert!(a.from_string(b"127.0.0.1"));
        assert!(a.is_inet_addr() && !a.is_unix_addr());
        assert_eq!(a.to_string(tr_port::default()), b"127.0.0.1".to_vec());
        assert!(a.from_string(b"unix:/tmp/rs06.sock"));
        assert!(a.is_unix_addr() && !a.is_inet_addr());
        assert_eq!(a.to_string(tr_port::default()), b"unix:/tmp/rs06.sock".to_vec());
        // a failed parse leaves the state alone
        assert!(!a.from_string(b"not an address"));
        assert!(a.is_unix_addr());
        let mut long = b"unix:/".to_vec();
        long.resize(TrUnixAddrStrLen, b'x');
        assert!(!a.from_string(&long));
        assert_eq!(a.to_string(tr_port::default()), b"unix:/tmp/rs06.sock".to_vec());
        assert!(a.from_string(b"::1"));
        assert!(a.is_inet_addr());
        assert_eq!(a.to_string(tr_port::from_host(9091)), b"[::1]:9091".to_vec());
        assert_eq!(tr_rpc_address::new().to_string(tr_port::default()), b"0.0.0.0".to_vec());
    }
}
