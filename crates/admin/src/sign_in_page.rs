use dioxus::prelude::*;
use family_tablet_model::Credentials;

use crate::api::{self, ApiError};
use crate::app::{APP_NAME, Session};
use crate::icon::{Icon, Shape};
use crate::texts::AdminTexts;

#[component]
pub fn SignInPage() -> Element {
    let texts = AdminTexts::of_reader();
    let mut session: Signal<Session> = use_context();
    let mut name = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    let mut is_busy = use_signal(|| false);

    let sign_in = move |event: FormEvent| async move {
        event.prevent_default();
        is_busy.set(true);
        let answer = api::sign_in(&Credentials {
            name: name(),
            password: password(),
        })
        .await;
        is_busy.set(false);
        match answer {
            Ok(member) => session.set(Session::SignedIn(member)),
            Err(ApiError::SignedOut) => {
                problem.set(Some(texts.sign_in.wrong));
            }
            Err(error) => problem.set(Some(error.message())),
        }
    };
    rsx! {
        main { class: "sign-in",
            form { class: "card", onsubmit: sign_in,
                p { class: "brand",
                    Icon { shape: Shape::Tablet }
                    {APP_NAME}
                }
                h1 { {texts.common.sign_in} }
                label { r#for: "name", {texts.sign_in.first_name} }
                input {
                    id: "name",
                    autocomplete: "username",
                    value: "{name}",
                    oninput: move |event| name.set(event.value()),
                }
                label { r#for: "password", {texts.sign_in.password} }
                input {
                    id: "password",
                    r#type: "password",
                    autocomplete: "current-password",
                    value: "{password}",
                    oninput: move |event| password.set(event.value()),
                }
                if let Some(problem) = problem() {
                    p { class: "problem", role: "alert", "{problem}" }
                }
                button { class: "primary", r#type: "submit", disabled: is_busy(), {texts.common.sign_in} }
            }
        }
    }
}
