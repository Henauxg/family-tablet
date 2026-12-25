use dioxus::prelude::*;
use family_tablet_model::PhoneId;
use family_tablet_screen::{french, local_time};
use jiff::Timestamp;

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};
use crate::family_device::{AppState, DeviceId, FamilyDevice, Release};
use crate::icon::{Icon, Shape};

/// The family's phones and tablets, with the state of their app.
#[component]
pub fn AdvancedSettings() -> Element {
    let session: Signal<Session> = use_context();
    let mut devices: Signal<Option<Vec<FamilyDevice>>> = use_signal(|| None);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let load = move || async move {
        match family_devices().await {
            Ok(list) => {
                devices.set(Some(list));
                problem.set(None);
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    let on_remove = move |id: PhoneId| async move {
        match api::remove_phone(&id).await {
            Ok(()) => load().await,
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        details { class: "setting fold", ontoggle: move |_| load(),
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
                            DeviceRow { key: "{device.id.key()}", device, on_remove }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DeviceRow(device: FamilyDevice, on_remove: EventHandler<PhoneId>) -> Element {
    let mut is_about_to_go = use_signal(|| false);
    let (shape, phone) = match device.id {
        DeviceId::Phone(id) => (Shape::Smartphone, Some(id)),
        DeviceId::Tablet(_) => (Shape::Tablet, None),
    };
    let removable = phone.filter(|_| device.is_gone);
    rsx! {
        li {
            span { class: "kind", Icon { shape } }
            div {
                div { class: "title",
                    b { "{device.title}" }
                    span { class: device.state.class(), "{device.state.words()}" }
                }
                p { class: "hint", "{device.detail}" }
                if let Some(advice) = device.advice {
                    p { class: "hint",
                        if device.state == AppState::Stuck {
                            b { "À faire sur ce téléphone\u{a0}: " }
                        }
                        "{advice}"
                    }
                }
                if let Some(id) = removable {
                    if is_about_to_go() {
                        p { class: "hint",
                            b { "Retirer ce téléphone\u{a0}? " }
                            "Il ne sonnera plus, et devra se connecter à nouveau."
                        }
                        div { class: "actions",
                            button { class: "danger", onclick: move |_| on_remove.call(id.clone()), "Retirer" }
                            button { onclick: move |_| is_about_to_go.set(false), "Garder" }
                        }
                    } else {
                        div { class: "actions",
                            button { onclick: move |_| is_about_to_go.set(true), "Retirer de la liste" }
                        }
                    }
                }
            }
        }
    }
}

async fn family_devices() -> Result<Vec<FamilyDevice>, ApiError> {
    let (phones, tablets) = (api::phones().await?, api::tablets().await?);
    let installed_at = match api::phone_app().await {
        Ok(app) => app.installed_at,
        // This server has no app to give.
        Err(ApiError::Refused) => None,
        Err(error) => return Err(error),
    };
    let release = Release::of_this_page(installed_at);
    let now = Timestamp::now();
    let today = local_time::at(now).date();
    let phones = phones.into_iter().map(|phone| {
        let contact = phone.last_contact.map(local_time::at);
        let seen = contact.map(|contact| french::past_moment(contact, today));
        FamilyDevice::phone(phone, seen.as_deref(), release, now)
    });
    let tablets = tablets
        .iter()
        .map(|tablet| FamilyDevice::tablet(tablet, release));
    Ok(phones.chain(tablets).collect())
}
