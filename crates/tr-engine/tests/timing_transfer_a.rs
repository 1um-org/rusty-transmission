//! Timing-hardening regression tests: verify -> Started, disk flush tail, move failures.
#![forbid(unsafe_code)]

#[path = "timing_transfer_a/common.rs"]
mod common;

#[path = "timing_transfer_a/announce.rs"]
mod announce;

#[path = "timing_transfer_a/reloc.rs"]
mod reloc;

#[path = "timing_transfer_a/webseed.rs"]
mod webseed;
