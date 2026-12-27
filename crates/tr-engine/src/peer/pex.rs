//! BEP 11 `ut_pex` diff engine (`90s`, `50`-peer cap, `!ipv6` drop, BEP 27 private suppression).

use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use tr_codec::wire::pex::{MAX_PEX_PEERS, PexPeer4, PexPeer6, UtPex};
use tr_codec::{SocketAddr4, SocketAddr6};

use crate::discovery::blocklist::Blocklist;
use crate::error::EngineError;
use crate::net::{FamilyPolicy, IpFamily};
use crate::peer::PeerAddr;

pub const SEND_PEX_INTERVAL: Duration = Duration::from_secs(90);
pub const MAX_PEX_PEER_COUNT: usize = MAX_PEX_PEERS;

pub const PEX_FLAG_PREFERS_ENCRYPTION: u8 = 0x01;
pub const PEX_FLAG_IS_UPLOAD_ONLY: u8 = 0x02;
pub const PEX_FLAG_SUPPORTS_UTP: u8 = 0x04;
pub const PEX_FLAG_SUPPORTS_HOLEPUNCH: u8 = 0x08;
pub const PEX_FLAG_IS_REACHABLE: u8 = 0x10;

pub fn pex_info(
    addr: SocketAddr,
    inbound: bool,
    utp: bool,
    encrypted: bool,
    listen_port: Option<u16>,
) -> Option<PexPeerInfo> {
    let mut sa = addr;
    if inbound {
        sa.set_port(listen_port?);
    }
    let addr = PeerAddr::new(sa).ok()?;
    let mut flags = PEX_FLAG_IS_REACHABLE;
    if encrypted {
        flags |= PEX_FLAG_PREFERS_ENCRYPTION;
    }
    if utp {
        flags |= PEX_FLAG_SUPPORTS_UTP;
    }
    Some(PexPeerInfo { addr, flags })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PexPeerInfo {
    pub addr: PeerAddr,
    pub flags: u8,
}

impl PexPeerInfo {
    /// Returns `Some(true)` if `PEX_FLAG_SUPPORTS_UTP` is set, `Some(false)` if other flags are
    /// present without uTP, or `None` when `flags == 0` (no flags advertised).
    pub const fn supports_utp(self) -> Option<bool> {
        if self.flags == 0 {
            None
        } else {
            Some((self.flags & PEX_FLAG_SUPPORTS_UTP) != 0)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PexCandidate {
    pub addr: PeerAddr,
    pub supports_utp: Option<bool>,
}

#[derive(Debug, Default, Clone)]
pub struct PexPeerState {
    last_sent_ms: Option<i64>,
    sent_v4: BTreeMap<SocketAddr4, u8>,
    sent_v6: BTreeMap<SocketAddr6, u8>,
}

impl PexPeerState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_due(&self, now_ms: i64) -> bool {
        self.last_sent_ms
            .is_none_or(|prev| now_ms.saturating_sub(prev) >= SEND_PEX_INTERVAL.as_millis() as i64)
    }

    /// Computes a `<=50`-entry `ut_pex` diff, suppressing private torrents and IPv6 when disabled.
    pub fn build_diff(
        &mut self,
        peers: &[PexPeerInfo],
        policy: FamilyPolicy,
        is_private: bool,
        pex_enabled: bool,
        now_ms: i64,
    ) -> Option<UtPex> {
        if is_private || !pex_enabled {
            return None;
        }

        let allow_v6 = policy.allows(IpFamily::V6);
        let mut next_v4 = BTreeMap::new();
        let mut next_v6 = BTreeMap::new();

        for peer in peers {
            match peer.addr.socket_addr() {
                SocketAddr::V4(v4) => {
                    if next_v4.len() < MAX_PEX_PEER_COUNT {
                        next_v4.insert(
                            SocketAddr4 {
                                ip: v4.ip().octets(),
                                port: v4.port(),
                            },
                            peer.flags,
                        );
                    }
                }
                SocketAddr::V6(v6) if allow_v6 => {
                    if next_v6.len() < MAX_PEX_PEER_COUNT {
                        next_v6.insert(
                            SocketAddr6 {
                                ip: v6.ip().octets(),
                                port: v6.port(),
                            },
                            peer.flags,
                        );
                    }
                }
                SocketAddr::V6(_) => {}
            }
        }

        let added: Vec<_> = next_v4
            .iter()
            .filter(|(addr, _)| !self.sent_v4.contains_key(addr))
            .take(MAX_PEX_PEER_COUNT)
            .map(|(&addr, &flags)| PexPeer4 { addr, flags })
            .collect();
        let dropped: Vec<_> = self
            .sent_v4
            .keys()
            .filter(|addr| !next_v4.contains_key(addr))
            .take(MAX_PEX_PEER_COUNT)
            .copied()
            .collect();

        let (added6, dropped6) = if allow_v6 {
            let a6: Vec<_> = next_v6
                .iter()
                .filter(|(addr, _)| !self.sent_v6.contains_key(addr))
                .take(MAX_PEX_PEER_COUNT)
                .map(|(&addr, &flags)| PexPeer6 { addr, flags })
                .collect();
            let d6: Vec<_> = self
                .sent_v6
                .keys()
                .filter(|addr| !next_v6.contains_key(addr))
                .take(MAX_PEX_PEER_COUNT)
                .copied()
                .collect();
            (a6, d6)
        } else {
            self.sent_v6.clear();
            (Vec::new(), Vec::new())
        };

        if added.is_empty() && dropped.is_empty() && added6.is_empty() && dropped6.is_empty() {
            return None;
        }

        self.last_sent_ms = Some(now_ms);
        self.sent_v4 = next_v4;
        self.sent_v6 = next_v6;

        Some(UtPex {
            added,
            dropped,
            added6,
            dropped6,
        })
    }

    pub fn encode_diff(
        &mut self,
        peers: &[PexPeerInfo],
        policy: FamilyPolicy,
        is_private: bool,
        pex_enabled: bool,
        now_ms: i64,
    ) -> Option<Vec<u8>> {
        self.build_diff(peers, policy, is_private, pex_enabled, now_ms)
            .map(|pex| pex.encode())
    }
}

/// Decodes `ut_pex` payload; suppresses without parsing when private or disabled, drops v6 if `!ipv6_enabled`.
pub fn decode_ut_pex(
    bytes: &[u8],
    policy: FamilyPolicy,
    is_private: bool,
    pex_enabled: bool,
    blocklist: &Blocklist,
) -> Result<Vec<PexPeerInfo>, EngineError> {
    if is_private || !pex_enabled {
        return Ok(Vec::new());
    }
    let decoded = UtPex::decode(bytes)?;
    Ok(extract_pex_peers(&decoded, policy, blocklist))
}

pub fn extract_pex_peers(
    pex: &UtPex,
    policy: FamilyPolicy,
    blocklist: &Blocklist,
) -> Vec<PexPeerInfo> {
    extract_pex_peers_counted(pex, policy, blocklist).0
}

/// Like `extract_pex_peers`, also returning how many valid peers the blocklist refused.
pub fn extract_pex_peers_counted(
    pex: &UtPex,
    policy: FamilyPolicy,
    blocklist: &Blocklist,
) -> (Vec<PexPeerInfo>, u64) {
    let (mut out, mut blocked) = (Vec::new(), 0u64);
    let v6_cap = if policy.allows(IpFamily::V6) {
        MAX_PEX_PEER_COUNT
    } else {
        0
    };
    let v4 = pex.added.iter().take(MAX_PEX_PEER_COUNT);
    let v4 = v4.map(|p| {
        (
            SocketAddr::new(IpAddr::from(p.addr.ip), p.addr.port),
            p.flags,
        )
    });
    let v6 = pex.added6.iter().take(v6_cap);
    let v6 = v6.map(|p| {
        (
            SocketAddr::new(IpAddr::from(p.addr.ip), p.addr.port),
            p.flags,
        )
    });
    for (sa, flags) in v4.chain(v6) {
        let Ok(addr) = PeerAddr::new(sa) else {
            continue;
        };
        if blocklist.is_blocked(sa.ip()) {
            blocked = blocked.saturating_add(1);
        } else {
            out.push(PexPeerInfo { addr, flags });
        }
    }
    (out, blocked)
}

/// Like `extract_pex_peers_counted`, extracting per-candidate uTP capability from BEP 11 flags.
pub fn extract_pex_peers_with_utp_counted(
    pex: &UtPex,
    policy: FamilyPolicy,
    blocklist: &Blocklist,
) -> (Vec<PexCandidate>, u64) {
    let (peers, blocked) = extract_pex_peers_counted(pex, policy, blocklist);
    let candidates = peers
        .into_iter()
        .map(|p| PexCandidate {
            addr: p.addr,
            supports_utp: p.supports_utp(),
        })
        .collect();
    (candidates, blocked)
}

#[cfg(test)]
mod counted_tests {
    use super::*;
    use tr_codec::ip::SocketAddr4;
    use tr_codec::wire::pex::PexPeer;

    #[test]
    fn blocklisted_peers_are_counted_not_returned() -> Result<(), EngineError> {
        let mut blocklist = Blocklist::new(true);
        blocklist.reload(b"bad:1.2.3.0-1.2.3.255\n")?;
        let peer = |ip: [u8; 4]| PexPeer {
            addr: SocketAddr4 { ip, port: 6881 },
            flags: 0,
        };
        let pex = UtPex {
            added: vec![peer([1, 2, 3, 4]), peer([9, 9, 9, 9]), peer([1, 2, 3, 5])],
            ..UtPex::default()
        };
        let (peers, blocked) = extract_pex_peers_counted(&pex, FamilyPolicy::default(), &blocklist);
        assert_eq!((peers.len(), blocked), (1, 2));
        assert_eq!(
            extract_pex_peers(&pex, FamilyPolicy::default(), &blocklist).len(),
            1
        );
        Ok(())
    }

    #[test]
    fn utp_flag_extraction_handles_advertised_and_zero_flags() {
        let blocklist = Blocklist::new(false);
        let peer = |ip: [u8; 4], flags| PexPeer {
            addr: SocketAddr4 { ip, port: 6881 },
            flags,
        };
        let pex = UtPex {
            added: vec![
                peer([9, 9, 9, 1], 0),
                peer([9, 9, 9, 2], PEX_FLAG_IS_REACHABLE),
                peer([9, 9, 9, 3], PEX_FLAG_IS_REACHABLE | PEX_FLAG_SUPPORTS_UTP),
                peer([9, 9, 9, 4], PEX_FLAG_SUPPORTS_UTP),
            ],
            ..UtPex::default()
        };
        let (candidates, blocked) =
            extract_pex_peers_with_utp_counted(&pex, FamilyPolicy::default(), &blocklist);
        assert_eq!(blocked, 0);
        let got: Vec<_> = candidates
            .into_iter()
            .map(|c| (c.addr.socket_addr(), c.supports_utp))
            .collect();
        assert_eq!(
            got,
            vec![
                (SocketAddr::from(([9, 9, 9, 1], 6881)), None),
                (SocketAddr::from(([9, 9, 9, 2], 6881)), Some(false)),
                (SocketAddr::from(([9, 9, 9, 3], 6881)), Some(true)),
                (SocketAddr::from(([9, 9, 9, 4], 6881)), Some(true)),
            ]
        );
    }
}
