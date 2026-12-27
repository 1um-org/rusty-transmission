use std::net::SocketAddr;
use std::time::Instant;

use super::*;
use crate::net::udp_mux::UdpTx;
use crate::seams::EnvMode;

#[test]
fn udp_tracker_blocks_private_target_under_ssrf_policy() -> Result<(), Box<dyn std::error::Error>> {
    let profile = PrivacyProfile::UpstreamCompat;
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(profile, Some(false), false, 9091, &env)?;
    let mut tracker = UdpTracker::default().with_ssrf(policy);
    let (tx, _rx) = UdpTx::channel();
    let mut rng = RngMode::Seeded(7);
    let options = UdpOptions {
        family: FamilyPolicy::default(),
        profile,
        proxied: false,
        now: Instant::now(),
    };
    let request = TrackerRequest::Scrape(vec![InfoHash::from_bytes([1; 20])]);
    let target: SocketAddr = "127.0.0.1:6969".parse()?;
    assert!(
        tracker
            .begin(&tx, &mut rng, target, request, options)
            .is_err()
    );
    Ok(())
}
