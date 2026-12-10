//! Timing-hardening regressions: shutdown truthfulness, stalled adds, NTP jumps, metadata.
//!
//! `DhtTable` and `WebseedState` are crate-private, so DHT/webseed clock behaviour stays
//! covered by their unit tests; here the engine is exercised black-box via its handle.
#![forbid(unsafe_code)]

#[path = "timing_chaos_clocks/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

#[path = "timing_chaos_clocks/flush.rs"]
mod flush;

#[path = "timing_chaos_clocks/stall.rs"]
mod stall;

#[path = "timing_chaos_clocks/clocks.rs"]
mod clocks;
