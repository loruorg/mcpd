//! Which addresses a URL that a customer typed may reach.
//!
//! On a daemon with accounts the people who type URLs are not the people who
//! run it, so a URL that led into the daemon's own network would hand them
//! that network: the metadata service, a database, another tenant's service.
//! Checking the name before the request is not enough, because the name can
//! resolve to something else a moment later. So the check sits in the
//! resolver of the client that makes the connection, and the address checked
//! is the address connected to. Redirects are refused, because a public host
//! could answer with a private one.
//!
//! On a daemon with no accounts the person who types the URL already runs it,
//! and a webhook to a service on the same host is the ordinary case, so
//! nothing is refused.

use crate::error::{ApiError, ApiResult};
use crate::state::ServerConfig;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

/// How long one request to a customer's URL may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The longest URL taken.
const MAX_URL_BYTES: usize = 2048;

/// Who may be reached by a URL a customer typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Any address, over HTTP or HTTPS.
    Anywhere,
    /// Public addresses only, over HTTPS only.
    PublicOnly,
}

/// Whether an address is one the public internet routes.
#[must_use]
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => is_public_v4(v),
        IpAddr::V6(v) => is_public_v6(v),
    }
}

fn is_public_v4(v: Ipv4Addr) -> bool {
    let [a, b, c, _] = v.octets();
    !(a == 0
        || a == 10
        || a == 127
        || a >= 224
        || (a == 100 && (64..128).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..32).contains(&b))
        || (a == 192 && b == 168)
        || (a == 192 && b == 0 && (c == 0 || c == 2))
        || (a == 192 && b == 88 && c == 99)
        || (a == 198 && (b == 18 || b == 19))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113))
}

/// Only global unicast, `2000::/3`, less the blocks inside it that carry an
/// IPv4 address or are set aside: a translated or tunnelled address would
/// otherwise name a private one in a form no other rule here reads.
fn is_public_v6(v: Ipv6Addr) -> bool {
    if let Some(mapped) = v.to_ipv4_mapped() {
        return is_public_v4(mapped);
    }
    let s = v.segments();
    (s[0] & 0xe000) == 0x2000
        && s[0] != 0x2002
        && !(s[0] == 0x2001 && (s[1] < 0x0200 || s[1] == 0x0db8))
        && s[0] != 0x3fff
}

/// The refusal, which reaches the customer, so it names no address.
#[derive(Debug, thiserror::Error)]
#[error("the host is not on the public internet")]
struct NotPublic;

/// A resolver that answers only when every address of the name is public.
struct PublicResolver;

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let found: Vec<SocketAddr> =
                tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            if found.iter().any(|a| !is_public(a.ip())) {
                return Err(NotPublic.into());
            }
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

/// The client for URLs that customers typed, and the rule it applies.
#[derive(Debug, Clone)]
pub struct CustomerClient {
    reach: Reach,
    http: reqwest::Client,
}

impl CustomerClient {
    /// The client this configuration calls for: public addresses only on a
    /// daemon with accounts.
    #[must_use]
    pub fn new(config: &ServerConfig) -> Self {
        Self::with_reach(if config.accounts_enabled() {
            Reach::PublicOnly
        } else {
            Reach::Anywhere
        })
    }

    /// A client with this reach.
    #[must_use]
    pub fn with_reach(reach: Reach) -> Self {
        let build = || {
            let b = reqwest::Client::builder()
                .timeout(TIMEOUT)
                .redirect(reqwest::redirect::Policy::none());
            match reach {
                Reach::Anywhere => b,
                // No proxy from the environment: a proxy resolves the name
                // itself, and the check here would never see the address.
                Reach::PublicOnly => {
                    b.https_only(true).no_proxy().dns_resolver(Arc::new(PublicResolver))
                }
            }
        };
        let http = build().build().expect("the TLS backend starts, as it did for `outbound`");
        Self { reach, http }
    }

    /// Which addresses this client reaches.
    #[must_use]
    pub const fn reach(&self) -> Reach {
        self.reach
    }

