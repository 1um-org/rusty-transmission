use std::fmt::Write;
use std::future::pending;
use std::io;
use std::net::SocketAddr;

use tr_codec::{InfoHash, Port};

use super::DiscoveryPolicy;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::seams::RngMode;

#[path = "lpd_socket.rs"]
pub(super) mod lpd_socket;
use lpd_socket::{Channel, multicast_addr};

pub const LPD_MAX_DATAGRAM: usize = 1400;
pub const LPD_TORRENT_INTERVAL_SECS: i64 = 240;
const PREFIX: &str = "BT-SEARCH * HTTP/";

#[derive(Clone, Copy)]
pub struct LpdTorrent {
    pub info_hash: InfoHash,
    pub private: bool,
    pub downloading: bool,
    pub announce_after: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LpdPeer {
    pub info_hash: InfoHash,
    pub address: SocketAddr,
}

pub struct Lpd {
    protocol: LpdProtocol,
    v4: Option<Channel>,
    v6: Option<Channel>,
    last_announce: Option<i64>,
}

impl Lpd {
    pub fn bind(
        policy: DiscoveryPolicy,
        port: Port,
        rng: &mut RngMode,
    ) -> Result<Self, EngineError> {
        tokio::runtime::Handle::try_current().map_err(io::Error::other)?;
        let channel = |family| {
            if !policy.allows_lpd(false, family) {
                return Ok(None);
            }
            let ip = policy
                .bind_address(family)
                .ok_or_else(|| io::Error::other("LPD bind family is missing"))?;
            Channel::bind(ip).map(Some)
        };
        let (v4, v6) = match (channel(IpFamily::V4), channel(IpFamily::V6)) {
            (Ok(v4), Ok(v6)) => (v4, v6),
            (Ok(Some(v4)), Err(error)) => {
                log::debug!("IPv6 LPD socket unavailable: {error}");
                (Some(v4), None)
            }
            (Err(error), Ok(Some(v6))) => {
                log::debug!("IPv4 LPD socket unavailable: {error}");
                (None, Some(v6))
            }
            (Err(error), _) | (_, Err(error)) => return Err(error),
        };
        if v4.is_none() && v6.is_none() {
            return Err(EngineError::PrivacyBlocked(
                "LPD has no enabled bind family".into(),
            ));
        }
        let mut bytes = [0; 12];
        rng.fill_bytes(&mut bytes)?;
        let cookie = bytes
            .into_iter()
            .map(|n| {
                char::from(
                    b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
                        .get(usize::from(n % 62))
                        .copied()
                        .unwrap_or(b'0'),
                )
            })
            .collect();
        Ok(Self {
            protocol: LpdProtocol::new(policy, port, cookie),
            v4,
            v6,
            last_announce: None,
        })
    }

    /// Returns the hashes sent on at least one family. Record their next deadline at now + 240.
    pub fn announce(&mut self, now: i64, running: &[LpdTorrent]) -> Vec<InfoHash> {
        if self
            .last_announce
            .is_some_and(|last| now >= last && now < last.saturating_add(5))
        {
            return Vec::new();
        }
        let mut sent = Vec::new();
        for (family, channel) in [(IpFamily::V4, &self.v4), (IpFamily::V6, &self.v6)] {
            if let Some(channel) = channel
                && let Some((packet, hashes)) = self.protocol.packet_for(family, now, running)
                && channel.tx.try_send_to(&packet, channel.group).is_ok()
            {
                for hash in hashes {
                    if !sent.contains(&hash) {
                        sent.push(hash);
                    }
                }
            }
        }
        if !sent.is_empty() {
            self.last_announce = Some(now);
        }
        sent
    }

    pub async fn recv(&self) -> io::Result<(SocketAddr, Vec<u8>)> {
        let mut v4_buffer = [0; LPD_MAX_DATAGRAM + 1];
        let mut v6_buffer = [0; LPD_MAX_DATAGRAM + 1];
        tokio::select! {
            result = recv(self.v4.as_ref(), &mut v4_buffer) => received(result, &v4_buffer),
            result = recv(self.v6.as_ref(), &mut v6_buffer) => received(result, &v6_buffer),
        }
    }

