//! HTTP and UDP fixtures for the isolated real-daemon swarm.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use http::{Method, Request, Response, StatusCode};
use http_body_util::Full;
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use serde_json::Value;
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::{mpsc, oneshot};
use tr_engine::spawner::ReactorTasks;

use crate::HarnessError;

#[path = "swarm_dht.rs"]
mod dht;
#[path = "swarm_tracker.rs"]
mod tracker;
#[path = "swarm_tracker_udp.rs"]
mod tracker_udp;
#[path = "swarm_webseed.rs"]
mod webseed;

pub use tracker::serve as serve_tracker;
pub use webseed::serve as serve_webseed;

pub const TRACKER_PORT: u16 = 6969;
pub const WEBSEED_PORT: u16 = 8080;
pub const DHT_STATS_PORT: u16 = 7000;
pub const DHT_PORTS: std::ops::RangeInclusive<u16> = 7001..=7012;

const MAX_CONNECTIONS: usize = 64;
const REQUEST_CAPACITY: usize = 64;

pub async fn serve(root: &Path) -> Result<(), HarnessError> {
    let root = root.canonicalize()?;
    let subnet = match std::env::var("TR_SWARM_SUBNET") {
        Ok(value) => value.parse::<u8>().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "TR_SWARM_SUBNET must be an integer from 0 to 255",
            )
        })?,
        Err(std::env::VarError::NotPresent) => 0,
        Err(error) => return Err(io::Error::other(error).into()),
    };
    let fixture_ip = Ipv4Addr::new(10, 202, subnet, 10);
    let tracker_tcp = TcpListener::bind((fixture_ip, TRACKER_PORT)).await?;
    let tracker_udp = UdpSocket::bind((fixture_ip, TRACKER_PORT)).await?;
    let webseed_tcp = TcpListener::bind((fixture_ip, WEBSEED_PORT)).await?;
    let dht_stats = TcpListener::bind((fixture_ip, DHT_STATS_PORT)).await?;
    tokio::try_join!(
        serve_tracker(tracker_tcp, tracker_udp, &root),
        serve_webseed(webseed_tcp, &root),
        dht::serve(dht_stats, fixture_ip, DHT_PORTS),
    )?;
    Ok(())
}

type Reply = Response<Full<Bytes>>;
struct HttpEvent {
    request: Request<Incoming>,
    source: SocketAddr,
    reply: oneshot::Sender<Reply>,
}

fn http_channel() -> (mpsc::Sender<HttpEvent>, mpsc::Receiver<HttpEvent>) {
    mpsc::channel(REQUEST_CAPACITY)
}

async fn http_server(listener: TcpListener, events: mpsc::Sender<HttpEvent>) -> io::Result<()> {
    let mut tasks = ReactorTasks::default();
    let mut active = 0_usize;
    loop {
        tokio::select! {
            result = tasks.join_next(), if active != 0 => {
                if result.is_some() {
                    active = active.saturating_sub(1);
                }
            }
            accepted = listener.accept(), if active < MAX_CONNECTIONS => {
                let (stream, source) = accepted?;
                let events = events.clone();
                tasks.spawn(async move {
                    let service = hyper::service::service_fn(|request: Request<Incoming>| {
                        let events = events.clone();
                        async move {
                            let reply = if matches!(*request.method(), Method::GET | Method::HEAD) {
                                http_event(events, request, source).await
                            } else {
                                empty(StatusCode::METHOD_NOT_ALLOWED)
                            };
                            Ok::<_, std::convert::Infallible>(reply)
                        }
                    });
                    let connection = hyper::server::conn::http1::Builder::new()
                        .serve_connection(TokioIo::new(stream), service);
                    let _ = tokio::time::timeout(Duration::from_secs(30), connection).await;
                }).map_err(io::Error::other)?;
                active += 1;
            }
        }
    }
}

async fn http_event(
    events: mpsc::Sender<HttpEvent>,
    request: Request<Incoming>,
    source: SocketAddr,
) -> Reply {
    let (reply, wait) = oneshot::channel();
    if events
        .try_send(HttpEvent {
            request,
            source,
            reply,
        })
        .is_err()
    {
        return empty(StatusCode::SERVICE_UNAVAILABLE);
    }
    wait.await
        .unwrap_or_else(|_| empty(StatusCode::SERVICE_UNAVAILABLE))
}

