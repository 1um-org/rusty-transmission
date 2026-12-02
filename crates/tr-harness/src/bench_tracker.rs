//! Local HTTP tracker process for the benchmark's private Docker network.

use std::ffi::OsStr;
use std::fs::File;
use std::io::Read as _;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::path::PathBuf;
use std::process::Command;

use bytes::Bytes;
use http::{Request, Response, StatusCode};
use http_body_util::Full;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tr_codec::bencode::{BencValue, encode};
use tr_codec::url::{percent_decode, query_entries};
use tr_codec::{CompactAddr, SocketAddr4};
use tr_engine::spawner::ReactorTasks;

use super::live::{cleanup, docker};
use super::{ensure, error};
use crate::HarnessError;

const TRACKER_IP: Ipv4Addr = Ipv4Addr::new(10, 203, 0, 10);
const TRACKER_PORT: u16 = 6969;

pub(super) struct Tracker(String);

impl Tracker {
    pub(super) fn announce_url() -> String {
        format!("http://{TRACKER_IP}:{TRACKER_PORT}/announce")
    }

    pub(super) fn start(
        network: &str,
        image: &OsStr,
        platform: &str,
        seeders: [SocketAddrV4; 2],
    ) -> Result<Self, HarnessError> {
        let [first, second] = seeders.map(|seed| seed.to_string());
        let worker = native_worker(platform)?;
        let name = format!("{network}-tracker");
        docker(
            Command::new("docker")
                .args([
                    "create",
                    "--pull=never",
                    "--platform",
                    platform,
                    "--network",
                    network,
                    "--ip",
                    &TRACKER_IP.to_string(),
                    "--entrypoint",
                    "/tmp/tr-harness",
                    "--cap-drop",
                    "ALL",
                    "--security-opt",
                    "no-new-privileges",
                    "--name",
                    &name,
                ])
                .arg(image)
                .args(["bench", "--tracker-worker", &first, &second]),
        )?;
        let tracker = Self(name);
        docker(
            Command::new("docker")
                .arg("cp")
                .arg(worker)
                .arg(format!("{}:/tmp/tr-harness", tracker.0)),
        )?;
        docker(Command::new("docker").args(["start", &tracker.0]))?;
        Ok(tracker)
    }
}

impl Drop for Tracker {
    fn drop(&mut self) {
        cleanup(&["rm", "-f", &self.0]);
    }
}

fn native_worker(platform: &str) -> Result<PathBuf, HarnessError> {
    let path = std::env::var_os("TR_HARNESS_LINUX")
        .map_or_else(std::env::current_exe, |path| Ok(PathBuf::from(path)))?;
    let machine: u16 = match platform {
        "linux/amd64" => 62,
        "linux/arm64" => 183,
        _ => return Err(error("unsupported benchmark tracker architecture")),
    };
    let mut header = [0; 20];
    File::open(&path)?.read_exact(&mut header)?;
    ensure(
        header.starts_with(b"\x7fELF\x02\x01")
            && header.get(18..20) == Some(machine.to_le_bytes().as_slice()),
        format!("TR_HARNESS_LINUX must point to a native {platform} tr-harness binary"),
    )?;
    Ok(path)
}

pub fn worker(seeders: [SocketAddrV4; 2]) -> Result<(), HarnessError> {
    let [first, second] = seeders;
    ensure(
        first.ip() != second.ip()
            && seeders.iter().all(|seed| {
                seed.ip().octets().starts_with(&[10, 203, 0])
                    && *seed.ip() != TRACKER_IP
                    && seed.port() == 51413
            }),
        "benchmark tracker requires two seeders on its private bridge",
    )?;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(serve(seeders))
}

async fn serve(seeders: [SocketAddrV4; 2]) -> Result<(), HarnessError> {
    let listener = TcpListener::bind((TRACKER_IP, TRACKER_PORT)).await?;
    let peers = seeders.map(|peer| SocketAddr4 {
        ip: peer.ip().octets(),
        port: peer.port(),
    });
    let peers = Bytes::from(tracker_reply(CompactAddr::encode_v4(&peers)));
    let empty = Bytes::from(tracker_reply(Vec::new()));
    let mut tasks = ReactorTasks::default();
    loop {
        let (socket, remote) = listener.accept().await?;
        while tasks.try_join_next().is_some() {}
        let SocketAddr::V4(remote) = remote else {
            continue;
        };
        if !remote.ip().octets().starts_with(&[10, 203, 0]) {
            continue;
        }
        let body = if seeders.iter().any(|seed| seed.ip() == remote.ip()) {
            empty.clone()
        } else {
            peers.clone()
        };
        tasks
            .spawn(async move {
                let service = service_fn(move |request: Request<Incoming>| {
                    std::future::ready(Ok::<_, std::convert::Infallible>(reply(&request, &body)))
                });
                let connection = http1::Builder::new()
                    .keep_alive(false)
                    .serve_connection(TokioIo::new(socket), service);
                let _ = tokio::time::timeout(std::time::Duration::from_secs(4), connection).await;
            })
            .map_err(error)?;
    }
}

fn reply(request: &Request<Incoming>, body: &Bytes) -> Response<Full<Bytes>> {
    let valid_hash = request.uri().query().is_some_and(|query| {
        query_entries(query)
            .iter()
            .any(|(key, value)| *key == "info_hash" && percent_decode(value).len() == 20)
    });
    if request.uri().path() == "/announce" && valid_hash {
        return Response::new(Full::new(body.clone()));
    }
    let mut response = Response::new(Full::new(Bytes::new()));
    *response.status_mut() = StatusCode::NOT_FOUND;
    response
}

fn tracker_reply(peers: Vec<u8>) -> Vec<u8> {
    encode(&BencValue::Dict(
        [
            (b"interval".to_vec(), BencValue::Int(30)),
            (b"complete".to_vec(), BencValue::Int(2)),
            (b"incomplete".to_vec(), BencValue::Int(0)),
            (b"peers".to_vec(), BencValue::Bytes(peers)),
        ]
        .into(),
    ))
}
