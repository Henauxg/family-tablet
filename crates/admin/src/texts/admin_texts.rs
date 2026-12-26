use std::sync::OnceLock;

use dioxus::prelude::Element;
use family_tablet_model::{AppVersion, Language, PasswordRule};
use family_tablet_screen::browser_language;
use jiff::civil::{Date, DateTime};

use crate::event_fields::{Phase, ShownTitle};
use crate::family_device::AppState;
use crate::photo_interval_choice::IntervalChoice;
use crate::stay::Stay;
use crate::texts::{english, french, german, italian, spanish};

/// Every text of the back-end, in one language.
///
/// A text with a name, a number or a date is a function, because the order of the words differs
/// from one language to another. It returns an `Element` when some of its words are in bold. It
/// takes `today` to leave out the day of a near moment.
#[derive(Debug)]
pub struct AdminTexts {
    pub common: CommonTexts,
    pub errors: ErrorTexts,
    pub pages: PageTexts,
    pub home: HomeTexts,
    pub events: EventTexts,
    pub photos: PhotoTexts,
    pub contacts: ContactTexts,
    pub settings: SettingsTexts,
    pub tablets: TabletTexts,
    pub unlock: UnlockTexts,
    pub phone_app: PhoneAppTexts,
    pub devices: DeviceTexts,
    pub calls: CallTexts,
    pub history: HistoryTexts,
    pub sign_in: SignInTexts,
    pub invitation: InvitationTexts,
    pub welcome: WelcomeTexts,
}

/// The words that several pages share.
#[derive(Debug)]
pub struct CommonTexts {
    pub loading: &'static str,
    pub connecting: &'static str,
    pub save: &'static str,
    pub saved: &'static str,
    pub cancel: &'static str,
    /// The button that does not delete.
    pub keep: &'static str,
    pub edit: &'static str,
    pub delete: &'static str,
    pub download: &'static str,
    pub sign_in: &'static str,
    pub sign_out: &'static str,
    /// A tablet without a name.
    pub tablet: fn(number: u32) -> String,
    /// For screen readers.
    pub step: fn(current: usize, count: usize) -> String,
}

/// Why the server did not do what the page asked.
#[derive(Debug)]
pub struct ErrorTexts {
    pub signed_out: &'static str,
    pub app_too_old: &'static str,
    pub too_many_attempts: &'static str,
    pub refused: &'static str,
    pub unreachable: &'static str,
}

/// The menu, and the title of each page.
#[derive(Debug)]
pub struct PageTexts {
    /// For screen readers.
    pub menu: &'static str,
    pub home: &'static str,
    pub events: &'static str,
    pub photos: &'static str,
    pub contacts: &'static str,
    pub settings: &'static str,
}

/// The first page, with the tablets' screens.
#[derive(Debug)]
pub struct HomeTexts {
    pub write_message: &'static str,
    pub server_lost: &'static str,
    pub no_tablet: &'static str,
    pub no_tablet_hint: &'static str,
    pub never_seen: &'static str,
    pub offline_since: fn(since: DateTime, today: Date) -> String,
    /// While the page has lost the server.
    pub last_known_screen: &'static str,
    pub live: &'static str,
}

/// The messages, their list and their form.
#[derive(Debug)]
pub struct EventTexts {
    pub new: &'static str,
    pub edit: &'static str,
    pub delete: &'static str,
    pub text: &'static str,
    pub placeholder: &'static str,
    pub characters: fn(count: usize, most: usize) -> String,
    pub day: &'static str,
    pub appears: &'static str,
    pub disappears: &'static str,
    pub stay: fn(Stay) -> &'static str,
    /// The choice after those of `stay`.
    pub exact_date: &'static str,
    /// The label of the exact date's field, under `disappears`.
    pub exact_date_label: &'static str,

    /// In place of the message's title, while it has no day.
    pub which_day: &'static str,
    /// The titles that the message has on the tablet, one after the other.
    pub titles: fn(&[ShownTitle]) -> String,
    pub shows_now: fn(disappears_at: DateTime, today: Date) -> String,
    /// Leaves out the second day if it is the same.
    pub shows_later: fn(appears_at: DateTime, disappears_at: DateTime, today: Date) -> String,

