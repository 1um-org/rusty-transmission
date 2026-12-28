//! Discovery policy shared by DHT, LPD, and tracker integration.

pub mod announcer;
pub mod blocklist;
mod blocklist_telemetry;
pub mod dht;
mod dht_krpc;
mod dht_maint;
mod dht_peers;
mod dht_persist;
mod dht_search;
mod dht_table;
mod dht_telemetry;
pub mod lpd;
pub mod natpmp;
pub mod portmap;
pub mod telemetry;
#[path = "announcer/tracker_error.rs"]
mod tracker_error;
pub use tracker_error::TrackerErrorKind;
pub mod tracker_http;
pub mod tracker_udp;
pub mod upnp;

#[cfg(test)]
mod dht_bootstrap_tests;
#[cfg(test)]
mod dht_tests;
#[cfg(test)]
mod lpd_portmap_tests;
#[cfg(test)]
mod tracker_tests;

use std::net::{IpAddr, SocketAddr};

use tr_codec::InfoHash;

use crate::net::bind::BindAddresses;
use crate::net::{FamilyPolicy, IpFamily};
use crate::seams::PrivacyProfile;

/// A batch of peers found by DHT for one torrent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DhtEvent {
    pub info_hash: InfoHash,
    pub peers: Vec<SocketAddr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscoveryToggles {
    pub dht: bool,
    pub lpd: bool,
    pub portmap: bool,
    pub cookies: bool,
}

impl DiscoveryToggles {
    pub const fn defaults_for(profile: PrivacyProfile) -> Self {
        let enabled = !profile.is_strict();
        Self {
            dht: enabled,
            lpd: enabled,
            portmap: enabled,
            cookies: enabled,
        }
    }
}

impl Default for DiscoveryToggles {
    fn default() -> Self {
        Self::defaults_for(PrivacyProfile::UpstreamCompat)
    }
}

/// Effective discovery settings and per-torrent BEP 27 gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscoveryPolicy {
    profile: PrivacyProfile,
    binds: BindAddresses,
    enabled: DiscoveryToggles,
}

impl DiscoveryPolicy {
    pub fn new(profile: PrivacyProfile, binds: BindAddresses, requested: DiscoveryToggles) -> Self {
        let mut enabled = if profile.is_strict() && !binds.has_explicit_interface() {
            DiscoveryToggles {
                dht: profile.allows_unbound_dht() && requested.dht,
                ..DiscoveryToggles::defaults_for(profile)
            }
        } else {
            requested
        };
        if profile.is_strict() {
            enabled.cookies = false;
        }
        Self {
            profile,
            binds,
            enabled,
        }
    }

    pub(super) const fn profile(self) -> PrivacyProfile {
        self.profile
    }

    pub(super) fn bind_address(self, family: IpFamily) -> Option<IpAddr> {
        self.binds.addr(family, 0).map(|addr| addr.ip())
    }

    pub const fn enabled(self) -> DiscoveryToggles {
        self.enabled
    }

    pub const fn family_policy(self) -> FamilyPolicy {
        self.binds.family_policy()
    }

    pub const fn binds(self) -> BindAddresses {
        self.binds
    }

    pub const fn settings_locked(self) -> bool {
        self.profile.is_strict()
    }

    pub fn blocklist_url(self, configured: &str) -> &str {
        if self.profile.is_strict() {
            ""
        } else {
            configured
        }
    }

    pub const fn allows_tracker_ip(self, family: IpFamily) -> bool {
        !self.profile.is_strict() && self.family_policy().allows(family)
    }

    pub fn allows_dht(self, private: bool, family: IpFamily) -> bool {
        let unbound = self.profile.allows_unbound_dht() && self.family_policy().allows(family);
        self.enabled.dht && !private && (unbound || self.allows_discovery_family(family))
    }

    pub fn allows_dht_port(self, private: bool, family: IpFamily) -> bool {
        self.allows_dht(private, family)
    }

    pub fn allows_lpd(self, private: bool, family: IpFamily) -> bool {
        self.enabled.lpd && !private && self.allows_discovery_family(family)
    }

    pub fn allows_portmap(self, family: IpFamily) -> bool {
        self.enabled.portmap && self.allows_discovery_family(family)
    }

    pub const fn allows_pex(self, private: bool, family: IpFamily) -> bool {
        !private && self.family_policy().allows(family)
    }

    /// Check before parsing an incoming metadata message.
    pub const fn allows_metadata(self, private: bool) -> bool {
        !private
    }

    fn allows_discovery_family(self, family: IpFamily) -> bool {
        self.family_policy().allows(family)
            && (!self.profile.is_strict()
                || match family {
                    IpFamily::V4 => self.binds.ipv4_explicit && !self.binds.ipv4.is_unspecified(),
                    IpFamily::V6 => {
                        self.binds.ipv6_explicit
                            && self
                                .binds
                                .ipv6
                                .is_some_and(|address| !address.is_unspecified())
                    }
                })
    }
}
