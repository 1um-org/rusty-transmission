//! One outbound HTTP job: proxy/TLS/client setup plus the webseed-batch or plain fetch.

use http::{HeaderMap, StatusCode};
use std::{io, time::Duration};

use crate::error::EngineError;
use crate::net::http_fetch::{CookieEntry, FetchOptions, fetch_kind_lazy_counted};
use crate::net::tls::{LazyTls, SharedTlsConfig};
use crate::net::{
    bind::BindAddresses, http_caps::ResponseKind, http_client::HttpClient, proxy::ProxyConfig,
    ssrf::SsrfPolicy,
};
use crate::seams::{EnvMode, PrivacyProfile};
use crate::session::mediators::{WebseedTask, run_webseed_batch_lazy};
use crate::spawner::DnsProcPool;

pub(in crate::session::actor) struct FetchJob {
    pub(in crate::session::actor) url: String,
    pub(in crate::session::actor) headers: HeaderMap,
    pub(in crate::session::actor) cookies: Vec<CookieEntry>,
    pub(in crate::session::actor) raw_proxy: Option<String>,
    pub(in crate::session::actor) env: EnvMode,
    pub(in crate::session::actor) policy: SsrfPolicy,
    pub(in crate::session::actor) profile: PrivacyProfile,
    pub(in crate::session::actor) bind: BindAddresses,
    pub(in crate::session::actor) ipv6: bool,
    pub(in crate::session::actor) now: i64,
}
impl FetchJob {
    #[cfg(test)]
    pub(in crate::session::actor) async fn run_op(
        self,
        pool: &mut DnsProcPool,
        webseed: Option<&WebseedTask>,
    ) -> Result<Vec<u8>, EngineError> {
        let mut transferred = 0;
        self.run_op_tls(pool, None, ResponseKind::General, webseed, &mut transferred)
            .await
    }

    pub(in crate::session::actor) async fn run_op_tls(
        self,
        pool: &mut DnsProcPool,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
    ) -> Result<Vec<u8>, EngineError> {
        let mut lazy_tls = LazyTls::default();
        let mut net = crate::net::telemetry::NetCounters::default();
        self.run_op_lazy(
            pool,
            shared_tls,
            kind,
            webseed,
            transferred,
            (&mut lazy_tls, &mut net),
        )
        .await
    }

    pub(in crate::session::actor) async fn run_op_lazy(
        self,
        pool: &mut DnsProcPool,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
        (lazy_tls, net): (&mut LazyTls, &mut crate::net::telemetry::NetCounters),
    ) -> Result<Vec<u8>, EngineError> {
        let proxy = ProxyConfig::from_settings(self.raw_proxy.as_deref(), &self.env)?;
        let client = HttpClient {
            tls: shared_tls,
            proxy: proxy.as_ref(),
            policy: &self.policy,
            bind: Some(self.bind),
            ipv6_enabled: self.ipv6,
            timeout: Duration::from_secs(if webseed.is_some() { 30 } else { 20 }),
        };
        if let Some(task) = webseed {
            let ctx = (self.cookies.as_slice(), self.profile, self.now);
            let lazy = (&self.env, lazy_tls);
            run_webseed_batch_lazy(&client, pool, task, ctx, lazy, (transferred, net))
                .await
                .map(|(b, c)| {
                    *transferred = c;
                    b
                })
                .map_err(|e| {
                    *transferred = e.transferred;
                    e.error
                })
        } else {
            let opts = FetchOptions {
                url: &self.url,
                headers: self.headers,
                range: None,
                cookies: &self.cookies,
                profile: self.profile,
                now_unix: self.now,
            };
            match fetch_kind_lazy_counted(&client, pool, opts, kind, (&self.env, lazy_tls), net)
                .await
            {
                Ok(r) if r.status() == StatusCode::OK => Ok(r.into_body().into_vec()),
                Ok(r) => Err(io::Error::other(r.status().to_string()).into()),
                Err(error) => Err(error),
            }
        }
    }
}
