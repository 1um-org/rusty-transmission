use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use tr_codec::CodecError;

use crate::error::EngineError;
use crate::seams::PrivacyProfile;

use super::bind::{BindAddresses, SocketOptions, bind_udp_std};
use super::{FamilyPolicy, IpFamily};

pub const IP_CHECK_INTERVAL_SECS: i64 = 30 * 60;
pub const IP_CHECK_RETRY_SECS: i64 = 30;
pub const IP_CHECK_V4_URL: &str = "https://ip4.transmissionbt.com/";
pub const IP_CHECK_V6_URL: &str = "https://ip6.transmissionbt.com/";

#[derive(Debug, Default)]
struct IpState {
    source: Option<IpAddr>,
    global: Option<IpAddr>,
    pending: Option<u64>,
    next_check_at: i64,
}

#[derive(Debug)]
pub struct IpCache {
    profile: PrivacyProfile,
    binds: BindAddresses,
    ipv4: IpState,
    ipv6: IpState,
    query_id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpQuery {
    pub family: IpFamily,
    pub url: &'static str,
    id: u64,
}

impl IpCache {
    pub fn new(profile: PrivacyProfile, binds: BindAddresses) -> Self {
        Self {
            profile,
            binds,
            ipv4: IpState::default(),
            ipv6: IpState::default(),
            query_id: 0,
        }
    }

    pub fn family_policy(&self) -> FamilyPolicy {
        let family = self.binds.family_policy();
        if self.profile.is_strict() && !self.binds.ipv6_explicit {
            FamilyPolicy::V4Only
        } else {
            family
        }
    }

    pub fn source_addr(&self, family: IpFamily) -> Result<Option<IpAddr>, EngineError> {
        self.require(family)?;
        Ok(self.state(family).source)
    }

    pub fn global_addr(&self, family: IpFamily) -> Result<Option<IpAddr>, EngineError> {
        self.require(family)?;
        Ok(self.state(family).global)
    }

    /// Cache a public address reported by a tracker or by the dedicated IP check.
    pub fn set_global_addr(&mut self, addr: IpAddr) -> Result<bool, EngineError> {
        let addr = addr.to_canonical();
        let family = IpFamily::of(addr);
        self.require(family)?;
        if !global_unicast(addr) {
            return Ok(false);
        }
        self.state_mut(family).global = Some(addr);
        Ok(true)
    }

    pub fn refresh_source(&mut self, family: IpFamily, now: i64) -> Result<IpAddr, EngineError> {
        self.require(family)?;
        let destination = match family {
            IpFamily::V4 => IpAddr::V4(Ipv4Addr::new(91, 121, 74, 28)),
            IpFamily::V6 => IpAddr::V6(Ipv6Addr::new(0x2001, 0x1890, 0x1112, 1, 0, 0, 0, 0x20)),
        };
        let result = self.probe_source(SocketAddr::new(destination, 6969));
        let state = self.state_mut(family);
        match result {
            Ok(addr) => {
                if state.source != Some(addr) {
                    *state = IpState {
                        source: Some(addr),
                        next_check_at: now,
                        ..IpState::default()
                    };
                }
                Ok(addr)
            }
            Err(error) => {
                *state = IpState {
                    next_check_at: now.saturating_add(IP_CHECK_RETRY_SECS),
                    ..IpState::default()
                };
                Err(error)
            }
        }
    }

    /// A UDP connect determines the local route without sending a datagram.
    pub fn probe_source(&self, destination: SocketAddr) -> Result<IpAddr, EngineError> {
        let family = IpFamily::of(destination.ip());
        self.require(family)?;
        let local = self.binds.addr(family, 0).ok_or_else(disabled)?;
        let socket = bind_udp_std(local, SocketOptions::default())?;
        socket.connect(destination)?;
        let source = socket.local_addr()?.ip();
        if source.is_unspecified() {
            return Err(
                io::Error::new(io::ErrorKind::AddrNotAvailable, "no UDP source address").into(),
            );
        }
        Ok(source)
    }

    pub fn query_url(&self, family: IpFamily) -> Result<&'static str, EngineError> {
        self.require(family)?;
        Ok(match family {
            IpFamily::V4 => IP_CHECK_V4_URL,
            IpFamily::V6 => IP_CHECK_V6_URL,
        })
    }

