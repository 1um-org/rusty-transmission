use std::net::{IpAddr, SocketAddr};

use http::{StatusCode, uri::Authority};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use tr_codec::url::percent_decode;

use crate::error::EngineError;
use crate::seams::EnvMode;

use super::{FamilyPolicy, IpFamily};

const MAX_CONNECT_HEADER: usize = 16 * 1024;
type Credentials = (Vec<u8>, Vec<u8>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProxyScheme {
    Socks5h,
    Http,
    Https,
}

#[derive(Clone)]
pub struct ProxyConfig {
    scheme: ProxyScheme,
    host: String,
    port: u16,
    auth: Option<Credentials>,
}

impl ProxyConfig {
    pub fn from_settings(url: Option<&str>, env: &EnvMode) -> Result<Option<Self>, EngineError> {
        for name in [
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
        ] {
            if env.var_os(name).is_some() {
                return Err(EngineError::ProxyRejected(format!("{name} is set")));
            }
        }
        url.filter(|url| !url.is_empty())
            .map(Self::parse)
            .transpose()
    }

    pub fn parse(url: &str) -> Result<Self, EngineError> {
        let (scheme, authority) = url
            .split_once("://")
            .ok_or_else(|| rejected("invalid proxy URL"))?;
        let (scheme, default_port) = match scheme.to_ascii_lowercase().as_str() {
            "socks5h" => (ProxyScheme::Socks5h, 1080),
            "http" => (ProxyScheme::Http, 80),
            "https" => (ProxyScheme::Https, 443),
            _ => return Err(rejected("unsupported proxy scheme")),
        };
        let authority = authority.strip_suffix('/').unwrap_or(authority);
        if authority.contains(['/', '?', '#']) {
            return Err(rejected("proxy URL must contain only an authority"));
        }
        let (userinfo, endpoint) = authority
            .rsplit_once('@')
            .map_or((None, authority), |(user, addr)| (Some(user), addr));
        let endpoint: Authority = endpoint
            .parse()
            .map_err(|_| rejected("invalid proxy authority"))?;
        let port = endpoint
            .port_u16()
            .or_else(|| (endpoint.as_str() == endpoint.host()).then_some(default_port))
            .filter(|port| *port != 0)
            .ok_or_else(|| rejected("invalid proxy port"))?;
        let host = checked_host(endpoint.host())?.to_owned();
        let auth = userinfo.map(|user| credentials(user, scheme)).transpose()?;
        Ok(Self {
            scheme,
            host,
            port,
            auth,
        })
    }

    pub const fn scheme(&self) -> ProxyScheme {
        self.scheme
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub const fn port(&self) -> u16 {
        self.port
    }

    /// Connect only to the proxy address pinned by the caller's resolver and family policy.
    pub async fn connect_proxy(
        &self,
        resolved: SocketAddr,
        policy: FamilyPolicy,
    ) -> Result<TcpStream, EngineError> {
        policy.require(IpFamily::of(resolved.ip()))?;
        let wrong_literal = self
            .host
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip != resolved.ip());
        if resolved.port() != self.port || wrong_literal {
            return Err(rejected("proxy address does not match configuration"));
        }
        Ok(TcpStream::connect(resolved).await?)
    }

    pub async fn handshake(
        &self,
        stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
        host: &str,
        port: u16,
    ) -> Result<(), EngineError> {
        let host = destination(host, port)?;
        match self.scheme {
            ProxyScheme::Socks5h => socks5h(stream, host, port, self.auth.as_ref()).await,
            ProxyScheme::Http => http_connect(stream, host, port, self.auth.as_ref()).await,
            ProxyScheme::Https => Err(rejected("HTTPS proxy requires TLS transport")),
        }
    }

    pub async fn handshake_tls(
        &self,
        stream: &mut TlsStream<TcpStream>,
        host: &str,
        port: u16,
    ) -> Result<(), EngineError> {
        if self.scheme != ProxyScheme::Https {
            return Err(rejected("TLS proxy transport requires https scheme"));
        }
        http_connect(stream, destination(host, port)?, port, self.auth.as_ref()).await
    }
}

fn rejected(reason: &str) -> EngineError {
    EngineError::ProxyRejected(reason.into())
}

fn checked_host(host: &str) -> Result<&str, EngineError> {
    if let Some(inner) = host
        .strip_prefix('[')
        .and_then(|text| text.strip_suffix(']'))
        && inner.parse::<std::net::Ipv6Addr>().is_ok()
    {
        return Ok(inner);
    }
    if host.parse::<IpAddr>().is_ok()
        || (host.len() <= 255
            && host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_'))
            && host.bytes().any(|byte| byte.is_ascii_alphanumeric()))
    {
        return Ok(host);
    }
    Err(rejected("invalid proxy host or tunnel destination"))
}

fn destination(host: &str, port: u16) -> Result<&str, EngineError> {
    if port == 0 {
        return Err(rejected("invalid tunnel port"));
    }
    checked_host(host)
}

fn credentials(userinfo: &str, scheme: ProxyScheme) -> Result<Credentials, EngineError> {
    let (user, password) = userinfo.split_once(':').unwrap_or((userinfo, ""));
    let (user, password) = (percent_decode(user), percent_decode(password));
    if user.is_empty()
        || user.len() > 255
        || password.len() > 255
        || user.iter().chain(&password).any(u8::is_ascii_control)
        || (scheme == ProxyScheme::Socks5h && password.is_empty())
        || (scheme != ProxyScheme::Socks5h && user.contains(&b':'))
    {
        return Err(rejected("invalid proxy credentials"));
    }
    Ok((user, password))
}

async fn socks5h(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    host: &str,
    port: u16,
    auth: Option<&Credentials>,
) -> Result<(), EngineError> {
    let method = if auth.is_some() { 2 } else { 0 };
    stream.write_all(&[5, 1, method]).await?;
    stream.flush().await?;
    let mut selection = [0; 2];
    stream.read_exact(&mut selection).await?;
    if selection != [5, method] {
        return Err(rejected("SOCKS5 authentication method rejected"));
    }
    if let Some((user, password)) = auth {
        let mut message = vec![1, user.len() as u8];
        message.extend_from_slice(user);
        message.push(password.len() as u8);
        message.extend_from_slice(password);
        stream.write_all(&message).await?;
        stream.flush().await?;
        stream.read_exact(&mut selection).await?;
        if selection != [1, 0] {
            return Err(rejected("SOCKS5 credentials rejected"));
        }
    }
    let mut request = vec![5, 1, 0, 3, host.len() as u8];
    request.extend_from_slice(host.as_bytes());
    request.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&request).await?;
    stream.flush().await?;
    let mut reply = [0; 4];
    stream.read_exact(&mut reply).await?;
    let address_len = match reply {
        [5, 0, 0, 1] => 4,
        [5, 0, 0, 3] => usize::from(stream.read_u8().await?),
        [5, 0, 0, 4] => 16,
        _ => return Err(rejected("SOCKS5 CONNECT rejected")),
    };
    let mut address_and_port = vec![0; address_len + 2];
    stream.read_exact(&mut address_and_port).await?;
    Ok(())
}

