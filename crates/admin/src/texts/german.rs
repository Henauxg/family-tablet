use dioxus::prelude::*;
use family_tablet_model::{NewPassword, PasswordRule};
use family_tablet_screen::texts::{capitalized, german};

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
        loading: "Wird geladen …",
        connecting: "Verbindung wird hergestellt …",
        save: "Speichern",
        saved: "Gespeichert.",
        cancel: "Abbrechen",
        keep: "Behalten",
        edit: "Bearbeiten",
        delete: "Löschen",
        download: "Herunterladen",
        sign_in: "Anmelden",
        sign_out: "Abmelden",
        tablet: |number| format!("Tablet {number}"),
        step: |current, count| format!("Schritt {current} von {count}"),
    },
    errors: ErrorTexts {
        signed_out: "Sie sind nicht mehr angemeldet.",
        app_too_old: "Aktualisieren Sie die App.",
        too_many_attempts: "Zu viele Versuche. Versuchen Sie es in 15 Minuten noch einmal.",
        refused: "Der Server hat die Anfrage abgelehnt. Laden Sie die Seite neu und versuchen Sie es noch einmal.",
        unreachable: "Der Server antwortet nicht. Es wurde nichts gespeichert.",
    },
    pages: PageTexts {
        menu: "Seiten",
        home: "Start",
        events: "Nachrichten",
        photos: "Fotos",
        contacts: "Kontakte",
        settings: "Einstellungen",
    },
    home: HomeTexts {
        write_message: "Nachricht schreiben",
        server_lost: "Der Server antwortet nicht. Neuer Versuch läuft …",
        no_tablet: "Kein Tablet verbunden",
        no_tablet_hint: "Sobald ein Tablet verbunden ist, sehen Sie hier genau das, was es anzeigt.",
        never_seen: "Noch nie online",
        offline_since: |moment, today| format!("Offline seit {}", german::moment(moment, today)),
        last_known_screen: "Letzter bekannter Stand",
        live: "Live",
    },
    events: EventTexts {
        new: "Neue Nachricht",
        edit: "Nachricht bearbeiten",
        delete: "Nachricht löschen",
        text: "Nachricht",
        placeholder: "Schreiben Sie hier Ihre Nachricht …",
        characters: |count, most| format!("{count} von {most} Zeichen"),
        day: "Tag",
        appears: "Erscheint",
        disappears: "Verschwindet",
        stay: |stay| match stay {
            Stay::EndOfDay => "Am Ende des Tages",
            Stay::OneHour => "Nach 1 Stunde",
            Stay::ThreeHours => "Nach 3 Stunden",
            Stay::OneDay => "Nach 1 Tag",
            Stay::ThreeDays => "Nach 3 Tagen",
            Stay::OneWeek => "Nach 1 Woche",
        },
        exact_date: "Genaues Datum …",
        exact_date_label: "Am",

        which_day: "Welcher Tag?",
        titles,
        shows_now: |end, today| {
            let end = german::moment(end, today);
            format!("Wird ab sofort bis {end} angezeigt.")
        },
        shows_later: |start, end, today| {
            let end = german::moment(end, start.date());
            let start = german::moment(start, today);
            format!("Wird von {start} bis {end} angezeigt.")
        },

        no_text: "Schreiben Sie eine Nachricht.",
        text_too_long: |most| format!("Die Nachricht hat mehr als {most} Zeichen."),
        no_day: "Geben Sie den Tag an.",
        no_appearance: "Geben Sie an, wann die Nachricht erscheinen soll.",
        no_disappearance: "Geben Sie an, wann die Nachricht verschwinden soll.",
        disappears_first: "Die Nachricht kann nicht verschwinden, bevor sie erscheint.",
        is_over: "Dieser Zeitraum ist vorbei. Die Nachricht wird nicht angezeigt.",
        is_at_night: "Zu dieser Zeit ist das Tablet im Nachtmodus. Die Nachricht wird nicht angezeigt.",

        phase: |phase| match phase {
            Phase::Now => "Jetzt auf dem Bildschirm",
            Phase::Later => "Geplant",
            Phase::Over => "Abgelaufen",
        },
        none: "Keine Nachrichten geplant.",
        on_screen_until: |end, today| {
            format!("Auf dem Bildschirm bis {}.", german::moment(end, today))
        },
        on_screen_between: |start, end, today| {
            let end = german::moment(end, start.date());
            let start = german::moment(start, today);
            format!("Auf dem Bildschirm von {start} bis {end}.")
        },
        written_by: |author| format!("Geschrieben von {author}."),
        day_and_month: german::day_and_month,
        short_weekday: german::short_weekday,
        unbroken: german::unbroken,
    },
    photos: PhotoTexts {
        count: |count| match count {
            1 => "1 Foto".to_owned(),
            _ => format!("{count} Fotos"),
        },
        refused: |file| {
            format!(
                "„{file}“ kann nicht verwendet werden. Möglich sind Fotos im Format JPEG, PNG oder WebP bis 25 MB."
            )
        },
        sending: |current, count| format!("Foto {current} von {count} wird hochgeladen …"),
        none: "Noch keine Fotos",
        none_hint: "Das Tablet zeigt nur die Uhr. Ziehen Sie Fotos hierher oder wählen Sie welche aus.",
        choose: "Fotos auswählen",
        add: "Fotos hinzufügen",
        drop: "oder hierher ziehen",
        privacy: "Ort und Datum, die in den Fotos gespeichert sind, werden beim Hochladen entfernt.",
        on_screen: "Wird gerade angezeigt",
        edit_caption: "Bildunterschrift bearbeiten",
        add_caption: "+ Bildunterschrift hinzufügen",
        caption: "Bildunterschrift",
        delete: "Foto löschen",
        confirm_delete: "Dieses Foto löschen?",
        interval: "Anzeigedauer pro Foto",
        interval_choice: |choice| match choice {
            IntervalChoice::ThirtySeconds => "30 Sekunden",
            IntervalChoice::OneMinute => "1 Minute",
            IntervalChoice::FiveMinutes => "5 Minuten",
            IntervalChoice::FifteenMinutes => "15 Minuten",
            IntervalChoice::OneHour => "1 Stunde",
            IntervalChoice::SixHours => "6 Stunden",
            IntervalChoice::OneDay => "1 Tag",
        },
    },
    contacts: ContactTexts {
        count: |count, most| {
            format!("{count} von höchstens {most}. So bleiben die Tasten auf dem Tablet groß.")
        },
        new: "Neuer Kontakt",
        needs_account: "Jede Person, die angerufen werden soll, braucht ein Konto. Es wird auf dem Server angelegt.",
        add: "Kontakt hinzufügen",
        account: "Konto, das angerufen wird",
        choose_account: "Auswählen …",
        name: "Name auf der Taste",
        no_account: "Wählen Sie das Konto aus, das angerufen wird.",
        wrong_name: |most| format!("Der Name muss zwischen 1 und {most} Zeichen lang sein."),
        rings_on: |account| format!("Ruft das Konto von {account} an"),
        add_photo: "Foto hinzufügen",
        change_photo: "Foto ändern",
        adjust_photo: "Fotoausschnitt wählen",
        adjust_help: "Verschieben Sie das Foto im Kreis, und vergrößern Sie es bei Bedarf.",
        photo_size: "Größe des Fotos",
        unreadable_photo: "Dieses Foto kann nicht gelesen werden.",
        refused_photo: "Diese Datei ist kein lesbares Foto oder ist größer als 25 MB.",
        delete: "Diesen Kontakt löschen",
        confirm_delete: |name| format!("Kontakt „{name}“ löschen?"),
    },
    settings: SettingsTexts {
        tablet_language: "Sprache des Tablets",
        tablet_language_hint: "Bei „Automatisch“ gilt die Sprache, die im Tablet eingestellt ist. Diese Seite richtet sich nach der Sprache Ihres Browsers.",
        automatic: "Automatisch",
        night_calls: "Anrufe in der Nacht erlauben",
        night_calls_hint: "Sonst zeigt der Nachtbildschirm nur die Uhrzeit, ohne Anruftasten.",
        no_hang_up: "Auflegen am Tablet verhindern",
        no_hang_up_hint: "Sobald der Anruf angenommen ist, kann ihn nur die angerufene Person beenden. Vorher lässt er sich am Tablet immer abbrechen.",
        your_account: "Ihr Konto",
    },
    tablets: TabletTexts {
        connect: "Tablet verbinden",
        connect_hint: |path| {
            rsx! {
                "Öffnen Sie auf dem Tablet die Adresse dieser Seite, gefolgt von "
                code { "{path}" }
                ", und geben Sie dann den Code ein."
            }
        },
        code_hint: "Er gilt nur einmal und nur 10 Minuten lang.",
        get_code: "Code anfordern",
        name: "Name des Tablets",
        name_example: "Wohnzimmer",
        connected_since: |moment, today| {
            format!("Tablet verbunden seit {}", german::moment(moment, today))
        },
        rename: "Umbenennen",
        disconnect: "Trennen",
    },
    unlock: UnlockTexts {
        title: "Tablet entsperren",
        hint: "So ändern Sie das WLAN oder eine andere Einstellung direkt am Tablet.",
        corner: "1. Tippen Sie auf die Ecke oben links",
        corner_text: "Siebenmal, in weniger als fünf Sekunden.",
        app_title: "Nur für die Familie",
        app_word: "Familie",
        word: "2. Geben Sie „Familie“ ein",
        word_text: "Das ist kein Geheimnis. Das Wort verhindert nur, dass jemand das Tablet aus Versehen entsperrt.",
        app_settings: "Android-Einstellungen öffnen",
        settings: "3. Öffnen Sie die Android-Einstellungen",
        settings_text: "Das WLAN finden Sie unter „Verbindungen“ oder „Netzwerk“.",
        home: "4. Kehren Sie zum Startbildschirm zurück",
        home_text: "Das Tablet sperrt sich von selbst wieder.",
        no_answer: "Das Tablet reagiert nicht?",
        no_answer_text: "Halten Sie die Ein-/Aus-Taste etwa zehn Sekunden gedrückt. Das Tablet startet neu und zeigt danach von selbst wieder die Uhr.",
    },
    phone_app: PhoneAppTexts {
        download: "App für Android-Telefone",
        download_rings: "Wenn das Tablet Sie anruft, klingelt das Telefon, auch wenn es gesperrt ist.",
        download_hint: "Installieren Sie die Datei innerhalb von 30 Minuten und tippen Sie dann auf „Öffnen“: Die App meldet Sie an. Diese Datei ist nur für Sie. Geben Sie sie nicht weiter.",
        open: "App öffnen",
        ringing: "Klingeln bei Anrufen",
        ringing_hint: "Hier prüfen Sie die Berechtigungen und machen einen Testanruf.",
        check_ringing: "Klingeln prüfen",
        app: "App auf diesem Telefon",
        version: |version| {
            format!("Version {version}. Die App aktualisiert sich einmal am Tag von selbst.")
        },
        search_update: "Nach Updates suchen",
        too_old: "Aktualisieren Sie die App",
        too_old_text: "Diese Version der App ist zu alt.",
        too_old_update: |address| {
            rsx! {
                "Öffnen Sie "
                b { "{address}" }
                " im Browser dieses Telefons. Tippen Sie in den Einstellungen auf „Herunterladen“ und öffnen Sie dann die Datei."
            }
        },
    },
    devices: DeviceTexts {
        title: "Erweitert",
        hint: "Hier sehen Sie die Geräte der Familie und ob ihre App aktuell ist.",
        none: "Noch keine Geräte.",
        state: |state| match state {
            AppState::UpToDate => "Aktuell".to_owned(),
            AppState::UpdateToCome => "Update steht an".to_owned(),
            AppState::Stuck => "Update hängt".to_owned(),
            AppState::Old => "Alte Version".to_owned(),
            AppState::Unknown => "Version unbekannt".to_owned(),
            AppState::Unseen { days } => format!("Seit {days} Tagen nicht online"),
        },
        phone_of: |owner| format!("Telefon von {owner}"),
        version: |app, version| format!("{app}, Version {version}."),
        seen: |moment, today| format!("Zuletzt online: {}.", german::past_moment(moment, today)),
        tablet: "Tablet.",
        tablet_without_app: "Tablet, im Browser oder mit einer alten App.",
        to_do: "Auf diesem Telefon zu tun:",
        update_by_search: "Öffnen Sie Family Desk, dann die Einstellungen, und tippen Sie auf „Nach Updates suchen“.",
        update_by_download: "Öffnen Sie diese Seite im Browser, dann die Einstellungen, tippen Sie auf „Herunterladen“ und öffnen Sie die Datei.",
        update_to_come: "Nichts zu tun: Das Telefon installiert das Update innerhalb eines Tages von selbst.",
        gone: "Es ist ausgeschaltet, hat kein Internet, oder die App ist nicht mehr installiert.",
        old_tablet: "Die App lässt sich nur mit einem Computer aktualisieren.",
        remove_from_list: "Aus der Liste entfernen",
        confirm_removal: "Dieses Telefon entfernen?",
        confirm_removal_text: "Es klingelt dann nicht mehr und muss sich neu anmelden.",
        remove: "Entfernen",
    },
    calls: CallTexts {
        page_title: |tablet| format!("☎ {tablet} ruft an"),
        incoming: "Eingehender Anruf",
        calls_you: "ruft Sie an",
        answer: "Annehmen",
        decline: "Ablehnen",
        call: "Anruf",
        camera: "Kamera des Tablets",
        in_progress: "Laufender Anruf",
        camera_refused: "Der Browser des Tablets erlaubt den Zugriff auf die Kamera nicht.",
        turn_camera_on: "Tablet-Kamera einschalten",
        turn_camera_off: "Tablet-Kamera ausschalten",
        hang_up: "Auflegen",
        close: "Schließen",
        over: "Anruf beendet",
        already_over: "Der Anruf ist schon beendet.",
        failed: "Die Verbindung zum Tablet konnte nicht hergestellt werden.",
        no_microphone_in_app: "Die App darf das Mikrofon nicht verwenden. Erlauben Sie es in den Einstellungen des Telefons.",
        no_microphone_in_browser: "Der Browser darf das Mikrofon nicht verwenden. Erlauben Sie es und rufen Sie dann zurück.",
    },
    history: HistoryTexts {
        title: "Anrufe",
        called: |tablet, contact| {
            rsx! {
                b { "{tablet}" }
                " hat "
                b { "{contact}" }
                " angerufen"
            }
        },
        time: |moment, today| capitalized(&german::past_moment(moment, today)),
        talk_time: |hours, minutes| match (hours, minutes) {
            (0, 0) => "Weniger als eine Minute".to_owned(),
            (0, _) => format!("{minutes}\u{a0}Min."),
            _ => format!("{hours}\u{a0}Std.\u{a0}{minutes}\u{a0}Min."),
        },
        cancelled: "Am Tablet abgebrochen",
        declined: |contact| format!("Von {contact} abgelehnt"),
        unanswered: |contact| format!("{contact} ist nicht rangegangen"),
        failed: "Verbindung fehlgeschlagen",
        hung_up_on_tablet: "am Tablet aufgelegt",
        hung_up_by: |contact| format!("von {contact} beendet"),
        show_more: "Mehr anzeigen",
        show_less: "Weniger anzeigen",
    },
    sign_in: SignInTexts {
        first_name: "Vorname",
        password: "Passwort",
        wrong: "Der Vorname oder das Passwort ist falsch.",
    },
    invitation: InvitationTexts {
        dead_link: "Dieser Link funktioniert nicht mehr",
        dead_link_text: "Er gilt nur einmal und nur 6 Stunden lang.",
        ask_again: "Bitten Sie die Person, die Ihnen den Link geschickt hat, um einen neuen.",
        already_chosen: "Haben Sie Ihr Passwort schon gewählt?",

        hello: |name| format!("Hallo {name}"),
        purpose: "Sie können Nachrichten und Fotos an das Tablet senden und Anrufe vom Tablet annehmen.",
        your_password: "Ihr Passwort",
        propose_another: "Anderes Passwort vorschlagen",
        keep_it_safe: "Bewahren Sie es in einem Passwort-Manager auf.",
        accept_saving: "Wenn Ihr Telefon anbietet, es zu speichern, stimmen Sie zu.",
        use_it: "Dieses Passwort verwenden",
        choose_own: "Eigenes Passwort wählen",

        choose_yours: "Wählen Sie Ihr Passwort.",
        password: "Passwort",
        phrase_hint: "Ein kurzer Satz ist leicht zu merken.",
        keep_phrase_safe: "Bewahren Sie ihn in einem Passwort-Manager auf.",
        rule: |rule| match rule {
            PasswordRule::Length => format!("mindestens {} Zeichen", NewPassword::MIN_CHARACTERS),
            PasswordRule::Uppercase => "ein Großbuchstabe".to_owned(),
            PasswordRule::Lowercase => "ein Kleinbuchstabe".to_owned(),
            PasswordRule::Digit => "eine Ziffer".to_owned(),
            PasswordRule::Sign => "ein Sonderzeichen oder ein Leerzeichen".to_owned(),
        },
        so_far: |count| format!("(bisher {count})"),
        rule_met: ": erfüllt",
        proceed: "Weiter",
        propose_one: "Passwort vorschlagen",
    },
    welcome: WelcomeTexts {
        no_place_left: "Die Kontaktliste des Tablets ist voll. Bitte sagen Sie der Person Bescheid, die Ihnen den Link geschickt hat.",

        install_app: "Installieren Sie die App",
        app_rings: "Wenn das Tablet Sie anruft, klingelt Ihr Telefon, auch wenn es gesperrt ist.",
        for_you_only: "Diese Datei ist nur für Sie. Geben Sie sie nicht weiter.",
        open_file: "Öffnen Sie die Datei. Android zeigt eine Warnung. Das ist normal, denn die App kommt nicht aus dem Play Store.",
        android: AndroidTexts {
            unknown_apps: "Installieren unbekannter Apps",
            allow_source: "Dieser Quelle vertrauen",
            allowed: "eingeschaltet",
            install_question: "Möchtest du diese App installieren?",
            install: "Installieren",
            open: "Öffnen",
            installed: "App wurde installiert.",
        },
        touch_open: "Tippen Sie am Ende der Installation auf „Öffnen“: Die App meldet Sie an.",
        already_installed: "Ist die App schon installiert, oder hat die Anmeldung nicht geklappt?",
        without_app: "Ohne die App fortfahren",

        ready: |name| format!("Alles bereit, {name}"),
        keep_page: "Halten Sie diese Seite griffbereit.",
        add_to_home_screen: || {
            rsx! {
                "Tippen Sie auf "
                b { "Teilen" }
                " und dann auf "
                b { "Zum Home-Bildschirm" }
                "."
            }
        },
        add_to_favorites: "Fügen Sie sie zu den Lesezeichen Ihres Browsers hinzu.",
        rings_when_open_on_iphone: "Auf dem iPhone klingelt es nur, solange diese Seite geöffnet ist.",
        rings_when_open: "Bei Anrufen klingelt es nur, solange diese Seite geöffnet ist.",
        always_works: "Nachrichten und Fotos können Sie jederzeit senden.",
        go_home: "Zur Startseite",
    },
};

fn titles(titles: &[ShownTitle]) -> String {
    let titles: Vec<String> = titles
        .iter()
        .map(|title| {
            let from = if title.lasts { "ab dem" } else { "am" };
            let day = german::day_and_month(title.first_day);
            format!("„{}“ {from} {day}", title.text)
        })
        .collect();
    format!("Titel: {}.", titles.join(", dann "))
}
