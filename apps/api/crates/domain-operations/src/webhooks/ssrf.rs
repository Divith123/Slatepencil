//! Where a webhook may not be sent.
//!
//! A webhook is a request the server makes to an address a customer typed. Without a guard that
//! address could be this machine, a private network or the cloud's metadata service. The guard is
//! applied **to the address about to be connected to**, after the name has been resolved, so a name
//! that resolves to something harmless when checked and to something private when connected cannot
//! get through; and an address that is not written in the canonical way is refused rather than
//! guessed at (`127.1`, `0177.0.0.1`, `2130706433` all mean 127.0.0.1 to a socket and are not IPs
//! here).
//!
//! The blocked ranges are the legacy's, no more and no fewer; the parity suite checks every range
//! edge. Gaps in that list are pinned by the test `known_gaps_in_the_legacy_list` and recorded in
//! the migration ledger rather than quietly closed, because closing them changes behaviour that
//! must be decided by the owner.
//!
//! # Differs from the legacy
//!
//! An address with a zone id (`::1%lo`, `fe80::1%eth0`) is judged by the address in front of the
//! `%`. On Bun, the legacy's production runtime, `BlockList.check("::1%lo", "ipv6")` answers `false`
//! (Node 24.22 answers `true`), so a zone-qualified loopback or link-local address slips through.
//! A URL cannot carry a zone (`new URL("http://[::1%25lo]/")` throws on both runtimes), so this is
//! reachable only through an address list a resolver returns; it is closed here anyway.
//!
//! ```
//! use domain_operations::webhooks::ssrf::is_internal;
//!
//! assert!(is_internal("127.0.0.1") && is_internal("169.254.169.254") && is_internal("::1"));
//! assert!(is_internal("::ffff:10.0.0.1")); // IPv4 inside IPv6 is looked at as IPv4
//! assert!(is_internal("localhost")); // not an address at all: refused
//! assert!(!is_internal("93.184.216.34"));
//! ```

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// `(network, prefix length)` of every IPv4 range a webhook may never reach.
const BLOCKED_V4: [(Ipv4Addr, u32); 11] = [
    (Ipv4Addr::UNSPECIFIED, 8),
    (Ipv4Addr::new(10, 0, 0, 0), 8),
    (Ipv4Addr::new(100, 64, 0, 0), 10),
    (Ipv4Addr::new(127, 0, 0, 0), 8),
    (Ipv4Addr::new(169, 254, 0, 0), 16),
    (Ipv4Addr::new(172, 16, 0, 0), 12),
    (Ipv4Addr::new(192, 0, 0, 0), 24),
    (Ipv4Addr::new(192, 168, 0, 0), 16),
    (Ipv4Addr::new(198, 18, 0, 0), 15),
    (Ipv4Addr::new(224, 0, 0, 0), 4),
    (Ipv4Addr::new(240, 0, 0, 0), 4),
];

/// The same for IPv6: unspecified, loopback, unique-local, link-local, multicast and NAT64.
const BLOCKED_V6: [(Ipv6Addr, u32); 6] = [
    (Ipv6Addr::UNSPECIFIED, 128),
    (Ipv6Addr::LOCALHOST, 128),
    (Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0), 7),
    (Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 0), 10),
    (Ipv6Addr::new(0xff00, 0, 0, 0, 0, 0, 0, 0), 8),
    (Ipv6Addr::new(0x64, 0xff9b, 0, 0, 0, 0, 0, 0), 96),
];

fn v4_in(address: Ipv4Addr, network: Ipv4Addr, prefix: u32) -> bool {
    let mask = u32::MAX.checked_shl(32 - prefix).unwrap_or(0);
    u32::from(address) & mask == u32::from(network) & mask
}

fn v6_in(address: Ipv6Addr, network: Ipv6Addr, prefix: u32) -> bool {
    let mask = u128::MAX.checked_shl(128 - prefix).unwrap_or(0);
    u128::from(address) & mask == u128::from(network) & mask
}

fn blocked_v4(address: Ipv4Addr) -> bool {
    BLOCKED_V4
        .iter()
        .any(|&(network, prefix)| v4_in(address, network, prefix))
}

