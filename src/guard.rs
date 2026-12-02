//! Which addresses a stranger may make the application fetch.
//!
//! A request the application sends comes from inside its network, where databases, admin
//! panels, and the cloud's metadata service answer without asking who is calling. So an address
//! is only fetched when every IP address it resolves to is a public one.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::http::client::reqwest::Url;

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

    // A name that doesn't resolve can't be fetched either, so the request itself reports that.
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
    let [first, second, ..] = ip.octets();
    let shared = first == 100 && (64..128).contains(&second);

    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || first == 0
        || shared)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    let unique_local = first & 0xfe00 == 0xfc00;
    let link_local = first & 0xffc0 == 0xfe80;

    !(ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() || unique_local || link_local)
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
        ] {
            assert!(!public(ip), "{ip} is not public");
        }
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