    /// Reserve at most one HTTP lookup per usable family. The session fetches the returned URL.
    pub fn begin_query(
        &mut self,
        family: IpFamily,
        now: i64,
    ) -> Result<Option<IpQuery>, EngineError> {
        let url = self.query_url(family)?;
        let state = self.state_mut(family);
        if state.next_check_at.saturating_sub(now) > IP_CHECK_INTERVAL_SECS {
            state.next_check_at = now;
        }
        if state.source.is_none() || state.pending.is_some() || now < state.next_check_at {
            return Ok(None);
        }
        self.query_id = self
            .query_id
            .checked_add(1)
            .ok_or_else(|| io::Error::other("IP query ID space exhausted"))?;
        let id = self.query_id;
        self.state_mut(family).pending = Some(id);
        Ok(Some(IpQuery { family, url, id }))
    }

    /// Drop an in-flight lookup so a rebind or finished actor can start a fresh one.
    pub fn abort_pending(&mut self, query: IpQuery) {
        let state = self.state_mut(query.family);
        if state.pending == Some(query.id) {
            state.pending = None;
        }
    }

    pub fn finish_query(
        &mut self,
        query: IpQuery,
        status: u16,
        body: &[u8],
        now: i64,
    ) -> Result<Option<IpAddr>, EngineError> {
        self.require(query.family)?;
        let state = self.state_mut(query.family);
        if state.pending != Some(query.id) {
            return Ok(None);
        }
        let result = parse_global_response(query.family, status, body);
        state.pending = None;
        state.global = result.as_ref().ok().copied();
        let interval = if result.is_ok() {
            IP_CHECK_INTERVAL_SECS
        } else {
            IP_CHECK_RETRY_SECS
        };
        state.next_check_at = now.saturating_add(interval);
        Ok(Some(result?))
    }

    fn require(&self, family: IpFamily) -> Result<(), EngineError> {
        if self.profile.is_strict() {
            return Err(disabled());
        }
        self.family_policy().require(family)
    }

    fn state(&self, family: IpFamily) -> &IpState {
        match family {
            IpFamily::V4 => &self.ipv4,
            IpFamily::V6 => &self.ipv6,
        }
    }

    fn state_mut(&mut self, family: IpFamily) -> &mut IpState {
        match family {
            IpFamily::V4 => &mut self.ipv4,
            IpFamily::V6 => &mut self.ipv6,
        }
    }
}

fn disabled() -> EngineError {
    EngineError::PrivacyBlocked("IP address discovery is disabled".into())
}

pub fn parse_global_response(
    family: IpFamily,
    status: u16,
    body: &[u8],
) -> Result<IpAddr, CodecError> {
    let invalid = || CodecError::Invalid("invalid IP address query response".into());
    if status != 200 {
        return Err(invalid());
    }
    let addr = std::str::from_utf8(body)
        .map_err(|_| invalid())?
        .trim_ascii()
        .parse::<IpAddr>()
        .map_err(|_| invalid())?
        .to_canonical();
    if IpFamily::of(addr) != family || !global_unicast(addr) {
        return Err(invalid());
    }
    Ok(addr)
}

fn global_unicast(addr: IpAddr) -> bool {
    match addr.to_canonical() {
        IpAddr::V4(addr) => !matches!(
            addr.octets(),
            [0 | 10 | 127 | 224..=255, ..]
                | [100, 64..=127, ..]
                | [169, 254, ..]
                | [172, 16..=31, ..]
                | [192, 168, ..]
                | [192, 0, 0 | 2, _]
                | [192, 88, 99, _]
                | [198, 18 | 19, ..]
                | [198, 51, 100, _]
                | [203, 0, 113, _]
        ),
        IpAddr::V6(addr) => {
            let [first, second, ..] = addr.segments();
            !addr.is_unspecified()
                && !addr.is_loopback()
                && !addr.is_multicast()
                && !addr.is_unicast_link_local()
                && (first & 0xfe00) != 0xfc00
                && !(first == 0x2001 && second == 0x0db8)
        }
    }
}
