#![allow(clippy::disallowed_methods)]
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::task::JoinSet;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcReply};
pub const TEST_PAYLOAD: &[u8] = b"Transmission local smoke payload\n";
pub async fn serve(peer: Option<SocketAddr>) -> io::Result<()> {
    let slot = std::env::var("TR_NETNS_SLOT").ok().and_then(|value| value.parse().ok()).unwrap_or(0);
    let dns_udp = UdpSocket::bind(("::", 53)).await?;
    let dns = TcpListener::bind(("::", 53)).await?;
    let proxy = TcpListener::bind(("::", 1080)).await?;
    let http = TcpListener::bind(("::", 8080)).await?;
    let ssdp = multicast(Ipv4Addr::new(239, 255, 255, 250), 1900).await?;
    let _lpd = multicast(Ipv4Addr::new(239, 192, 152, 143), 6771).await?;
    let _nat = UdpSocket::bind(("::", 5351)).await?;
    let dht = UdpSocket::bind(("::", 6881)).await?;
    let mut tasks = JoinSet::new();
    let mut bytes = [0; 4096];
    let mut ssdp_bytes = [0; 4096];
    let mut dht_bytes = [0; 4096];
    loop {
        let admit = tasks.len() < 64;
        let (stream, handler) = tokio::select! {
            response = dns_udp.recv_from(&mut bytes) => {
                let (len, remote) = response?;
                if let Some(answer) = bytes.get(..len).and_then(dns_answer) {
                    dns_udp.send_to(&answer, remote).await?;
                }
                continue;
            }
            packet = ssdp.recv_from(&mut ssdp_bytes) => {
                let (count, caller) = packet?;
                if ssdp_bytes.get(..count).is_some_and(|bytes| bytes.starts_with(b"M-SEARCH")) {
                    let answer = format!("HTTP/1.1 200 OK\r\nLocation: http://10.200.{}.10:8080/device.xml\r\n\r\n", 10 * slot + 2);
                    ssdp.send_to(answer.as_bytes(), caller).await?;
                }
                continue;
            }
            packet = dht.recv_from(&mut dht_bytes) => {
                let (count, caller) = packet?;
                if let Some(answer) = dht_bytes.get(..count).and_then(krpc_answer) {
                    dht.send_to(&answer, caller).await?;
                }
                continue;
            }
            result = dns.accept(), if admit => (result?.0, Service::Dns),
            result = proxy.accept(), if admit => (result?.0, Service::Proxy),
            result = http.accept(), if admit => (result?.0, Service::Http),
            _ = tasks.join_next(), if !tasks.is_empty() => continue,
        };
        tasks.spawn(async move {
            let _ = tokio::time::timeout(Duration::from_secs(5), connection(stream, handler, peer))
                .await;
        });
    }
}

async fn multicast(group: Ipv4Addr, port: u16) -> io::Result<UdpSocket> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).await?;
    for ip in nix::ifaddrs::getifaddrs()?
        .filter_map(|entry| Some(entry.address?.as_sockaddr_in()?.ip()))
        .filter(|ip| matches!(ip.octets(), [10, 200 | 201, _, _]))
    {
        socket.join_multicast_v4(group, ip)?;
    }
    Ok(socket)
}

fn krpc_answer(bytes: &[u8]) -> Option<Vec<u8>> {
    let KrpcMessage {
        tid,
        body: KrpcBody::Query(_),
    } = KrpcMessage::decode(bytes).ok()?
    else {
        return None;
    };
    let reply = KrpcReply {
        id: [0x75; 20],
        ..KrpcReply::default()
    };
    KrpcMessage {
        tid,
        body: KrpcBody::Reply(reply),
    }
    .encode()
    .ok()
}

#[derive(Clone, Copy)]
enum Service {
    Dns,
    Proxy,
    Http,
}

async fn connection(
    mut stream: TcpStream,
    handler: Service,
    peer: Option<SocketAddr>,
) -> io::Result<()> {
    match handler {
        Service::Dns => {
            let mut length = [0; 2];
            stream.read_exact(&mut length).await?;
            let count = usize::from(u16::from_be_bytes(length));
            if count > 4096 {
                return Err(invalid());
            }
            let mut bytes = vec![0; count];
            stream.read_exact(&mut bytes).await?;
            if let Some(answer) = dns_answer(&bytes) {
                let count = u16::try_from(answer.len()).map_err(io::Error::other)?;
                stream.write_all(&count.to_be_bytes()).await?;
                stream.write_all(&answer).await?;
            }
            Ok(())
        }
        Service::Proxy => {
            proxy_handshake(&mut stream).await?;
            http_response(&mut stream, peer).await
        }
        Service::Http => http_response(&mut stream, peer).await,
    }
}

