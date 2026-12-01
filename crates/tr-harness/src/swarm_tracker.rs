//! Stateful HTTP tracker with shared swarm state for BEP 15.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read as _};
use std::net::{IpAddr, SocketAddr, SocketAddrV4};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use http::StatusCode;
use serde_json::json as object;
use tokio::net::{TcpListener, UdpSocket};
use tr_codec::InfoHash;
use tr_codec::bencode::{BencValue, encode};
use tr_codec::url::percent_decode;

use super::{HttpEvent, Reply, empty, http_channel, http_server, json, response};

const MAX_PEERS: usize = 1024;
pub(super) const MAX_RETURNED: usize = 50;
pub(super) const INTERVAL: u32 = 15;
const COUNTERS: &[&str] = &[
    "http_announce",
    "udp_announce",
    "http_scrape",
    "udp_scrape",
    "started",
    "completed",
    "stopped",
    "udp_dropped",
    "udp_delayed",
];

pub async fn serve(tcp: TcpListener, raw: UdpSocket, root: &Path) -> io::Result<()> {
    let (sender, http) = http_channel();
    let state = Tracker::new(root.join("tracker-routes.json"));
    tokio::try_join!(
        http_server(tcp, sender),
        super::tracker_udp::run(raw, http, state, root)
    )?;
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Event {
    Regular,
    Started,
    Completed,
    Stopped,
}

pub(super) struct Announce {
    pub(super) hash: InfoHash,
    pub(super) source: SocketAddr,
    pub(super) identity: [u8; 20],
    pub(super) left: u64,
    pub(super) event: Event,
    pub(super) num_want: usize,
}

struct Peer {
    identity: [u8; 20],
    left: u64,
    expires: Instant,
}

pub(super) struct Tracker {
    routes: PathBuf,
    peers: BTreeMap<(InfoHash, SocketAddr), Peer>,
    completed: BTreeMap<InfoHash, u32>,
    counters: BTreeMap<&'static str, u64>,
}

impl Tracker {
    pub(super) fn new(routes: PathBuf) -> Self {
        Self {
            routes,
            peers: BTreeMap::new(),
            completed: BTreeMap::new(),
            counters: COUNTERS.iter().copied().map(|key| (key, 0)).collect(),
        }
    }

    pub(super) fn record(&mut self, key: &'static str) {
        let count = self.counters.entry(key).or_default();
        *count = count.saturating_add(1);
    }

    pub(super) fn announce(
        &mut self,
        request: &Announce,
        transport: &'static str,
    ) -> Vec<(SocketAddr, [u8; 20])> {
        self.record(transport);
        let now = Instant::now();
        self.peers.retain(|_, peer| peer.expires > now);
        let key = (request.hash, request.source);
        match request.event {
            Event::Started => self.record("started"),
            Event::Completed => {
                self.record("completed");
                if self.completed.len() < MAX_PEERS || self.completed.contains_key(&request.hash) {
                    let count = self.completed.entry(request.hash).or_default();
                    *count = count.saturating_add(1);
                }
            }
            Event::Stopped => {
                self.record("stopped");
                self.peers.remove(&key);
                return Vec::new();
            }
            Event::Regular => {}
        }
        if self.peers.len() < MAX_PEERS || self.peers.contains_key(&key) {
            self.peers.insert(
                key,
                Peer {
                    identity: request.identity,
                    left: request.left,
                    expires: now + Duration::from_secs(180),
                },
            );
        }
        let routes = self.routes();
        self.peers
            .iter()
            .filter(|((hash, addr), _)| {
                *hash == request.hash
                    && *addr != request.source
                    && routes.as_ref().is_none_or(|routes| {
                        routes
                            .get(&request.source.ip())
                            .is_some_and(|allowed| allowed.contains(&addr.ip()))
                    })
            })
            .take(request.num_want.min(MAX_RETURNED))
            .map(|((_, addr), peer)| (*addr, peer.identity))
            .collect()
    }

    fn routes(&self) -> Option<BTreeMap<IpAddr, Vec<IpAddr>>> {
        let file = match File::open(&self.routes) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
            Err(_) => return Some(BTreeMap::new()),
        };
        let mut bytes = Vec::new();
        if file.take(8193).read_to_end(&mut bytes).is_ok() && bytes.len() <= 8192 {
            return Some(serde_json::from_slice(&bytes).unwrap_or_default());
        }
        Some(BTreeMap::new())
    }

    pub(super) fn totals(&self, hash: InfoHash) -> [u32; 3] {
        let matching = self
            .peers
            .iter()
            .filter(|((candidate, _), _)| *candidate == hash);
        let seeders = matching.clone().filter(|(_, peer)| peer.left == 0).count() as u32;
        let leechers = matching.count() as u32 - seeders;
        let completed = self.completed.get(&hash).copied().unwrap_or_default();
        [seeders, completed, leechers]
    }

    pub(super) fn http(&mut self, event: &HttpEvent) -> Reply {
        let uri = event.request.uri();
        if uri.path() == "/stats" {
            let mut swarms = BTreeMap::<String, Vec<SocketAddr>>::new();
            for (hash, address) in self.peers.keys() {
                swarms.entry(hash.to_hex()).or_default().push(*address);
            }
            return json(&object!({"counters":self.counters,"swarms":swarms}));
        }
        let params: Vec<_> = uri
            .query()
            .unwrap_or_default()
            .split('&')
            .filter_map(|part| part.split_once('='))
            .collect();
        let query = |key| {
            params
                .iter()
                .find_map(|&(name, value)| (name == key).then_some(value))
        };
        let hash = |text| {
            percent_decode(text)
                .try_into()
                .ok()
                .map(InfoHash::from_bytes)
        };
        if uri.path() == "/scrape" {
            self.record("http_scrape");
            let files = params
                .iter()
                .filter(|(name, _)| *name == "info_hash")
                .filter_map(|(_, value)| hash(value))
                .take(MAX_RETURNED)
                .map(|hash| (hash.as_bytes().to_vec(), scrape_values(self.totals(hash))))
                .collect();
            return bencoded(dict([(b"files".as_slice(), BencValue::Dict(files))]));
        }
        if !matches!(uri.path(), "/announce" | "/announce-noncompact") {
            return empty(StatusCode::NOT_FOUND);
        }

        let parse = || -> Option<Announce> {
            let kind = match query("event") {
                Some("started") => Event::Started,
                Some("completed") => Event::Completed,
                Some("stopped") => Event::Stopped,
                _ => Event::Regular,
            };
            let port = query("port")?.parse().ok().filter(|&port| port != 0)?;
            let source = SocketAddr::new(event.source.ip(), port);
            Some(Announce {
                hash: hash(query("info_hash")?)?,
                source,
                identity: percent_decode(query("peer_id")?).try_into().ok()?,
                left: query("left")?.parse().ok()?,
                event: kind,
                num_want: query("numwant")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(MAX_RETURNED),
            })
        };
        let Some(request) = parse() else {
            return bencoded(dict([(
                b"failure reason".as_slice(),
                BencValue::Bytes(b"invalid announce".to_vec()),
            )]));
        };
        let peers = self.announce(&request, "http_announce");
        let [seeders, _, leechers] = self.totals(request.hash);
        let mut reply = BTreeMap::from([
            (b"complete".to_vec(), BencValue::Int(seeders.into())),
            (b"incomplete".to_vec(), BencValue::Int(leechers.into())),
            (b"interval".to_vec(), BencValue::Int(INTERVAL.into())),
        ]);
        if uri.path() == "/announce-noncompact" || query("compact") != Some("1") {
            reply.insert(
                b"peers".to_vec(),
                BencValue::List(
                    peers
                        .iter()
                        .map(|(addr, id)| {
                            dict([
                                (
                                    b"ip".as_slice(),
                                    BencValue::Bytes(addr.ip().to_string().into_bytes()),
                                ),
                                (b"port".as_slice(), BencValue::Int(addr.port().into())),
                                (b"peer id".as_slice(), BencValue::Bytes(id.to_vec())),
                            ])
                        })
                        .collect(),
                ),
            );
        } else {
            let v4 = peers.iter().filter_map(|(addr, _)| match addr {
                SocketAddr::V4(addr) => Some(*addr),
                SocketAddr::V6(_) => None,
            });
            reply.insert(b"peers".to_vec(), BencValue::Bytes(compact_v4(v4)));
        }
        bencoded(BencValue::Dict(reply))
    }
}

pub(super) fn compact_v4(addrs: impl IntoIterator<Item = SocketAddrV4>) -> Vec<u8> {
    addrs
        .into_iter()
        .flat_map(|addr| {
            addr.ip()
                .octets()
                .into_iter()
                .chain(addr.port().to_be_bytes())
        })
        .collect()
}

fn scrape_values([seeders, downloads, leechers]: [u32; 3]) -> BencValue {
    dict([
        (b"complete".as_slice(), BencValue::Int(seeders.into())),
        (b"downloaded".as_slice(), BencValue::Int(downloads.into())),
        (b"incomplete".as_slice(), BencValue::Int(leechers.into())),
    ])
}

fn dict<'a>(values: impl IntoIterator<Item = (&'a [u8], BencValue)>) -> BencValue {
    BencValue::Dict(
        values
            .into_iter()
            .map(|(key, value)| (key.to_vec(), value))
            .collect(),
    )
}

fn bencoded(value: BencValue) -> Reply {
    response(StatusCode::OK, "application/x-bittorrent", encode(&value))
}
