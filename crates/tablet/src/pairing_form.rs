use dioxus::prelude::*;
use family_tablet_call::LocalMedia;
use family_tablet_model::{Language, PairingCode, paths};
use family_tablet_screen::{PairingTexts, ScreenTexts};
use gloo_net::http::Request;

const TOO_MANY_REQUESTS: u16 = 429;

/// Asks for the code that the back-end gives, once, when the tablet is set up.
#[component]
pub fn PairingForm(language: Language, on_paired: EventHandler<()>) -> Element {
    let texts = &ScreenTexts::of(language).pairing;
    let mut code = use_signal(String::new);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let connect = move |event: FormEvent| async move {
        event.prevent_default();
        match pair(texts, code()).await {
            Ok(()) => {
                // The browser asks now, with the family there, and not during the first call. What is
                // refused shows then.
                let _ = LocalMedia::microphone().await;
                let _ = LocalMedia::camera().await;
                on_paired.call(());
            }
            Err(text) => problem.set(Some(text)),
        }
    };
    rsx! {
        form { class: "pairing", onsubmit: connect,
            h1 { {texts.title} }
            label { r#for: "code", {texts.code} }
            input {
                id: "code",
                value: "{code}",
                autocomplete: "off",
                autocapitalize: "characters",
                spellcheck: "false",
                oninput: move |event| code.set(event.value()),
            }
            if let Some(problem) = problem() {
                p { role: "alert", "{problem}" }
            }
            button { r#type: "submit", {texts.connect} }
        }
    }
}

async fn pair(texts: &PairingTexts, code: String) -> Result<(), &'static str> {
    let request = Request::post(paths::PAIRING).json(&PairingCode { code });
    let answer = request
        .map_err(|_| texts.unreachable)?
        .send()
        .await
        .map_err(|_| texts.unreachable)?;
    match answer.status() {
        200..300 => Ok(()),
        TOO_MANY_REQUESTS => Err(texts.too_many_attempts),
        400..500 => Err(texts.wrong_code),
        _ => Err(texts.unreachable),
    }
}