    /// Check a URL before it is used, and hand back the client to use it with.
    ///
    /// An address written as a literal never reaches a resolver, so it is
    /// refused here.
    ///
    /// # Errors
    /// Why the URL cannot be used, in words for the person who typed it.
    pub fn open(&self, raw: &str) -> Result<&reqwest::Client, String> {
        if raw.len() > MAX_URL_BYTES {
            return Err(format!("the URL is longer than {MAX_URL_BYTES} bytes"));
        }
        let url = url::Url::parse(raw).map_err(|_| "that is not a URL".to_owned())?;
        match (url.scheme(), self.reach) {
            ("https", _) | ("http", Reach::Anywhere) => {}
            ("http", Reach::PublicOnly) => return Err("the URL must start with https://".into()),
            _ => return Err("the URL must start with https:// or http://".into()),
        }
        let literal = match url.host() {
            None => return Err("the URL names no host".into()),
            Some(url::Host::Domain(_)) => None,
            Some(url::Host::Ipv4(v)) => Some(IpAddr::V4(v)),
            Some(url::Host::Ipv6(v)) => Some(IpAddr::V6(v)),
        };
        if self.reach == Reach::PublicOnly && literal.is_some_and(|ip| !is_public(ip)) {
            return Err(NotPublic.to_string());
        }
        Ok(&self.http)
    }

    /// [`open`](Self::open), and resolve the name too, for a URL about to be
    /// saved. The person who typed it hears about a private or misspelt host
    /// now rather than from a failed delivery.
    ///
    /// # Errors
    /// A 400 naming `field`.
    pub async fn check(&self, field: &str, raw: &str) -> ApiResult<()> {
        let bad = |message: String| ApiError::BadParam { field: field.to_owned(), message };
        self.open(raw).map_err(bad)?;
        if self.reach == Reach::Anywhere {
            return Ok(());
        }
        let host = url::Url::parse(raw).ok().and_then(|u| u.domain().map(str::to_owned));
        let Some(host) = host else { return Ok(()) };
        let found: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 443))
            .await
            .map_err(|_| bad(format!("the host {host:?} does not resolve")))?
            .collect();
        if found.is_empty() || found.iter().any(|a| !is_public(a.ip())) {
            return Err(bad(NotPublic.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_special_addresses_are_not_public() {
        for ip in [
            "0.0.0.0",
            "10.1.2.3",
            "100.64.0.1",
            "100.127.255.255",
            "127.0.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "172.31.255.255",
            "192.0.0.1",
            "192.0.2.1",
            "192.168.1.1",
            "198.18.0.1",
            "198.51.100.1",
            "203.0.113.1",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "fc00::1",
            "fd00:ec2::254",
            "fe80::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
            "64:ff9b::a9fe:a9fe",
            "2002:a9fe:a9fe::1",
            "2001::1",
            "2001:db8::1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip} must be refused");
        }
        for ip in [
            "1.1.1.1",
            "100.63.255.255",
            "100.128.0.1",
            "172.15.0.1",
            "172.32.0.1",
            "192.0.1.1",
            "198.20.0.1",
            "2606:4700:4700::1111",
            "2a00:1450:4001:80b::200e",
            "::ffff:1.1.1.1",
        ] {
            assert!(is_public(ip.parse().unwrap()), "{ip} must be allowed");
        }
    }

    #[test]
    fn a_public_only_client_refuses_other_schemes_and_private_literals() {
        let c = CustomerClient::with_reach(Reach::PublicOnly);
        for url in [
            "http://example.com/x",
            "ftp://example.com",
            "https://127.0.0.1/x",
            "https://[::1]/x",
            "https://2130706433/",
            "https://0x7f.1/",
            "https://169.254.169.254/latest/meta-data",
            "https://[::ffff:10.0.0.1]/",
            "not a url",
            "https://",
        ] {
            assert!(c.open(url).is_err(), "{url} must be refused");
        }
        assert!(c.open("https://example.com/hook").is_ok());
        let any = CustomerClient::with_reach(Reach::Anywhere);
        assert!(any.open("http://127.0.0.1:9000/hook").is_ok());
        assert!(any.open("file:///etc/passwd").is_err());
    }

    /// The check that matters: a name that passes [`CustomerClient::open`] and
    /// resolves to this machine is refused when the connection is made.
    #[tokio::test]
    async fn a_name_that_resolves_to_a_private_address_is_never_connected_to() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("https://localhost:{}/", listener.local_addr().unwrap().port());
        let c = CustomerClient::with_reach(Reach::PublicOnly);
        let error = c.open(&url).unwrap().get(&url).send().await.unwrap_err();
        let said = crate::outbound_error(error);
        assert!(said.contains("not on the public internet"), "{said}");
        let touched = tokio::time::timeout(Duration::from_millis(100), listener.accept()).await;
        assert!(touched.is_err(), "the connection was opened before the address was checked");
        assert!(c.check("url", &url).await.is_err());
    }
}