fn response(status: StatusCode, content_type: &'static str, bytes: impl Into<Bytes>) -> Reply {
    let mut reply = Response::new(Full::new(bytes.into()));
    *reply.status_mut() = status;
    reply.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static(content_type),
    );
    reply
}

fn empty(status: StatusCode) -> Reply {
    response(status, "text/plain", Bytes::new())
}

fn json(value: &Value) -> Reply {
    response(StatusCode::OK, "application/json", value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_ports_are_distinct_except_for_tracker_transports() {
        assert_eq!(DHT_PORTS.clone().count(), 12);
        assert!(
            DHT_PORTS
                .clone()
                .all(|port| port != TRACKER_PORT && port != WEBSEED_PORT)
        );
        assert!(!DHT_PORTS.contains(&DHT_STATS_PORT));
    }

    #[test]
    fn tracker_and_webseed_http_responses_use_the_shared_wire_contract() {
        let reply = json(&serde_json::json!({"fixture":true}));
        assert_eq!(reply.status(), StatusCode::OK);
        assert_eq!(
            reply
                .headers()
                .get(http::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("application/json")
        );
        assert_eq!(empty(StatusCode::NOT_FOUND).status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn announce_and_get_peers_round_trip_between_fixture_clients() {
        use std::net::SocketAddrV4;
        use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery};
        use tr_codec::{CompactAddr, InfoHash, SocketAddr4};
        let mut lab = dht::Lab::default();
        let seed = SocketAddrV4::new(Ipv4Addr::new(10, 202, 0, 20), 6881);
        let client = SocketAddrV4::new(Ipv4Addr::new(10, 202, 0, 21), 6882);
        let hash = InfoHash::from_bytes([9; 20]);
        let node_id = tr_codec::crypto::sha1_digest(&7001_u16.to_be_bytes());
        let call = |query| KrpcMessage {
            tid: vec![1, 2],
            body: KrpcBody::Query(query),
        };
        let reply = lab.answer(
            node_id,
            seed,
            call(KrpcQuery::AnnouncePeer {
                id: [1; 20],
                info_hash: hash,
                port: seed.port(),
                implied_port: false,
                token: tr_codec::crypto::sha1_digest(&seed.ip().octets()).to_vec(),
            }),
        );
        assert!(reply.is_some());
        let reply = lab.answer(
            node_id,
            client,
            call(KrpcQuery::GetPeers {
                id: [2; 20],
                info_hash: hash,
                want: Default::default(),
            }),
        );
        assert!(
            matches!(reply, Some(KrpcMessage { body: KrpcBody::Reply(reply), .. })
            if reply.values == [CompactAddr::V4(SocketAddr4 { ip: seed.ip().octets(), port: seed.port() })] && reply.token.is_some())
        );
    }

    #[test]
    fn tracker_rereads_directed_routes_without_forgetting_the_swarm() -> Result<(), HarnessError> {
        use std::fs;
        use std::path::PathBuf;
        use tr_codec::InfoHash;

        struct Workspace(PathBuf);
        impl Drop for Workspace {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        let path = std::env::temp_dir().join(format!("tr-swarm-routes-{}", std::process::id()));
        fs::create_dir(&path)?;
        let workspace = Workspace(path);
        let route_file = workspace.0.join("tracker-routes.json");
        let mut state = tracker::Tracker::new(route_file.clone());
        let announce = |octet| tracker::Announce {
            hash: InfoHash::from_bytes([7; 20]),
            source: SocketAddr::from(([10, 202, 0, octet], 6881)),
            identity: [octet; 20],
            left: 0,
            event: tracker::Event::Started,
            num_want: 10,
        };
        let (seed, relay, leech) = (announce(20), announce(21), announce(30));
        state.announce(&seed, "http_announce");
        state.announce(&relay, "http_announce");
        assert_eq!(state.announce(&leech, "http_announce").len(), 2);

        let update = |allowed| -> io::Result<()> {
            let routes = serde_json::json!({ (leech.source.ip().to_string()): [allowed] });
            fs::write(&route_file, routes.to_string())
        };
        update(relay.source.ip())?;
        assert_eq!(
            state.announce(&leech, "http_announce"),
            [(relay.source, relay.identity)]
        );
        update(seed.source.ip())?;
        assert_eq!(
            state.announce(&leech, "http_announce"),
            [(seed.source, seed.identity)]
        );
        Ok(())
    }
}
