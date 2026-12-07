//! SOCKS5h CONNECT request encoding.

use std::net::IpAddr;

/// SOCKS5 CONNECT request: ATYP 1/4 for IP literals, ATYP 3 for names.
pub(super) fn socks5_connect(host: &str, port: u16) -> Vec<u8> {
    let mut request = vec![5, 1, 0];
    match host.parse::<IpAddr>().map(|ip| ip.to_canonical()) {
        Ok(IpAddr::V4(ip)) => {
            request.push(1);
            request.extend_from_slice(&ip.octets());
        }
        Ok(IpAddr::V6(ip)) => {
            request.push(4);
            request.extend_from_slice(&ip.octets());
        }
        Err(_) => {
            request.extend_from_slice(&[3, host.len() as u8]);
            request.extend_from_slice(host.as_bytes());
        }
    }
    request.extend_from_slice(&port.to_be_bytes());
    request
}

#[cfg(test)]
mod tests {
    use super::socks5_connect;

    #[test]
    fn socks5_uses_ip_atyp_for_literals() {
        assert_eq!(
            socks5_connect("1.2.3.4", 80),
            [5, 1, 0, 1, 1, 2, 3, 4, 0, 80]
        );
        let v6 = socks5_connect("::1", 443);
        assert_eq!(v6.get(..4), Some(&[5, 1, 0, 4][..]));
        assert_eq!(v6.len(), 4 + 16 + 2);
        assert_eq!(v6.get(19), Some(&1));
        assert_eq!(v6.get(20..), Some(&[1, 187][..]));
    }

    #[test]
    fn socks5_canonicalizes_ipv4_mapped_ipv6_literals() {
        assert_eq!(
            socks5_connect("::ffff:1.2.3.4", 80),
            [5, 1, 0, 1, 1, 2, 3, 4, 0, 80]
        );
        assert_eq!(
            socks5_connect("::ffff:7f00:1", 443),
            [5, 1, 0, 1, 127, 0, 0, 1, 1, 187]
        );
    }

    #[test]
    fn socks5_uses_domain_atyp_for_names() {
        assert_eq!(
            socks5_connect("a.b", 1),
            [5, 1, 0, 3, 3, b'a', b'.', b'b', 0, 1]
        );
    }
}
