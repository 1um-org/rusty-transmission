//! Hyper HTTP/1 client for the two native RPC wire dialects.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use http::{Method, Request, StatusCode, header};
use http_body_util::{BodyExt, Full, Limited};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tr_codec::compat::{Style, convert_jsonrpc};

use super::matrix::{Kind, Node, Trace};
use super::runtime::Swarm;
use super::transfer::entry;
use super::{Data, Result, ensure, fail};

const TIMEOUT: Duration = Duration::from_secs(12);
const BODY_LIMIT: usize = 2 * 1024 * 1024;
const SESSION: &str = "x-transmission-session-id";

pub(super) const FIELDS: [&str; 12] = [
    "hash_string",
    "name",
    "status",
    "error",
    "error_string",
    "labels",
    "download_dir",
    "percent_done",
    "metadata_percent_complete",
    "is_stalled",
    "files",
    "file_stats",
];

pub(super) struct Rpc {
    address: SocketAddr,
    legacy: bool,
    session: Option<http::HeaderValue>,
}

impl Rpc {
    pub(super) fn new(address: SocketAddr, legacy: bool) -> Self {
        Self {
            address,
            legacy,
            session: None,
        }
    }

    pub(super) async fn call(&mut self, method: &str, args: &Value) -> Result<Value> {
        ensure(
            method
                .bytes()
                .all(|ch| ch.is_ascii_lowercase() || ch == b'_'),
            "invalid RPC method name",
        )?;
        let request = json!({"jsonrpc":"2.0","id":1,"method":method,"params":args});
        let request = if self.legacy {
            convert_jsonrpc(request, Style::Tr4).map_err(io::Error::other)?
        } else {
            request
        };
        let body = Bytes::from(serde_json::to_vec(&request).map_err(io::Error::other)?);
        for _ in 0..2 {
            let mut req = request_for(
                self.address,
                Method::POST,
                "/transmission/rpc",
                body.clone(),
            )?;
            if let Some(value) = &self.session {
                req.headers_mut().insert(SESSION, value.clone());
            }
            let (status, csrf, body) = send(self.address, req).await?;
            match status {
                StatusCode::CONFLICT => {
                    self.session = Some(csrf.ok_or_else(|| fail("RPC 409 omitted session id"))?);
                }
                StatusCode::OK => return rpc_result(&body, method, self.legacy),
                _ => {
                    return Err(fail(format!(
                        "{method} HTTP {status}: {}",
                        String::from_utf8_lossy(&body)
                    )));
                }
            }
        }
        Err(fail("RPC repeated its session id challenge"))
    }
}

fn rpc_result(body: &[u8], method: &str, legacy: bool) -> Result<Value> {
    let mut reply: Value = serde_json::from_slice(body).map_err(io::Error::other)?;
    if legacy {
        reply = convert_jsonrpc(reply, Style::Tr5).map_err(io::Error::other)?;
    }
    ensure(
        reply.get("id").and_then(Value::as_i64) == Some(1),
        "unexpected RPC response id",
    )?;
    if let Some(error) = reply.get("error") {
        return Err(fail(format!("{method}: {error}")));
    }
    reply
        .get_mut("result")
        .map(Value::take)
        .ok_or_else(|| fail(format!("{method} omitted result")))
}

pub(super) async fn get(address: SocketAddr, path: &str) -> Result<Bytes> {
    ensure(path.starts_with('/'), "invalid fixture HTTP path")?;
    let req = request_for(address, Method::GET, path, Bytes::new())?;
    let (status, _, body) = send(address, req).await?;
    ensure(status == StatusCode::OK, format!("fixture HTTP {status}"))?;
    Ok(body)
}

fn request_for(
    address: SocketAddr,
    method: Method,
    path: &str,
    body: Bytes,
) -> Result<Request<Full<Bytes>>> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, address.to_string())
        .header(header::CONNECTION, "close")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Full::new(body))
        .map_err(|error| io::Error::other(error).into())
}

async fn send(
    address: SocketAddr,
    req: Request<Full<Bytes>>,
) -> Result<(StatusCode, Option<http::HeaderValue>, Bytes)> {
    tokio::time::timeout(TIMEOUT, async {
        let stream = TcpStream::connect(address).await?;
        let (mut tx, conn) = http1::handshake(TokioIo::new(stream))
            .await
            .map_err(io::Error::other)?;
        let response = async {
            let res = tx.send_request(req).await.map_err(io::Error::other)?;
            let (parts, body) = res.into_parts();
            let bytes = Limited::new(body, BODY_LIMIT)
                .collect()
                .await
                .map_err(io::Error::other)?
                .to_bytes();
            Ok::<_, crate::HarnessError>((parts.status, parts.headers.get(SESSION).cloned(), bytes))
        };
        let (response, conn) = tokio::join!(response, conn);
        let response = response?;
        conn.map_err(io::Error::other)?;
        Ok(response)
    })
    .await
    .map_err(io::Error::other)?
}

