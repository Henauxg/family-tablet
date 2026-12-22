use dioxus::prelude::*;
use family_tablet_model::{
    ContactDraft, ContactName, Member, PhoneNumber, PhoneNumberError, PhoneService,
};

/// Writes a contact, or changes `edited`.
#[component]
pub fn ContactForm(
    /// Tells the fields of several forms apart.
    id: String,
    edited: Option<ContactDraft>,
    members: Vec<Member>,
    phone_service: PhoneService,
    on_save: EventHandler<ContactDraft>,
    on_cancel: Option<EventHandler<()>>,
) -> Element {
    let mut name = use_signal(|| match &edited {
        Some(draft) => draft.name.as_str().to_owned(),
        None => String::new(),
    });
    let mut member = use_signal(|| edited.as_ref().and_then(|draft| draft.member));
    // Without the phone service there is no field, and a known number stays.
    let mut phone = use_signal(|| {
        let phone = edited.as_ref().and_then(|draft| draft.phone.as_ref());
        phone.map(PhoneNumber::readable).unwrap_or_default()
    });
    let mut problem: Signal<Option<String>> = use_signal(|| None);

    let save = move |event: FormEvent| {
        event.prevent_default();
        let fields = parse(&name.peek(), &phone.peek());
        match fields {
            Ok((name, phone)) => {
                problem.set(None);
                on_save.call(ContactDraft {
                    name,
                    member: *member.peek(),
                    phone,
                });
            }
            Err(text) => problem.set(Some(text)),
        }
    };
    let accounts = members.clone();
    let choose_account = move |event: FormEvent| {
        let chosen = event.value();
        let account = accounts
            .iter()
            .find(|account| account.id.get().to_string() == chosen);
        member.set(account.map(|account| account.id));
        if let Some(account) = account
            && name.peek().trim().is_empty()
        {
            name.set(account.name.clone());
        }
    };
    rsx! {
        form { onsubmit: save,
            div { class: "pair",
                div {
                    label { r#for: "{id}-member", "Compte à appeler" }
                    select { id: "{id}-member", onchange: choose_account,
                        option { value: "", selected: member().is_none(), "Aucun" }
                        for account in members {
                            option {
                                key: "{account.id.get()}",
                                value: "{account.id.get()}",
                                selected: member() == Some(account.id),
                                "{account.name}"
                            }
                        }
                    }
                }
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
                if phone_service == PhoneService::Ready {
                    div {
                        label { r#for: "{id}-phone", "Téléphone, si la personne n’a pas de compte" }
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

/// The name and the number, or what is wrong with them, for the user.
fn parse(name: &str, phone: &str) -> Result<(ContactName, Option<PhoneNumber>), String> {
    let name = ContactName::try_new(name).map_err(|_| {
        format!(
            "Le nom a de 1 à {} caractères.",
            ContactName::MAX_CHARACTERS
        )
    })?;
    if phone.trim().is_empty() {
        return Ok((name, None));
    }
    let phone = PhoneNumber::try_new(phone).map_err(|error| match error {
        PhoneNumberError::Unreadable => {
            "Ce numéro n’est pas valable. Exemples : 06 12 34 56 78, ou +32 470 12 34 56."
                .to_owned()
        }
        PhoneNumberError::NotFrenchLine => {
            "Ce numéro français est incomplet, ou c’est un numéro spécial ou surtaxé.".to_owned()
        }
    })?;
    Ok((name, Some(phone)))
}
