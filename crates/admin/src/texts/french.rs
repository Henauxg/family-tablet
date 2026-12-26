use dioxus::prelude::*;
use family_tablet_model::{NewPassword, PasswordRule};
use family_tablet_screen::texts::{capitalized, french};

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
        loading: "Chargement…",
        connecting: "Connexion…",
        save: "Enregistrer",
        saved: "Enregistré.",
        cancel: "Annuler",
        keep: "Garder",
        edit: "Modifier",
        delete: "Supprimer",
        download: "Télécharger",
        sign_in: "Se connecter",
        sign_out: "Se déconnecter",
        tablet: |number| format!("Tablette {number}"),
        step: |current, count| format!("Étape {current} sur {count}"),
    },
    errors: ErrorTexts {
        signed_out: "Votre session est terminée.",
        app_too_old: "Mettez à jour l’application.",
        too_many_attempts: "Trop d’essais. Réessayez dans 15 minutes.",
        refused: "Le serveur a refusé la demande. Rechargez la page et réessayez.",
        unreachable: "Le serveur ne répond pas. Rien n’a été enregistré.",
    },
    pages: PageTexts {
        menu: "Pages",
        home: "Accueil",
        events: "Messages",
        photos: "Photos",
        contacts: "Contacts",
        settings: "Réglages",
    },
    home: HomeTexts {
        write_message: "Écrire un message",
        server_lost: "Le serveur ne répond pas. Nouvel essai en cours…",
        no_tablet: "Aucune tablette n’est connectée",
        no_tablet_hint: "Une fois une tablette connectée, vous verrez ici son écran, tel qu’il est.",
        never_seen: "Pas encore en ligne",
        offline_since: |moment, today| format!("Hors ligne {}", french::since(moment, today)),
        last_known_screen: "Dernier écran connu",
        live: "En direct",
    },
    events: EventTexts {
        new: "Nouveau message",
        edit: "Modifier le message",
        delete: "Supprimer le message",
        text: "Message",
        placeholder: "Écrivez votre message ici…",
        characters: |count, most| match count {
            0 | 1 => format!("{count} caractère sur {most}"),
            _ => format!("{count} caractères sur {most}"),
        },
        day: "Jour",
        appears: "Apparaît",
        disappears: "Disparaît",
        stay: |stay| match stay {
            Stay::EndOfDay => "À la fin de la journée",
            Stay::OneHour => "Après 1 heure",
            Stay::ThreeHours => "Après 3 heures",
            Stay::OneDay => "Après 1 jour",
            Stay::ThreeDays => "Après 3 jours",
            Stay::OneWeek => "Après 1 semaine",
        },
        exact_date: "Une date précise…",
        exact_date_label: "Le",

        which_day: "Quel jour\u{a0}?",
        titles,
        shows_now: |end, today| {
            let end = french::until(end, today);
            format!("S’affichera tout de suite, {end}.")
        },
        shows_later: |start, end, today| {
            let end = french::until(end, start.date());
            let start = french::from(start, today);
            format!("S’affichera {start}, {end}.")
        },

        no_text: "Écrivez le message.",
        text_too_long: |most| format!("Le message dépasse {most} caractères."),
        no_day: "Indiquez le jour.",
        no_appearance: "Indiquez quand le message apparaît.",
        no_disappearance: "Indiquez quand le message disparaît.",
        disappears_first: "Le message doit disparaître après être apparu.",
        is_over: "Cette période est passée\u{a0}: le message ne s’affichera pas.",
        is_at_night: "La tablette est en mode nuit à ce moment\u{a0}: le message ne s’affichera pas.",

        phase: |phase| match phase {
            Phase::Now => "À l’écran maintenant",
            Phase::Later => "À venir",
            Phase::Over => "Passés",
        },
        none: "Aucun message prévu.",
        on_screen_until: |end, today| format!("À l’écran {}.", french::until(end, today)),
        on_screen_between: |start, end, today| {
            format!("À l’écran {}.", french::period(start, end, today))
        },
        written_by: |author| format!("Écrit par {author}."),
        day_and_month: french::day_and_month,
        short_weekday: french::short_weekday,
        unbroken: french::unbroken,
    },
    photos: PhotoTexts {
        count: |count| match count {
            0 | 1 => format!("{count} photo"),
            _ => format!("{count} photos"),
        },
        refused: |file| {
            format!(
                "«\u{a0}{file}\u{a0}» n’est pas une photo JPEG, PNG ou WebP lisible, ou dépasse 25 Mo."
            )
        },
        sending: |current, count| format!("Envoi de la photo {current} sur {count}…"),
        none: "Aucune photo pour l’instant",
        none_hint: "La tablette n’affiche que l’horloge. Glissez des photos ici, ou choisissez-les.",
        choose: "Choisir des photos",
        add: "Ajouter des photos",
        drop: "ou glissez-les ici",
        privacy: "Le lieu et la date enregistrés dans les photos sont effacés à l’envoi.",
        on_screen: "À l’écran",
        edit_caption: "Modifier la légende",
        add_caption: "+ Ajouter une légende",
        caption: "Légende",
        delete: "Supprimer la photo",
        confirm_delete: "Supprimer cette photo\u{a0}?",
        interval: "Chaque photo reste",
        interval_choice: |choice| match choice {
            IntervalChoice::ThirtySeconds => "30 secondes",
            IntervalChoice::OneMinute => "1 minute",
            IntervalChoice::FiveMinutes => "5 minutes",
            IntervalChoice::FifteenMinutes => "15 minutes",
            IntervalChoice::OneHour => "1 heure",
            IntervalChoice::SixHours => "6 heures",
            IntervalChoice::OneDay => "1 jour",
        },
    },
    contacts: ContactTexts {
        count: |count, most| {
            let contacts = match count {
                0 | 1 => "contact",
                _ => "contacts",
            };
            format!(
                "{count} {contacts} sur {most} au maximum, pour garder de grands boutons sur la tablette"
            )
        },
        new: "Nouveau contact",
        needs_account: "Chaque personne à appeler a besoin d’un compte, qui se crée sur le serveur.",
        add: "Ajouter un contact",
        account: "Compte à appeler",
        choose_account: "Choisissez…",
        name: "Nom sur le bouton",
        no_account: "Choisissez le compte à appeler.",
        wrong_name: |most| format!("Le nom doit avoir entre 1 et {most} caractères."),
        rings_on: |account| format!("Sonne sur le compte {}", french::of(account)),
        add_photo: "Ajouter une photo",
        change_photo: "Changer la photo",
        adjust_photo: "Cadrer la photo",
        adjust_help: "Déplacez la photo dans le cercle, et agrandissez-la si besoin.",
        photo_size: "Taille de la photo",
        unreadable_photo: "Cette photo ne peut pas être lue.",
        refused_photo: "Ce fichier n’est pas une photo lisible, ou dépasse 25 Mo.",
        delete: "Supprimer ce contact",
        confirm_delete: |name| format!("Supprimer {name} de la tablette\u{a0}?"),
    },
    settings: SettingsTexts {
        tablet_language: "Langue de la tablette",
        tablet_language_hint: "«\u{a0}Automatique\u{a0}» suit la langue choisie dans Android sur la tablette. Ce site suit la langue de votre navigateur.",
        automatic: "Automatique",
        night_calls: "Permettre d’appeler la nuit",
        night_calls_hint: "Sinon, l’écran de nuit montre l’heure, sans bouton d’appel.",
        no_hang_up: "Empêcher la tablette de raccrocher",
        no_hang_up_hint: "Une fois l’appel décroché, seule la personne appelée peut y mettre fin. Avant la réponse, la tablette peut toujours annuler.",
        your_account: "Votre compte",
    },
    tablets: TabletTexts {
        connect: "Connecter une tablette",
        connect_hint: |path| {
            rsx! {
                "Sur la tablette, ouvrez l’adresse de ce site suivie de "
                code { "{path}" }
                ", puis tapez le code."
            }
        },
        code_hint: "Il ne sert qu’une fois, et expire au bout de 10 minutes.",
        get_code: "Obtenir un code",
        name: "Nom de la tablette",
        name_example: "Salon",
        connected_since: |moment, today| {
            format!("Tablette connectée {}", french::since(moment, today))
        },
        rename: "Renommer",
        disconnect: "Déconnecter",
    },
    unlock: UnlockTexts {
        title: "Déverrouiller la tablette",
        hint: "Pour changer le Wi-Fi ou un autre réglage, sur la tablette elle-même.",
        corner: "1. Touchez le coin en haut à gauche",
        corner_text: "Sept fois, en moins de cinq secondes.",
        app_title: "Réservé à la famille",
        app_word: "famille",
        word: "2. Écrivez «\u{a0}famille\u{a0}»",
        word_text: "Ce n’est pas un secret\u{a0}: le mot évite seulement d’ouvrir cet écran par erreur.",
        app_settings: "Ouvrir les paramètres d’Android",
        settings: "3. Ouvrez les paramètres d’Android",
        settings_text: "Le Wi-Fi est dans «\u{a0}Connexions\u{a0}» ou «\u{a0}Réseau et Internet\u{a0}».",
        home: "4. Revenez à l’écran d’accueil",
        home_text: "La tablette se verrouille à nouveau toute seule.",
        no_answer: "La tablette ne répond pas\u{a0}?",
        no_answer_text: "Maintenez le bouton d’alimentation enfoncé environ dix secondes\u{a0}: elle redémarre, et sa page revient toute seule.",
    },
    phone_app: PhoneAppTexts {
        download: "Application pour téléphone Android",
        download_rings: "Le téléphone sonne quand la tablette vous appelle, même s’il est verrouillé.",
        download_hint: "Installez le fichier dans les 30 minutes, puis touchez «\u{a0}Ouvrir\u{a0}»\u{a0}: l’application vous connecte. Ce fichier est pour vous seulement\u{a0}: ne le partagez pas.",
        open: "Ouvrir l’application",
        ringing: "Sonnerie de ce téléphone",
        ringing_hint: "Pour revoir les autorisations et faire un appel d’essai.",
        check_ringing: "Vérifier la sonnerie",
        app: "Application de ce téléphone",
        version: |version| {
            format!(
                "Version {version}. L’application se met à jour toute seule, une fois par jour."
            )
        },
        search_update: "Rechercher une mise à jour",
        too_old: "Mettez à jour l’application",
        too_old_text: "Cette version de l’application est trop ancienne.",
        too_old_update: |address| {
            rsx! {
                "Ouvrez "
                b { "{address}" }
                " dans le navigateur de ce téléphone. Dans les réglages, touchez «\u{a0}Télécharger\u{a0}», puis ouvrez le fichier."
            }
        },
    },
    devices: DeviceTexts {
        title: "Avancé",
        hint: "Les appareils de la famille, et si leur application est à jour.",
        none: "Aucun appareil pour l’instant.",
        state: |state| match state {
            AppState::UpToDate => "À jour".to_owned(),
            AppState::UpdateToCome => "Mise à jour à venir".to_owned(),
            AppState::Stuck => "Mise à jour bloquée".to_owned(),
            AppState::Old => "Ancienne version".to_owned(),
            AppState::Unknown => "Version inconnue".to_owned(),
            AppState::Unseen { days } => format!("Hors ligne depuis {days}\u{a0}jours"),
        },
        phone_of: |owner| format!("Téléphone {}", french::of(owner)),
        version: |app, version| format!("{app}, version {version}."),
        seen: |moment, today| {
            format!(
                "Dernière connexion\u{a0}: {}.",
                french::past_moment(moment, today)
            )
        },
        tablet: "Tablette.",
        tablet_without_app: "Tablette, dans un navigateur ou avec une ancienne application.",
        to_do: "À faire sur ce téléphone\u{a0}:",
        update_by_search: "ouvrez Family Desk, puis Réglages, et touchez «\u{a0}Rechercher une mise à jour\u{a0}».",
        update_by_download: "ouvrez ce site dans le navigateur, puis Réglages, touchez «\u{a0}Télécharger\u{a0}», et ouvrez le fichier.",
        update_to_come: "Rien à faire\u{a0}: le téléphone l’installera tout seul sous 24 heures.",
        gone: "Il est éteint, sans internet, ou l’application n’y est plus.",
        old_tablet: "Elle doit être mise à jour avec un ordinateur.",
        remove_from_list: "Retirer de la liste",
        confirm_removal: "Retirer ce téléphone\u{a0}?",
        confirm_removal_text: "Il ne sonnera plus, et devra se connecter à nouveau.",
        remove: "Retirer",
    },
    calls: CallTexts {
        page_title: |tablet| format!("☎ {tablet} appelle"),
        incoming: "Appel entrant",
        calls_you: "vous appelle",
        answer: "Répondre",
        decline: "Refuser",
        call: "Appel",
        camera: "Caméra de la tablette",
        in_progress: "Appel en cours",
        camera_refused: "Le navigateur de la tablette n’autorise pas sa caméra.",
        turn_camera_on: "Voir la personne",
        turn_camera_off: "Couper la caméra",
        hang_up: "Raccrocher",
        close: "Fermer",
        over: "Appel terminé",
        already_over: "L’appel est déjà terminé.",
        failed: "La connexion avec la tablette n’a pas pu s’établir.",
        no_microphone_in_app: "L’application n’a pas accès au micro. Autorisez-le dans les paramètres du téléphone.",
        no_microphone_in_browser: "Le navigateur n’a pas accès au micro. Autorisez-le, puis rappelez.",
    },
    history: HistoryTexts {
        title: "Appels",
        called: |tablet, contact| {
            rsx! {
                b { "{tablet}" }
                " a appelé "
                b { "{contact}" }
            }
        },
        time: |moment, today| capitalized(&french::past_moment(moment, today)),
        talk_time: |hours, minutes| match (hours, minutes) {
            (0, 0) => "Moins d’une minute".to_owned(),
            (0, _) => format!("{minutes}\u{a0}min"),
            _ => format!("{hours}\u{a0}h\u{a0}{minutes:02}"),
        },
        cancelled: "Annulé sur la tablette",
        declined: |contact| format!("Refusé par {contact}"),
        unanswered: |contact| format!("{contact} n’a pas répondu"),
        failed: "La connexion a échoué",
        hung_up_on_tablet: "raccroché sur la tablette",
        hung_up_by: |contact| format!("raccroché par {contact}"),
        show_more: "Voir plus",
        show_less: "Voir moins",
    },
    sign_in: SignInTexts {
        first_name: "Prénom",
        password: "Mot de passe",
        wrong: "Le prénom ou le mot de passe est incorrect.",
    },
    invitation: InvitationTexts {
        dead_link: "Ce lien ne marche plus",
        dead_link_text: "Chaque lien ne sert qu’une fois, et expire au bout de 6 heures.",
        ask_again: "Demandez-en un nouveau à la personne qui vous l’a envoyé.",
        already_chosen: "Vous avez déjà choisi votre mot de passe\u{a0}?",

        hello: |name| format!("Bonjour {name}"),
        purpose: "Vous pourrez envoyer des messages et des photos sur la tablette, et répondre à ses appels.",
        your_password: "Votre mot de passe",
        propose_another: "En proposer un autre",
        keep_it_safe: "Gardez-le dans un gestionnaire de mots de passe.",
        accept_saving: "Si votre téléphone propose de l’enregistrer, acceptez.",
        use_it: "Utiliser ce mot de passe",
        choose_own: "Choisir le mien",

        choose_yours: "Choisissez votre mot de passe.",
        password: "Mot de passe",
        phrase_hint: "Une petite phrase est facile à retenir.",
        keep_phrase_safe: "Gardez-la dans un gestionnaire de mots de passe.",
        rule: |rule| match rule {
            PasswordRule::Length => format!("{} caractères au moins", NewPassword::MIN_CHARACTERS),
            PasswordRule::Uppercase => "une majuscule".to_owned(),
            PasswordRule::Lowercase => "une minuscule".to_owned(),
            PasswordRule::Digit => "un chiffre".to_owned(),
            PasswordRule::Sign => "un symbole ou un espace".to_owned(),
        },
        so_far: |count| format!("({count} pour l’instant)"),
        rule_met: "\u{a0}: c’est bon",
        proceed: "Continuer",
        propose_one: "M’en proposer un",
    },
    welcome: WelcomeTexts {
        no_place_left: "Il n’y a plus de place pour vous parmi les contacts de la tablette. Dites-le à la personne qui vous a envoyé le lien.",

        install_app: "Installez l’application",
        app_rings: "Votre téléphone sonnera quand la tablette vous appellera, même verrouillé.",
        for_you_only: "Ce fichier est pour vous seulement\u{a0}: ne le partagez pas.",
        open_file: "Ouvrez le fichier. Android vous met en garde\u{a0}: c’est normal, l’application ne vient pas du Play Store.",
        android: AndroidTexts {
            unknown_apps: "Installation d’applis inconnues",
            allow_source: "Autoriser depuis cette source",
            allowed: "activé",
            install_question: "Voulez-vous installer cette appli\u{a0}?",
            install: "Installer",
            open: "Ouvrir",
            installed: "Application installée.",
        },
        touch_open: "Touchez «\u{a0}Ouvrir\u{a0}» à la fin de l’installation\u{a0}: l’application vous connecte.",
        already_installed: "L’application est déjà installée, ou ne vous connecte pas\u{a0}?",
        without_app: "Continuer sans l’application",

        ready: |name| format!("C’est prêt, {name}"),
        keep_page: "Gardez cette page à portée de main.",
        add_to_home_screen: || {
            rsx! {
                "Touchez "
                b { "Partager" }
                ", puis "
                b { "Sur l’écran d’accueil" }
                "."
            }
        },
        add_to_favorites: "Ajoutez-la aux favoris de votre navigateur.",
        rings_when_open_on_iphone: "Sur iPhone, les appels sonnent seulement quand cette page est ouverte.",
        rings_when_open: "Les appels sonnent seulement quand cette page est ouverte.",
        always_works: "Les messages et les photos marchent tout le temps.",
        go_home: "Aller à l’accueil",
    },
};

