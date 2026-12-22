use dioxus::prelude::*;
use family_tablet_model::{ContactDraft, ContactName, PhoneNumber, PhoneNumberError};

/// Writes a contact, or changes `edited`.
#[component]
pub fn ContactForm(
    /// Tells the fields of several forms apart.
    id: String,
    edited: Option<ContactDraft>,
    on_save: EventHandler<ContactDraft>,
    on_cancel: Option<EventHandler<()>>,
) -> Element {
    let mut name = use_signal(|| match &edited {
        Some(draft) => draft.name.as_str().to_owned(),
        None => String::new(),
    });
    let mut phone = use_signal(|| match &edited {
        Some(draft) => draft.phone.readable(),
        None => String::new(),
    });
    let mut problem: Signal<Option<String>> = use_signal(|| None);

    let save = move |event: FormEvent| {
        event.prevent_default();
        match draft(&name.peek(), &phone.peek()) {
            Ok(draft) => {
                problem.set(None);
                on_save.call(draft);
            }
            Err(text) => problem.set(Some(text)),
        }
    };
    rsx! {
        form { onsubmit: save,
            div { class: "pair",
                div {
                    label { r#for: "{id}-name", "Nom sur le bouton" }
                    input {
                        id: "{id}-name",
                        value: "{name}",
                        maxlength: ContactName::MAX_CHARACTERS as i64,
                        autocomplete: "off",
                        oninput: move |event| name.set(event.value()),
                    }
                }
                div {
                    label { r#for: "{id}-phone", "Numéro de téléphone" }
                    input {
                        id: "{id}-phone",
                        r#type: "tel",
                        value: "{phone}",
                        placeholder: "06 12 34 56 78",
                        autocomplete: "off",
                        oninput: move |event| phone.set(event.value()),
                    }
                }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            div { class: "actions",
                button { class: "primary", r#type: "submit", "Enregistrer" }
                if let Some(on_cancel) = on_cancel {
                    button { r#type: "button", onclick: move |_| on_cancel.call(()), "Annuler" }
                }
            }
        }
    }
}

fn draft(name: &str, phone: &str) -> Result<ContactDraft, String> {
    let name = ContactName::try_new(name).map_err(|_| {
        format!(
            "Le nom a de 1 à {} caractères.",
            ContactName::MAX_CHARACTERS
        )
    })?;
    let phone = PhoneNumber::try_new(phone).map_err(|error| match error {
        PhoneNumberError::Unreadable => {
            "Ce numéro n’est pas valable. Exemples : 06 12 34 56 78, ou +32 470 12 34 56."
                .to_owned()
        }
        PhoneNumberError::NotFrenchLine => {
            "Ce numéro français est incomplet, ou c’est un numéro spécial ou surtaxé.".to_owned()
        }
    })?;
    Ok(ContactDraft { name, phone })
}
