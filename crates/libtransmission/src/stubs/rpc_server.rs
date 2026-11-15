// FORWARD-STUB (D-022): libtransmission/rpc-server.h, rpc-server.cc; replaced by the translation in wave 5 (5g)
// [deviation: rpc_server.001]
use crate::net::*;
use crate::session::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;

#[derive(Default)]
pub struct tr_rpc_server__Settings {}

impl tr_rpc_server__Settings {
    pub fn new() -> Self {
        unimplemented!("forward stub: tr_rpc_server::Settings::new")
    }
    pub fn new__2(src: &tr_variant) -> Self {
        unimplemented!("forward stub: tr_rpc_server::Settings::new__2")
    }
    pub fn save(&self) -> tr_variant__Map {
        unimplemented!("forward stub: tr_rpc_server::Settings::save")
    }
}

pub struct tr_rpc_server {}

impl tr_rpc_server {
    pub fn new(session: *mut tr_session, settings: tr_rpc_server__Settings) -> Self {
        unimplemented!("forward stub: tr_rpc_server::new")
    }
    pub fn load(&mut self, settings: tr_rpc_server__Settings) {
        unimplemented!("forward stub: tr_rpc_server::load")
    }
    pub fn settings(&self) -> &tr_rpc_server__Settings {
        unimplemented!("forward stub: tr_rpc_server::settings")
    }
    pub fn port(&self) -> tr_port {
        unimplemented!("forward stub: tr_rpc_server::port")
    }
    pub fn set_port(&mut self, port: tr_port) {
        unimplemented!("forward stub: tr_rpc_server::set_port")
    }
    pub fn is_enabled(&self) -> bool {
        unimplemented!("forward stub: tr_rpc_server::is_enabled")
    }
    pub fn set_enabled(&mut self, is_enabled: bool) {
        unimplemented!("forward stub: tr_rpc_server::set_enabled")
    }
    pub fn is_whitelist_enabled(&self) -> bool {
        unimplemented!("forward stub: tr_rpc_server::is_whitelist_enabled")
    }
    pub fn set_whitelist_enabled(&mut self, enabled: bool) {
        unimplemented!("forward stub: tr_rpc_server::set_whitelist_enabled")
    }
    pub fn set_whitelist(&mut self, whitelist: &[u8]) {
        unimplemented!("forward stub: tr_rpc_server::set_whitelist")
    }
    pub fn whitelist_c_str(&self) -> *const std::ffi::c_char {
        unimplemented!("forward stub: tr_rpc_server::whitelist_c_str")
    }
    pub fn username_c_str(&self) -> *const std::ffi::c_char {
        unimplemented!("forward stub: tr_rpc_server::username_c_str")
    }
    pub fn set_username(&mut self, username: &[u8]) {
        unimplemented!("forward stub: tr_rpc_server::set_username")
    }
    pub fn is_password_enabled(&self) -> bool {
        unimplemented!("forward stub: tr_rpc_server::is_password_enabled")
    }
    pub fn set_password_enabled(&mut self, enabled: bool) {
        unimplemented!("forward stub: tr_rpc_server::set_password_enabled")
    }
    pub fn get_salted_password_c_str(&self) -> *const std::ffi::c_char {
        unimplemented!("forward stub: tr_rpc_server::get_salted_password_c_str")
    }
    pub fn set_password(&mut self, password: &[u8]) {
        unimplemented!("forward stub: tr_rpc_server::set_password")
    }
    pub fn set_anti_brute_force_limit(&mut self, limit: i32) {
        unimplemented!("forward stub: tr_rpc_server::set_anti_brute_force_limit")
    }
    pub fn get_anti_brute_force_limit(&self) -> usize {
        unimplemented!("forward stub: tr_rpc_server::get_anti_brute_force_limit")
    }
    pub fn set_anti_brute_force_enabled(&mut self, enabled: bool) {
        unimplemented!("forward stub: tr_rpc_server::set_anti_brute_force_enabled")
    }
    pub fn is_anti_brute_force_enabled(&self) -> bool {
        unimplemented!("forward stub: tr_rpc_server::is_anti_brute_force_enabled")
    }
}
