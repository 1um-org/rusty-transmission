//! SSDP discovery and pinned HTTP/1.1 SOAP for an IGD.

use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;

use bytes::Bytes;
use http::header::{CONNECTION, CONTENT_TYPE, HOST};
use http::{Method, Request};
use http_body_util::{BodyExt, Full};
use hyper::body::Body;
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use tokio::net::{TcpSocket, UdpSocket};
use tr_codec::CodecError;
use tr_codec::upnp_xml::{MAX_XML_BYTES, parse_igd, parse_soap_reply};

use super::DiscoveryPolicy;
use super::natpmp::Transport;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::ssrf::AllowedUrl;

const SSDP_ADDR: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 1900);
const SEARCH: &[u8] = b"M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: urn:schemas-upnp-org:device:InternetGatewayDevice:1\r\n\r\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlEndpoint {
    pub address: SocketAddr,
    pub path: String,
}

pub fn validate_control_url(url: &str, responder: IpAddr) -> Result<ControlEndpoint, EngineError> {
    let url = AllowedUrl::parse(url)?;
    let address = url
        .literal_socket_addr()
        .filter(|address| address.ip() == responder)
        .ok_or_else(|| blocked("UPnP URL must use the literal SSDP responder address"))?;
    let url = url.as_url();
    if url.scheme != "http" || url.full.contains('#') {
        return Err(blocked("UPnP URL must use plain HTTP without a fragment"));
    }
    let mut path = if url.path.is_empty() {
        "/".into()
    } else {
        url.path.clone()
    };
    if !url.query.is_empty() {
        path.push('?');
        path.push_str(&url.query);
    }
    Ok(ControlEndpoint { address, path })
}

pub fn parse_ssdp_location(packet: &[u8]) -> Option<&str> {
    let mut lines = std::str::from_utf8(packet).ok()?.lines();
    let mut status = lines.next()?.split_ascii_whitespace();
    if !matches!(status.next()?, "HTTP/1.0" | "HTTP/1.1") || status.next()? != "200" {
        return None;
    }
    lines
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_once(':'))
        .find_map(|(name, value)| {
            name.eq_ignore_ascii_case("Location")
                .then_some(value.trim_ascii())
        })
}

pub struct UpnpClient {
    endpoint: ControlEndpoint,
    local: Ipv4Addr,
    service: String,
    timeout: Duration,
}

impl UpnpClient {
    pub async fn discover(
        local: Ipv4Addr,
        policy: DiscoveryPolicy,
        timeout: Duration,
    ) -> Result<Option<Self>, EngineError> {
        if !policy.allows_portmap(IpFamily::V4)
            || policy.bind_address(IpFamily::V4) != Some(IpAddr::V4(local))
        {
            return Err(blocked(
                "UPnP bind is disabled or does not match the policy",
            ));
        }
        let socket = UdpSocket::bind(SocketAddrV4::new(local, 0)).await?;
        super::lpd::lpd_socket::bind_ssdp_device(&socket, local)?;
        socket.send_to(SEARCH, SSDP_ADDR).await?;
        let search = async {
            let mut packet = [0; 4096];
            loop {
                let (length, from) = socket.recv_from(&mut packet).await?;
                let location = packet.get(..length).and_then(parse_ssdp_location);
                if let Some(location) = location
                    && let Ok(client) = Self::load(local, location, from.ip(), timeout).await
                {
                    return Ok::<_, EngineError>(client);
                }
            }
        };
        match tokio::time::timeout(timeout, search).await {
            Ok(result) => result.map(Some),
            Err(_) => Ok(None),
        }
    }

    async fn load(
        local: Ipv4Addr,
        location: &str,
        responder: IpAddr,
        timeout: Duration,
    ) -> Result<Self, EngineError> {
        let location = validate_control_url(location, responder)?;
        let (local, xml) = exchange(local, &location, Method::GET, None, String::new()).await?;
        let description = parse_igd(&xml)?;
        let base = if description.url_base.is_empty() {
            location
        } else {
            validate_control_url(&description.url_base, responder)?
        };
        for service in [description.first, description.second] {
            if service
                .service_type
                .rsplit_once(':')
                .is_none_or(|(_, version)| version.parse::<u16>().is_err())
            {
                continue;
            }
            let endpoint = resolve_control_url(&base, &service.control_url)?;
            return Ok(Self {
                endpoint,
                local,
                service: service.service_type,
                timeout,
            });
        }
        Err(protocol_error("IGD advertises no supported WAN service"))
    }

    pub async fn map(
        &self,
        transport: Transport,
        internal: u16,
        external: u16,
        lifetime: u32,
    ) -> Result<(), EngineError> {
        if internal == 0 || external == 0 {
            return Err(protocol_error("UPnP mapping requires nonzero ports"));
        }
        let protocol = protocol(transport);
        let local = self.local;
        let args = format!(
            "<NewRemoteHost></NewRemoteHost><NewExternalPort>{external}</NewExternalPort><NewProtocol>{protocol}</NewProtocol><NewInternalPort>{internal}</NewInternalPort><NewInternalClient>{local}</NewInternalClient><NewEnabled>1</NewEnabled><NewPortMappingDescription>Transmission</NewPortMappingDescription><NewLeaseDuration>{lifetime}</NewLeaseDuration>"
        );
        self.soap("AddPortMapping", &args).await
    }

