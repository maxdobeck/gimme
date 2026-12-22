use lazy_static::lazy_static;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::net::{Ipv4Addr, Ipv6Addr};

/// Find hosts (DNS names, IPv4, bracketed IPv6, `host:port` authorities, and URLs)
/// in `source`, grouped by host with any discovered ports sorted and deduplicated:
/// `host1:22,40,80` or `example.com` when no port was found.
pub fn find_hosts(source: &str) -> Vec<String> {
    lazy_static! {
        static ref HOST_RE: Regex = Regex::new(
            r"(?x)
            (?:[a-zA-Z][a-zA-Z0-9+.-]*://(?:[^\s/@]*@)?)?   # optional scheme and userinfo
            (\[[0-9A-Fa-f:]+\]|[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]*[a-zA-Z0-9])?)*) # host
            (?::(\d{1,5}(?:\s*,\s*\d{1,5})*))?             # optional :port list
            "
        )
        .unwrap();
    }

    let mut hosts: BTreeMap<String, BTreeSet<u16>> = BTreeMap::new();

    for caps in HOST_RE.captures_iter(source) {
        let full = caps.get(0).unwrap();
        if touches_email_or_path(source, full.start(), full.end()) {
            continue;
        }

        let raw_host = caps.get(1).unwrap().as_str();
        let ports_specified = caps.get(2).is_some();
        let mut ports = BTreeSet::new();
        if let Some(port_list) = caps.get(2) {
            for part in port_list.as_str().split(',') {
                if let Ok(port) = part.trim().parse::<u16>() {
                    if port > 0 {
                        ports.insert(port);
                    }
                }
            }
        }
        if ports_specified && ports.is_empty() {
            continue; // out-of-range ports only
        }

        let host_key = if raw_host.starts_with('[') {
            if raw_host[1..raw_host.len() - 1].parse::<Ipv6Addr>().is_err() {
                continue;
            }
            raw_host.to_string()
        } else {
            let lower = raw_host.to_lowercase();
            if lower.contains('.') {
                // Dotted hosts must be an IPv4 address or contain a letter (skips "1.2.3").
                if lower.parse::<Ipv4Addr>().is_err()
                    && !lower.chars().any(|c| c.is_ascii_alphabetic())
                {
                    continue;
                }
            } else if ports.is_empty() && lower != "localhost" {
                // Bare single-label words are only hosts when paired with a port.
                continue;
            }
            lower
        };

        hosts.entry(host_key).or_default().extend(ports);
    }

    hosts
        .into_iter()
        .map(|(host, ports)| {
            if ports.is_empty() {
                host
            } else {
                let port_list = ports
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{}:{}", host, port_list)
            }
        })
        .collect()
}

fn touches_email_or_path(source: &str, start: usize, end: usize) -> bool {
    let prev = source[..start].chars().next_back();
    let next = source[end..].chars().next();
    matches!(prev, Some('@' | '/' | ':' | '.' | '-')) || next == Some('@')
}

#[cfg(test)]
mod tests {
    #[test]
    fn groups_ports_like_issue_example() {
        assert_eq!(super::find_hosts("host1:80,40,22"), vec!["host1:22,40,80"]);
        assert_eq!(
            super::find_hosts("host1:80 host1:22 host1:40 host1:80"),
            vec!["host1:22,40,80"]
        );
    }

    #[test]
    fn extracts_urls_and_bare_dotted_hosts() {
        let input = "https://admin:pw@Example.com:8443/api and example.com plus localhost:3000";
        assert_eq!(
            super::find_hosts(input),
            vec!["example.com:8443", "localhost:3000"]
        );
        assert_eq!(
            super::find_hosts("ping grafana.internal"),
            vec!["grafana.internal"]
        );
    }

    #[test]
    fn handles_ipv4_and_ipv6() {
        assert_eq!(
            super::find_hosts("10.0.0.5:9000 and 10.0.0.5 and [::1]:443"),
            vec!["10.0.0.5:9000", "[::1]:443"]
        );
    }

    #[test]
    fn ignores_prose_email_addresses_and_bad_ports() {
        assert_eq!(
            super::find_hosts("version 1.2.3 from bob.smith@example.com to alice@foo"),
            Vec::<String>::new()
        );
        assert_eq!(super::find_hosts("host1:99999"), Vec::<String>::new());
    }
}
