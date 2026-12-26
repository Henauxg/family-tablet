//! What the tablets show, sent to the family as it changes.

use axum::extract::State;
use axum::extract::ws::WebSocketUpgrade;
use axum::response::Response;
use family_tablet_model::{LiveTablet, TabletStatus};
use jiff::{SignedDuration, Timestamp};

use crate::access::SignedInMember;
use crate::app::App;
use crate::routes::feed;
use crate::store::LastReport;

/// A tablet reports every 10 seconds: after three missed reports, it is offline.
const MAX_REPORT_AGE: SignedDuration = SignedDuration::from_secs(30);
/// The back-end sends nothing.
const MAX_MESSAGE_BYTES: usize = 1024;

pub async fn socket(
    State(app): State<App>,
    member: SignedInMember,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |socket| {
            let changes = app.reports.subscribe();
            let tablets = || live_tablets(&app);
            if let Err(error) = feed::send(&app, &member.session, socket, changes, tablets).await {
                tracing::warn!("a live view stopped: {error:#}");
            }
        })
}

async fn live_tablets(app: &App) -> anyhow::Result<Vec<LiveTablet>> {
    let now = Timestamp::now();
    let tablets = app.store.reporting_tablets().await?.into_iter();
    Ok(tablets
        .map(|tablet| LiveTablet {
            id: tablet.id,
            name: tablet.name,
            status: status(tablet.last, now),
        })
        .collect())
}

fn status(last: Option<LastReport>, now: Timestamp) -> TabletStatus {
    match last {
        None => TabletStatus::NeverSeen,
        Some(last) if now.duration_since(last.received_at) > MAX_REPORT_AGE => {
            TabletStatus::Offline {
                since: last.received_at,
                last: last.report,
            }
        }
        Some(last) => TabletStatus::Online(last.report),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use family_tablet_model::{Language, NightCalls, TabletHangUp, TabletReport};
    use jiff::civil;

    #[test]
    fn a_tablet_is_offline_after_three_missed_reports() {
        let now = Timestamp::from_second(1_800_000_000).unwrap();
        let report = TabletReport {
            language: Language::French,
            time: civil::date(2026, 12, 22).at(10, 24, 0, 0),
            message: None,
            photo: None,
            contacts: Vec::new(),
            night_calls: NightCalls::Allowed,
            tablet_hang_up: TabletHangUp::Hidden,
            call: None,
        };
        let status_after = |seconds| {
            let last = LastReport {
                report: report.clone(),
                received_at: now - SignedDuration::from_secs(seconds),
            };
            status(Some(last), now)
        };
        assert_eq!(status(None, now), TabletStatus::NeverSeen);
        assert_eq!(status_after(30), TabletStatus::Online(report.clone()));
        let offline = TabletStatus::Offline {
            since: now - SignedDuration::from_secs(31),
            last: report.clone(),
        };
        assert_eq!(status_after(31), offline);
    }
}
