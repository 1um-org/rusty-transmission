//! Twelve deterministic, isolated BEP 5 fixture nodes.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

use http::StatusCode;
use serde_json::json as object;
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::{mpsc, oneshot};
use tr_codec::crypto::sha1_digest;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply};
use tr_codec::{CompactAddr, InfoHash, SocketAddr4};
use tr_engine::spawner::ReactorTasks;

use super::{empty, http_channel, http_server, json};

const MAX_PEERS: usize = 256;
const MAX_DAEMONS: usize = 64;

pub(super) async fn serve(
    stats: TcpListener,
    ip: Ipv4Addr,
    ports: std::ops::RangeInclusive<u16>,
) -> io::Result<()> {
    let nodes: Vec<_> = ports.map(|port| Node::new(ip, port)).collect();
    let (events, receive) = mpsc::channel(64);
    let (http, requests) = http_channel();
    let mut workers = ReactorTasks::default();
    for node in &nodes {
        let socket = UdpSocket::bind(node.address).await?;
        workers
            .spawn(node_worker(socket, node.id, events.clone()))
            .map_err(io::Error::other)?;
    }
    drop(events);
    let engine = run(nodes, receive, requests, workers);
    tokio::try_join!(http_server(stats, http), engine)?;
    Ok(())
}

struct Node {
    id: [u8; 20],
    address: SocketAddrV4,
}

impl Node {
    fn new(ip: Ipv4Addr, port: u16) -> Self {
        let id = sha1_digest(&port.to_be_bytes());
        Self {
            id,
            address: SocketAddrV4::new(ip, port),
        }
    }

    fn compact(&self) -> KrpcNode {
        KrpcNode {
            id: self.id,
            addr: compact(self.address),
        }
    }
}

struct NodeEvent {
    node_id: [u8; 20],
    source: SocketAddrV4,
    query: KrpcMessage,
    reply: oneshot::Sender<Vec<u8>>,
}

async fn node_worker(
    socket: UdpSocket,
    node_id: [u8; 20],
    events: mpsc::Sender<NodeEvent>,
) -> io::Result<()> {
    let mut buffer = [0; 4096];
    loop {
        let (len, from) = socket.recv_from(&mut buffer).await?;
        let SocketAddr::V4(source) = from else {
            continue;
        };
        let Some(bytes) = buffer.get(..len) else {
            continue;
        };
        let Ok(query) = KrpcMessage::decode(bytes) else {
            continue;
        };
        let (reply, wait) = oneshot::channel();
        if events
            .try_send(NodeEvent {
                node_id,
                source,
                query,
                reply,
            })
            .is_ok()
            && let Ok(bytes) = wait.await
        {
            socket.send_to(&bytes, source).await?;
        }
    }
}