    pub fn handle_packet(
        &mut self,
        src: SocketAddr,
        bytes: &[u8],
        now: i64,
        is_public: impl FnMut(InfoHash) -> bool,
    ) -> Vec<LpdPeer> {
        self.protocol.handle_packet(src, bytes, now, is_public)
    }
}

async fn recv(channel: Option<&Channel>, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
    match channel {
        Some(channel) => channel.rx.recv_from(buf).await,
        None => pending().await,
    }
}

fn received(
    result: io::Result<(usize, SocketAddr)>,
    buf: &[u8],
) -> io::Result<(SocketAddr, Vec<u8>)> {
    let (size, addr) = result?;
    Ok((addr, buf.get(..size).unwrap_or_default().to_vec()))
}

pub(super) struct LpdProtocol {
    policy: DiscoveryPolicy,
    port: Port,
    cookie: String,
    window: Option<i64>,
    received: u8,
}

impl LpdProtocol {
    pub fn new(policy: DiscoveryPolicy, port: Port, cookie: String) -> Self {
        Self {
            policy,
            port,
            cookie,
            window: None,
            received: 0,
        }
    }

    pub fn packet_for(
        &self,
        family: IpFamily,
        now: i64,
        running: &[LpdTorrent],
    ) -> Option<(Vec<u8>, Vec<InfoHash>)> {
        let mut torrents: Vec<_> = running
            .iter()
            .filter(|t| t.announce_after < now && self.policy.allows_lpd(t.private, family))
            .collect();
        torrents.sort_by_key(|t| (!t.downloading, t.announce_after));
        let group = multicast_addr(family, 0);
        let mut payload = format!(
            "{PREFIX}1.1\r\nHost: {group}\r\nPort: {}\r\n",
            self.port.get()
        );
        let end = format!("cookie: {}\r\n\r\n\r\n", self.cookie);
        let count = LPD_MAX_DATAGRAM.saturating_sub(payload.len() + end.len()) / 52;
        let mut hashes = Vec::new();
        for torrent in torrents.into_iter().take(count) {
            write!(
                payload,
                "Infohash: {}\r\n",
                torrent.info_hash.to_hex().to_ascii_uppercase()
            )
            .ok()?;
            hashes.push(torrent.info_hash);
        }
        payload.push_str(&end);
        (!hashes.is_empty()).then(|| (payload.into_bytes(), hashes))
    }

    pub fn handle_packet(
        &mut self,
        mut src: SocketAddr,
        bytes: &[u8],
        now: i64,
        mut is_public: impl FnMut(InfoHash) -> bool,
    ) -> Vec<LpdPeer> {
        if !self.policy.allows_lpd(false, IpFamily::of(src.ip()))
            || bytes.len() > LPD_MAX_DATAGRAM
            || !bytes.starts_with(PREFIX.as_bytes())
        {
            return Vec::new();
        }
        let window = now.div_euclid(5);
        if self.window != Some(window) {
            self.window = Some(window);
            self.received = 0;
        }
        if self.received >= 50 {
            return Vec::new();
        }
        self.received += 1;
        let Some((port, hashes)) = parse(bytes, &self.cookie) else {
            return Vec::new();
        };
        src.set_port(port.get());
        hashes
            .into_iter()
            .filter(|hash| is_public(*hash))
            .map(|info_hash| LpdPeer {
                info_hash,
                address: src,
            })
            .collect()
    }
}

fn parse(bytes: &[u8], own_cookie: &str) -> Option<(Port, Vec<InfoHash>)> {
    let message = std::str::from_utf8(bytes).ok()?;
    let (headers, _) = message.split_once("\r\n\r\n")?;
    let mut lines = headers.split("\r\n");
    let (major, minor) = lines.next()?.strip_prefix(PREFIX)?.split_once('.')?;
    if major != "1" || minor.parse::<u16>().ok()? == 0 {
        return None;
    }
    let mut hashes = Vec::new();
    let mut port = None;
    for line in lines {
        let (key, value) = line.split_once(':')?;
        let value = value.trim();
        if key.eq_ignore_ascii_case("port") {
            if port.is_some() {
                return None;
            }
            port = Some(Port::new(value.parse().ok()?).ok()?);
        } else if key.eq_ignore_ascii_case("cookie") && value == own_cookie {
            return None;
        } else if key.eq_ignore_ascii_case("infohash")
            && let Ok(hash) = InfoHash::from_hex(value)
            && !hashes.contains(&hash)
        {
            hashes.push(hash);
        }
    }
    Some((port?, hashes))
}
