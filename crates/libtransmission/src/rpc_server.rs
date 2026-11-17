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
struct tr_rpc_server__Settings__is_anti_brute_force_enabled;
impl Field__MemberPtr for tr_rpc_server__Settings__is_anti_brute_force_enabled {
    type Owner = tr_rpc_server__Settings;
    type T = bool;
    fn member(owner: &tr_rpc_server__Settings) -> &bool {
        &owner.is_anti_brute_force_enabled
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut bool {
        &mut owner.is_anti_brute_force_enabled
    }
}
struct tr_rpc_server__Settings__anti_brute_force_limit;
impl Field__MemberPtr for tr_rpc_server__Settings__anti_brute_force_limit {
    type Owner = tr_rpc_server__Settings;
    type T = usize;
    fn member(owner: &tr_rpc_server__Settings) -> &usize {
        &owner.anti_brute_force_limit
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut usize {
        &mut owner.anti_brute_force_limit
    }
}
struct tr_rpc_server__Settings__authentication_required;
impl Field__MemberPtr for tr_rpc_server__Settings__authentication_required {
    type Owner = tr_rpc_server__Settings;
    type T = bool;
    fn member(owner: &tr_rpc_server__Settings) -> &bool {
        &owner.authentication_required
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut bool {
        &mut owner.authentication_required
    }
}
struct tr_rpc_server__Settings__bind_address_str;
impl Field__MemberPtr for tr_rpc_server__Settings__bind_address_str {
    type Owner = tr_rpc_server__Settings;
    type T = Vec<u8>;
    fn member(owner: &tr_rpc_server__Settings) -> &Vec<u8> {
        &owner.bind_address_str
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut Vec<u8> {
        &mut owner.bind_address_str
    }
}
struct tr_rpc_server__Settings__is_enabled;
impl Field__MemberPtr for tr_rpc_server__Settings__is_enabled {
    type Owner = tr_rpc_server__Settings;
    type T = bool;
    fn member(owner: &tr_rpc_server__Settings) -> &bool {
        &owner.is_enabled
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut bool {
        &mut owner.is_enabled
    }
}
struct tr_rpc_server__Settings__host_whitelist_str;
impl Field__MemberPtr for tr_rpc_server__Settings__host_whitelist_str {
    type Owner = tr_rpc_server__Settings;
    type T = Vec<u8>;
    fn member(owner: &tr_rpc_server__Settings) -> &Vec<u8> {
        &owner.host_whitelist_str
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut Vec<u8> {
        &mut owner.host_whitelist_str
    }
}
struct tr_rpc_server__Settings__is_host_whitelist_enabled;
impl Field__MemberPtr for tr_rpc_server__Settings__is_host_whitelist_enabled {
    type Owner = tr_rpc_server__Settings;
    type T = bool;
    fn member(owner: &tr_rpc_server__Settings) -> &bool {
        &owner.is_host_whitelist_enabled
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut bool {
        &mut owner.is_host_whitelist_enabled
    }
}
struct tr_rpc_server__Settings__port;
impl Field__MemberPtr for tr_rpc_server__Settings__port {
    type Owner = tr_rpc_server__Settings;
    type T = tr_port;
    fn member(owner: &tr_rpc_server__Settings) -> &tr_port {
        &owner.port
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut tr_port {
        &mut owner.port
    }
}
struct tr_rpc_server__Settings__salted_password;
impl Field__MemberPtr for tr_rpc_server__Settings__salted_password {
    type Owner = tr_rpc_server__Settings;
    type T = Vec<u8>;
    fn member(owner: &tr_rpc_server__Settings) -> &Vec<u8> {
        &owner.salted_password
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut Vec<u8> {
        &mut owner.salted_password
    }
}
struct tr_rpc_server__Settings__socket_mode;
impl Field__MemberPtr for tr_rpc_server__Settings__socket_mode {
    type Owner = tr_rpc_server__Settings;
    type T = tr_mode_t;
    fn member(owner: &tr_rpc_server__Settings) -> &tr_mode_t {
        &owner.socket_mode
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut tr_mode_t {
        &mut owner.socket_mode
    }
}
struct tr_rpc_server__Settings__url;
impl Field__MemberPtr for tr_rpc_server__Settings__url {
    type Owner = tr_rpc_server__Settings;
    type T = Vec<u8>;
    fn member(owner: &tr_rpc_server__Settings) -> &Vec<u8> {
        &owner.url
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut Vec<u8> {
        &mut owner.url
    }
}
struct tr_rpc_server__Settings__username;
impl Field__MemberPtr for tr_rpc_server__Settings__username {
    type Owner = tr_rpc_server__Settings;
    type T = Vec<u8>;
    fn member(owner: &tr_rpc_server__Settings) -> &Vec<u8> {
        &owner.username
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut Vec<u8> {
        &mut owner.username
    }
}
struct tr_rpc_server__Settings__whitelist_str;
impl Field__MemberPtr for tr_rpc_server__Settings__whitelist_str {
    type Owner = tr_rpc_server__Settings;
    type T = Vec<u8>;
    fn member(owner: &tr_rpc_server__Settings) -> &Vec<u8> {
        &owner.whitelist_str
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut Vec<u8> {
        &mut owner.whitelist_str
    }
}
struct tr_rpc_server__Settings__is_whitelist_enabled;
impl Field__MemberPtr for tr_rpc_server__Settings__is_whitelist_enabled {
    type Owner = tr_rpc_server__Settings;
    type T = bool;
    fn member(owner: &tr_rpc_server__Settings) -> &bool {
        &owner.is_whitelist_enabled
    }
    fn member_mut(owner: &mut tr_rpc_server__Settings) -> &mut bool {
        &mut owner.is_whitelist_enabled
    }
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
    pub fn settings(&self) -> &tr_rpc_server__Settings {
//|         return settings_;
        return &self.settings_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_port port() const noexcept
//|     {
impl tr_rpc_server {
    pub fn port(&self) -> tr_port {
//|         return settings_.port;
        return self.settings_.port;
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
        return self.settings_.is_enabled;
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
        return self.settings_.is_whitelist_enabled;
//|     }
    }
}
//|
//|     constexpr void set_whitelist_enabled(bool is_whitelist_enabled) noexcept
//|     {
impl tr_rpc_server {
    pub fn set_whitelist_enabled(&mut self, is_whitelist_enabled: bool) {
//|         settings_.is_whitelist_enabled = is_whitelist_enabled;
        self.settings_.is_whitelist_enabled = is_whitelist_enabled;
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
    pub fn whitelist_c_str(&self) -> *const c_char {
        self.whitelist_c_.as_ptr() as *const c_char
    }
    pub fn username_c_str(&self) -> *const c_char {
        self.username_c_.as_ptr() as *const c_char
    }
    pub fn get_salted_password_c_str(&self) -> *const c_char {
        self.salted_password_c_.as_ptr() as *const c_char
    }
}
//|
//|     [[nodiscard]] constexpr auto const& whitelist() const noexcept
//|     {
impl tr_rpc_server {
    pub fn whitelist(&self) -> &Vec<u8> {
//|         return settings_.whitelist_str;
        return &self.settings_.whitelist_str;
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
    pub fn username(&self) -> &Vec<u8> {
//|         return settings_.username;
        return &self.settings_.username;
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
        return self.settings_.authentication_required;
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
    pub fn get_salted_password(&self) -> &Vec<u8> {
//|         return settings_.salted_password;
        return &self.settings_.salted_password;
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
        return self.settings_.is_anti_brute_force_enabled;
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
        return self.settings_.anti_brute_force_limit;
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
        self.settings_.anti_brute_force_limit = limit;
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
    pub fn url(&self) -> &Vec<u8> {
//|         return settings_.url;
        return &self.settings_.url;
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
        return self.settings_.socket_mode;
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
// [gap: drop order] the fields are declared in reverse of the C++ order (R4.7): upstream's destructor body (stop_server(this)) reads httpd, start_retry_timer, bind_address_ and session through `this`, so C++'s reverse-declaration destruction order is kept
#[repr(C)]
pub struct tr_rpc_server {
    // [deviation: rpc_server.251]
    pub salted_password_c_: Vec<u8>,
    pub username_c_: Vec<u8>,
    pub whitelist_c_: Vec<u8>,
    pub start_retry_counter: i32,
    pub login_attempts_: usize,
    pub session: *mut tr_session,
    pub httpd: evhttp_unique_ptr,
    pub start_retry_timer: Option<Box<dyn Timer>>,
    // [deviation: rpc_server.265] BUG-21 (A05-B6): cleared by stop_server; async reply closures check it before touching the request or the server (session thread only)
    pub alive_: std::rc::Rc<std::cell::Cell<bool>>,
    pub bind_address_: Option<Box<tr_rpc_address>>,
    pub web_client_dir_: Vec<u8>,
    pub whitelist_: Vec<Vec<u8>>,
    pub host_whitelist_: Vec<Vec<u8>>,
    pub settings_: tr_rpc_server__Settings,
    pub compressor: LibdeflateCompressor,
}
// std::unique_ptr<libdeflate_compressor, void (*)(libdeflate_compressor*)> is a struct holding the raw pointer, with a Drop guard (R4.7); the deleter is libdeflate_free_compressor.
pub struct LibdeflateCompressor(*mut libdeflate_compressor);
impl LibdeflateCompressor {
    // [deviation: rpc_server.251]
    pub fn get(&self) -> *mut libdeflate_compressor {
        self.0
    }
}
impl Drop for LibdeflateCompressor {
    fn drop(&mut self) {
        // SAFETY: self.0 is the compressor allocated by libdeflate_alloc_compressor and owned by this guard; freed exactly once here.
        unsafe { libdeflate_free_compressor(self.0) };
    }
}
//@ upstream: libtransmission/rpc-server.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
use std::ffi::{c_char, c_void, CStr};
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
use tr_libdeflate_sys::*;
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
//|     TR_RPC_INET_ADDR,
pub const TR_RPC_INET_ADDR: tr_rpc_address_type = tr_rpc_address_type(0);
//|     TR_RPC_UNIX_ADDR
pub const TR_RPC_UNIX_ADDR: tr_rpc_address_type = tr_rpc_address_type(1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_rpc_address_type(pub u8);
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
tr_logAddError!(shim::fmt_runtime(__!(b"Unix socket path must be fewer than {count} characters (including '{prefix}' prefix)"), &[("count", &(TrUnixAddrStrLen.wrapping_sub(1)) as &dyn std::fmt::Display), ("prefix", &shim::B(TrUnixSocketPrefix) as &dyn std::fmt::Display)]));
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
#[repr(C)]
#[derive(Clone, Debug)]
struct tr_unix_addr {
    unix_socket_path_: Vec<u8>,
}
impl tr_unix_addr {
    fn new() -> Self {
        Self { unix_socket_path_: Vec::new() }
    }
}
impl Default for tr_unix_addr {
    fn default() -> Self {
        Self::new()
    }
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
let mut this = Self { type_: TR_RPC_INET_ADDR, inet_addr_: tr_address::any(TR_AF_INET), unix_addr_: tr_unix_addr::new() };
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
//| // Prevent clickjacking on the browser-facing WebUI and RPC responses.
//| // https://github.com/transmission/transmission/issues/8726
//| // https://cheatsheetseries.owasp.org/cheatsheets/Clickjacking_Defense_Cheat_Sheet.html.
//| void add_clickjacking_prevention_headers(struct evkeyvalq* headers)
//| {
fn add_clickjacking_prevention_headers(headers: *mut evkeyvalq) {
//|     // Send X-Frame-Options for older browsers + CSP frame-ancestors for newer ones
//|     evhttp_add_header(headers, "X-Frame-Options", "SAMEORIGIN");
// SAFETY: headers is the live output header table of the request being answered.
unsafe { evhttp_add_header(headers, c"X-Frame-Options".as_ptr(), c"SAMEORIGIN".as_ptr()) };
//|     evhttp_add_header(headers, "Content-Security-Policy", "frame-ancestors 'self'");
// SAFETY: as above.
unsafe { evhttp_add_header(headers, c"Content-Security-Policy".as_ptr(), c"frame-ancestors 'self'".as_ptr()) };
//| }
}
//|
// [deviation: rpc_server.261] BUG-21 (A05-B10): the body of the simple (error) responses; `text` is HTML-escaped
fn simple_response_body(code: i32, code_text: &[u8], text: &[u8]) -> Vec<u8> {
    let mut out = format!("<h1>{}: ", code).into_bytes();
    out.extend_from_slice(code_text);
    out.extend_from_slice(b"</h1>");
    for &b in text {
        match b {
            b'&' => out.extend_from_slice(b"&amp;"),
            b'<' => out.extend_from_slice(b"&lt;"),
            b'>' => out.extend_from_slice(b"&gt;"),
            b'"' => out.extend_from_slice(b"&quot;"),
            b'\'' => out.extend_from_slice(b"&#39;"),
            _ => out.push(b),
        }
    }
    out
}
//| void send_simple_response(struct evhttp_request* req, int code, char const* text = nullptr)
//| {
fn send_simple_response(req: *mut evhttp_request, code: i32, text: *const c_char) {
//|     char const* code_text = tr_webGetResponseStr(code);
let code_text = tr_webGetResponseStr(code as i64);
//|     struct evbuffer* body = evbuffer_new();
// SAFETY: evbuffer_new has no preconditions; body is freed below.
let body = unsafe { evbuffer_new() };
// [deviation: rpc_server.252] BUG-20 (A05-B9): evbuffer_new null returns early; no reply is built
if body.is_null() {
    return;
}
//|
//|     evbuffer_add_printf(body, "<h1>%d: %s</h1>", code, code_text);
//|
//|     if (text != nullptr)
//|     {
//|         evbuffer_add_printf(body, "%s", text);
//|     }
// [deviation: rpc_server.261] BUG-21 (A05-B10): the body is built by simple_response_body, which HTML-escapes the text (the request URI of a 404); the bytes are added without a format string
// SAFETY: code_text is the NUL-terminated static string from tr_webGetResponseStr and text, when non-null, is a NUL-terminated string owned by the caller; both are only read for the call.
let body_bytes = unsafe {
    simple_response_body(
        code,
        CStr::from_ptr(code_text).to_bytes(),
        if text.is_null() { &[] } else { CStr::from_ptr(text).to_bytes() },
    )
};
// SAFETY: body is live and body_bytes outlives the call.
unsafe { evbuffer_add(body, body_bytes.as_ptr() as *const c_void, body_bytes.len()) };
//|
//|     evhttp_send_reply(req, code, code_text, body);
// SAFETY: req is the live request; body is the buffer built above.
unsafe { evhttp_send_reply(req, code, code_text, body) };
//|
//|     evbuffer_free(body);
// SAFETY: body was returned by evbuffer_new and is freed exactly once.
unsafe { evbuffer_free(body) };
//| }
}
//|
//| // ---
//|
//| [[nodiscard]] constexpr char const* mimetype_guess(std::string_view path)
//| {
fn mimetype_guess(path: &[u8]) -> *const c_char {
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
const Types: [(&[u8], *const c_char); 7] = [
    (sv!(".css"), c"text/css".as_ptr()),
    (sv!(".gif"), c"image/gif".as_ptr()),
    (sv!(".html"), c"text/html".as_ptr()),
    (sv!(".ico"), c"image/vnd.microsoft.icon".as_ptr()),
    (sv!(".js"), c"application/javascript".as_ptr()),
    (sv!(".png"), c"image/png".as_ptr()),
    (sv!(".svg"), c"image/svg+xml".as_ptr()),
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
return c"application/octet-stream".as_ptr();
//| }
}
//|
//| [[nodiscard]] evbuffer* make_response(struct evhttp_request* req, tr_rpc_server const* server, std::string_view content)
//| {
fn make_response(req: *mut evhttp_request, server: &tr_rpc_server, content: &[u8]) -> *mut evbuffer {
//|     auto* const out = evbuffer_new();
// SAFETY: evbuffer_new has no preconditions; out is returned to the caller.
let out = unsafe { evbuffer_new() };
// [deviation: rpc_server.252] BUG-20 (A05-B9): evbuffer_new null returns null; the caller sends the reply with no body
if out.is_null() {
    return out;
}
//|     auto const* const input_headers = evhttp_request_get_input_headers(req);
// SAFETY: req is the live request being answered.
let input_headers = unsafe { evhttp_request_get_input_headers(req) };
//|     auto* const output_headers = evhttp_request_get_output_headers(req);
// SAFETY: req is the live request being answered.
let output_headers = unsafe { evhttp_request_get_output_headers(req) };
//|
//|     char const* encoding = evhttp_find_header(input_headers, "Accept-Encoding");
// SAFETY: input_headers is the live header table of req.
let encoding = unsafe { evhttp_find_header(input_headers, c"Accept-Encoding".as_ptr()) };
//|
//|     if (bool const do_compress = encoding != nullptr && tr_strv_contains(encoding, "gzip"sv); !do_compress)
//|     {
// SAFETY: encoding is a NUL-terminated header value; it is read only when non-null.
{ let do_compress = !encoding.is_null() && !server.compressor.get().is_null() && tr_strv_contains(unsafe { shim::cstr_to_sv(encoding) }, sv!("gzip")); if !do_compress { // [deviation: rpc_server.252] null compressor means never gzip
//|         evbuffer_add(out, std::data(content), std::size(content));
// SAFETY: out is live; content is valid for content.len() bytes.
unsafe { evbuffer_add(out, content.as_ptr() as *const c_void, content.len()) };
//|     }
} else {
//|     else
//|     {
//|         auto const max_compressed_len = libdeflate_deflate_compress_bound(server->compressor.get(), std::size(content));
// SAFETY: the compressor was allocated by the server and is live for the call.
let max_compressed_len = unsafe { libdeflate_deflate_compress_bound(server.compressor.get(), content.len()) };
//|
//|         auto iov = evbuffer_iovec{};
// SAFETY: evbuffer_iovec is plain C data; all-zero is a valid value, and it is filled by evbuffer_reserve_space.
let mut iov: iovec = unsafe { std::mem::zeroed() };
//|         evbuffer_reserve_space(out, std::max(std::size(content), max_compressed_len), &iov, 1);
// SAFETY: out is live; on success the reserved space is at least max_compressed_len and at least content.len() bytes; on failure (iov_base null) the content is added with evbuffer_add instead [deviation: rpc_server.252].
unsafe {
    if evbuffer_reserve_space(out, content.len().max(max_compressed_len) as isize, &mut iov, 1) != 1 {
        evbuffer_add(out, content.as_ptr() as *const c_void, content.len());
        return out;
    }
}
//|
//|         auto const compressed_len = libdeflate_gzip_compress(
//|             server->compressor.get(),
//|             std::data(content),
//|             std::size(content),
//|             iov.iov_base,
//|             iov.iov_len);
// SAFETY: the compressor is live; iov describes the space reserved above, which holds iov_len bytes.
let compressed_len = unsafe { libdeflate_gzip_compress(server.compressor.get(), content.as_ptr() as *const c_void, content.len(), iov.iov_base, iov.iov_len) };
//|         if (0 < compressed_len && compressed_len < std::size(content))
//|         {
if 0 < compressed_len && compressed_len < content.len() {
//|             iov.iov_len = compressed_len;
iov.iov_len = compressed_len;
//|             evhttp_add_header(output_headers, "Content-Encoding", "gzip");
// SAFETY: output_headers is the live output header table of req.
unsafe { evhttp_add_header(output_headers, c"Content-Encoding".as_ptr(), c"gzip".as_ptr()) };
//|         }
} else {
//|         else
//|         {
//|             std::copy(std::begin(content), std::end(content), static_cast<char*>(iov.iov_base));
// SAFETY: iov_base is the reserved space, at least content.len() bytes long.
unsafe { shim::copy(content, iov.iov_base as *mut u8) };
//|             iov.iov_len = std::size(content);
iov.iov_len = content.len();
//|         }
}
//|
//|         evbuffer_commit_space(out, &iov, 1);
// SAFETY: out is live and iov is the space reserved above.
unsafe { evbuffer_commit_space(out, &mut iov, 1) };
//|     }
}
}
//|
//|     return out;
return out;
//| }
}
//|
//| void add_time_header(struct evkeyvalq* headers, char const* key, time_t now)
//| {
fn add_time_header(headers: *mut evkeyvalq, key: *const c_char, now: i64) {
//|     // RFC 2616 says this must follow RFC 1123's date format, so use gmtime instead of localtime
//|     evhttp_add_header(headers, key, fmt::format("{:%a %b %d %T %Y%n}", fmt::gmtime(now)).c_str());
// [deviation: rpc_server.100] fmt::format of a gmtime chrono spec becomes shim::fmt_strftime_gmt (the same strftime conversion, C locale); the date string is kept alive by the CStrTemp for the call.
// SAFETY: headers is the live output header table; the CStrTemp outlives the call.
unsafe { evhttp_add_header(headers, key, shim::c_str(&shim::fmt_strftime_gmt("%a %b %d %T %Y%n", now)).as_ptr()) };
//| }
}
//|
//| void serve_file(struct evhttp_request* req, tr_rpc_server const* server, std::string_view filename)
//| {
fn serve_file(req: *mut evhttp_request, server: &tr_rpc_server, filename: &[u8]) {
//|     auto* const output_headers = evhttp_request_get_output_headers(req);
// SAFETY: req is the live request being answered.
let output_headers = unsafe { evhttp_request_get_output_headers(req) };
//|     if (auto const cmd = evhttp_request_get_command(req); cmd != EVHTTP_REQ_GET)
//|     {
// SAFETY: req is the live request being answered.
{ let cmd = unsafe { evhttp_request_get_command(req) }; if cmd != evhttp_cmd_type_EVHTTP_REQ_GET {
//|         evhttp_add_header(output_headers, "Allow", "GET");
// SAFETY: output_headers is the live output header table of req.
unsafe { evhttp_add_header(output_headers, c"Allow".as_ptr(), c"GET".as_ptr()) };
//|         send_simple_response(req, HTTP_BADMETHOD);
send_simple_response(req, HTTP_BADMETHOD, std::ptr::null());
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
send_simple_response(req, HTTP_NOTFOUND, shim::c_str(&bformat!("{} ({})", shim::B(filename), shim::B(error.message()))).as_ptr());
//|         return;
return;
//|     }
} }
//|
//|     auto const now = tr_time();
let now = tr_time();
//|     add_time_header(output_headers, "Date", now);
add_time_header(output_headers, c"Date".as_ptr(), now);
//|     add_time_header(output_headers, "Expires", now + (24 * 60 * 60));
add_time_header(output_headers, c"Expires".as_ptr(), now + (24 * 60 * 60));
//|     evhttp_add_header(output_headers, "Content-Type", mimetype_guess(filename));
// SAFETY: output_headers is the live output header table of req.
unsafe { evhttp_add_header(output_headers, c"Content-Type".as_ptr(), mimetype_guess(filename)) };
//|
//|     auto* const response = make_response(req, server, std::string_view{ std::data(content), std::size(content) });
let response = make_response(req, server, &content);
//|     evhttp_send_reply(req, HTTP_OK, "OK", response);
// SAFETY: req is the live request; response was returned by make_response.
unsafe { evhttp_send_reply(req, HTTP_OK, c"OK".as_ptr(), response) };
//|     evbuffer_free(response);
// SAFETY: response is freed exactly once, after the reply took its contents.
unsafe { evbuffer_free(response) };
//| }
}
//|
//| void handle_web_client(struct evhttp_request* req, tr_rpc_server const* server)
//| {
fn handle_web_client(req: *mut evhttp_request, server: &tr_rpc_server) {
//|     if (std::empty(server->web_client_dir_))
//|     {
if server.web_client_dir_.is_empty() {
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
send_simple_response(req, HTTP_NOTFOUND, c"<p>Couldn't find Transmission's web interface files!</p><p>Users: to tell Transmission where to look, set the TRANSMISSION_WEB_HOME environment variable to the folder where the web interface's index.html is located.</p><p>Package Builders: to set a custom default at compile time, #define PACKAGE_DATA_DIR in libtransmission/platform.c or tweak tr_getClutchDir() by hand.</p>".as_ptr());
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
// SAFETY: evhttp_request_get_uri returns the NUL-terminated request URI, alive for the call.
let mut subpath: &[u8] = &(unsafe { shim::cstr_to_sv(evhttp_request_get_uri(req)) })[server.url().len().wrapping_add(Web.len())..];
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
// SAFETY: req is the live request being answered.
{ let con = unsafe { evhttp_request_get_connection(req) }; if !con.is_null() {
//| #if LIBEVENT_VERSION_NUMBER >= 0x02020001
// [no-equivalent: preprocessor directive]
//|             char const* remote_host = nullptr;
let mut remote_host: *const c_char = std::ptr::null();
//| #else
// [no-equivalent-block: inactive configuration (LIBEVENT_VERSION_NUMBER)]
//|             char* remote_host = nullptr;
//| #endif
// [no-equivalent: preprocessor directive]
//|             auto remote_port = ev_uint16_t{};
let mut remote_port: u16 = 0;
//|             evhttp_connection_get_peer(con, &remote_host, &remote_port);
// SAFETY: con is the live connection of req; both out parameters are locals that outlive the call.
unsafe { evhttp_connection_get_peer(con, &mut remote_host as *mut *const c_char as *mut *mut c_char, &mut remote_port) };
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Rejected request from {host} (possible directory traversal attack)")),
//|                     fmt::arg("host", remote_host)));
// [deviation: rpc_server.103] fmt::format(fmt::runtime(_(..)), named arg) becomes shim::fmt_runtime with the `__!` NLS identity; the C host string is shown through shim::B.
// SAFETY: remote_host was set by evhttp_connection_get_peer above and is a NUL-terminated string owned by the connection, alive for this call.
let remote_host_sv: &[u8] = unsafe { shim::cstr_to_sv(remote_host) };
tr_logAddWarn!(shim::fmt_runtime(__!(b"Rejected request from {host} (possible directory traversal attack)"), &[("host", &shim::B(remote_host_sv) as &dyn std::fmt::Display)]));
//|         }
} }
//|         send_simple_response(req, HTTP_NOTFOUND);
send_simple_response(req, HTTP_NOTFOUND, std::ptr::null());
//|     }
} else {
//|     else
//|     {
//|         serve_file(req, server, tr_pathbuf{ server->web_client_dir_, '/', subpath });
serve_file(req, server, tr_pathbuf::new__2((&server.web_client_dir_, &b'/', subpath)).sv());
//|     }
}
//| }
}
//|
//| void handle_rpc_from_json(struct evhttp_request* req, tr_rpc_server* server, std::string_view json)
//| {
fn handle_rpc_from_json(req: *mut evhttp_request, server: *mut tr_rpc_server, json: &[u8]) {
//|     tr_rpc_request_exec(
//|         server->session,
//|         json,
//|         [req, server](tr_session* /*session*/, tr_variant&& content)
//|         {
// [deviation: rpc_server.265] BUG-21 (A05-B6): the reply closure holds the liveness flag of the server start that accepted the request
// SAFETY: server is live (we are inside its request handler); the Rc is cloned on the session thread.
let alive = unsafe { (*server).alive_.clone() };
// SAFETY: server is the live tr_rpc_server that owns the session; the session pointer is copied out.
tr_rpc_request_exec__2(unsafe { (*server).session }, json, Some(Box::new(move |_session: *mut tr_session, content: tr_variant| {
if !alive.get() {
    // the server was stopped (httpd freed, which freed req) before this async reply finished: drop the response
    return;
}
//|             if (!content.has_value())
//|             {
if !content.has_value() {
//|                 evhttp_send_reply(req, HTTP_NOCONTENT, "OK", nullptr);
// SAFETY: req is the live request; a null body is allowed by libevent.
unsafe { evhttp_send_reply(req, HTTP_NOCONTENT, c"OK".as_ptr(), std::ptr::null_mut()) };
//|                 return;
return;
//|             }
}
//|
//|             auto* const output_headers = evhttp_request_get_output_headers(req);
// SAFETY: req is the live request being answered.
let output_headers = unsafe { evhttp_request_get_output_headers(req) };
//|             auto* const response = make_response(req, server, tr_variant_serde::json().compact().to_string(content));
// SAFETY: server outlives the request; the reference is used only for the call.
let response = make_response(req, unsafe { &*server }, &tr_variant_serde::json().compact().to_string(&content));
//|             evhttp_add_header(output_headers, "Content-Type", "application/json; charset=UTF-8");
// SAFETY: output_headers is the live output header table of req.
unsafe { evhttp_add_header(output_headers, c"Content-Type".as_ptr(), c"application/json; charset=UTF-8".as_ptr()) };
//|             evhttp_send_reply(req, HTTP_OK, "OK", response);
// SAFETY: req is the live request; response was returned by make_response.
unsafe { evhttp_send_reply(req, HTTP_OK, c"OK".as_ptr(), response) };
//|             evbuffer_free(response);
// SAFETY: response is freed exactly once, after the reply took its contents.
unsafe { evbuffer_free(response) };
//|         });
})));
//| }
}
//|
//| void handle_rpc(struct evhttp_request* req, tr_rpc_server* server)
//| {
fn handle_rpc(req: *mut evhttp_request, server: *mut tr_rpc_server) {
//|     if (auto const cmd = evhttp_request_get_command(req); cmd == EVHTTP_REQ_POST)
//|     {
// SAFETY: req is the live request being answered.
{ let cmd = unsafe { evhttp_request_get_command(req) }; if cmd == evhttp_cmd_type_EVHTTP_REQ_POST {
//|         auto* const input_buffer = evhttp_request_get_input_buffer(req);
// SAFETY: req is the live request being answered.
let input_buffer = unsafe { evhttp_request_get_input_buffer(req) };
//|         auto json = std::string_view{ reinterpret_cast<char const*>(evbuffer_pullup(input_buffer, -1)),
//|                                       evbuffer_get_length(input_buffer) };
// SAFETY: evbuffer_pullup makes the input buffer contiguous and returns its data, which holds evbuffer_get_length bytes.
let json: &[u8] = unsafe { shim::slice_from_raw_parts(evbuffer_pullup(input_buffer, -1) as *const u8, evbuffer_get_length(input_buffer)) };
//|         handle_rpc_from_json(req, server, json);
handle_rpc_from_json(req, server, json);
//|         return;
return;
//|     }
} }
//|
//|     send_simple_response(req, HTTP_BADMETHOD);
send_simple_response(req, HTTP_BADMETHOD, std::ptr::null());
//| }
}
//|
// [deviation: rpc_server.250] the libevent HTTP_* status macros are not in the generated tr-libevent-sys bindings (they are #defines outside its VARS list), so the values used here are module constants
const HTTP_OK: i32 = 200;
const HTTP_NOCONTENT: i32 = 204;
const HTTP_MOVEPERM: i32 = 301;
const HTTP_NOTFOUND: i32 = 404;
const HTTP_BADMETHOD: i32 = 405;
//| bool is_address_allowed(tr_rpc_server const* server, char const* address)
//| {
pub fn is_address_allowed(server: &tr_rpc_server, address: *const c_char) -> bool {
//|     if (!server->is_whitelist_enabled())
//|     {
//|         return true;
//|     }
if !server.is_whitelist_enabled() {
    return true;
}
//|
//|     // Convert IPv4-mapped address to IPv4 address
//|     // so that it can match with IPv4 whitelist entries
//|     auto native = std::string{};
let mut native: Vec<u8> = Vec::new();
// SAFETY: address is the NUL-terminated string the caller passes (peer address or literal), alive for this call; the slice is only read
let address_bytes: &[u8] = unsafe { CStr::from_ptr(address) }.to_bytes(); // [deviation: rpc_server.150]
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
let src = &server.whitelist_;
//|     return std::any_of(std::begin(src), std::end(src), [&addr](auto const& s) { return tr_wildmat(addr, s.c_str()); });
return src.iter().any(|s| {
    let mut s_nul = s.clone();
    s_nul.push(0); // [deviation: rpc_server.153]
    tr_wildmat(addr.as_ptr() as *const c_char, s_nul.as_ptr() as *const c_char)
});
//| }
}
//|
//| bool isIPAddressWithOptionalPort(char const* host)
//| {
pub fn isIPAddressWithOptionalPort(host: *const c_char) -> bool {
//|     auto address = sockaddr_storage{};
// SAFETY: sockaddr_storage is a plain C struct of integers and byte arrays; the all-zero bit pattern is a valid value
let mut address: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     int address_len = sizeof(address);
let mut address_len: libc::c_int = std::mem::size_of::<libc::sockaddr_storage>() as libc::c_int;
//|
//|     /* TODO: move to net.{c,h} */
//|     return evutil_parse_sockaddr_port(host, reinterpret_cast<sockaddr*>(&address), &address_len) != -1;
// SAFETY: host is the non-null NUL-terminated string passed in by the caller; address and address_len are live locals and address_len holds sizeof(address), so the parser writes within it
return unsafe { evutil_parse_sockaddr_port(host, &mut address as *mut libc::sockaddr_storage as *mut tr_libevent_sys::sockaddr, &mut address_len) } != -1;
//| }
}
//|
//| bool isHostnameAllowed(tr_rpc_server const* server, evhttp_request* const req)
//| {
pub fn isHostnameAllowed(server: &tr_rpc_server, req: *mut evhttp_request) -> bool {
//|     /* If password auth is enabled, any hostname is permitted. */
//|     if (server->is_password_enabled())
//|     {
//|         return true;
//|     }
if server.is_password_enabled() {
    return true;
}
//|
//|     /* If whitelist is disabled, no restrictions. */
//|     if (!server->settings_.is_host_whitelist_enabled)
//|     {
//|         return true;
//|     }
if !server.settings_.is_host_whitelist_enabled {
    return true;
}
//|
//|     auto const* const host = evhttp_request_get_host(req);
// SAFETY: req is the live evhttp_request of the running callback; evhttp_request_get_host returns null or a string owned by req
let host: *const c_char = unsafe { evhttp_request_get_host(req) } as *const c_char;
//|
//|     /* No host header, invalid request. */
//|     if (host == nullptr)
//|     {
//|         return false;
//|     }
if host.is_null() {
    return false;
}
//|
//|     /* IP address is always acceptable. */
//|     if (isIPAddressWithOptionalPort(host))
//|     {
//|         return true;
//|     }
if isIPAddressWithOptionalPort(host) {
    return true;
}
//|
//|     /* Host header might include the port. */
//|     auto const hostname = std::string_view{ host, strcspn(host, ":") };
let hostname: &[u8] = {
    // SAFETY: host was null-checked above and is the NUL-terminated Host header value owned by req, alive for this call; the slice is only read
    let b = unsafe { CStr::from_ptr(host) }.to_bytes(); // [deviation: rpc_server.150]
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
let src = &server.host_whitelist_;
//|     auto const hostname_sz = tr_urlbuf{ hostname };
let hostname_sz = tr_urlbuf::new__2((hostname,));
//|     return std::any_of(
//|         std::begin(src),
//|         std::end(src),
//|         [&hostname_sz](auto const& str) { return tr_wildmat(hostname_sz, str.c_str()); });
return src.iter().any(|s| {
    let mut s_nul = s.clone();
    s_nul.push(0); // [deviation: rpc_server.153]
    tr_wildmat(hostname_sz.operator_auto() as *const c_char, s_nul.as_ptr() as *const c_char)
});
//| }
}
//|
//| bool test_session_id(tr_rpc_server const* server, evhttp_request* const req)
//| {
pub fn test_session_id(server: &tr_rpc_server, req: *mut evhttp_request) -> bool {
//|     auto const* const input_headers = evhttp_request_get_input_headers(req);
// SAFETY: req is the live evhttp_request of the running callback; its input headers are owned by req
let input_headers = unsafe { evhttp_request_get_input_headers(req) } as *const evkeyvalq;
//|     char const* const session_id = evhttp_find_header(input_headers, TR_RPC_SESSION_ID_HEADER);
// SAFETY: input_headers was just obtained from the live req; the header name is a NUL-terminated literal
let session_id = unsafe { evhttp_find_header(input_headers, c"X-Transmission-Session-Id".as_ptr()) };
//|     return session_id != nullptr && server->session->sessionId() == session_id;
// SAFETY: session_id was null-checked in this expression and is a NUL-terminated header value owned by req; server.session is the live session that owns this server and only sessionId() is read
return !session_id.is_null() && unsafe { CStr::from_ptr(session_id).to_bytes() == (*server.session).sessionId() };
//| }
}
//|
//| bool is_authorized(tr_rpc_server const* server, char const* auth_header)
//| {
pub fn is_authorized(server: &tr_rpc_server, auth_header: *const c_char) -> bool {
//|     if (!server->is_password_enabled())
//|     {
//|         return true;
//|     }
if !server.is_password_enabled() {
    return true;
}
//|
//|     // https://datatracker.ietf.org/doc/html/rfc7617
//|     // `Basic ${base64(username)}:${base64(password)}`
//|
//|     auto constexpr Prefix = "Basic "sv;
const Prefix: &[u8] = b"Basic ";
//|     auto auth = std::string_view{ auth_header != nullptr ? auth_header : "" };
// SAFETY: auth_header is null-checked in this expression; otherwise it is the NUL-terminated header value owned by the live request, read only
let mut auth: &[u8] = if auth_header.is_null() { &[] } else { unsafe { CStr::from_ptr(auth_header) }.to_bytes() }; // [deviation: rpc_server.150]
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
return server.username().as_slice() == username && tr_ssha1_matches(&server.settings().salted_password, password);
//| }
}
//|
//| void handle_request(struct evhttp_request* req, void* arg)
//| {
// SAFETY: libevent calls this as the evhttp generic callback: req is the live evhttp_request and arg is the tr_rpc_server registered in start_server, both valid for the whole callback
pub unsafe extern "C" fn handle_request(req: *mut evhttp_request, arg: *mut c_void) {
//|     auto constexpr HttpErrorUnauthorized = 401;
//|     auto constexpr HttpErrorForbidden = 403;
const HttpErrorUnauthorized: i32 = 401;
//|
const HttpErrorForbidden: i32 = 403;
//|     if (req == nullptr)
//|     {
//|         return;
//|     }
if req.is_null() {
    return;
}
//|
//|     auto* const con = evhttp_request_get_connection(req);
// SAFETY: req is the live evhttp_request of the callback; the connection is owned by req
let con = unsafe { evhttp_request_get_connection(req) };
//|     if (con == nullptr)
//|     {
//|         return;
//|     }
if con.is_null() {
    return;
}
//|
//|     auto* server = static_cast<tr_rpc_server*>(arg);
let server_mut: *mut tr_rpc_server = arg as *mut tr_rpc_server; // [deviation: rpc_server.158]
// SAFETY: server_mut is arg, the live tr_rpc_server registered with evhttp_set_gencb; this shared reference is not used across the writes through server_mut below and is rebound after them (D-070, rpc_server.158)
let server: &tr_rpc_server = unsafe { &*server_mut };
//|
//| #if LIBEVENT_VERSION_NUMBER >= 0x02020001
// [no-equivalent: #if LIBEVENT_VERSION_NUMBER >= 0x02020001 is taken; libevent here is newer]
//|     char const* remote_host = nullptr;
let mut remote_host: *const c_char = std::ptr::null();
//| #else
// [no-equivalent: #else branch (char* remote_host) is inactive and dropped]
//|     char* remote_host = nullptr;
//| #endif
// [no-equivalent: #endif]
//|     auto remote_port = ev_uint16_t{};
let mut remote_port: u16 = 0;
//|     evhttp_connection_get_peer(con, &remote_host, &remote_port);
// SAFETY: con is the live connection of req; remote_host and remote_port are live locals that the call fills in; the `*mut *mut c_char` cast only changes the declared constness of the libevent out-parameter (R4.13 pointer cast)
unsafe { evhttp_connection_get_peer(con, &mut remote_host as *mut *const c_char as *mut *mut c_char, &mut remote_port) };
//|
//|     auto* const output_headers = evhttp_request_get_output_headers(req);
// SAFETY: req is the live evhttp_request of the callback; its output headers are owned by req
let output_headers = unsafe { evhttp_request_get_output_headers(req) };
//|     evhttp_add_header(output_headers, "Server", MY_REALM);
// SAFETY: output_headers was just obtained from the live req; key and value are NUL-terminated literals that libevent copies
unsafe { evhttp_add_header(output_headers, c"Server".as_ptr(), c"Transmission".as_ptr()) };
//|     add_clickjacking_prevention_headers(output_headers);
add_clickjacking_prevention_headers(output_headers);
//|
//|     if (server->is_anti_brute_force_enabled() && server->login_attempts_ >= server->settings().anti_brute_force_limit)
//|     {
if server.is_anti_brute_force_enabled() && server.login_attempts_ >= server.settings().anti_brute_force_limit {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Rejected request from {host} (brute force protection active)")),
//|                 fmt::arg("host", remote_host)));
// SAFETY: remote_host was filled in by evhttp_connection_get_peer above and is a NUL-terminated string owned by the connection, alive for the callback; it is only read
tr_logAddWarn!(shim::fmt_runtime(__!(b"Rejected request from {host} (brute force protection active)"), &[("host", &shim::B(unsafe { CStr::from_ptr(remote_host) }.to_bytes()) as &dyn Display)])); // [deviation: rpc_server.151]
//|         send_simple_response(req, HttpErrorForbidden);
send_simple_response(req, HttpErrorForbidden, std::ptr::null());
//|         return;
return;
//|     }
}
//|
//|     if (!is_address_allowed(server, remote_host))
//|     {
if !is_address_allowed(server, remote_host) {
//|         tr_logAddWarn(
//|             fmt::format(fmt::runtime(_("Rejected request from {host} (IP not whitelisted)")), fmt::arg("host", remote_host)));
// SAFETY: remote_host was filled in by evhttp_connection_get_peer above and is a NUL-terminated string owned by the connection, alive for the callback; it is only read
tr_logAddWarn!(shim::fmt_runtime(__!(b"Rejected request from {host} (IP not whitelisted)"), &[("host", &shim::B(unsafe { CStr::from_ptr(remote_host) }.to_bytes()) as &dyn Display)])); // [deviation: rpc_server.151]
//|         send_simple_response(req, HttpErrorForbidden);
send_simple_response(req, HttpErrorForbidden, std::ptr::null());
//|         return;
return;
//|     }
}
//|
//|     auto const* const input_headers = evhttp_request_get_input_headers(req);
// SAFETY: req is the live evhttp_request of the callback; its input headers are owned by req
let input_headers = unsafe { evhttp_request_get_input_headers(req) } as *const evkeyvalq;
//|     if (auto const cmd = evhttp_request_get_command(req); cmd == EVHTTP_REQ_OPTIONS)
// SAFETY: req is the live evhttp_request of the callback; the call only reads its command
let cmd = unsafe { evhttp_request_get_command(req) };
//|     {
if cmd == evhttp_cmd_type_EVHTTP_REQ_OPTIONS {
//|         send_simple_response(req, HTTP_OK);
send_simple_response(req, HTTP_OK, std::ptr::null());
//|         return;
return;
//|     }
}
//|
//|     if (!is_authorized(server, evhttp_find_header(input_headers, "Authorization")))
//|     {
// SAFETY: input_headers belongs to the live req; the result is null or a NUL-terminated header value owned by req, used only during is_authorized
if !is_authorized(server, unsafe { evhttp_find_header(input_headers, c"Authorization".as_ptr()) }) {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Rejected request from {host} (failed authentication)")),
//|                 fmt::arg("host", remote_host)));
// SAFETY: remote_host was filled in by evhttp_connection_get_peer above and is a NUL-terminated string owned by the connection, alive for the callback; it is only read
tr_logAddWarn!(shim::fmt_runtime(__!(b"Rejected request from {host} (failed authentication)"), &[("host", &shim::B(unsafe { CStr::from_ptr(remote_host) }.to_bytes()) as &dyn Display)])); // [deviation: rpc_server.151]
//|         evhttp_add_header(output_headers, "WWW-Authenticate", "Basic realm=\"" MY_REALM "\"");
// SAFETY: output_headers belongs to the live req; key and value are NUL-terminated literals that libevent copies
unsafe { evhttp_add_header(output_headers, c"WWW-Authenticate".as_ptr(), c"Basic realm=\"Transmission\"".as_ptr()) };
//|         if (server->is_anti_brute_force_enabled())
//|         {
if server.is_anti_brute_force_enabled() {
//|             ++server->login_attempts_;
// SAFETY: server_mut is the live server of the callback; no reference into it is live at this write (the shared `server` is not used again before it is rebound below)
unsafe { (*server_mut).login_attempts_ += 1 };
//|         }
}
//|
//|         send_simple_response(req, HttpErrorUnauthorized);
send_simple_response(req, HttpErrorUnauthorized, std::ptr::null());
//|         return;
return;
//|     }
}
//|
//|     server->login_attempts_ = 0;
// SAFETY: server_mut is the live server of the callback; no reference into it is live at this write (the shared `server` is not used again before it is rebound below)
unsafe { (*server_mut).login_attempts_ = 0 };
// SAFETY: server_mut is still the live server; the writes above are finished, so a fresh shared reference does not overlap any `&mut`
let server: &tr_rpc_server = unsafe { &*server_mut };
//|
//|     auto const* const uri = evhttp_request_get_uri(req);
// SAFETY: req is the live evhttp_request of the callback; the URI string is owned by req
let uri = unsafe { evhttp_request_get_uri(req) };
//|     auto const uri_sv = std::string_view{ uri };
// SAFETY: uri was returned by evhttp_request_get_uri for the live req: NUL-terminated and owned by req, alive for the callback; the slice is only read
let uri_sv: &[u8] = unsafe { CStr::from_ptr(uri) }.to_bytes(); // [deviation: rpc_server.150]
//|     auto const location = tr_strv_starts_with(uri_sv, server->url()) ? uri_sv.substr(std::size(server->url())) : ""sv;
let location: &[u8] = if tr_strv_starts_with__2(uri_sv, server.url().as_slice()) { &uri_sv[server.url().len()..] } else { &[] };
//|
//|     if (std::empty(location) || location == "web"sv)
//|     {
if location.is_empty() || location == &b"web"[..] {
//|         auto const new_location = fmt::format("{:s}web/", server->url());
let mut new_location: Vec<u8> = server.url().clone();
new_location.extend_from_slice(b"web/"); // [deviation: rpc_server.152]
//|         evhttp_add_header(output_headers, "Location", new_location.c_str());
let mut new_location_nul = new_location.clone();
new_location_nul.push(0); // [deviation: rpc_server.153]
// SAFETY: output_headers belongs to the live req; new_location_nul is a NUL-terminated Vec that outlives the call and libevent copies the value
unsafe { evhttp_add_header(output_headers, c"Location".as_ptr(), new_location_nul.as_ptr() as *const c_char) };
//|         send_simple_response(req, HTTP_MOVEPERM, nullptr);
send_simple_response(req, HTTP_MOVEPERM, std::ptr::null());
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
// SAFETY: remote_host was filled in by evhttp_connection_get_peer above and is a NUL-terminated string owned by the connection, alive for the callback; it is only read
tr_logAddWarn!(shim::fmt_runtime(__!(b"Rejected request from {host} (Host not whitelisted)"), &[("host", &shim::B(unsafe { CStr::from_ptr(remote_host) }.to_bytes()) as &dyn Display)])); // [deviation: rpc_server.151]
//|         send_simple_response(req, 421, Body);
send_simple_response(req, 421, Body.as_ptr());
//|     }
//| #ifdef REQUIRE_SESSION_ID
// [no-equivalent: #ifdef REQUIRE_SESSION_ID (defined at upstream line 60): branch kept]
//|     else if (!test_session_id(server, req))
//|     {
} else if !test_session_id(server, req) {
//|         auto const session_id = std::string{ server->session->sessionId() };
// SAFETY: server.session is the live session that owns this server; sessionId() is read and copied into a Vec before any other session call
let session_id: Vec<u8> = unsafe { (*server.session).sessionId() }.to_vec();
let mut session_id_nul = session_id.clone();
session_id_nul.push(0); // [deviation: rpc_server.153]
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
let body: Vec<u8> = shim::fmt_runtime(__!(b"<p>Your request had an invalid session_id header.</p><p>To fix this, follow these steps:<ol><li> When reading a response, get its X-Transmission-Session-Id header and remember it<li> Add the updated header to your outgoing requests<li> When you get this 409 error message, resend your request with the updated header</ol></p><p>This requirement has been added to help prevent <a href=\"https://en.wikipedia.org/wiki/Cross-site_request_forgery\">CSRF</a> attacks.</p><p><code>{header}: {session_id}</code></p>"), &[("header", &shim::B(b"X-Transmission-Session-Id") as &dyn Display), ("session_id", &shim::B(&session_id[..]) as &dyn Display)]); // [deviation: rpc_server.151]
//|         evhttp_add_header(output_headers, TR_RPC_SESSION_ID_HEADER, session_id.c_str());
// SAFETY: output_headers belongs to the live req; session_id_nul is a NUL-terminated Vec that outlives the call and libevent copies the value
unsafe { evhttp_add_header(output_headers, c"X-Transmission-Session-Id".as_ptr(), session_id_nul.as_ptr() as *const c_char) };
//|         evhttp_add_header(output_headers, TR_RPC_RPC_VERSION_HEADER, std::data(TrRpcVersionSemver));
let mut version_nul: Vec<u8> = TrRpcVersionSemver.as_bytes().to_vec();
version_nul.push(0); // [deviation: rpc_server.153]
// SAFETY: output_headers belongs to the live req; version_nul is a NUL-terminated Vec that outlives the call and libevent copies the value
unsafe { evhttp_add_header(output_headers, c"X-Transmission-Rpc-Version".as_ptr(), version_nul.as_ptr() as *const c_char) };
//|         send_simple_response(req, 409, body.c_str());
let mut body_nul = body.clone();
body_nul.push(0); // [deviation: rpc_server.153]
send_simple_response(req, 409, body_nul.as_ptr() as *const c_char);
//|     }
//| #endif
// [no-equivalent: #endif]
//|     else if (tr_strv_starts_with(location, "rpc"sv))
//|     {
} else if tr_strv_starts_with__2(location, b"rpc") {
//|         handle_rpc(req, server);
handle_rpc(req, server_mut);
//|     }
//|     else
//|     {
} else {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Unknown URI from {host}: '{uri}'")),
//|                 fmt::arg("host", remote_host),
//|                 fmt::arg("uri", uri_sv)));
// SAFETY: remote_host was filled in by evhttp_connection_get_peer above and is a NUL-terminated string owned by the connection, alive for the callback; it is only read
tr_logAddWarn!(shim::fmt_runtime(__!(b"Unknown URI from {host}: '{uri}'"), &[("host", &shim::B(unsafe { CStr::from_ptr(remote_host) }.to_bytes()) as &dyn Display), ("uri", &shim::B(uri_sv) as &dyn Display)])); // [deviation: rpc_server.151]
//|         send_simple_response(req, HTTP_NOTFOUND, uri);
send_simple_response(req, HTTP_NOTFOUND, uri);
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
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't set RPC socket mode to {mode}, defaulting to 0755"), &[("mode", &shim::B(mode_text.as_bytes()) as &dyn Display)])); // [deviation: rpc_server.151]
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
pub fn rpc_server_start_retry(server: *mut tr_rpc_server) -> milliseconds {
//|     if (!server->start_retry_timer)
//|     {
// SAFETY: server is the live tr_rpc_server pointer passed by the caller; only the start_retry_timer field is read and no reference to it is kept
if unsafe { (*server).start_retry_timer.is_none() } {
//|         server->start_retry_timer = server->session->timerMaker().create([server]() { start_server(server); });
// SAFETY: server and its session are live (the session owns the server); the closure captures only the raw server pointer, and the timer it is stored in is a field of the server, so it is dropped no later than the server
unsafe { (*server).start_retry_timer = (*(*server).session).timerMaker().create__2(Box::new(move || unsafe { start_server(server) })) };
//|     }
}
//|
//|     ++server->start_retry_counter;
// SAFETY: server is live; plain integer field update with no reference into the server held
unsafe { (*server).start_retry_counter += 1 };
//|     auto const interval = std::min(ServerStartRetryDelayIncrement * server->start_retry_counter, ServerStartRetryMaxDelay);
// SAFETY: server is live; plain integer field read
let increment_ms: i64 = ServerStartRetryDelayIncrement.count() * i64::from(unsafe { (*server).start_retry_counter });
let interval: milliseconds = milliseconds(std::cmp::min(increment_ms, ServerStartRetryMaxDelay.count())); // [deviation: rpc_server.157]
//|     server->start_retry_timer->start_single_shot(std::chrono::duration_cast<std::chrono::milliseconds>(interval));
// SAFETY: server is live; the timer was created above when it was absent, so the Option is Some; start_single_shot only schedules the timer
unsafe { (*server).start_retry_timer.as_mut().unwrap().start_single_shot(duration_cast::<milliseconds>(interval)) };
//|     return interval;
return interval;
//| }
}
//|
//| void rpc_server_start_retry_cancel(tr_rpc_server* server)
//| {
pub fn rpc_server_start_retry_cancel(server: *mut tr_rpc_server) {
//|     server->start_retry_timer.reset();
// [deviation: rpc_server.260] BUG-16a (A05-B7): the retry timer is stopped, not dropped: this runs inside that timer's own callback (start_server succeeded), and dropping the running timer would free the executing closure; the timer is dropped with the server
// SAFETY: server is live; the timer is only stopped (no reference into it is kept), so it stays valid even while its own callback is running
if let Some(t) = unsafe { (*server).start_retry_timer.as_mut() } {
    t.stop();
}
//|     server->start_retry_counter = 0;
// SAFETY: server is live; plain integer field write
unsafe { (*server).start_retry_counter = 0 };
//| }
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
fn start_server(server: *mut tr_rpc_server) {
//|     if (server->httpd)
//|     {
//|         return;
//|     }
    // SAFETY: server is the live tr_rpc_server pointer the caller (start_server) was queued with; only the httpd handle is read
    if unsafe { !(*server).httpd.get().is_null() } {
        return;
    }
//|
    // [deviation: rpc_server.265] BUG-21 (A05-B6): a fresh liveness flag per start; replies to requests of an earlier start stay dead
    // SAFETY: server is live; plain field write with no reference into the server held
    unsafe { (*server).alive_ = std::rc::Rc::new(std::cell::Cell::new(true)) };
//|     auto* const base = server->session->event_base();
    // SAFETY: server and its session are live; event_base() returns the session's own event_base, which outlives the server
    let base = unsafe { (*(*server).session).event_base() };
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
    // SAFETY: server is live; get_bind_address only reads fields and returns an owned Vec
    let address = unsafe { (*server).get_bind_address() };
//|     auto const port = server->port();
    // SAFETY: server is live; port() only reads a field
    let port = unsafe { (*server).port() };
//|
//|     bool const success = server->bind_address_->is_unix_addr() ?
//|         bindUnixSocket(base, httpd, address.c_str(), server->settings().socket_mode) :
//|         (tr_evhttp_bind_socket(httpd, address.c_str(), port.host()) != -1);
    let address_c = address.c_str();
    // SAFETY: server is live; bind_address_ is Some since the constructor
    let success = if unsafe { (*server).bind_address_.as_ref().unwrap().is_unix_addr() } {
        // SAFETY: base and httpd are live as above; address_c is a NUL-terminated Vec that outlives the call; server is live and only socket_mode is read
        unsafe { bindUnixSocket(base, httpd, address_c.as_ptr(), (*server).settings().socket_mode) }
    } else {
        // SAFETY: httpd is live as above; address_c is a NUL-terminated Vec that outlives the call
        unsafe { tr_evhttp_bind_socket(httpd, address_c.as_ptr(), port.host()) != -1 }
    };
//|
//|     auto const addr_port_str = server->bind_address_->to_string(port);
    // SAFETY: server is live; bind_address_ is Some since the constructor
    let addr_port_str = unsafe { (*server).bind_address_.as_ref().unwrap().to_string(port) };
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
        // SAFETY: server is live; plain integer field read
        if unsafe { (*server).start_retry_counter } < ServerStartRetryCount {
//|             auto const retry_delay = rpc_server_start_retry(server);
            // SAFETY: server is live; rpc_server_start_retry takes the raw pointer and no reference into the server is held here
            let retry_delay = unsafe { rpc_server_start_retry(server) };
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
        // SAFETY: httpd is the live evhttp created above; handle_request has the evhttp generic-callback signature and server is the live server, which outlives httpd (stop_server resets httpd before the server goes away)
        unsafe { tr_libevent_sys::evhttp_set_gencb(httpd, Some(handle_request), server as *mut c_void) };
//|         server->httpd.reset(httpd);
        // SAFETY: httpd is the evhttp created above and is handed over to server.httpd, which frees it exactly once through evhttp_unique_ptr; no other owner exists
        unsafe { (*server).httpd.reset(httpd) };
//|
//|         tr_logAddInfo(
//|             fmt::format(
//|                 fmt::runtime(_("Listening for RPC and Web requests on '{address}'")),
//|                 fmt::arg("address", addr_port_str)));
        tr_logAddInfo!(shim::fmt_runtime(__!(b"Listening for RPC and Web requests on '{address}'"), &[("address", &shim::B(&addr_port_str) as &dyn std::fmt::Display)])); // [deviation: rpc_server.151]
//|     }
    }
//|
//|     rpc_server_start_retry_cancel(server);
    rpc_server_start_retry_cancel(server);
//| }
}
//|
//| void stop_server(tr_rpc_server* server)
//| {
fn stop_server(server: *mut tr_rpc_server) {
//|     auto const lock = server->session->unique_lock();
    // SAFETY: server and its session are live; the returned lock guard holds the session mutex for this function's scope
    let lock = unsafe { tr_session::unique_lock((*server).session) };
//|
    // [deviation: rpc_server.265] BUG-21 (A05-B6): pending reply closures must not touch the requests or the server freed below
    // SAFETY: server is live; the flag is a plain Cell
    unsafe { (*server).alive_.set(false) };
//|     rpc_server_start_retry_cancel(server);
    rpc_server_start_retry_cancel(server);
//|
//|     auto& httpd = server->httpd;
//|     if (!httpd)
//|     {
//|         return;
//|     }
    // SAFETY: server is live; only the httpd handle is read
    if unsafe { (*server).httpd.get().is_null() } {
        return;
    }
//|
//|     auto const address = server->get_bind_address();
    // SAFETY: server is live; get_bind_address only reads fields and returns an owned Vec
    let address = unsafe { (*server).get_bind_address() };
//|
//|     httpd.reset();
    // SAFETY: server is live; reset frees the old evhttp exactly once through evhttp_unique_ptr, and the address was copied out before so nothing borrows from the freed object
    unsafe { (*server).httpd.reset(std::ptr::null_mut()) };
//|
//|     if (server->bind_address_->is_unix_addr())
//|     {
    // SAFETY: server is live; bind_address_ is Some since the constructor
    if unsafe { (*server).bind_address_.as_ref().unwrap().is_unix_addr() } {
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
    // SAFETY: server is live; bind_address_ is Some since the constructor
    let addr_port_str = unsafe { (*server).bind_address_.as_ref().unwrap().to_string((*server).port()) };
    tr_logAddInfo!(shim::fmt_runtime(__!(b"Stopped listening for RPC and Web requests on '{address}'"), &[("address", &shim::B(&addr_port_str) as &dyn std::fmt::Display)])); // [deviation: rpc_server.151]
//| }
}
//|
//| void restart_server(tr_rpc_server* const server)
//| {
fn restart_server(server: *mut tr_rpc_server) {
//|     if (server->is_enabled())
//|     {
    // SAFETY: server is live; is_enabled() only reads a settings field
    if unsafe { (*server).is_enabled() } {
//|         stop_server(server);
        stop_server(server);
//|         start_server(server);
        start_server(server);
//|     }
    }
//| }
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
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Added '{entry}' to host whitelist"), &[("entry", &shim::B(item) as &dyn std::fmt::Display)])); // [deviation: rpc_server.151]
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
        self.settings_.is_enabled = is_enabled;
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
        let this = self as *mut tr_rpc_server;
        // SAFETY: session is live; run_in_session_thread takes the raw pointer, and the closure only uses the raw `this` (D-111(a))
        unsafe {
            tr_session::run_in_session_thread(
                self.session,
                move || {
                    // SAFETY: `this` is the raw server pointer taken from `&mut self` before the call; the closure runs on the session thread (D-111(a)) while the session still owns the server, and no reference into the server is live here
                    if !unsafe { (*this).settings_.is_enabled } {
                        stop_server(this);
                    } else {
                        start_server(this);
                    }
                },
                (),
            )
        };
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
        if self.settings_.port == port {
            return;
        }
//|
//|     settings_.port = port;
        self.settings_.port = port;
//|
//|     if (is_enabled())
//|     {
        if self.is_enabled() {
//|         session->run_in_session_thread(&restart_server, this);
            // SAFETY: session is live; the raw pointer form is passed (D-111(a))
            unsafe { tr_session::run_in_session_thread(self.session, restart_server, (self as *mut tr_rpc_server,)) };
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
        self.settings_.url = url.to_vec();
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
        self.settings_.whitelist_str = whitelist.to_vec();
        self.whitelist_c_ = nul_terminated_copy(&self.settings_.whitelist_str); // [deviation: rpc_server.251]
//|     whitelist_ = parse_whitelist(whitelist);
        self.whitelist_ = parse_whitelist(whitelist);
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
        self.settings_.username = username.to_vec();
        self.username_c_ = nul_terminated_copy(&self.settings_.username); // [deviation: rpc_server.251]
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
        self.settings_.salted_password = if is_salted { password.to_vec() } else { tr_ssha1(password) };
        self.salted_password_c_ = nul_terminated_copy(&self.settings_.salted_password); // [deviation: rpc_server.251]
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
        self.settings_.authentication_required = enabled;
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
        return self.bind_address_.as_ref().unwrap().to_string(tr_port::default());
//| }
    }
}
//|
//| void tr_rpc_server::set_anti_brute_force_enabled(bool enabled) noexcept
//| {
impl tr_rpc_server {
    pub fn set_anti_brute_force_enabled(&mut self, enabled: bool) {
//|     settings_.is_anti_brute_force_enabled = enabled;
        self.settings_.is_anti_brute_force_enabled = enabled;
//|
//|     if (!enabled)
//|     {
        if !enabled {
//|         login_attempts_ = 0;
            self.login_attempts_ = 0;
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
    // `this` escapes in the constructor (load() queues start_server with it): R4.8 / D-046 Box form
    pub fn new(session_in: *mut tr_session, settings: tr_rpc_server__Settings) -> Box<Self> {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            salted_password_c_: vec![0],
            username_c_: vec![0],
            whitelist_c_: vec![0],
            start_retry_counter: 0,
            login_attempts_: 0,
            session: session_in,
            httpd: evhttp_unique_ptr::default(),
            start_retry_timer: None,
            alive_: std::rc::Rc::new(std::cell::Cell::new(false)),
            bind_address_: Some(Box::new(tr_rpc_address::new())),
            web_client_dir_: tr_getWebClientDir(session_in),
            whitelist_: Vec::new(),
            host_whitelist_: Vec::new(),
            settings_: Default::default(),
            // SAFETY: libdeflate_alloc_compressor has no preconditions (DeflateLevel is a valid level); the result is owned by LibdeflateCompressor and freed once in its Drop
            compressor: LibdeflateCompressor(unsafe { libdeflate_alloc_compressor(DeflateLevel) }),
        }));
//|     load(std::move(settings));
        // SAFETY: this_ptr is the live, uniquely owned heap allocation just created; the `&mut` of load ends before start() queues the raw pointer, and the box is rebuilt from the same pointer below
        unsafe {
            if (*this_ptr).load(settings) {
                (*this_ptr).start();
            }
        }
        // SAFETY: this_ptr came from Box::into_raw above and is not used afterwards; the Box is rebuilt exactly once from it and returned (D-046)
        unsafe { Box::from_raw(this_ptr) }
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
        self.settings_ = settings;
//|
//|     if (!tr_strv_ends_with(settings_.url, '/'))
//|     {
        if !tr_strv_ends_with__2(&self.settings_.url, b'/') {
//|         settings_.url = fmt::format("{:s}/", settings_.url);
            // [deviation: rpc_server.206] fmt::format("{:s}/") becomes bformat!
            self.settings_.url = bformat!("{}/", shim::B(&self.settings_.url));
//|     }
        }
//|
//|     host_whitelist_ = parse_whitelist(settings_.host_whitelist_str);
        self.host_whitelist_ = parse_whitelist(&self.settings_.host_whitelist_str);
//|     set_password_enabled(settings_.authentication_required);
        self.set_password_enabled(self.settings_.authentication_required);
//|     set_whitelist(settings_.whitelist_str);
        // [deviation: rpc_server.207] the stored value is cloned before each setter call (the setter takes &mut self; the C++ view is copied)
        let whitelist_str = self.settings_.whitelist_str.clone();
        self.set_whitelist(&whitelist_str);
//|     set_username(settings_.username);
        let username = self.settings_.username.clone();
        self.set_username(&username);
//|     set_password(settings_.salted_password);
        let salted_password = self.settings_.salted_password.clone();
        self.set_password(&salted_password);
//|
//|     if (!bind_address_->from_string(settings_.bind_address_str))
//|     {
        if !self.bind_address_.as_mut().unwrap().from_string(&self.settings_.bind_address_str) {
//|         // NOTE: bind_address_ is default initialized to INADDR_ANY
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_(
//|                     "The '{key}' setting is '{value}' but must be an IPv4 or IPv6 address or a Unix socket path. Using default value '0.0.0.0'")),
//|                 fmt::arg("key", tr_quark_get_string_view(TR_KEY_rpc_bind_address)),
//|                 fmt::arg("value", settings_.bind_address_str)));
            tr_logAddWarn!(shim::fmt_runtime(__!(b"The '{key}' setting is '{value}' but must be an IPv4 or IPv6 address or a Unix socket path. Using default value '0.0.0.0'"), &[("key", &shim::B(tr_quark_get_string_view(TR_KEY_rpc_bind_address)) as &dyn std::fmt::Display), ("value", &shim::B(&self.settings_.bind_address_str) as &dyn std::fmt::Display)])); // [deviation: rpc_server.151]
//|     }
        }
//|
//|     if (bind_address_->is_unix_addr())
//|     {
        if self.bind_address_.as_ref().unwrap().is_unix_addr() {
//|         set_whitelist_enabled(false);
            self.set_whitelist_enabled(false);
//|         settings_.is_host_whitelist_enabled = false;
            self.settings_.is_host_whitelist_enabled = false;
//|     }
        }
//|     if (this->is_enabled())
//|     {
        if self.is_enabled() {
//|         auto const rpc_uri = bind_address_->to_string(port()) + settings_.url;
            let mut rpc_uri = self.bind_address_.as_ref().unwrap().to_string(self.port());
            rpc_uri.extend_from_slice(&self.settings_.url);
//|         tr_logAddInfo(fmt::format(fmt::runtime(_("Serving RPC and Web requests on {address}")), fmt::arg("address", rpc_uri)));
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Serving RPC and Web requests on {address}"), &[("address", &shim::B(&rpc_uri) as &dyn std::fmt::Display)])); // [deviation: rpc_server.151]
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
        if !self.web_client_dir_.is_empty() {
//|         tr_logAddInfo(
//|             fmt::format(fmt::runtime(_("Serving RPC and Web requests from '{path}'")), fmt::arg("path", web_client_dir_)));
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Serving RPC and Web requests from '{path}'"), &[("path", &shim::B(&self.web_client_dir_) as &dyn std::fmt::Display)])); // [deviation: rpc_server.151]
//|     }
        }
        want_start
//| }
    }
}
impl tr_rpc_server {
    // [deviation: rpc_server.266] BUG-21 (A05-B8): the `session->run_in_session_thread(start_server, this)` of load, run by the caller after load returned true
    pub fn start(&mut self) {
        let this = self as *mut tr_rpc_server;
        // SAFETY: session is live; the raw pointer form is passed, derived from `&mut self` (D-111(a)), and start_server only uses it
        unsafe { tr_session::run_in_session_thread(self.session, start_server, (this,)) };
    }
}
//|
//| tr_rpc_server::~tr_rpc_server()
//| {
impl Drop for tr_rpc_server {
    fn drop(&mut self) {
//|     stop_server(this);
        stop_server(self as *mut tr_rpc_server);
//| }
    }
}

#[cfg(test)]
mod bug21_tests {
    use super::*;

    // a server without a session or a listener: enough for the setters and the log
    fn bare_server() -> tr_rpc_server {
        tr_rpc_server {
            salted_password_c_: vec![0],
            username_c_: vec![0],
            whitelist_c_: vec![0],
            start_retry_counter: 0,
            login_attempts_: 0,
            session: std::ptr::null_mut(),
            httpd: evhttp_unique_ptr::default(),
            start_retry_timer: None,
            alive_: std::rc::Rc::new(std::cell::Cell::new(false)),
            bind_address_: Some(Box::new(tr_rpc_address::new())),
            web_client_dir_: Vec::new(),
            whitelist_: Vec::new(),
            host_whitelist_: Vec::new(),
            settings_: Default::default(),
            // SAFETY: libdeflate_alloc_compressor has no preconditions; the guard frees it once.
            compressor: LibdeflateCompressor(unsafe { libdeflate_alloc_compressor(DeflateLevel) }),
        }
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
        tr_logSetLevel(TR_LOG_DEBUG);
        tr_logSetQueueEnabled(true);
        // never dropped: stop_server would reach for the (null) session
        let mut server = std::mem::ManuallyDrop::new(bare_server());
        tr_logFreeQueue(tr_logGetQueue());
        server.set_password(b"hunter2-bug21");
        let hash = server.settings_.salted_password.clone();
        assert!(!hash.is_empty());
        let queue = tr_logGetQueue();
        let mut leaked = false;
        let mut seen = 0;
        let mut node = queue;
        while !node.is_null() {
            // SAFETY: node walks the list just returned by tr_logGetQueue, which owns the entries until tr_logFreeQueue below.
            let m = unsafe { &*node };
            seen += 1;
            if m.message.windows(hash.len()).any(|w| w == hash.as_slice()) {
                leaked = true;
            }
            node = m.next;
        }
        tr_logFreeQueue(queue);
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
        // SAFETY: a fresh base and evhttp, freed below in the reverse order.
        let (base, httpd) = unsafe {
            let base = event_base_new();
            (base, evhttp_new(base))
        };
        let ok = bindUnixSocket(base, httpd, path.as_ptr(), 0o750);
        let truncated_exists = truncated.exists();
        // SAFETY: httpd and base are the objects created above and are freed once.
        unsafe {
            evhttp_free(httpd);
            event_base_free(base);
        }
        let _ = std::fs::remove_file(&truncated);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!ok, "an over-long unix socket path was accepted");
        assert!(!truncated_exists, "a socket was bound at the truncated path");
    }
}