pub(super) fn assert_fields(torrent: &Value, expected_hash: &str) -> Result<()> {
    ensure(
        torrent.get("hash_string").and_then(Value::as_str) == Some(expected_hash),
        "torrent_get returned an unexpected hash",
    )?;
    for field in ["name", "error_string", "download_dir"] {
        ensure(
            torrent.get(field).is_some_and(Value::is_string),
            format!("invalid {field}"),
        )?;
    }
    for field in ["status", "error"] {
        ensure(
            torrent.get(field).and_then(Value::as_i64).is_some(),
            format!("invalid {field}"),
        )?;
    }
    for field in ["percent_done", "metadata_percent_complete"] {
        ensure(
            torrent
                .get(field)
                .and_then(Value::as_f64)
                .is_some_and(|value| (0.0..=1.0).contains(&value)),
            format!("invalid {field}"),
        )?;
    }
    ensure(
        torrent.get("is_stalled").is_some_and(Value::is_boolean),
        "invalid is_stalled",
    )?;
    ensure(
        torrent
            .get("labels")
            .and_then(Value::as_array)
            .is_some_and(|labels| labels.iter().all(Value::is_string)),
        "invalid labels",
    )?;
    let files = torrent
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| fail("missing files"))?;
    let stats = torrent
        .get("file_stats")
        .and_then(Value::as_array)
        .ok_or_else(|| fail("missing file_stats"))?;
    ensure(
        files.len() == stats.len(),
        "files and file_stats cardinality mismatch",
    )?;
    for (file, stat) in files.iter().zip(stats) {
        let length = file
            .get("length")
            .and_then(Value::as_u64)
            .ok_or_else(|| fail("invalid file length"))?;
        let complete = file.get("bytes_completed").and_then(Value::as_u64);
        ensure(
            file.get("name").is_some_and(Value::is_string)
                && complete.is_some_and(|bytes| bytes <= length)
                && complete == stat.get("bytes_completed").and_then(Value::as_u64)
                && stat.get("wanted").is_some_and(Value::is_boolean)
                && stat.get("priority").and_then(Value::as_i64).is_some(),
            "invalid torrent file wire fields",
        )?;
    }
    Ok(())
}
pub(super) fn negative(kind: Kind, trace: Trace) -> Option<Duration> {
    let none = kind == Kind::DhtDaemons
        || match trace {
            Trace::Encryption {
                seeder,
                leecher,
                seed_dials,
            } => {
                let (initiator, recipient) = if seed_dials {
                    (seeder, leecher)
                } else {
                    (leecher, seeder)
                };
                initiator == "allowed" && recipient == "required"
            }
            Trace::Transport { seeder, leecher } => seeder == ["tcp"] && leecher == ["utp"],
            _ => false,
        };
    none.then(|| Duration::from_secs(40))
}

pub(super) fn assert_route(
    swarm: &Swarm,
    node: Node,
    data: &Data,
    kind: Kind,
    trace: Trace,
) -> Result<()> {
    if let Trace::Webseed(with_peer) = trace {
        let minimum = if with_peer { 1 } else { data.size };
        return ensure(
            swarm
                .http(8080, "/_stats")?
                .get("bytes")
                .and_then(Value::as_u64)
                .is_some_and(|bytes| bytes >= minimum),
            "webseed served insufficient data",
        );
    }
    let field = match kind {
        Kind::Dht => "from_dht",
        Kind::Lpd => "from_lpd",
        Kind::Trackers | Kind::Udp | Kind::Utp => "from_tracker",
        Kind::Pex => "from_pex",
        _ => return Ok(()),
    };
    let row = entry(swarm, node, data, &["peers_from"])?;
    ensure(
        row.pointer(&format!("/peers_from/{field}"))
            .and_then(Value::as_u64)
            .is_some_and(|count| count > 0),
        format!("expected {field}: {row}"),
    )
}

pub(super) fn assert_uploaded(swarm: &Swarm, seed: Node, data: &Data) -> Result<()> {
    let stats = entry(swarm, seed, data, &["uploaded_ever"])?;
    ensure(
        stats
            .get("uploaded_ever")
            .and_then(Value::as_u64)
            .is_some_and(|bytes| bytes > 0),
        "seeder served no data",
    )
}
