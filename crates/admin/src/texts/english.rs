use dioxus::prelude::*;
use family_tablet_model::{NewPassword, PasswordRule};
use family_tablet_screen::texts::{capitalized, english};

use crate::event_fields::{Phase, ShownTitle};
use crate::family_device::AppState;
use crate::photo_interval_choice::IntervalChoice;
use crate::stay::Stay;
use crate::texts::admin_texts::{
    AdminTexts, AndroidTexts, CallTexts, CommonTexts, ContactTexts, DeviceTexts, ErrorTexts,
    EventTexts, HistoryTexts, HomeTexts, InvitationTexts, PageTexts, PhoneAppTexts, PhotoTexts,
    SettingsTexts, SignInTexts, TabletTexts, UnlockTexts, WelcomeTexts,
};

pub static TEXTS: AdminTexts = AdminTexts {
    common: CommonTexts {
        loading: "Loading…",
        connecting: "Connecting…",
        save: "Save",
        saved: "Saved.",
        cancel: "Cancel",
        keep: "Keep",
        edit: "Edit",
        delete: "Delete",
        download: "Download",
        sign_in: "Sign in",
        sign_out: "Sign out",
        tablet: |number| format!("Tablet {number}"),
        step: |current, count| format!("Step {current} of {count}"),
    },
    errors: ErrorTexts {
        signed_out: "You’re no longer signed in.",
        app_too_old: "Update the app.",
        too_many_attempts: "Too many attempts. Try again in 15 minutes.",
        refused: "The server refused this. Reload the page and try again.",
        unreachable: "The server isn’t responding. Nothing was saved.",
    },
    pages: PageTexts {
        menu: "Pages",
        home: "Home",
        events: "Messages",
        photos: "Photos",
        contacts: "Contacts",
        settings: "Settings",
    },
    home: HomeTexts {
        write_message: "Write a message",
        server_lost: "The server isn’t responding. Trying again…",
        no_tablet: "No tablet is connected",
        no_tablet_hint: "Once a tablet is connected, you’ll see its screen here, exactly as it is.",
        never_seen: "Not online yet",
        offline_since: |moment, today| format!("Offline since {}", english::moment(moment, today)),
        last_known_screen: "Last known screen",
        live: "Live",
    },
    events: EventTexts {
        new: "New message",
        edit: "Edit message",
        delete: "Delete message",
        text: "Message",
        placeholder: "Write your message here…",
        characters: |count, most| format!("{count} of {most} characters"),
        day: "Day",
        appears: "Appears",
        disappears: "Disappears",
        stay: |stay| match stay {
            Stay::EndOfDay => "At the end of the day",
            Stay::OneHour => "After 1 hour",
            Stay::ThreeHours => "After 3 hours",
            Stay::OneDay => "After 1 day",
            Stay::ThreeDays => "After 3 days",
            Stay::OneWeek => "After 1 week",
        },
        exact_date: "On a specific date…",
        exact_date_label: "On",

        which_day: "Which day?",
        titles,
        shows_now: |end, today| {
            let end = english::moment(end, today);
            format!("Will show right away, until {end}.")
        },
        shows_later: |start, end, today| {
            let end = english::moment(end, start.date());
            let start = english::moment(start, today);
            format!("Will show from {start} until {end}.")
        },

        no_text: "Write a message.",
        text_too_long: |most| format!("The message is longer than {most} characters."),
        no_day: "Choose a day.",
        no_appearance: "Choose when the message appears.",
        no_disappearance: "Choose when the message disappears.",
        disappears_first: "“Disappears” must be later than “Appears”.",
        is_over: "This time has passed, so the message won’t show.",
        is_at_night: "The tablet is in night mode at that time, so the message won’t show.",

        phase: |phase| match phase {
            Phase::Now => "On screen now",
            Phase::Later => "Coming up",
            Phase::Over => "Past",
        },
        none: "No messages scheduled.",
        on_screen_until: |end, today| format!("On screen until {}.", english::moment(end, today)),
        on_screen_between: |start, end, today| {
            let end = english::moment(end, start.date());
            let start = english::moment(start, today);
            format!("On screen from {start} until {end}.")
        },
        written_by: |author| format!("Written by {author}."),
        day_and_month: english::day_and_month,
        short_weekday: english::short_weekday,
        unbroken: english::unbroken,
    },
    photos: PhotoTexts {
        count: |count| match count {
            1 => "1 photo".to_owned(),
            _ => format!("{count} photos"),
        },
        refused: |file| {
            format!(
                "“{file}” can’t be used. Photos must be JPEG, PNG or WebP, and no larger than 25 MB."
            )
        },
        sending: |current, count| format!("Sending photo {current} of {count}…"),
        none: "No photos yet",
        none_hint: "The tablet only shows the clock. Drag photos here, or choose them.",
        choose: "Choose photos",
        add: "Add photos",
        drop: "or drag them here",
        privacy: "The location and date saved in your photos are removed when you add them.",
        on_screen: "On screen",
        edit_caption: "Edit caption",
        add_caption: "+ Add a caption",
        caption: "Caption",
        delete: "Delete photo",
        confirm_delete: "Delete this photo?",
        interval: "Show each photo for",
        interval_choice: |choice| match choice {
            IntervalChoice::ThirtySeconds => "30 seconds",
            IntervalChoice::OneMinute => "1 minute",
            IntervalChoice::FiveMinutes => "5 minutes",
            IntervalChoice::FifteenMinutes => "15 minutes",
            IntervalChoice::OneHour => "1 hour",
            IntervalChoice::SixHours => "6 hours",
            IntervalChoice::OneDay => "1 day",
        },
    },
    contacts: ContactTexts {
        count: |count, most| {
            format!("{count} of {most} contacts. The limit keeps the tablet’s buttons large.")
        },
        new: "New contact",
        needs_account: "Everyone the tablet can call needs an account. Accounts are created on the server.",
        add: "Add a contact",
        account: "Account to call",
        choose_account: "Choose…",
        name: "Name on the button",
        no_account: "Choose the account to call.",
        wrong_name: |most| format!("Enter a name of up to {most} characters."),
        rings_on: |account| format!("Calls go to {account}’s account"),
        add_photo: "Add a photo",
        change_photo: "Change photo",
        adjust_photo: "Adjust the photo",
        adjust_help: "Move the photo inside the circle, and make it larger if needed.",
        photo_size: "Photo size",
        unreadable_photo: "This photo can’t be read.",
        refused_photo: "This file can’t be used. Choose a photo no larger than 25 MB.",
        delete: "Delete this contact",
        confirm_delete: |name| format!("Delete {name} from the tablet’s contacts?"),
    },
    settings: SettingsTexts {
        tablet_language: "Tablet language",
        tablet_language_hint: "For the tablet’s screen. “Automatic” uses the language set on the tablet. This site uses your browser’s language.",
        automatic: "Automatic",
        night_calls: "Allow calls at night",
        night_calls_hint: "When this is off, the night screen shows only the time, with no call buttons.",
        no_hang_up: "Stop the tablet from hanging up",
        no_hang_up_hint: "Once a call is answered, only the person who was called can end it. Until then, it can still be cancelled on the tablet.",
        your_account: "Your account",
    },
    tablets: TabletTexts {
        connect: "Connect a tablet",
        connect_hint: |path| {
            rsx! {
                "On the tablet, open this site’s address followed by "
                code { "{path}" }
                ", then type the code."
            }
        },
        code_hint: "It works once, and expires after 10 minutes.",
        get_code: "Get a code",
        name: "Tablet name",
        name_example: "Living room",
        connected_since: |moment, today| {
            format!("Tablet connected since {}", english::moment(moment, today))
        },
        rename: "Rename",
        disconnect: "Disconnect",
    },
    unlock: UnlockTexts {
        title: "Unlock the tablet",
        hint: "To change the Wi-Fi or another setting on the tablet itself.",
        corner: "1. Tap the top-left corner",
        corner_text: "Seven times, in less than five seconds.",
        app_title: "For the family only",
        app_word: "family",
        word: "2. Type “family”",
        word_text: "It’s not a secret. It just stops anyone opening this by accident.",
        app_settings: "Open Android settings",
        settings: "3. Open Android settings",
        settings_text: "Wi-Fi is under “Connections” or “Network & internet”.",
        home: "4. Go back to the home screen",
        home_text: "The tablet locks itself again.",
        no_answer: "The tablet isn’t responding?",
        no_answer_text: "Hold the power button for about ten seconds. The tablet will restart, and its screen will come back by itself.",
    },
    phone_app: PhoneAppTexts {
        download: "App for Android phones",
        download_rings: "The phone rings when the tablet calls you, even when it’s locked.",
        download_hint: "Install the app within 30 minutes, then tap “Open” and it will sign you in. This file is just for you, so don’t share it.",
        open: "Open the app",
        ringing: "Calls on this phone",
        ringing_hint: "To check the permissions again and make a test call.",
        check_ringing: "Check that it rings",
        app: "App on this phone",
        version: |version| format!("Version {version}. It checks for updates once a day."),
        search_update: "Check for updates",
        too_old: "Update the app",
        too_old_text: "This version of the app is too old.",
        too_old_update: |address| {
            rsx! {
                "Open "
                b { "{address}" }
                " in this phone’s browser. Go to Settings, tap “Download”, then open the file."
            }
        },
    },
    devices: DeviceTexts {
        title: "Advanced",
        hint: "The family’s devices, and whether their app is up to date.",
        none: "No devices yet.",
        state: |state| match state {
            AppState::UpToDate => "Up to date".to_owned(),
            AppState::UpdateToCome => "Update coming".to_owned(),
            AppState::Stuck => "Update stuck".to_owned(),
            AppState::Old => "Old version".to_owned(),
            AppState::Unknown => "Unknown version".to_owned(),
            AppState::Unseen { days } => format!("Not seen for {days} days"),
        },
        phone_of: |owner| format!("{owner}’s phone"),
        version: |app, version| format!("{app}, version {version}."),
        seen: |moment, today| format!("Last seen {}.", english::past_moment(moment, today)),
        tablet: "Tablet.",
        tablet_without_app: "Tablet, in a browser or with an old app.",
        to_do: "To do on this phone:",
        update_by_search: "open Family Desk, go to Settings and tap “Check for updates”.",
        update_by_download: "open this site in the browser, go to Settings, tap “Download”, then open the file.",
        update_to_come: "You don’t need to do anything: the phone will install it by itself within a day.",
        gone: "It may be switched off or offline, or no longer have the app.",
        old_tablet: "This tablet has to be updated from a computer.",
        remove_from_list: "Remove from the list",
        confirm_removal: "Remove this phone?",
        confirm_removal_text: "Calls will stop ringing on it, and its owner will have to sign in again.",
        remove: "Remove",
    },
    calls: CallTexts {
        page_title: |tablet| format!("☎ {tablet} is calling"),
        incoming: "Incoming call",
        calls_you: "is calling you",
        answer: "Answer",
        decline: "Decline",
        call: "Call",
        camera: "Tablet camera",
        in_progress: "Call in progress",
        camera_refused: "The camera is blocked in the tablet’s browser.",
        turn_camera_on: "Show their video",
        turn_camera_off: "Stop their video",
        hang_up: "Hang up",
        close: "Close",
        over: "Call ended",
        already_over: "The call has already ended.",
        failed: "Couldn’t connect to the tablet.",
        no_microphone_in_app: "The app can’t use the microphone. Allow it in the phone’s settings.",
        no_microphone_in_browser: "The browser can’t use the microphone. Allow it, then call back.",
    },
    history: HistoryTexts {
        title: "Calls",
        called: |tablet, contact| {
            rsx! {
                b { "{tablet}" }
                " called "
                b { "{contact}" }
            }
        },
        time: |moment, today| capitalized(&english::past_moment(moment, today)),
        talk_time: |hours, minutes| match (hours, minutes) {
            (0, 0) => "Less than a minute".to_owned(),
            (0, _) => format!("{minutes}\u{a0}min"),
            _ => format!("{hours}\u{a0}h\u{a0}{minutes}\u{a0}min"),
        },
        cancelled: "Cancelled on the tablet",
        declined: |contact| format!("Declined by {contact}"),
        unanswered: |contact| format!("{contact} didn’t answer"),
        failed: "Couldn’t connect",
        hung_up_on_tablet: "ended on the tablet",
        hung_up_by: |contact| format!("ended by {contact}"),
        show_more: "Show more",
        show_less: "Show less",
    },
    sign_in: SignInTexts {
        first_name: "First name",
        password: "Password",
        wrong: "The first name or the password is wrong.",
    },
    invitation: InvitationTexts {
        dead_link: "This link no longer works",
        dead_link_text: "Each link works only once, and expires after 6 hours.",
        ask_again: "Ask the person who sent it to you for a new one.",
        already_chosen: "Have you already chosen your password?",

        hello: |name| format!("Hello {name}"),
        purpose: "You’ll be able to send messages and photos to the tablet, and answer its calls.",
        your_password: "Your password",
        propose_another: "Suggest another",
        keep_it_safe: "Save it in a password manager.",
        accept_saving: "If your phone offers to save it, say yes.",
        use_it: "Use this password",
        choose_own: "Choose my own",

        choose_yours: "Choose your password.",
        password: "Password",
        phrase_hint: "A short sentence is easy to remember.",
        keep_phrase_safe: "Save it in a password manager.",
        rule: |rule| match rule {
            PasswordRule::Length => format!("at least {} characters", NewPassword::MIN_CHARACTERS),
            PasswordRule::Uppercase => "a capital letter".to_owned(),
            PasswordRule::Lowercase => "a small letter".to_owned(),
            PasswordRule::Digit => "a number".to_owned(),
            PasswordRule::Sign => "a symbol or a space".to_owned(),
        },
        so_far: |count| format!("({count} so far)"),
        rule_met: ": done",
        proceed: "Continue",
        propose_one: "Suggest one",
    },
    welcome: WelcomeTexts {
        no_place_left: "The tablet’s contact list is full, so it can’t call you yet. Tell the person who sent you the link.",

        install_app: "Install the app",
        app_rings: "Your phone will ring when the tablet calls you, even when it’s locked.",
        for_you_only: "This file is just for you, so don’t share it.",
        open_file: "Open the file. Android will show a warning. That’s normal, because the app doesn’t come from the Play Store.",
        android: AndroidTexts {
            unknown_apps: "Install unknown apps",
            allow_source: "Allow from this source",
            allowed: "on",
            install_question: "Do you want to install this app?",
            install: "Install",
            open: "Open",
            installed: "App installed.",
        },
        touch_open: "Once it’s installed, tap “Open” and the app will sign you in.",
        already_installed: "Is the app already installed, or did it not sign you in?",
        without_app: "Continue without the app",

        ready: |name| format!("All set, {name}"),
        keep_page: "Keep this page handy.",
        add_to_home_screen: || {
            rsx! {
                "Tap "
                b { "Share" }
                ", then "
                b { "Add to Home Screen" }
                "."
            }
        },
        add_to_favorites: "Add it to your browser’s bookmarks.",
        rings_when_open_on_iphone: "On an iPhone, calls ring only while this page is open.",
        rings_when_open: "Calls ring only while this page is open.",
        always_works: "Messages and photos always work.",
        go_home: "Go to the home page",
    },
};

fn titles(titles: &[ShownTitle]) -> String {
    let titles: Vec<String> = titles
        .iter()
        .map(|title| {
            let from = if title.lasts { "from" } else { "on" };
            let day = english::day_and_month(title.first_day);
            format!("“{}” {from} {day}", title.text)
        })
        .collect();
    format!("Title: {}.", titles.join(", then "))
}