async fn http_connect(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    host: &str,
    port: u16,
    auth: Option<&Credentials>,
) -> Result<(), EngineError> {
    let authority = if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    let mut request = format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n");
    if let Some((user, pass)) = auth {
        request.push_str("Proxy-Authorization: Basic ");
        encode_basic(
            &[user.as_slice(), b":", pass.as_slice()].concat(),
            &mut request,
        );
        request.push_str("\r\n");
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes()).await?;
    stream.flush().await?;
    let mut response = Vec::new();
    // Read exactly through the header terminator, preserving bytes from the tunnel.
    while response.len() < MAX_CONNECT_HEADER {
        response.push(stream.read_u8().await?);
        if response.ends_with(b"\r\n\r\n") {
            return connect_status(&response);
        }
    }
    Err(rejected("HTTP CONNECT response headers too large"))
}

fn connect_status(bytes: &[u8]) -> Result<(), EngineError> {
    let mut fields = bytes.split(|&byte| matches!(byte, b' ' | b'\r' | b'\n'));
    if !matches!(fields.next(), Some(b"HTTP/1.0" | b"HTTP/1.1"))
        || !fields
            .next()
            .and_then(|code| StatusCode::from_bytes(code).ok())
            .is_some_and(|status| status.is_success())
    {
        return Err(rejected("HTTP CONNECT rejected"));
    }
    Ok(())
}

fn encode_basic(bytes: &[u8], output: &mut String) {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for chunk in bytes.chunks(3) {
        let mut padded = [0; 3];
        for (dst, &src) in padded.iter_mut().zip(chunk) {
            *dst = src;
        }
        let [a, b, c] = padded;
        let digits = [
            a >> 2,
            ((a & 3) << 4) | (b >> 4),
            ((b & 15) << 2) | (c >> 6),
            c & 63,
        ];
        for &digit in digits.iter().take(chunk.len() + 1) {
            output.push(char::from(
                ALPHABET.get(digit as usize).copied().unwrap_or(b'A'),
            ));
        }
        output.extend(std::iter::repeat_n('=', 3 - chunk.len()));
    }
}
