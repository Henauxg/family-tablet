use dioxus::prelude::*;
use family_tablet_screen::{french, local_time};

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};
use crate::family_device::{FamilyDevice, latest_version};

/// The family's phones and tablets, with the state of their app.
#[component]
pub fn AdvancedSettings() -> Element {
    let session: Signal<Session> = use_context();
    let mut devices: Signal<Option<Vec<FamilyDevice>>> = use_signal(|| None);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let load = move |_| async move {
        match family_devices().await {
            Ok(list) => {
                devices.set(Some(list));
                problem.set(None);
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        details { class: "setting fold", ontoggle: load,
            summary {
                div {
                    h2 { "Avancé" }
                    p { class: "hint", "Les appareils de la famille, et si leur application est à jour." }
                }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            if let Some(devices) = devices() {
                if devices.is_empty() {
                    p { class: "hint", "Aucun appareil pour l’instant." }
                } else {
                    ul { class: "devices",
                        for device in devices {
                            DeviceRow { device }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DeviceRow(device: FamilyDevice) -> Element {
    rsx! {
        li {
            div {
                b { "{device.title}" }
                span { class: device.state.class(), "{device.state.words()}" }
            }
            p { class: "hint", "{device.detail}" }
            if let Some(advice) = device.advice {
                p { class: "hint", "{advice}" }
            }
        }
    }
}

async fn family_devices() -> Result<Vec<FamilyDevice>, ApiError> {
    let (phones, tablets) = (api::phones().await?, api::tablets().await?);
    let latest = latest_version();
    let today = local_time::now().date();
    let phones = phones.iter().map(|phone| {
        let contact = phone.last_contact.map(local_time::at);
        let seen = contact.map(|contact| french::past_moment(contact, today));
        FamilyDevice::phone(phone, seen.as_deref(), latest)
    });
    let tablets = tablets
        .iter()
        .map(|tablet| FamilyDevice::tablet(tablet, latest));
    Ok(phones.chain(tablets).collect())
}
