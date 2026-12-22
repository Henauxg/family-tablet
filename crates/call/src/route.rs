//! Which way a call takes, from the statistics that WebRTC keeps.

use std::collections::BTreeMap;

use family_tablet_model::{AddressKind, CallRoute, RouteReport, RouteTransport};
use serde::Deserialize;

/// One entry of WebRTC's statistics, whose fields depend on `kind`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(rename = "type")]
    kind: String,
    selected_candidate_pair_id: Option<String>,
    #[serde(default)]
    nominated: bool,
    state: Option<String>,
    local_candidate_id: Option<String>,
    remote_candidate_id: Option<String>,
    candidate_type: Option<String>,
    protocol: Option<String>,
    relay_protocol: Option<String>,
}

/// Reads the statistics, as JSON by ID. What a browser does not say is left out.
pub fn read(statistics: &str, is_connected: bool) -> RouteReport {
    let entries: BTreeMap<String, Entry> = serde_json::from_str(statistics).unwrap_or_default();
    let own = entries
        .values()
        .filter(|entry| entry.kind == "local-candidate");
    let mut offered: Vec<AddressKind> = own.filter_map(address_kind).collect();
    offered.sort_unstable();
    offered.dedup();
    RouteReport {
        is_connected,
        route: route(&entries).filter(|_| is_connected),
        offered,
    }
}

fn route(entries: &BTreeMap<String, Entry>) -> Option<CallRoute> {
    let selected = entries
        .values()
        .find_map(|entry| entry.selected_candidate_pair_id.as_ref())
        .and_then(|id| entries.get(id));
    // Firefox does not name the selected pair.
    let pair = selected.or_else(|| {
        let mut pairs = entries.values();
        pairs.find(|entry| entry.nominated && entry.state.as_deref() == Some("succeeded"))
    })?;
    let own = entries.get(pair.local_candidate_id.as_ref()?)?;
    let other = entries.get(pair.remote_candidate_id.as_ref()?)?;
    let transport = own.relay_protocol.as_ref().or(own.protocol.as_ref())?;
    Some(CallRoute {
        own: address_kind(own)?,
        other: address_kind(other)?,
        transport: match transport.as_str() {
            "udp" => RouteTransport::Udp,
            "tcp" => RouteTransport::Tcp,
            "tls" => RouteTransport::Tls,
            _ => return None,
        },
    })
}

fn address_kind(candidate: &Entry) -> Option<AddressKind> {
    match candidate.candidate_type.as_deref()? {
        "host" => Some(AddressKind::Local),
        "srflx" | "prflx" => Some(AddressKind::Public),
        "relay" => Some(AddressKind::Relay),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANDIDATES: &str = r#"
        "L1": {"type": "local-candidate", "candidateType": "host", "protocol": "udp"},
        "L2": {"type": "local-candidate", "candidateType": "relay", "protocol": "udp", "relayProtocol": "tls"},
        "L3": {"type": "local-candidate", "candidateType": "host", "protocol": "tcp"},
        "R1": {"type": "remote-candidate", "candidateType": "prflx", "protocol": "udp"},
        "P1": {"type": "candidate-pair", "localCandidateId": "L1", "remoteCandidateId": "R1", "state": "failed", "nominated": false},
        "P2": {"type": "candidate-pair", "localCandidateId": "L2", "remoteCandidateId": "R1", "state": "succeeded", "nominated": true}"#;

    #[test]
    fn a_relayed_call_says_so() {
        let route = CallRoute {
            own: AddressKind::Relay,
            other: AddressKind::Public,
            transport: RouteTransport::Tls,
        };
        let expected = RouteReport {
            is_connected: true,
            route: Some(route),
            offered: vec![AddressKind::Local, AddressKind::Relay],
        };
        assert!(route.is_relayed());
        let named = format!(
            r#"{{{CANDIDATES}, "T": {{"type": "transport", "selectedCandidatePairId": "P2"}}}}"#
        );
        assert_eq!(read(&named, true), expected);
        assert_eq!(read(&format!("{{{CANDIDATES}}}"), true), expected);
    }

    #[test]
    fn a_call_without_a_connection_keeps_what_was_offered() {
        let statistics = CANDIDATES.replace("succeeded", "failed");
        let report = read(&format!("{{{statistics}}}"), false);
        assert_eq!(report.route, None);
        assert_eq!(report.offered, [AddressKind::Local, AddressKind::Relay]);
        assert_eq!(read("nothing", false), RouteReport::default());
    }
}
