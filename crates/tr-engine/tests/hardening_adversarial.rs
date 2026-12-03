#![forbid(unsafe_code)]
//! Adversarial hardening scenarios: troll peers, slow uploaders, handshake floods,
//! lazy metadata, resets, and address-policy rejection.

use std::error::Error;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[path = "hardening_adversarial/addr_policy.rs"]
mod addr_policy;
#[path = "hardening_adversarial/engine_rst.rs"]
mod engine_rst;
#[path = "hardening_adversarial/handshakes.rs"]
mod handshakes;
#[path = "hardening_adversarial/magnet.rs"]
mod magnet;
#[path = "hardening_adversarial/peer_uploads.rs"]
mod peer_uploads;
#[path = "hardening_adversarial/strikes.rs"]
mod strikes;
#[path = "hardening_adversarial/upload_credit.rs"]
mod upload_credit;
#[path = "hardening_adversarial/utp_isolation.rs"]
mod utp_isolation;
#[path = "hardening_adversarial/utp_pair.rs"]
mod utp_pair;
#[path = "hardening_adversarial/utp_throughput.rs"]
mod utp_throughput;