fn dns_answer(request: &[u8]) -> Option<Vec<u8>> {
    let slot = std::env::var("TR_NETNS_SLOT").ok().and_then(|value| value.parse().ok()).unwrap_or(0);
    let vpn_hextet = u16::from(slot) * 16 + 1;
    let (header, mut name) = request.split_first_chunk::<12>()?;
    if header.get(4..6)? != [0, 1] {
        return None;
    }
    let mut labels = Vec::new();
    loop {
        let (&len, rest) = name.split_first()?;
        if len == 0 {
            name = rest;
            break;
        }
        if len > 63 {
            return None;
        }
        let (label, rest) = rest.split_at_checked(usize::from(len))?;
        labels.push(std::str::from_utf8(label).ok()?);
        name = rest;
    }
    let [high, low, 0, 1, ..] = name else {
        return None;
    };
    let host = labels.join(".");
    let known = matches!(
        host.as_str(),
        "dht.transmissionbt.com"
            | "ip4.transmissionbt.com"
            | "ip6.transmissionbt.com"
            | "portcheck.transmissionbt.com"
            | "fixture.test"
            | "tracker.test"
            | "v6.fixture.test"
    );
    let kind = u16::from_be_bytes([*high, *low]);
    let ip = match (known, kind) {
        (true, 1) if host != "v6.fixture.test" => Ipv4Addr::new(10, 200, 10 * slot + 1, 10).octets().to_vec(),
        (true, 28) => Ipv6Addr::new(0xfd00, 0x200, vpn_hextet, 0, 0, 0, 0, 0x10)
            .octets()
            .to_vec(),
        _ => Vec::new(),
    };
    let mut response = Vec::new();
    response.extend_from_slice(header.get(..2)?);
    response.extend_from_slice(&[
        0x81,
        if known { 0x80 } else { 0x83 },
        0,
        1,
        0,
        u8::from(!ip.is_empty()),
        0,
        0,
        0,
        0,
    ]);
    let question_end = request.len().checked_sub(name.len())?.checked_add(4)?;
    response.extend_from_slice(request.get(12..question_end)?);
    if !ip.is_empty() {
        response.extend_from_slice(&[0xc0, 12, *high, *low, 0, 1, 0, 0, 0, 1, 0, ip.len() as u8]);
        response.extend(ip);
    }
    Some(response)
}

async fn proxy_handshake(stream: &mut TcpStream) -> io::Result<()> {
    let first = stream.read_u8().await?;
    if first == 5 {
        let count = stream.read_u8().await?;
        let mut methods = vec![0; usize::from(count)];
        stream.read_exact(&mut methods).await?;
        if !methods.contains(&0) {
            return Err(invalid());
        }
        stream.write_all(&[5, 0]).await?;
        let mut destination = [0; 4];
        stream.read_exact(&mut destination).await?;
        if destination != [5, 1, 0, 3] {
            return Err(invalid());
        }
        let mut host = vec![0; usize::from(stream.read_u8().await?)];
        stream.read_exact(&mut host).await?;
        let port = stream.read_u16().await?;
        if port != 8080 || !matches!(host.as_slice(), b"fixture.test" | b"tracker.test") {
            return Err(invalid());
        }
        stream
            .write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 31, 144])
            .await?;
    } else if first == b'C' {
        let mut head = vec![first];
        read_header(stream, &mut head).await?;
        if !head.starts_with(b"CONNECT fixture.test:8080 ")
            && !head.starts_with(b"CONNECT tracker.test:8080 ")
        {
            return Err(invalid());
        }
        stream
            .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            .await?;
    } else {
        return Err(invalid());
    }
    Ok(())
}

async fn read_header(stream: &mut TcpStream, bytes: &mut Vec<u8>) -> io::Result<()> {
    while !bytes.ends_with(b"\r\n\r\n") && bytes.len() < 16_384 {
        bytes.push(stream.read_u8().await?);
    }
    if bytes.ends_with(b"\r\n\r\n") {
        Ok(())
    } else {
        Err(invalid())
    }
}

pub(crate) async fn http_response(
    stream: &mut TcpStream,
    peer: Option<SocketAddr>,
) -> io::Result<()> {
    let mut head = Vec::new();
    read_header(stream, &mut head).await?;
    let mut body = Vec::new();
    let status = if head.starts_with(b"GET /announce") {
        if let Some(SocketAddr::V4(peer)) = peer {
            body.extend_from_slice(b"d8:intervali1e5:peers6:");
            body.extend_from_slice(&peer.ip().octets());
            body.extend_from_slice(&peer.port().to_be_bytes());
            body.push(b'e');
        } else {
            body.extend_from_slice(b"d8:intervali1e5:peers0:e");
        }
        "200 OK"
    } else if head.starts_with(b"GET /payload") {
        body.extend_from_slice(TEST_PAYLOAD);
        "200 OK"
    } else {
        "404 Not Found"
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(response.as_bytes()).await?;
    stream.write_all(&body).await
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid fixture request")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_dns_answers_a_aaaa_and_respects_v6_only() -> io::Result<()> {
        let build = |kind| {
            let mut request = b"\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x02v6\x07fixture\x04test\x00\x00".to_vec();
            request.extend([kind, 0, 1]);
            dns_answer(&request).ok_or_else(invalid)
        };
        assert_eq!(build(1)?.get(6..8), Some([0, 0].as_slice()));
        let data = build(28)?;
        assert_eq!(data.get(6..8), Some([0, 1].as_slice()));
        assert!(data.ends_with(&Ipv6Addr::new(0xfd00, 0x200, 1, 0, 0, 0, 0, 0x10).octets()));
        assert!(dns_answer(b"short").is_none());
        Ok(())
    }
}
