//! Timing-hardening regression tests: upload layout cache, move-time faults, completion, verify.
#![forbid(unsafe_code)]

#[path = "timing_transfer_a/common.rs"]
mod common;

#[path = "timing_transfer_b/seed.rs"]
mod seed;

#[path = "timing_transfer_b/complete.rs"]
mod complete;
