//! Hardening chaos suite: engine resilience against disk, clock, and boot faults.
#![forbid(unsafe_code)]

#[path = "hardening_chaos/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

#[path = "hardening_chaos/boot.rs"]
mod boot;

#[path = "hardening_chaos/clock.rs"]
mod clock;

#[path = "hardening_chaos/enospc.rs"]
mod enospc;

#[path = "hardening_chaos/cache.rs"]
mod cache;

#[path = "hardening_chaos/dnd.rs"]
mod dnd;

#[path = "hardening_chaos/dnd_peer.rs"]
mod dnd_peer;

#[path = "hardening_chaos/memleak_session.rs"]
mod memleak_session;
