use std::time::Duration;

use dioxus::prelude::*;
use family_tablet_link::{Link, LinkClosed};
use family_tablet_model::{TabletReport, TabletState, TabletUpdate, paths};
use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use web_time::Instant;

use crate::saved_state;

const RETRY_MILLISECONDS: u32 = 3_000;
/// The server sends a heartbeat every 10 seconds: after three missed ones, the connection is dead.
const MAX_SILENCE: Duration = Duration::from_secs(30);
/// How long a change on screen can wait before the server learns of it.
const REPORT_MILLISECONDS: u32 = 500;
/// Without a change, a report still says that the tablet is on.
const REPORT_INTERVAL: Duration = Duration::from_secs(10);
const UNAUTHORIZED: u16 = 401;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
    Starting,
    /// The family has not connected this tablet, or has removed it.
    Unpaired,
    /// With the last known state, which stays on screen when the network is down.
    Paired(TabletState),
}

enum FetchError {
    Unpaired,
    Unreachable,
}

/// Keeps `connection` up to date and the server informed of what is `on_screen`. It connects again
/// by itself, until the tablet is unpaired.
pub async fn follow(mut connection: Signal<Connection>, on_screen: Signal<Option<TabletReport>>) {
    loop {
        match fetch_state().await {
            Ok(state) => {
                show(connection, state);
                // It ends with the connection, which the next turn opens again.
                let _ = exchange(connection, on_screen).await;
            }
            Err(FetchError::Unpaired) => {
                saved_state::clear();
                connection.set(Connection::Unpaired);
                return;
            }
            Err(FetchError::Unreachable) => {}
        }
        TimeoutFuture::new(RETRY_MILLISECONDS).await;
    }
}

fn show(mut connection: Signal<Connection>, state: TabletState) {
    saved_state::save(&state);
    connection.set(Connection::Paired(state));
}

async fn fetch_state() -> Result<TabletState, FetchError> {
    let answer = Request::get(paths::TABLET_STATE)
        .send()
        .await
        .map_err(|_| FetchError::Unreachable)?;
    if answer.status() == UNAUTHORIZED {
        return Err(FetchError::Unpaired);
    }
    // An error page of the server or of a proxy is no state either.
    answer.json().await.map_err(|_| FetchError::Unreachable)
}

/// Shows each state the server sends, and reports what is on screen, until the connection ends.
async fn exchange(
    connection: Signal<Connection>,
    on_screen: Signal<Option<TabletReport>>,
) -> Result<(), LinkClosed> {
    let mut link = Link::open(paths::TABLET_SOCKET, MAX_SILENCE)?;
    let mut last: Option<(TabletReport, Instant)> = None;
    loop {
        let report = on_screen.peek().clone();
        if let Some(report) = report
            && is_due(last.as_ref(), &report)
        {
            link.send(&report).await?;
            last = Some((report, Instant::now()));
        }
        match link.receive(REPORT_MILLISECONDS).await? {
            Some(TabletUpdate::State(state)) => show(connection, state),
            Some(TabletUpdate::Heartbeat) | None => {}
        }
    }
}

fn is_due(last: Option<&(TabletReport, Instant)>, report: &TabletReport) -> bool {
    last.is_none_or(|(sent, sent_at)| {
        sent_at.elapsed() >= REPORT_INTERVAL || !report.looks_like(sent)
    })
}
