//! Which addresses a stranger may make the application fetch.
//!
//! A request the application sends comes from inside its network, where databases, admin
//! panels, and the cloud's metadata service answer without asking who is calling. So an address
//! is only fetched when every IP address it resolves to is a public one.
//!
//! Checking a name and then letting the HTTP client look it up again would leave a gap: a name
//! server can answer the check with a public address and the client with `127.0.0.1`. So the
//! client looks names up through [`PublicOnly`], and connects to the addresses that were
//! checked, never to others.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::http::client::reqwest::Url;
use laravel::http::client::reqwest::dns::{Addrs, Name, Resolve, Resolving};

/// Looks names up for the HTTP client, and refuses a name that leads into a private network.
pub(crate) struct PublicOnly;

impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let addresses: Vec<_> = tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            if addresses.is_empty() || addresses.iter().any(|address| !is_public(address.ip())) {
                return Err(format!("{} leads into a private network", name.as_str()).into());
            }

            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}

/// Checks that the address is one a stranger may have fetched.
pub(crate) async fn check(url: &Url, allow_private: bool) -> laravel::Result<()> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(refused(url, "it isn't an http or https address"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(refused(url, "it carries a user name or a password"));
    }
    if allow_private {
        return Ok(());
    }

    let Some(host) = url.host_str() else {
        return Err(refused(url, "it names no host"));
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');

    if let Ok(ip) = host.parse::<IpAddr>() {
        return if is_public(ip) {
            Ok(())
        } else {
            Err(refused(url, "it leads into a private network"))
        };
    }

    // Refused here for a message that says why. A name that can't be looked up is left to the
    // request: it goes through `PublicOnly`, which is what decides where a connection may lead.
    let port = url.port_or_known_default().unwrap_or(443);
    let Ok(addresses) = tokio::net::lookup_host((host, port)).await else {
        return Ok(());
    };
    for address in addresses {
        if !is_public(address.ip()) {
            return Err(refused(url, "it leads into a private network"));
        }
    }

    Ok(())
}

fn refused(url: &Url, reason: &str) -> laravel::Error {
    laravel::Error::msg(format!("{url} wasn't fetched, because {reason}."))
}

fn is_public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [first, second, third, _] = ip.octets();
    let shared = first == 100 && (64..128).contains(&second);
    let protocol_assignments = (first, second, third) == (192, 0, 0);
    let benchmarking = first == 198 && (18..20).contains(&second);
    let reserved = first >= 240;
    let relayed_6to4 = (first, second, third) == (192, 88, 99);

    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || first == 0
        || relayed_6to4
        || shared
        || protocol_assignments
        || benchmarking
        || reserved)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let segments = ip.segments();
    let first = segments[0];
    let unique_local = first & 0xfe00 == 0xfc00;
    let link_local = first & 0xffc0 == 0xfe80;
    // Addresses that carry an IPv4 address inside, which a gateway would connect to: NAT64,
    // 6to4, and the old IPv4-compatible form.
    let translated = segments[..6] == [0x64, 0xff9b, 0, 0, 0, 0]
        || segments[..3] == [0x64, 0xff9b, 1]
        || first == 0x2002
        || segments[..2] == [0x2001, 0]
        || segments[..6] == [0; 6]
        || segments[..6] == [0, 0, 0, 0, 0xffff, 0];
    let site_local = first & 0xffc0 == 0xfec0;
    let discarded = segments[..4] == [0x100, 0, 0, 0];

    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || unique_local
        || link_local
        || site_local
        || discarded
        || translated)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn public(ip: &str) -> bool {
        is_public(ip.parse().expect("an address"))
    }

    #[test]
    fn addresses_inside_a_network_are_not_public() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "::",
            "fd00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "64:ff9b::7f00:1",
            "64:ff9b::a9fe:a9fe",
            "2002:7f00:1::1",
            "::127.0.0.1",
            "198.18.0.1",
            "198.19.255.255",
            "240.0.0.1",
            "255.255.255.255",
            "192.0.0.8",
            "192.88.99.1",
            "64:ff9b:1::a00:1",
            "2001::1",
            "fec0::1",
            "100::1",
            "::ffff:0:10.0.0.1",
        ] {
            assert!(!public(ip), "{ip} is not public");
        }
    }

    #[test]
    fn the_client_is_never_given_an_address_inside_the_network() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        let name: Name = "localhost".parse().expect("a name");

        let answer = runtime.block_on(PublicOnly.resolve(name));

        assert!(answer.is_err_and(|error| error.to_string().contains("private network")));
    }

    #[test]
    fn addresses_on_the_internet_are_public() {
        for ip in [
            "8.8.8.8",
            "203.0.113.7",
            "172.32.0.1",
            "100.128.0.1",
            "2606:4700::1111",
        ] {
            assert!(public(ip), "{ip} is public");
        }
    }
}