async fn run(
    nodes: Vec<Node>,
    mut wire: mpsc::Receiver<NodeEvent>,
    mut http: mpsc::Receiver<super::HttpEvent>,
    mut workers: ReactorTasks<io::Result<()>>,
) -> io::Result<()> {
    let mut lab = Lab {
        nodes,
        ..Lab::default()
    };
    loop {
        tokio::select! {
            event = wire.recv() => {
                let event = event.ok_or_else(|| io::Error::other("DHT fixture stopped"))?;
                if let Some(answer) = lab.answer(event.node_id, event.source, event.query)
                    && let Ok(bytes) = answer.encode()
                {
                    let _ = event.reply.send(bytes);
                }
            }
            request = http.recv() => {
                let request = request.ok_or_else(|| io::Error::other("DHT stats listener stopped"))?;
                let reply = if request.request.uri().path() == "/stats" {
                    json(&lab.stats())
                } else {
                    empty(StatusCode::NOT_FOUND)
                };
                let _ = request.reply.send(reply);
            }
            finished = workers.join_next() => {
                return finished
                    .transpose()
                    .map_err(io::Error::other)?
                    .unwrap_or_else(|| Err(io::Error::other("DHT fixture has no workers")));
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Lab {
    nodes: Vec<Node>,
    daemons: BTreeMap<SocketAddrV4, [u8; 20]>,
    peers: BTreeSet<(InfoHash, SocketAddrV4)>,
    counters: BTreeMap<&'static str, u64>,
}

impl Lab {
    pub(super) fn answer(
        &mut self,
        node_id: [u8; 20],
        source: SocketAddrV4,
        message: KrpcMessage,
    ) -> Option<KrpcMessage> {
        let KrpcBody::Query(query) = message.body else {
            return None;
        };
        let mut answer = KrpcReply {
            id: node_id,
            ..KrpcReply::default()
        };
        let (kind, id) = match query {
            KrpcQuery::Ping(id) => ("ping", id),
            KrpcQuery::FindNode { id, target, .. } => {
                answer.nodes = self.referrals(node_id, source, target);
                ("find_node", id)
            }
            KrpcQuery::GetPeers { id, info_hash, .. } => {
                answer.token = Some(token(source).to_vec());
                answer.values = self
                    .peers
                    .iter()
                    .filter(|(hash, addr)| *hash == info_hash && addr.ip() != source.ip())
                    .map(|(_, addr)| compact(*addr))
                    .take(32)
                    .collect();
                if answer.values.is_empty() {
                    answer.nodes = self.referrals(node_id, source, *info_hash.as_bytes());
                }
                ("get_peers", id)
            }
            KrpcQuery::AnnouncePeer {
                id,
                info_hash,
                port,
                implied_port,
                token: supplied,
            } => {
                if supplied != token(source) {
                    return Some(KrpcMessage {
                        tid: message.tid,
                        body: KrpcBody::Error(203, "invalid token".into()),
                    });
                }
                let port = if implied_port { source.port() } else { port };
                if port != 0 && self.peers.len() < MAX_PEERS {
                    self.peers
                        .insert((info_hash, SocketAddrV4::new(*source.ip(), port)));
                }
                ("announce_peer", id)
            }
        };
        if self.daemons.len() < MAX_DAEMONS {
            self.daemons.insert(source, id);
        }
        *self.counters.entry(kind).or_default() += 1;
        Some(KrpcMessage {
            tid: message.tid,
            body: KrpcBody::Reply(answer),
        })
    }

    fn referrals(&self, local: [u8; 20], source: SocketAddrV4, target: [u8; 20]) -> Vec<KrpcNode> {
        let mut nodes: Vec<_> = self
            .nodes
            .iter()
            .filter(|node| node.id != local)
            .map(Node::compact)
            .chain(
                self.daemons
                    .iter()
                    .filter(|(addr, _)| **addr != source)
                    .map(|(&addr, &id)| KrpcNode {
                        id,
                        addr: compact(addr),
                    }),
            )
            .collect();
        nodes.sort_by_key(|node| {
            let mut distance = node.id;
            for (byte, target) in distance.iter_mut().zip(target) {
                *byte ^= target;
            }
            distance
        });
        nodes.truncate(16);
        nodes
    }

    fn stats(&self) -> serde_json::Value {
        let ports: Vec<_> = self.nodes.iter().map(|node| node.address.port()).collect();
        let mut peers = BTreeMap::<String, Vec<SocketAddrV4>>::new();
        for (hash, addr) in &self.peers {
            peers.entry(hash.to_hex()).or_default().push(*addr);
        }
        object!({
            "nodes": self.nodes.len(),
            "ports": ports,
            "counters": self.counters,
            "daemons": self.daemons.keys().collect::<Vec<_>>(),
            "stored": peers,
        })
    }
}

fn compact(addr: SocketAddrV4) -> CompactAddr {
    CompactAddr::V4(SocketAddr4 {
        ip: addr.ip().octets(),
        port: addr.port(),
    })
}

fn token(addr: SocketAddrV4) -> [u8; 20] {
    sha1_digest(&addr.ip().octets())
}
