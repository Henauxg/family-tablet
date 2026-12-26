use dioxus::prelude::*;
use family_tablet_model::{NightCalls, TabletHangUp, TabletLanguage, TabletSettings};

use crate::advanced_settings::AdvancedSettings;
use crate::paired_tablets::PairedTablets;
use crate::phone_app_download::PhoneAppDownload;
use crate::phone_app_settings::PhoneAppSettings;
use crate::saved_settings::{SaveOutcome, use_saved_settings};
use crate::setting_switch::SettingSwitch;
use crate::tablet_language_choice::TabletLanguageChoice;
use crate::texts::AdminTexts;
use crate::unlock_help::UnlockHelp;

/// The setting under which the page says how the save went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    Language,
    NightCalls,
    TabletHangUp,
}

#[component]
pub fn SettingsPage(member_name: String, on_sign_out: EventHandler<()>) -> Element {
    let texts = AdminTexts::of_reader();
    let saved = use_saved_settings();
    let mut last_change: Signal<Option<Change>> = use_signal(|| None);
    rsx! {
        header { class: "page-head", h1 { {texts.pages.settings} } }
        div { class: "card settings",
            if let Some(settings) = saved.current() {
                TabletLanguageChoice {
                    chosen: settings.language,
                    on_change: move |language: TabletLanguage| {
                        last_change.set(Some(Change::Language));
                        saved.save(TabletSettings { language, ..settings })
                    },
                    if last_change() == Some(Change::Language) {
                        SaveOutcome { saved }
                    }
                }
                SettingSwitch {
                    id: "night-calls",
                    label: texts.settings.night_calls,
                    hint: texts.settings.night_calls_hint,
                    is_on: settings.night_calls == NightCalls::Allowed,
                    on_change: move |is_on| {
                        last_change.set(Some(Change::NightCalls));
                        let night_calls = if is_on { NightCalls::Allowed } else { NightCalls::Hidden };
                        saved.save(TabletSettings { night_calls, ..settings })
                    },
                    if last_change() == Some(Change::NightCalls) {
                        SaveOutcome { saved }
                    }
                }
                SettingSwitch {
                    id: "tablet-hang-up",
                    label: texts.settings.no_hang_up,
                    hint: texts.settings.no_hang_up_hint,
                    is_on: settings.tablet_hang_up == TabletHangUp::Hidden,
                    on_change: move |is_on| {
                        last_change.set(Some(Change::TabletHangUp));
                        let tablet_hang_up = if is_on { TabletHangUp::Hidden } else { TabletHangUp::Allowed };
                        saved.save(TabletSettings { tablet_hang_up, ..settings })
                    },
                    if last_change() == Some(Change::TabletHangUp) {
                        SaveOutcome { saved }
                    }
                }
            } else {
                SaveOutcome { saved }
            }
            PairedTablets {}
            UnlockHelp {}
            PhoneAppDownload {}
            PhoneAppSettings {}
            section { class: "setting",
                div {
                    h2 { "{member_name}" }
                    p { class: "hint", {texts.settings.your_account} }
                }
                button { onclick: move |_| on_sign_out.call(()), {texts.common.sign_out} }
            }
            AdvancedSettings {}
        }
    }
}
