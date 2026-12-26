use dioxus::prelude::*;
use family_tablet_model::{NewPassword, PasswordRule};
use family_tablet_screen::texts::{capitalized, italian};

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
        loading: "Caricamento…",
        connecting: "Connessione…",
        save: "Salva",
        saved: "Salvato.",
        cancel: "Annulla",
        keep: "Mantieni",
        edit: "Modifica",
        delete: "Elimina",
        download: "Scarica",
        sign_in: "Accedi",
        sign_out: "Esci",
        tablet: |number| format!("Tablet {number}"),
        step: |current, count| format!("Passaggio {current} di {count}"),
    },
    errors: ErrorTexts {
        signed_out: "Devi accedere di nuovo.",
        app_too_old: "Aggiorna l’app.",
        too_many_attempts: "Troppi tentativi. Riprova tra 15 minuti.",
        refused: "Il server ha rifiutato la richiesta. Ricarica la pagina e riprova.",
        unreachable: "Il server non risponde. Non è stato salvato nulla.",
    },
    pages: PageTexts {
        menu: "Pagine",
        home: "Home",
        events: "Messaggi",
        photos: "Foto",
        contacts: "Contatti",
        settings: "Impostazioni",
    },
    home: HomeTexts {
        write_message: "Scrivi un messaggio",
        server_lost: "Il server non risponde. Nuovo tentativo in corso…",
        no_tablet: "Nessun tablet è collegato",
        no_tablet_hint: "Quando ne colleghi uno, qui vedi il suo schermo, così com’è.",
        never_seen: "Mai stato online",
        offline_since: |moment, today| format!("Offline {}", italian::from(moment, today)),
        last_known_screen: "Ultima schermata nota",
        live: "In diretta",
    },
    events: EventTexts {
        new: "Nuovo messaggio",
        edit: "Modifica il messaggio",
        delete: "Elimina il messaggio",
        text: "Messaggio",
        placeholder: "Scrivi qui il tuo messaggio…",
        characters: |count, most| format!("{count} caratteri su {most}"),
        day: "Giorno",
        appears: "Appare",
        disappears: "Scompare",
        stay: |stay| match stay {
            Stay::EndOfDay => "Alla fine della giornata",
            Stay::OneHour => "Dopo 1 ora",
            Stay::ThreeHours => "Dopo 3 ore",
            Stay::OneDay => "Dopo 1 giorno",
            Stay::ThreeDays => "Dopo 3 giorni",
            Stay::OneWeek => "Dopo 1 settimana",
        },
        exact_date: "In una data precisa…",
        exact_date_label: "Il",

        which_day: "Che giorno?",
        titles,
        shows_now: |end, today| {
            format!(
                "Sarà sullo schermo da subito, {}.",
                italian::until(end, today)
            )
        },
        shows_later: |start, end, today| {
            let end = italian::until(end, start.date());
            let start = italian::from(start, today);
            format!("Sarà sullo schermo {start} {end}.")
        },

        no_text: "Scrivi il messaggio.",
        text_too_long: |most| format!("Il messaggio supera i {most} caratteri."),
        no_day: "Indica il giorno.",
        no_appearance: "Indica quando appare il messaggio.",
        no_disappearance: "Indica quando scompare il messaggio.",
        disappears_first: "Il messaggio deve scomparire dopo essere apparso.",
        is_over: "Questo periodo è passato: il messaggio non apparirà.",
        is_at_night: "A quell’ora il tablet è in modalità notte: il messaggio non apparirà.",

        phase: |phase| match phase {
            Phase::Now => "Ora sullo schermo",
            Phase::Later => "In programma",
            Phase::Over => "Passati",
        },
        none: "Nessun messaggio in programma.",
        on_screen_until: |end, today| format!("Sullo schermo {}.", italian::until(end, today)),
        on_screen_between: |start, end, today| {
            let end = italian::until(end, start.date());
            let start = italian::from(start, today);
            format!("Sullo schermo {start} {end}.")
        },
        written_by: |author| format!("Scritto da {author}."),
        day_and_month: italian::day_and_month,
        short_weekday: italian::short_weekday,
        unbroken: str::to_owned,
    },
    photos: PhotoTexts {
        count: |count| format!("{count} foto"),
        refused: |file| {
            format!("«{file}» non è una foto JPEG, PNG o WebP leggibile, o supera i 25 MB.")
        },
        sending: |current, count| format!("Invio della foto {current} di {count}…"),
        none: "Ancora nessuna foto",
        none_hint: "Il tablet mostra solo l’orologio. Trascina qui le foto, oppure sceglile.",
        choose: "Scegli le foto",
        add: "Aggiungi foto",
        drop: "o trascinale qui",
        privacy: "Il luogo e la data salvati nelle foto vengono cancellati all’invio.",
        on_screen: "Sullo schermo",
        edit_caption: "Modifica la didascalia",
        add_caption: "+ Aggiungi una didascalia",
        caption: "Didascalia",
        delete: "Elimina la foto",
        confirm_delete: "Eliminare questa foto?",
        interval: "Ogni foto resta",
        interval_choice: |choice| match choice {
            IntervalChoice::ThirtySeconds => "30 secondi",
            IntervalChoice::OneMinute => "1 minuto",
            IntervalChoice::FiveMinutes => "5 minuti",
            IntervalChoice::FifteenMinutes => "15 minuti",
            IntervalChoice::OneHour => "1 ora",
            IntervalChoice::SixHours => "6 ore",
            IntervalChoice::OneDay => "1 giorno",
        },
    },
    contacts: ContactTexts {
        count: |count, most| {
            format!("{count} su un massimo di {most}, per avere pulsanti grandi sul tablet")
        },
        new: "Nuovo contatto",
        needs_account: "Ogni persona da chiamare ha bisogno di un account, che si crea sul server.",
        add: "Aggiungi un contatto",
        account: "Account da chiamare",
        choose_account: "Scegli…",
        name: "Nome sul pulsante",
        no_account: "Scegli l’account da chiamare.",
        wrong_name: |most| format!("Il nome deve avere da 1 a {most} caratteri."),
        rings_on: |account| format!("Chiama l’account di {account}"),
        add_photo: "Aggiungi una foto",
        change_photo: "Cambia la foto",
        adjust_photo: "Inquadra la foto",
        adjust_help: "Sposta la foto dentro il cerchio e ingrandiscila se serve.",
        photo_size: "Dimensione della foto",
        unreadable_photo: "Non è possibile leggere questa foto.",
        refused_photo: "Questo file non è una foto leggibile, o supera i 25 MB.",
        delete: "Elimina questo contatto",
        confirm_delete: |name| format!("Eliminare il contatto {name} dal tablet?"),
    },
    settings: SettingsTexts {
        tablet_language: "Lingua del tablet",
        tablet_language_hint: "La lingua del suo schermo. «Automatica» è quella del tablet stesso. Questo sito segue la lingua del tuo browser.",
        automatic: "Automatica",
        night_calls: "Consenti le chiamate di notte",
        night_calls_hint: "Altrimenti la schermata notturna mostra l’ora, senza pulsanti di chiamata.",
        no_hang_up: "Impedisci al tablet di riagganciare",
        no_hang_up_hint: "Dopo la risposta, solo la persona chiamata può terminare la chiamata. Prima, dal tablet si può sempre annullare.",
        your_account: "Il tuo account",
    },
    tablets: TabletTexts {
        connect: "Collega un tablet",
        connect_hint: |path| {
            rsx! {
                "Sul tablet, apri l’indirizzo di questo sito seguito da "
                code { "{path}" }
                ", poi digita il codice."
            }
        },
        code_hint: "Si può usare una sola volta, entro 10 minuti.",
        get_code: "Ottieni un codice",
        name: "Nome del tablet",
        name_example: "Soggiorno",
        connected_since: |moment, today| {
            format!("Tablet collegato {}", italian::from(moment, today))
        },
        rename: "Rinomina",
        disconnect: "Scollega",
    },
    unlock: UnlockTexts {
        title: "Sblocca il tablet",
        hint: "Per cambiare il Wi-Fi o un’altra impostazione sul tablet stesso.",
        corner: "1. Tocca l’angolo in alto a sinistra",
        corner_text: "Sette volte, in meno di cinque secondi.",
        app_title: "Riservato alla famiglia",
        app_word: "famiglia",
        word: "2. Scrivi «famiglia»",
        word_text: "Non è un segreto: la parola serve a evitare errori.",
        app_settings: "Apri le impostazioni di Android",
        settings: "3. Apri le impostazioni di Android",
        settings_text: "Il Wi-Fi è in «Connessioni» o in «Rete e internet».",
        home: "4. Torna alla schermata Home",
        home_text: "Il tablet si blocca di nuovo da solo.",
        no_answer: "Il tablet non risponde?",
        no_answer_text: "Tieni premuto il tasto di accensione per circa dieci secondi: il tablet si riavvia e torna da solo alla sua pagina.",
    },
    phone_app: PhoneAppTexts {
        download: "App per telefoni Android",
        download_rings: "Il telefono squilla quando il tablet ti chiama, anche se è bloccato.",
        download_hint: "Installa il file entro 30 minuti, poi tocca «Apri»: l’accesso è automatico. Questo file è solo per te: non condividerlo.",
        open: "Apri l’app",
        ringing: "Suoneria di questo telefono",
        ringing_hint: "Per ricontrollare le autorizzazioni e fare una chiamata di prova.",
        check_ringing: "Controlla la suoneria",
        app: "App di questo telefono",
        version: |version| format!("Versione {version}. Si aggiorna da sola, una volta al giorno."),
        search_update: "Cerca aggiornamenti",
        too_old: "Aggiorna l’app",
        too_old_text: "Questa versione dell’app è troppo vecchia.",
        too_old_update: |address| {
            rsx! {
                "Apri "
                b { "{address}" }
                " nel browser di questo telefono. Nelle impostazioni, tocca «Scarica», poi apri il file."
            }
        },
    },
    devices: DeviceTexts {
        title: "Avanzate",
        hint: "I dispositivi della famiglia, e se la loro app è aggiornata.",
        none: "Ancora nessun dispositivo.",
        state: |state| match state {
            AppState::UpToDate => "App aggiornata".to_owned(),
            AppState::UpdateToCome => "Aggiornamento in arrivo".to_owned(),
            AppState::Stuck => "Aggiornamento bloccato".to_owned(),
            AppState::Old => "Versione vecchia".to_owned(),
            AppState::Unknown => "Versione sconosciuta".to_owned(),
            AppState::Unseen { days } => format!("Offline da {days} giorni"),
        },
        phone_of: |owner| format!("Telefono di {owner}"),
        version: |app, version| format!("{app}, versione {version}."),
        seen: |moment, today| {
            format!(
                "Ultima connessione: {}.",
                italian::past_moment(moment, today)
            )
        },
        tablet: "Tablet.",
        tablet_without_app: "Tablet, in un browser o con un’app vecchia.",
        to_do: "Da fare su questo telefono:",
        update_by_search: "apri Family Desk, poi Impostazioni, e tocca «Cerca aggiornamenti».",
        update_by_download: "apri questo sito nel browser, poi Impostazioni, tocca «Scarica» e apri il file.",
        update_to_come: "Niente da fare: il telefono lo installa da solo entro un giorno.",
        gone: "È spento, senza internet, o non ha più l’app.",
        old_tablet: "Si aggiorna con un computer.",
        remove_from_list: "Rimuovi dall’elenco",
        confirm_removal: "Rimuovere questo telefono?",
        confirm_removal_text: "Non squillerà più e bisognerà accedere di nuovo.",
        remove: "Rimuovi",
    },
    calls: CallTexts {
        page_title: |tablet| format!("☎ {tablet} ti chiama"),
        incoming: "Chiamata in arrivo",
        calls_you: "ti chiama",
        answer: "Rispondi",
        decline: "Rifiuta",
        call: "Chiamata",
        camera: "Fotocamera del tablet",
        in_progress: "Chiamata in corso",
        camera_refused: "Il browser del tablet non permette di usare la fotocamera.",
        turn_camera_on: "Vedi la persona",
        turn_camera_off: "Spegni la fotocamera",
        hang_up: "Riaggancia",
        close: "Chiudi",
        over: "Chiamata terminata",
        already_over: "La chiamata è già terminata.",
        failed: "Non è stato possibile collegarsi al tablet.",
        no_microphone_in_app: "L’app non può usare il microfono. Consentilo nelle impostazioni del telefono.",
        no_microphone_in_browser: "Il browser non può usare il microfono. Consentilo, poi richiama.",
    },
    history: HistoryTexts {
        title: "Chiamate",
        called: |tablet, contact| {
            rsx! {
                b { "{tablet}" }
                " ha chiamato "
                b { "{contact}" }
            }
        },
        time: |moment, today| capitalized(&italian::past_moment(moment, today)),
        talk_time: |hours, minutes| match (hours, minutes) {
            (0, 0) => "Meno di un minuto".to_owned(),
            (0, _) => format!("{minutes}\u{a0}min"),
            _ => format!("{hours}\u{a0}h\u{a0}{minutes}\u{a0}min"),
        },
        cancelled: "Annullata sul tablet",
        declined: |contact| format!("Rifiutata da {contact}"),
        unanswered: |contact| format!("{contact} non ha risposto"),
        failed: "Connessione non riuscita",
        hung_up_on_tablet: "terminata sul tablet",
        hung_up_by: |contact| format!("terminata da {contact}"),
        show_more: "Mostra altro",
        show_less: "Mostra meno",
    },
    sign_in: SignInTexts {
        first_name: "Nome",
        password: "Password",
        wrong: "Il nome o la password non sono corretti.",
    },
    invitation: InvitationTexts {
        dead_link: "Questo link non funziona più",
        dead_link_text: "Si può usare una sola volta, entro 6 ore.",
        ask_again: "Chiedine uno nuovo alla persona che te l’ha mandato.",
        already_chosen: "Hai già scelto la tua password?",

        hello: |name| format!("Ciao {name}"),
        purpose: "Potrai mandare messaggi e foto al tablet e rispondere alle sue chiamate.",
        your_password: "La tua password",
        propose_another: "Proponimene un’altra",
        keep_it_safe: "Conservala in un gestore di password.",
        accept_saving: "Se il telefono ti propone di salvarla, accetta.",
        use_it: "Usa questa password",
        choose_own: "La scelgo io",

        choose_yours: "Scegli la tua password.",
        password: "Password",
        phrase_hint: "Una breve frase è facile da ricordare.",
        keep_phrase_safe: "Conservala in un gestore di password.",
        rule: |rule| match rule {
            PasswordRule::Length => format!("almeno {} caratteri", NewPassword::MIN_CHARACTERS),
            PasswordRule::Uppercase => "una maiuscola".to_owned(),
            PasswordRule::Lowercase => "una minuscola".to_owned(),
            PasswordRule::Digit => "un numero".to_owned(),
            PasswordRule::Sign => "un simbolo o uno spazio".to_owned(),
        },
        so_far: |count| format!("({count} finora)"),
        rule_met: ": a posto",
        proceed: "Continua",
        propose_one: "Proponimene una",
    },
    welcome: WelcomeTexts {
        no_place_left: "Non c’è più posto per te tra i contatti del tablet. Dillo alla persona che ti ha mandato il link.",

        install_app: "Installa l’app",
        app_rings: "Il tuo telefono squillerà quando il tablet ti chiama, anche se è bloccato.",
        for_you_only: "Questo file è solo per te: non condividerlo.",
        open_file: "Apri il file. Android ti mostra un avviso: è normale, l’app non viene dal Play Store.",
        android: AndroidTexts {
            unknown_apps: "Installa app sconosciute",
            allow_source: "Consenti da questa origine",
            allowed: "attivo",
            install_question: "Vuoi installare questa app?",
            install: "Installa",
            open: "Apri",
            installed: "App installata.",
        },
        touch_open: "Tocca «Apri» alla fine dell’installazione: l’accesso è automatico.",
        already_installed: "L’app è già installata, o non riesci ad accedere?",
        without_app: "Continua senza l’app",

        ready: |name| format!("Tutto pronto, {name}"),
        keep_page: "Tieni questa pagina a portata di mano.",
        add_to_home_screen: || {
            rsx! {
                "Tocca "
                b { "Condividi" }
                ", poi "
                b { "Aggiungi alla schermata Home" }
                "."
            }
        },
        add_to_favorites: "Aggiungila ai preferiti del tuo browser.",
        rings_when_open_on_iphone: "Su iPhone le chiamate arrivano solo quando questa pagina è aperta.",
        rings_when_open: "Le chiamate arrivano solo quando questa pagina è aperta.",
        always_works: "I messaggi e le foto funzionano sempre.",
        go_home: "Vai alla Home",
    },
};

fn titles(titles: &[ShownTitle]) -> String {
    let titles: Vec<String> = titles
        .iter()
        .map(|title| {
            // The articles lose their vowel before `otto` and `undici`.
            let from = match (title.lasts, title.first_day.day()) {
                (true, 8 | 11) => "dall’",
                (true, _) => "dal ",
                (false, 8 | 11) => "l’",
                (false, _) => "il ",
            };
            let day = italian::day_and_month(title.first_day);
            format!("«{}» {from}{day}", title.text)
        })
        .collect();
    format!("Titolo: {}.", titles.join(", poi "))
}
