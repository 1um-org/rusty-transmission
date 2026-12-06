#![forbid(unsafe_code)]

pub mod common;

#[path = "hardening_daemon/boot.rs"]
mod boot;
#[path = "hardening_daemon/memleak_daemon.rs"]
mod memleak_daemon;
#[path = "hardening_daemon/rpc_access.rs"]
mod rpc_access;
#[path = "hardening_daemon/rpc_limits.rs"]
mod rpc_limits;
#[path = "hardening_daemon/sighup.rs"]
mod sighup;
#[path = "hardening_daemon/support.rs"]
mod support;
#[path = "hardening_daemon/watch.rs"]
mod watch;
