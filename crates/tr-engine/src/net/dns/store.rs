//! Uncached handle lookup that fills the positive and negative caches.

use std::io::{self, ErrorKind};
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::Duration;

use super::tag_dns_error;
use crate::error::EngineError;
use crate::seams::{DNS_NEG_CACHE_TTL, DnsHandle};

pub(super) async fn lookup_store(
    handle: &DnsHandle,
    host: &str,
    port: u16,
    ttl: Duration,
) -> Result<Vec<SocketAddr>, EngineError> {
    let name = host.to_owned();
    let reply = crate::spawner::submit_dns(handle, move || {
        (name.as_str(), port)
            .to_socket_addrs()
            .map(Iterator::collect::<Vec<_>>)
    })?;
    let found = match reply.await {
        Ok(Ok(addrs)) => addrs,
        Ok(Err(error)) => {
            handle.store_negative(
                host,
                port,
                error.kind(),
                error.to_string(),
                DNS_NEG_CACHE_TTL,
            );
            handle.note_lookup_outcome(false);
            return Err(tag_dns_error(error).into());
        }
        Err(error) => {
            return Err(io::Error::new(ErrorKind::BrokenPipe, error).into());
        }
    };
    if !found.is_empty() {
        handle.store(host, port, found.clone(), ttl);
        handle.note_lookup_outcome(true);
        Ok(found)
    } else {
        handle.store_negative(
            host,
            port,
            ErrorKind::NotFound,
            "DNS returned no addresses".to_owned(),
            DNS_NEG_CACHE_TTL,
        );
        handle.note_lookup_outcome(false);
        Err(io::Error::new(ErrorKind::NotFound, "DNS returned no addresses").into())
    }
}
