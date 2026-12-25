use dioxus::prelude::*;
use family_tablet_model::{InvitationAnswer, NewPassword, PasswordRule, Welcome};

use crate::api::{self, ApiError};
use crate::device::Device;
use crate::invitation_page::GuideBrand;
use crate::proposed_password;
use crate::steps::Steps;

/// So many characters always fit in `NewPassword::MAX_BYTES`: one takes 3 bytes at most.
const MAX_TYPED: usize = NewPassword::MAX_BYTES / 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Proposed,
    Own,
}

/// Proposes a password, or lets the person write one, then uses up the invitation.
#[component]
pub fn InvitationPassword(
    name: String,
    code: String,
    on_welcome: EventHandler<Welcome>,
    on_dead_link: EventHandler<()>,
) -> Element {
    let mut proposed = use_signal(proposed_password::propose);
    // Without randomness, there is nothing to propose.
    let mut choice = use_signal(|| {
        if proposed.peek().is_some() {
            Choice::Proposed
        } else {
            Choice::Own
        }
    });
    let mut typed = use_signal(String::new);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    let mut is_busy = use_signal(|| false);

    let text = match choice() {
        Choice::Proposed => proposed().unwrap_or_default(),
        // A phone's keyboard can add a space after the last word.
        Choice::Own => typed().trim().to_owned(),
    };
    let password = NewPassword::try_new(text.clone()).ok();
    let can_send = password.is_some() && !is_busy();
    let send = move |event: FormEvent| {
        event.prevent_default();
        let answer = password.clone().map(|password| InvitationAnswer {
            code: code.clone(),
            password,
        });
        async move {
            let Some(answer) = answer.filter(|_| !is_busy()) else {
                return;
            };
            is_busy.set(true);
            match api::accept_invitation(&answer).await {
                Ok(welcome) => on_welcome.call(welcome),
                Err(ApiError::SignedOut) => on_dead_link.call(()),
                Err(error) => {
                    is_busy.set(false);
                    problem.set(Some(error.message()));
                }
            }
        }
    };
    rsx! {
        GuideBrand {}
        Steps { current: 1, count: Device::current().invitation_steps() }
        h1 { "Bonjour {name}" }
        form { onsubmit: send,
            // A password manager finds the name and the password here, in both cases.
            div { class: "for-manager", "aria-hidden": "true",
                input { r#type: "text", name: "username", autocomplete: "username", tabindex: "-1", readonly: true, value: "{name}" }
                input {
                    r#type: "password",
                    name: "password",
                    autocomplete: "new-password",
                    tabindex: "-1",
                    value: "{text}",
                    oninput: move |event| {
                        typed.set(event.value());
                        choice.set(Choice::Own);
                    },
                }
            }
            if choice() == Choice::Proposed {
                p { "Vous pourrez envoyer des messages et des photos sur la tablette, et répondre à ses appels." }
                div { class: "card",
                    h2 { "Votre mot de passe" }
                    p { class: "proposed", "{text}" }
                    button {
                        r#type: "button",
                        onclick: move |_| proposed.set(proposed_password::propose()),
                        "Proposer un autre"
                    }
                    p { class: "hint",
                        b { "Gardez-le dans un gestionnaire de mots de passe." }
                        " Si votre téléphone propose de l’enregistrer, acceptez."
                    }
                }
            } else {
                p { "Choisissez votre mot de passe." }
                div { class: "card",
                    label { r#for: "own-password", "Mot de passe" }
                    input {
                        id: "own-password",
                        r#type: "text",
                        autocomplete: "off",
                        autocapitalize: "off",
                        spellcheck: false,
                        maxlength: MAX_TYPED as i64,
                        value: "{typed}",
                        oninput: move |event| typed.set(event.value()),
                    }
                    ul { class: "rules",
                        for rule in PasswordRule::ALL {
                            Rule { key: "{rule:?}", rule, password: text.clone() }
                        }
                    }
                    p { class: "hint",
                        "Une petite phrase est facile à retenir. "
                        b { "Gardez-la dans un gestionnaire de mots de passe." }
                    }
                }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            button { class: "primary", r#type: "submit", disabled: !can_send,
                if choice() == Choice::Proposed { "Utiliser ce mot de passe" } else { "Continuer" }
            }
            if choice() == Choice::Proposed {
                button { class: "plain", r#type: "button", onclick: move |_| choice.set(Choice::Own),
                    "Choisir le mien"
                }
            } else if proposed.read().is_some() {
                button { class: "plain", r#type: "button", onclick: move |_| choice.set(Choice::Proposed),
                    "M’en proposer un"
                }
            }
        }
    }
}

#[component]
fn Rule(rule: PasswordRule, password: String) -> Element {
    let is_met = rule.accepts(&password);
    let text = match rule {
        PasswordRule::Length => format!("{} caractères au moins", NewPassword::MIN_CHARACTERS),
        PasswordRule::Uppercase => "une majuscule".to_owned(),
        PasswordRule::Lowercase => "une minuscule".to_owned(),
        PasswordRule::Digit => "un chiffre".to_owned(),
        PasswordRule::Sign => "un signe ou un espace".to_owned(),
    };
    let count = password.chars().count();
    rsx! {
        li { class: if is_met { "met" },
            "{text}"
            if rule == PasswordRule::Length && !is_met && count > 0 {
                small { " ({count} pour l’instant)" }
            }
            if is_met {
                span { class: "for-reader", " : c’est bon" }
            }
        }
    }
}
