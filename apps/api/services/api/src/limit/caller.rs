//! Who is calling: the address a request really came from.
//!
//! A client can send any `X-Forwarded-For` it likes, so it is believed only when the connection
//! itself comes from a proxy the operator named in `TRUSTED_PROXIES`. Then the address that
//! counts is the nearest one in the header that is not itself a trusted proxy.

use std::net::IpAddr;

/// A range of addresses: one address, or a prefix such as `10.0.0.0/8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    network: u128,
    /// Bits of `network` that must match, counted in the 128-bit form of the address.
    bits: u8,
    v4: bool,
}

fn widen(ip: IpAddr) -> (u128, bool) {
    match ip {
        IpAddr::V4(v4) => (u128::from(u32::from(v4)), true),
        IpAddr::V6(v6) => (u128::from(v6), false),
    }
}

impl Range {
    fn parse(text: &str) -> Option<Self> {
        let (address, prefix) = match text.split_once('/') {
            Some((address, prefix)) => (address, Some(prefix)),
            None => (text, None),
        };
        let (network, v4) = widen(address.trim().parse().ok()?);
        let full: u8 = if v4 { 32 } else { 128 };
        let bits = match prefix {
            None => full,
            Some(p) => p.trim().parse::<u8>().ok().filter(|b| *b <= full)?,
        };
        Some(Self { network, bits, v4 })
    }

    fn holds(&self, ip: IpAddr) -> bool {
        let (value, v4) = widen(ip);
        if v4 != self.v4 {
            return false;
        }
        let full: u32 = if self.v4 { 32 } else { 128 };
        let keep = u32::from(self.bits);
        if keep == 0 {
            return true;
        }
        let shift = full - keep;
        (value >> shift) == (self.network >> shift)
    }
}

/// The proxies whose `X-Forwarded-For` is believed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Proxies(Vec<Range>);

impl Proxies {
    /// No proxy is trusted: the connection's own address always counts.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Reads a comma-separated list of addresses and ranges.
    ///
    /// # Errors
    ///
    /// The entry that is not an address or a range.
    ///
    /// ```
    /// use api::limit::Proxies;
    ///
    /// assert!(Proxies::parse("10.0.0.0/8, 192.168.1.5, fd00::/8").is_ok());
    /// assert!(Proxies::parse("").is_ok());
    /// assert_eq!(Proxies::parse("10.0.0.0/33"), Err("10.0.0.0/33".to_owned()));
    /// ```
    pub fn parse(list: &str) -> Result<Self, String> {
        list.split(',')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .map(|entry| Range::parse(entry).ok_or_else(|| entry.to_owned()))
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }

    fn trusts(&self, ip: IpAddr) -> bool {
        self.0.iter().any(|range| range.holds(ip))
    }

    /// The address a request counts under: the connection's, or, when that is a trusted proxy,
    /// the nearest address in `forwarded_for` that is not a trusted proxy.
    ///
    /// `None` when the connection's address is unknown (a request that did not arrive over a
    /// socket, such as one made in a test).
    ///
    /// ```
    /// use api::limit::Proxies;
    ///
    /// let proxies = Proxies::parse("10.0.0.0/8").unwrap();
    /// let peer = "10.1.1.1".parse().ok();
    /// assert_eq!(proxies.client(peer, Some("203.0.113.9, 10.2.2.2")), Some("203.0.113.9".parse().unwrap()));
    /// // A header from anyone else is ignored.
    /// let stranger = "198.51.100.7".parse().ok();
    /// assert_eq!(proxies.client(stranger, Some("203.0.113.9")), stranger);
    /// ```
    #[must_use]
    pub fn client(&self, peer: Option<IpAddr>, forwarded_for: Option<&str>) -> Option<IpAddr> {
        let peer = peer?;
        if !self.trusts(peer) {
            return Some(peer);
        }
        let nearest = forwarded_for.and_then(|header| {
            header
                .rsplit(',')
                .filter_map(|part| part.trim().parse::<IpAddr>().ok())
                .find(|ip| !self.trusts(*ip))
        });
        Some(nearest.unwrap_or(peer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn ranges_match_by_prefix_in_both_families_and_never_across_them() {
        let proxies = Proxies::parse("10.0.0.0/8, 192.168.1.5, fd00::/8, ::1").unwrap();
        for yes in ["10.255.255.255", "192.168.1.5", "fd12::1", "::1"] {
            assert!(proxies.trusts(ip(yes)), "{yes}");
        }
        for no in ["11.0.0.1", "192.168.1.6", "fe80::1", "2001:db8::1"] {
            assert!(!proxies.trusts(ip(no)), "{no}");
        }
        // The v4-mapped form of a v6 address is a different family here.
        assert!(
            !Proxies::parse("10.0.0.0/8")
                .unwrap()
                .trusts(ip("::ffff:10.0.0.1"))
        );
    }

    #[test]
    fn a_range_of_everything_and_a_single_address_both_work() {
        assert!(Proxies::parse("0.0.0.0/0").unwrap().trusts(ip("8.8.8.8")));
        let one = Proxies::parse("203.0.113.1/32").unwrap();
        assert!(one.trusts(ip("203.0.113.1")) && !one.trusts(ip("203.0.113.2")));
    }

    #[test]
    fn bad_entries_are_named() {
        for bad in ["nope", "10.0.0.0/40", "::/129", "10.0.0.0/x", "1.2.3"] {
            assert_eq!(Proxies::parse(bad), Err(bad.to_owned()));
        }
    }

    #[test]
    fn a_stranger_cannot_choose_its_own_address() {
        let proxies = Proxies::parse("10.0.0.0/8").unwrap();
        let stranger = Some(ip("198.51.100.7"));
        assert_eq!(proxies.client(stranger, Some("1.1.1.1")), stranger);
        assert_eq!(
            Proxies::none().client(Some(ip("10.0.0.1")), Some("1.1.1.1")),
            Some(ip("10.0.0.1"))
        );
    }

    #[test]
    fn behind_a_proxy_the_nearest_untrusted_address_counts() {
        let proxies = Proxies::parse("10.0.0.0/8").unwrap();
        let peer = Some(ip("10.0.0.1"));
        // The client claims 9.9.9.9 first; the proxy appended the address it really saw.
        assert_eq!(
            proxies.client(peer, Some("9.9.9.9, 203.0.113.50, 10.0.0.7")),
            Some(ip("203.0.113.50"))
        );
        assert_eq!(proxies.client(peer, None), peer);
        assert_eq!(proxies.client(peer, Some("garbage, , 10.0.0.9")), peer);
    }

    #[test]
    fn an_unknown_connection_has_no_address() {
        assert_eq!(Proxies::none().client(None, Some("1.1.1.1")), None);
    }
}
