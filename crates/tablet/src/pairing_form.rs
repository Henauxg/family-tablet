use dioxus::prelude::*;
use family_tablet_call::LocalMedia;
use family_tablet_model::{PairingCode, paths};
use gloo_net::http::Request;

const TOO_MANY_REQUESTS: u16 = 429;

/// Asks for the code that the back-end gives, once, when the tablet is set up.
#[component]
pub fn PairingForm(on_paired: EventHandler<()>) -> Element {
    let mut code = use_signal(String::new);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let connect = move |event: FormEvent| async move {
        event.prevent_default();
        match pair(code()).await {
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
            h1 { "Connecter cette tablette" }
            label { r#for: "code", "Code donné par la page de la famille" }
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
            button { r#type: "submit", "Connecter" }
        }
    }
}

async fn pair(code: String) -> Result<(), &'static str> {
    const UNREACHABLE: &str = "Le serveur ne répond pas. Vérifiez le Wi-Fi.";
    let request = Request::post(paths::PAIRING).json(&PairingCode { code });
    let answer = request
        .map_err(|_| UNREACHABLE)?
        .send()
        .await
        .map_err(|_| UNREACHABLE)?;
    match answer.status() {
        200..300 => Ok(()),
        TOO_MANY_REQUESTS => Err("Trop d’essais. Demandez un nouveau code."),
        400..500 => Err("Ce code n’est pas valable, ou il a expiré."),
        _ => Err(UNREACHABLE),
    }
}
