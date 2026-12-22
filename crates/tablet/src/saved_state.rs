//! The last known state, kept in the browser for when the network is down.

use family_tablet_model::TabletState;
use web_sys::Storage;

const KEY: &str = "tablet-state";

pub fn load() -> Option<TabletState> {
    let text = storage()?.get_item(KEY).ok()??;
    serde_json::from_str(&text).ok()
}

pub fn save(state: &TabletState) {
    // Without storage, only an outage at start-up shows the difference.
    if let (Some(storage), Ok(text)) = (storage(), serde_json::to_string(state)) {
        let _ = storage.set_item(KEY, &text);
    }
}

pub fn clear() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(KEY);
    }
}

fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok()?
}