/// The text of a dotted IPv4 address in canonical form only: four decimal numbers 0 to 255 with no
/// leading zeros and nothing else. Node's `isIP` accepts exactly this.
fn canonical_v4(text: &str) -> Option<Ipv4Addr> {
    let mut parts = text.split('.');
    let mut octets = [0_u8; 4];
    for slot in &mut octets {
        let part = parts.next()?;
        let ok = !part.is_empty()
            && part.len() <= 3
            && part.bytes().all(|b| b.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'));
        if !ok {
            return None;
        }
        *slot = part.parse().ok()?;
    }
    parts.next().is_none().then(|| Ipv4Addr::from(octets))
}

/// Parses an address the way Node's `net.isIP` accepts one: canonical dotted IPv4, or IPv6 with an
/// optional `%zone` suffix. Anything else is not an address.
fn parse(address: &str) -> Option<IpAddr> {
    if address.contains(':') {
        let without_zone = address.split_once('%').map_or(address, |(host, _)| host);
        if address.contains('%') && without_zone.is_empty() {
            return None;
        }
        without_zone.parse::<Ipv6Addr>().ok().map(IpAddr::V6)
    } else {
        canonical_v4(address).map(IpAddr::V4)
    }
}

/// Whether a webhook must not be sent to `address`. Text that is not an IP address is refused too,
/// so a misspelt or exotic form fails closed. IPv4 written inside IPv6 (`::ffff:a.b.c.d`) is looked
/// at as IPv4.
#[must_use]
pub fn is_internal(address: &str) -> bool {
    match parse(address) {
        None => true,
        Some(IpAddr::V4(v4)) => blocked_v4(v4),
        Some(IpAddr::V6(v6)) => {
            let mapped = v6.to_ipv4_mapped();
            mapped.map_or_else(
                || {
                    BLOCKED_V6
                        .iter()
                        .any(|&(network, prefix)| v6_in(v6, network, prefix))
                },
                blocked_v4,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zone_does_not_hide_the_address_in_front_of_it() {
        for blocked in ["::1%lo", "fe80::1%eth0", "fe80::1%", "::ffff:127.0.0.1%x"] {
            assert!(is_internal(blocked), "{blocked}");
        }
        assert!(is_internal("%eth0") && is_internal("%"));
        assert!(
            !is_internal("2001:db8::1%25eth0"),
            "a public address stays allowed with a zone"
        );
    }

    /// These are NOT blocked by the legacy list and are not blocked here. Closing any of them is a
    /// decision for the owner; this test makes sure it is made on purpose.
    #[test]
    fn known_gaps_in_the_legacy_list() {
        for open in [
            "::127.0.0.1", // IPv4-compatible IPv6 (deprecated)
            "::10.0.0.1",
            "::ffff:0:127.0.0.1", // IPv4-translated (SIIT)
            "::2",
            "fec0::1", // deprecated site-local
            "fe00::",
            "64:ff9b:1::1",   // local-use NAT64
            "2002:7f00:1::1", // 6to4 embedding 127.0.0.1
        ] {
            assert!(
                !is_internal(open),
                "{open} is open in the legacy list and must stay a conscious decision"
            );
        }
    }

    #[test]
    fn range_edges_are_exact() {
        for (address, internal) in [
            ("9.255.255.255", false),
            ("10.0.0.0", true),
            ("10.255.255.255", true),
            ("11.0.0.0", false),
            ("100.63.255.255", false),
            ("100.64.0.0", true),
            ("100.127.255.255", true),
            ("100.128.0.0", false),
            ("172.15.255.255", false),
            ("172.16.0.0", true),
            ("172.31.255.255", true),
            ("172.32.0.0", false),
            ("192.0.0.255", true),
            ("192.0.1.0", false),
            ("198.17.255.255", false),
            ("198.18.0.0", true),
            ("198.19.255.255", true),
            ("198.20.0.0", false),
            ("223.255.255.255", false),
            ("224.0.0.0", true),
            ("255.255.255.255", true),
            ("fbff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", false),
            ("fc00::", true),
            ("fdff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", true),
            ("fe80::", true),
            ("febf:ffff::1", true),
            ("ff00::", true),
            ("64:ff9a:ffff:ffff:ffff:ffff:ffff:ffff", false),
            ("64:ff9b::", true),
            ("64:ff9b::ffff:ffff", true),
        ] {
            assert_eq!(is_internal(address), internal, "{address}");
        }
    }

    #[test]
    fn anything_that_is_not_a_canonical_address_is_refused() {
        for text in [
            "",
            " ",
            "localhost",
            "127.1",
            "0177.0.0.1",
            "0x7f.0.0.1",
            "2130706433",
            "1.2.3",
            "1.2.3.4.5",
            "01.2.3.4",
            "256.1.1.1",
            " 1.2.3.4",
            "1.2.3.4 ",
            "[::1]",
            "::g",
            ":::",
            "١٢٧.٠.٠.١",
        ] {
            assert!(is_internal(text), "{text:?}");
        }
    }
}