    pub no_text: &'static str,
    pub text_too_long: fn(most: usize) -> String,
    pub no_day: &'static str,
    pub no_appearance: &'static str,
    pub no_disappearance: &'static str,
    pub disappears_first: &'static str,
    pub is_over: &'static str,
    pub is_at_night: &'static str,

    pub phase: fn(Phase) -> &'static str,
    pub none: &'static str,
    pub on_screen_until: fn(disappears_at: DateTime, today: Date) -> String,
    /// Leaves out the second day if it is the same.
    pub on_screen_between: fn(appears_at: DateTime, disappears_at: DateTime, today: Date) -> String,
    pub written_by: fn(author: &str) -> String,
    pub day_and_month: fn(Date) -> String,
    /// Above the number of the day, in a small square.
    pub short_weekday: fn(Date) -> String,
    /// A message's text with unbreakable spaces, where a line may not end.
    pub unbroken: fn(&str) -> String,
}

#[derive(Debug)]
pub struct PhotoTexts {
    pub count: fn(usize) -> String,
    pub refused: fn(file_name: &str) -> String,
    pub sending: fn(current: usize, count: usize) -> String,
    pub none: &'static str,
    pub none_hint: &'static str,
    pub choose: &'static str,
    pub add: &'static str,
    pub drop: &'static str,
    pub privacy: &'static str,
    pub on_screen: &'static str,
    pub edit_caption: &'static str,
    pub add_caption: &'static str,
    pub caption: &'static str,
    pub delete: &'static str,
    pub confirm_delete: &'static str,
    /// Before `interval_choice`.
    pub interval: &'static str,
    pub interval_choice: fn(IntervalChoice) -> &'static str,
}

#[derive(Debug)]
pub struct ContactTexts {
    pub count: fn(count: usize, most: usize) -> String,
    pub new: &'static str,
    pub needs_account: &'static str,
    pub add: &'static str,
    pub account: &'static str,
    pub choose_account: &'static str,
    pub name: &'static str,
    pub no_account: &'static str,
    pub wrong_name: fn(most_characters: usize) -> String,
    pub rings_on: fn(account: &str) -> String,
    pub add_photo: &'static str,
    pub change_photo: &'static str,
    pub adjust_photo: &'static str,
    pub adjust_help: &'static str,
    pub photo_size: &'static str,
    pub unreadable_photo: &'static str,
    pub refused_photo: &'static str,
    pub delete: &'static str,
    pub confirm_delete: fn(contact: &str) -> String,
}

#[derive(Debug)]
pub struct SettingsTexts {
    pub tablet_language: &'static str,
    pub tablet_language_hint: &'static str,
    /// The first choice of the list: the tablet's own language.
    pub automatic: &'static str,
    pub night_calls: &'static str,
    pub night_calls_hint: &'static str,
    pub no_hang_up: &'static str,
    pub no_hang_up_hint: &'static str,
    pub your_account: &'static str,
}

/// The settings that connect, name and disconnect the tablets.
#[derive(Debug)]
pub struct TabletTexts {
    pub connect: &'static str,
    /// `path` is the end of the address that the tablet opens.
    pub connect_hint: fn(path: &str) -> Element,
    pub code_hint: &'static str,
    pub get_code: &'static str,
    pub name: &'static str,
    /// The room where a tablet often is.
    pub name_example: &'static str,
    pub connected_since: fn(since: DateTime, today: Date) -> String,
    pub rename: &'static str,
    pub disconnect: &'static str,
}

/// How to leave the tablet's app. The texts name the word and the buttons that the app has.
#[derive(Debug)]
pub struct UnlockTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub corner: &'static str,
    pub corner_text: &'static str,
    /// Written on the app's screen, as are `app_word` and `app_settings`.
    pub app_title: &'static str,
    pub app_word: &'static str,
    pub word: &'static str,
    pub word_text: &'static str,
    pub app_settings: &'static str,
    pub settings: &'static str,
    pub settings_text: &'static str,
    pub home: &'static str,
    pub home_text: &'static str,
    pub no_answer: &'static str,
    pub no_answer_text: &'static str,
}

