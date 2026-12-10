#![forbid(unsafe_code)]
//! Hardening: scale tests (10k torrents, 10 TiB torrents, 100k-file layouts).
//!
//! Wall-time bounds are deliberately generous (debug builds, loaded CI); they
//! exist to catch `O(N^2)` blowups and full-bitfield scans, not micro-regressions.

#[path = "hardening_scale/announcer.rs"]
mod announcer;
#[path = "hardening_scale/common.rs"]
mod common;
#[path = "hardening_scale/memleak_disk_groups.rs"]
mod memleak_disk_groups;
#[path = "hardening_scale/open_files.rs"]
mod open_files;
#[path = "hardening_scale/queue.rs"]
mod queue;
#[path = "hardening_scale/resume.rs"]
mod resume;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;
#[path = "hardening_scale/tib_refill.rs"]
mod tib_refill;
#[path = "hardening_scale/tib_view.rs"]
mod tib_view;
#[path = "hardening_scale/tib_wishlist.rs"]
mod tib_wishlist;