fn titles(titles: &[ShownTitle]) -> String {
    let titles: Vec<String> = titles
        .iter()
        .map(|title| {
            let from = if title.lasts { "dès le" } else { "le" };
            let day = french::day_and_month(title.first_day);
            format!("« {} » {from} {day}", title.text)
        })
        .collect();
    french::unbroken(&format!("Titre : {}.", titles.join(", puis ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil;

    #[test]
    fn zero_and_one_are_singular() {
        let characters = |count| (TEXTS.events.characters)(count, 95);
        assert_eq!(characters(0), "0 caractère sur 95");
        assert_eq!(characters(1), "1 caractère sur 95");
        assert_eq!(characters(2), "2 caractères sur 95");
        assert_eq!(
            [0, 1, 2].map(TEXTS.photos.count),
            ["0 photo", "1 photo", "2 photos"]
        );
        let contacts = |count| (TEXTS.contacts.count)(count, 6);
        let end = "sur 6 au maximum, pour garder de grands boutons sur la tablette";
        assert_eq!(contacts(0), format!("0 contact {end}"));
        assert_eq!(contacts(1), format!("1 contact {end}"));
        assert_eq!(contacts(2), format!("2 contacts {end}"));
    }

    #[test]
    fn a_sentence_with_a_date_reads_well() {
        let today = civil::date(2026, 12, 22);
        let before = civil::date(2026, 12, 20);
        let sentences = [
            (TEXTS.home.offline_since)(before.at(7, 0, 0, 0), today),
            (TEXTS.tablets.connected_since)(today.at(7, 0, 0, 0), today),
            (TEXTS.devices.seen)(before.at(7, 0, 0, 0), today),
            (TEXTS.events.on_screen_between)(before.at(7, 0, 0, 0), before.at(22, 0, 0, 0), today),
        ];
        assert_eq!(
            sentences.map(|sentence| sentence.replace('\u{a0}', " ")),
            [
                "Hors ligne depuis le dimanche 20 décembre à 7 h",
                "Tablette connectée depuis 7 h",
                "Dernière connexion : dimanche 20 décembre à 7 h.",
                "À l’écran du dimanche 20 décembre à 7 h jusqu’à 22 h.",
            ]
        );
    }
}
