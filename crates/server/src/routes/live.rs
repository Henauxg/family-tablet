//! What the tablets show, sent to the family as it changes.

use std::time::Duration;

use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use chrono::{DateTime, TimeDelta, Utc};
use family_tablet_model::{LiveTablet, TabletStatus};
use tokio::time;

use crate::access::SignedInMember;
use crate::app::App;
use crate::secret::SecretHash;
use crate::store::LastReport;

/// Also how long a tablet can take to be shown offline, once it is.
const REFRESH_INTERVAL: Duration = Duration::from_secs(5);
/// A tablet reports every 10 seconds: after three missed reports, it is offline.
const MAX_REPORT_AGE: TimeDelta = TimeDelta::seconds(30);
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
            if let Err(error) = send_reports(&app, &member.session, socket).await {
                tracing::warn!("a live view stopped: {error:#}");
            }
        })
}

/// Sends every tablet now, at each report and at each interval, until the session ends.
async fn send_reports(
    app: &App,
    session: &SecretHash,
    mut socket: WebSocket,
) -> anyhow::Result<()> {
    let mut reports = app.reports.subscribe();
    let mut refresh = time::interval(REFRESH_INTERVAL);
    loop {
        tokio::select! {
            changed = reports.changed() => changed?,
            _ = refresh.tick() => {}
            message = socket.recv() => match message {
                Some(Ok(Message::Close(_)) | Err(_)) | None => return Ok(()),
                Some(Ok(_)) => continue,
            },
        }
        let now = Utc::now();
        if app.store.session_member(session, now).await?.is_none() {
            return Ok(());
        }
        let tablets: Vec<LiveTablet> = app
            .store
            .reporting_tablets()
            .await?
            .into_iter()
            .map(|tablet| LiveTablet {
                id: tablet.id,
                name: tablet.name,
                status: status(tablet.last, now),
            })
            .collect();
        let text = serde_json::to_string(&tablets)?;
        if socket.send(Message::Text(text.into())).await.is_err() {
            return Ok(());
        }
    }
}

fn status(last: Option<LastReport>, now: DateTime<Utc>) -> TabletStatus {
    match last {
        None => TabletStatus::NeverSeen,
        Some(last) if now - last.received_at > MAX_REPORT_AGE => TabletStatus::Offline {
            since: last.received_at,
            last: last.report,
        },
        Some(last) => TabletStatus::Online(last.report),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use family_tablet_model::{NightCalls, TabletReport};

    #[test]
    fn a_tablet_is_offline_after_three_missed_reports() {
        let now = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let report = TabletReport {
            time: NaiveDate::from_ymd_opt(2026, 12, 22)
                .unwrap()
                .and_hms_opt(10, 24, 0)
                .unwrap(),
            events: Vec::new(),
            photo: None,
            contacts: Vec::new(),
            night_calls: NightCalls::Allowed,
            call: None,
        };
        let status_after = |seconds| {
            let last = LastReport {
                report: report.clone(),
                received_at: now - TimeDelta::seconds(seconds),
            };
            status(Some(last), now)
        };
        assert_eq!(status(None, now), TabletStatus::NeverSeen);
        assert_eq!(status_after(30), TabletStatus::Online(report.clone()));
        let offline = TabletStatus::Offline {
            since: now - TimeDelta::seconds(31),
            last: report.clone(),
        };
        assert_eq!(status_after(31), offline);
    }
}
