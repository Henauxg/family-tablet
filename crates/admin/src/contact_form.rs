use dioxus::prelude::*;
use family_tablet_model::{ContactDraft, ContactName, Member, MemberId};

use crate::texts::{AdminTexts, ContactTexts};

/// Writes a contact, or changes `edited`.
#[component]
pub fn ContactForm(
    /// Tells the fields of several forms apart.
    id: String,
    edited: Option<ContactDraft>,
    members: Vec<Member>,
    on_save: EventHandler<ContactDraft>,
    on_cancel: Option<EventHandler<()>>,
) -> Element {
    let texts = AdminTexts::of_reader();
    let mut name = use_signal(|| match &edited {
        Some(draft) => draft.name.as_str().to_owned(),
        None => String::new(),
    });
    let mut member = use_signal(|| edited.as_ref().map(|draft| draft.member));
    let mut problem: Signal<Option<String>> = use_signal(|| None);

    let save = move |event: FormEvent| {
        event.prevent_default();
        match draft(&texts.contacts, &name.peek(), *member.peek()) {
            Ok(draft) => {
                problem.set(None);
                on_save.call(draft);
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
                    label { r#for: "{id}-member", {texts.contacts.account} }
                    select { id: "{id}-member", onchange: choose_account,
                        option { value: "", disabled: true, selected: member().is_none(), {texts.contacts.choose_account} }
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
                    label { r#for: "{id}-name", {texts.contacts.name} }
                    input {
                        id: "{id}-name",
                        value: "{name}",
                        maxlength: ContactName::MAX_CHARACTERS as i64,
                        autocomplete: "off",
                        oninput: move |event| name.set(event.value()),
                    }
                }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            div { class: "actions",
                button { class: "primary", r#type: "submit", {texts.common.save} }
                if let Some(on_cancel) = on_cancel {
                    button { r#type: "button", onclick: move |_| on_cancel.call(()), {texts.common.cancel} }
                }
            }
        }
    }
}

/// The contact, or what is wrong with it, for the user.
fn draft(
    texts: &ContactTexts,
    name: &str,
    member: Option<MemberId>,
) -> Result<ContactDraft, String> {
    let member = member.ok_or(texts.no_account)?;
    let name =
        ContactName::try_new(name).map_err(|_| (texts.wrong_name)(ContactName::MAX_CHARACTERS))?;
    Ok(ContactDraft { name, member })
}