/// The settings of the family's Android app, and the page that a refused app shows.
#[derive(Debug)]
pub struct PhoneAppTexts {
    pub download: &'static str,
    pub download_rings: &'static str,
    pub download_hint: &'static str,
    pub open: &'static str,
    pub ringing: &'static str,
    pub ringing_hint: &'static str,
    pub check_ringing: &'static str,
    pub app: &'static str,
    pub version: fn(AppVersion) -> String,
    pub search_update: &'static str,
    pub too_old: &'static str,
    pub too_old_text: &'static str,
    pub too_old_update: fn(server_address: &str) -> Element,
}

/// The family's phones and tablets, with the state of their app.
#[derive(Debug)]
pub struct DeviceTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub none: &'static str,
    pub state: fn(AppState) -> String,
    pub phone_of: fn(owner: &str) -> String,
    pub version: fn(app_name: &str, AppVersion) -> String,
    /// Always names the day.
    pub seen: fn(seen_at: DateTime, today: Date) -> String,
    pub tablet: &'static str,
    pub tablet_without_app: &'static str,
    /// Before `update_by_search` and `update_by_download`.
    pub to_do: &'static str,
    pub update_by_search: &'static str,
    pub update_by_download: &'static str,
    pub update_to_come: &'static str,
    pub gone: &'static str,
    pub old_tablet: &'static str,
    pub remove_from_list: &'static str,
    pub confirm_removal: &'static str,
    pub confirm_removal_text: &'static str,
    pub remove: &'static str,
}

#[derive(Debug)]
pub struct CallTexts {
    /// The browser's title while a tablet calls.
    pub page_title: fn(tablet: &str) -> String,
    /// For screen readers.
    pub incoming: &'static str,
    /// Under the tablet's name.
    pub calls_you: &'static str,
    pub answer: &'static str,
    pub decline: &'static str,
    /// For screen readers.
    pub call: &'static str,
    /// For screen readers.
    pub camera: &'static str,
    pub in_progress: &'static str,
    pub camera_refused: &'static str,
    pub turn_camera_on: &'static str,
    pub turn_camera_off: &'static str,
    pub hang_up: &'static str,
    pub close: &'static str,
    pub over: &'static str,
    pub already_over: &'static str,
    pub failed: &'static str,
    pub no_microphone_in_app: &'static str,
    pub no_microphone_in_browser: &'static str,
}

/// The tablets' last calls.
#[derive(Debug)]
pub struct HistoryTexts {
    pub title: &'static str,
    pub called: fn(tablet: &str, contact: &str) -> Element,
    /// Always names the day.
    pub time: fn(rang_at: DateTime, today: Date) -> String,
    pub talk_time: fn(hours: u32, minutes: u32) -> String,
    pub cancelled: &'static str,
    pub declined: fn(contact: &str) -> String,
    pub unanswered: fn(contact: &str) -> String,
    pub failed: &'static str,
    /// After `talk_time` and a comma.
    pub hung_up_on_tablet: &'static str,
    /// After `talk_time` and a comma.
    pub hung_up_by: fn(contact: &str) -> String,
    pub show_more: &'static str,
    pub show_less: &'static str,
}

#[derive(Debug)]
pub struct SignInTexts {
    pub first_name: &'static str,
    pub password: &'static str,
    pub wrong: &'static str,
}

/// The page that an invitation's link opens, until the password is chosen.
#[derive(Debug)]
pub struct InvitationTexts {
    pub dead_link: &'static str,
    pub dead_link_text: &'static str,
    pub ask_again: &'static str,
    pub already_chosen: &'static str,

    pub hello: fn(person: &str) -> String,
    pub purpose: &'static str,
    pub your_password: &'static str,
    pub propose_another: &'static str,
    pub keep_it_safe: &'static str,
    pub accept_saving: &'static str,
    pub use_it: &'static str,
    pub choose_own: &'static str,

    pub choose_yours: &'static str,
    pub password: &'static str,
    pub phrase_hint: &'static str,
    pub keep_phrase_safe: &'static str,
    pub rule: fn(PasswordRule) -> String,
    /// After the rule on the length.
    pub so_far: fn(characters: usize) -> String,
    /// For screen readers, after a rule that the password follows.
    pub rule_met: &'static str,
    pub proceed: &'static str,
    pub propose_one: &'static str,
}