    pub async fn unmap(&self, transport: Transport, external: u16) -> Result<(), EngineError> {
        if external == 0 {
            return Err(protocol_error("UPnP mapping requires a nonzero port"));
        }
        let protocol = protocol(transport);
        let args = format!(
            "<NewRemoteHost></NewRemoteHost><NewExternalPort>{external}</NewExternalPort><NewProtocol>{protocol}</NewProtocol>"
        );
        self.soap("DeletePortMapping", &args).await
    }

    async fn soap(&self, action: &str, args: &str) -> Result<(), EngineError> {
        let service = &self.service;
        let body = format!(
            "<?xml version=\"1.0\"?><s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{action} xmlns:u=\"{service}\">{args}</u:{action}></s:Body></s:Envelope>"
        );
        let soap_action = format!("\"{service}#{action}\"");
        let operation = exchange(
            self.local,
            &self.endpoint,
            Method::POST,
            Some(&soap_action),
            body,
        );
        let (_, bytes) = tokio::time::timeout(self.timeout, operation)
            .await
            .map_err(|error| io::Error::new(ErrorKind::TimedOut, error))??;
        if parse_soap_reply(&bytes)?.get("errorCode").is_some() {
            return Err(protocol_error("gateway returned a SOAP fault"));
        }
        Ok(())
    }
}

fn resolve_control_url(
    base: &ControlEndpoint,
    control: &str,
) -> Result<ControlEndpoint, EngineError> {
    let control = control.trim_ascii();
    if control.is_empty() || control.starts_with("//") {
        return Err(blocked("invalid UPnP control URL"));
    }
    if control.contains("://") {
        return validate_control_url(control, base.address.ip());
    }
    let path = if control.starts_with('/') {
        control.to_owned()
    } else {
        let base_path = base.path.split('?').next().unwrap_or_default();
        let parent = base_path.rsplit_once('/').map_or("", |(parent, _)| parent);
        format!("{parent}/{control}")
    };
    validate_control_url(&format!("http://{}{path}", base.address), base.address.ip())
}

fn protocol(transport: Transport) -> &'static str {
    match transport {
        Transport::Tcp => "TCP",
        Transport::Udp => "UDP",
    }
}

async fn exchange(
    local: Ipv4Addr,
    endpoint: &ControlEndpoint,
    method: Method,
    action: Option<&str>,
    body: String,
) -> Result<(Ipv4Addr, Vec<u8>), EngineError> {
    let socket = TcpSocket::new_v4()?;
    socket.bind(SocketAddrV4::new(local, 0).into())?;
    let stream = socket.connect(endpoint.address).await?;
    let IpAddr::V4(local) = stream.local_addr()?.ip() else {
        return Err(protocol_error("expected an IPv4 SSDP interface"));
    };
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|_| protocol_error("could not initialize UPnP HTTP connection"))?;
    let mut request = Request::builder()
        .method(method)
        .uri(&endpoint.path)
        .header(HOST, endpoint.address.to_string())
        .header(CONNECTION, "close");
    if let Some(action) = action {
        request = request
            .header("SOAPAction", action)
            .header(CONTENT_TYPE, "text/xml; charset=\"utf-8\"");
    }
    let request = request
        .body(Full::new(Bytes::from(body)))
        .map_err(|_| protocol_error("invalid UPnP HTTP request"))?;
    let read = async {
        let reply = sender
            .send_request(request)
            .await
            .map_err(|_| protocol_error("UPnP HTTP request failed"))?;
        if !reply.status().is_success() {
            return Err(protocol_error("gateway rejected UPnP HTTP request"));
        }
        if reply
            .body()
            .size_hint()
            .upper()
            .is_some_and(|length| length > MAX_XML_BYTES as u64)
        {
            return Err(CodecError::TooLarge { max: MAX_XML_BYTES }.into());
        }
        let mut body = reply.into_body();
        let mut bytes = Vec::new();
        while let Some(frame) = body.frame().await {
            let frame = frame.map_err(|_| protocol_error("invalid UPnP HTTP response"))?;
            if let Ok(data) = frame.into_data() {
                if data.len() > MAX_XML_BYTES.saturating_sub(bytes.len()) {
                    return Err(CodecError::TooLarge { max: MAX_XML_BYTES }.into());
                }
                bytes.extend_from_slice(&data);
            }
        }
        Ok((local, bytes))
    };
    tokio::pin!(read);
    tokio::select! {
        biased;
        result = &mut read => result,
        result = connection => {
            result.map_err(|_| protocol_error("UPnP HTTP connection failed"))?;
            read.await
        }
    }
}

fn blocked(message: &str) -> EngineError {
    EngineError::PrivacyBlocked(message.into())
}

fn protocol_error(message: &str) -> EngineError {
    io::Error::new(ErrorKind::InvalidData, message).into()
}
