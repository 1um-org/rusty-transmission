use std::io::{self, Write as _};
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use http::{Method, Request, StatusCode, header};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};

use crate::netns_pcap::PROBE;
use crate::privacy_netns::docker::{Result, fail};

pub enum Worker {
    Stub(Option<SocketAddr>),
    Capture(u32, Option<tr_codec::InfoHash>),
    Probe(SocketAddr),
    Http {
        address: SocketAddr,
        path: String,
        body: Option<String>,
        auth: Option<String>,
    },
}

pub fn worker(command: Worker) -> Result<()> {
    match command {
        Worker::Stub(peer) => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(crate::privacy_stubs::serve(peer))
            .map_err(Into::into),
        Worker::Capture(seconds, hash) => capture_worker(seconds, hash),
        Worker::Probe(address) => {
            let ip = address.ip();
            if crate::netns_pcap::interface(ip).is_none() {
                return Err(fail("probe needs a fixture address"));
            }
            let local = if ip.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" };
            std::net::UdpSocket::bind(local)?.send_to(PROBE, address)?;
            Ok(())
        }
        Worker::Http {
            address,
            path,
            body,
            auth,
        } => {
            if !fixture_address(address.ip()) {
                return Err(fail("HTTP worker needs an isolated fixture address"));
            }
            let response = fetch(address, &path, body.as_deref(), auth.as_deref())?;
            writeln!(io::stdout().lock(), "{response}")?;
            Ok(())
        }
    }
}

fn fixture_address(ip: std::net::IpAddr) -> bool {
    crate::netns_pcap::interface(ip).is_some()
        || match ip {
            std::net::IpAddr::V4(ip) => matches!(ip.octets(), [10, 201, 1 | 2, _]),
            std::net::IpAddr::V6(ip) => matches!(ip.segments(), [0xfd00, 0x201, 1 | 2, 0, ..]),
        }
}

#[cfg(target_os = "linux")]
fn capture_worker(seconds: u32, hash: Option<tr_codec::InfoHash>) -> Result<()> {
    let mut output = io::stdout().lock();
    let duration = Duration::from_secs(u64::from(seconds));
    let traffic = crate::netns_pcap::capture(duration, hash.as_ref(), || {
        writeln!(output, "capture-ready")?;
        output.flush()
    })?;
    serde_json::to_writer(&mut output, &traffic).map_err(io::Error::other)?;
    writeln!(output)?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn capture_worker(_: u32, _: Option<tr_codec::InfoHash>) -> Result<()> {
    Err(fail("packet capture requires a Linux worker"))
}

pub fn fetch(
    address: SocketAddr,
    path: &str,
    body: Option<&str>,
    auth: Option<&str>,
) -> io::Result<Value> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            tokio::time::timeout(Duration::from_secs(10), request(address, path, body, auth))
                .await
                .map_err(io::Error::other)?
        })
}

async fn request(
    address: SocketAddr,
    path: &str,
    body: Option<&str>,
    auth: Option<&str>,
) -> io::Result<Value> {
    let (status, session, text) = exchange(address, path, body, auth, None).await?;
    let (status, text) = if status == StatusCode::CONFLICT {
        let session = session.ok_or_else(|| io::Error::other("missing fixture session ID"))?;
        let (status, _, text) = exchange(address, path, body, auth, Some(session)).await?;
        (status, text)
    } else {
        (status, text)
    };
    Ok(json!({"status":status.as_u16(),"body":text}))
}

async fn exchange(
    address: SocketAddr,
    path: &str,
    body: Option<&str>,
    auth: Option<&str>,
    session: Option<http::HeaderValue>,
) -> io::Result<(StatusCode, Option<http::HeaderValue>, String)> {
    let stream = tokio::net::TcpStream::connect(address).await?;
    let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(io::Error::other)?;
    let method = if body.is_some() {
        Method::POST
    } else {
        Method::GET
    };
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, address.to_string())
        .header(header::CONNECTION, "close");
    if let Some(auth) = auth {
        builder = builder.header(header::AUTHORIZATION, auth);
    }
    if let Some(session) = session {
        builder = builder.header("x-transmission-session-id", session);
    }
    let request = builder
        .body(Full::new(Bytes::copy_from_slice(
            body.unwrap_or_default().as_bytes(),
        )))
        .map_err(io::Error::other)?;
    let read = async {
        let response = sender
            .send_request(request)
            .await
            .map_err(io::Error::other)?;
        let session = response.headers().get("x-transmission-session-id").cloned();
        let status = response.status();
        let bytes = Limited::new(response.into_body(), 4 * 1024 * 1024)
            .collect()
            .await
            .map_err(io::Error::other)?
            .to_bytes();
        Ok((status, session, String::from_utf8_lossy(&bytes).into()))
    };
    tokio::pin!(connection, read);
    tokio::select! {
        biased;
        result = &mut read => result,
        result = &mut connection => {
            result.map_err(io::Error::other)?;
            read.await
        }
    }
}

pub(crate) fn connect(network: &str, id: &str, v4: &str, v6: &str) -> super::Result<()> {
    super::docker(&["network", "connect", "--ip", v4, "--ip6", v6, network, id]).map(|_| ())
}
pub(crate) fn remove_daemon(id: &str) -> super::Result<()> {
    super::stop(id)?;
    super::docker(&["rm", "-v", id]).map(|_| ())
}
pub(crate) fn fetch_torrent(worker: &str, url: &str) -> super::Result<()> {
    super::rpc(
        worker,
        super::RPC,
        "torrent_add",
        serde_json::json!({"filename":url}),
    )
    .map(|_| ())
}
pub(crate) fn check(vector: u8, ok: bool, details: impl Into<String>) -> super::Result<()> {
    let err = || crate::HarnessError::Privacy {
        vector,
        detail: details.into(),
    };
    ok.then_some(()).ok_or_else(err)
}
pub(crate) fn v4(slot: u8, leg: u8, host: u8) -> String {
    format!("10.200.{}.{}", 10 * slot + leg, host)
}
pub(crate) fn v6(slot: u8, leg: u8, host: u8) -> String {
    format!("fd00:200:{}::{}", 10 * slot + leg, host)
}