/// What comes after the password: the app on an Android phone, or what to expect without it.
#[derive(Debug)]
pub struct WelcomeTexts {
    pub no_place_left: &'static str,

    pub install_app: &'static str,
    pub app_rings: &'static str,
    pub for_you_only: &'static str,
    pub open_file: &'static str,
    pub android: AndroidTexts,
    pub touch_open: &'static str,
    pub already_installed: &'static str,
    pub without_app: &'static str,

    pub ready: fn(person: &str) -> String,
    pub keep_page: &'static str,
    /// The names of Safari's buttons are in bold.
    pub add_to_home_screen: fn() -> Element,
    pub add_to_favorites: &'static str,
    pub rings_when_open_on_iphone: &'static str,
    pub rings_when_open: &'static str,
    pub always_works: &'static str,
    pub go_home: &'static str,
}

/// Android's own words, on the pictures that show how to install the app.
#[derive(Debug)]
pub struct AndroidTexts {
    pub unknown_apps: &'static str,
    pub allow_source: &'static str,
    /// Beside the switch, which is on.
    pub allowed: &'static str,
    pub install_question: &'static str,
    pub install: &'static str,
    pub open: &'static str,
    pub installed: &'static str,
}

impl AdminTexts {
    /// In the language of the person who reads the page.
    pub fn of_reader() -> &'static Self {
        Self::of(reader_language())
    }

    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::English => &english::TEXTS,
            Language::French => &french::TEXTS,
            Language::German => &german::TEXTS,
            Language::Spanish => &spanish::TEXTS,
            Language::Italian => &italian::TEXTS,
        }
    }
}

/// The language of the person who reads the page.
pub fn reader_language() -> Language {
    static READER: OnceLock<Language> = OnceLock::new();
    *READER.get_or_init(browser_language::current)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAY_OUT_WORDS: &str = include_str!(
        "../../../../android/tablet/src/main/kotlin/app/familytablet/tablet/WayOutWord.kt"
    );

    fn strings_of_the_tablets_app(language: Language) -> &'static str {
        match language {
            Language::English => {
                include_str!("../../../../android/tablet/src/main/res/values/strings.xml")
            }
            Language::French => {
                include_str!("../../../../android/tablet/src/main/res/values-fr/strings.xml")
            }
            Language::German => {
                include_str!("../../../../android/tablet/src/main/res/values-de/strings.xml")
            }
            Language::Spanish => {
                include_str!("../../../../android/tablet/src/main/res/values-es/strings.xml")
            }
            Language::Italian => {
                include_str!("../../../../android/tablet/src/main/res/values-it/strings.xml")
            }
        }
    }

    #[test]
    fn the_help_shows_the_words_of_the_tablets_app() {
        for language in Language::ALL {
            let texts = &AdminTexts::of(language).unlock;
            let strings = strings_of_the_tablets_app(language);
            let string = |name: &str| {
                let (_, rest) = strings.split_once(&format!("name=\"{name}\">")).unwrap();
                rest.split_once('<').unwrap().0
            };
            assert_eq!(string("family_title"), texts.app_title);
            assert_eq!(string("android_settings"), texts.app_settings);

            let word = texts.app_word;
            assert!(string("family_question").contains(word), "{word}");
            assert!(texts.word.contains(word), "{word}");
            let accepted = format!("\"{}\"", word.to_lowercase());
            assert!(WAY_OUT_WORDS.contains(&accepted), "{word}");
        }
    }

    #[test]
    fn a_hint_has_the_exact_name_of_its_button() {
        for language in Language::ALL {
            let texts = AdminTexts::of(language);
            let (devices, welcome) = (&texts.devices, &texts.welcome);
            for (hint, name) in [
                (devices.update_by_search, texts.phone_app.search_update),
                (devices.update_by_search, texts.pages.settings),
                (devices.update_by_download, texts.common.download),
                (devices.update_by_download, texts.pages.settings),
                (welcome.touch_open, welcome.android.open),
            ] {
                assert!(hint.contains(name), "{name}: {hint}");
            }
        }
    }
}
