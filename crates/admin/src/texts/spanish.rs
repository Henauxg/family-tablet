use dioxus::prelude::*;
use family_tablet_model::{NewPassword, PasswordRule};
use family_tablet_screen::texts::{capitalized, spanish};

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
        loading: "Cargando…",
        connecting: "Conectando…",
        save: "Guardar",
        saved: "Guardado.",
        cancel: "Cancelar",
        keep: "Conservar",
        edit: "Editar",
        delete: "Eliminar",
        download: "Descargar",
        sign_in: "Iniciar sesión",
        sign_out: "Cerrar sesión",
        tablet: |number| format!("Tablet {number}"),
        step: |current, count| format!("Paso {current} de {count}"),
    },
    errors: ErrorTexts {
        signed_out: "Se ha cerrado tu sesión.",
        app_too_old: "Actualiza la aplicación.",
        too_many_attempts: "Demasiados intentos. Vuelve a intentarlo en 15 minutos.",
        refused: "El servidor ha rechazado la operación. Recarga la página y vuelve a intentarlo.",
        unreachable: "El servidor no responde. No se ha guardado nada.",
    },
    pages: PageTexts {
        menu: "Páginas",
        home: "Inicio",
        events: "Mensajes",
        photos: "Fotos",
        contacts: "Contactos",
        settings: "Ajustes",
    },
    home: HomeTexts {
        write_message: "Escribir un mensaje",
        server_lost: "El servidor no responde. Reintentando…",
        no_tablet: "No hay ninguna tablet conectada",
        no_tablet_hint: "Cuando conectes una, aquí verás su pantalla en directo.",
        never_seen: "Aún no se ha conectado",
        offline_since: |moment, today| {
            format!("Sin conexión desde {}", spanish::moment(moment, today))
        },
        last_known_screen: "Última pantalla conocida",
        live: "En directo",
    },
    events: EventTexts {
        new: "Nuevo mensaje",
        edit: "Editar el mensaje",
        delete: "Eliminar el mensaje",
        text: "Mensaje",
        placeholder: "Escribe aquí tu mensaje…",
        characters: |count, most| format!("{count} de {most} caracteres"),
        day: "Día",
        appears: "Aparece",
        disappears: "Desaparece",
        stay: |stay| match stay {
            Stay::EndOfDay => "Al final del día",
            Stay::OneHour => "Después de 1 hora",
            Stay::ThreeHours => "Después de 3 horas",
            Stay::OneDay => "Después de 1 día",
            Stay::ThreeDays => "Después de 3 días",
            Stay::OneWeek => "Después de 1 semana",
        },
        exact_date: "En una fecha concreta…",
        exact_date_label: "Fecha",

        which_day: "¿Qué día?",
        titles,
        shows_now: |end, today| {
            let end = spanish::moment(end, today);
            format!("Se mostrará enseguida, hasta {end}.")
        },
        shows_later: |start, end, today| {
            let end = spanish::moment(end, start.date());
            let start = spanish::moment(start, today);
            format!("Se mostrará desde {start} hasta {end}.")
        },

        no_text: "Escribe el mensaje.",
        text_too_long: |most| format!("El mensaje supera los {most} caracteres."),
        no_day: "Indica el día.",
        no_appearance: "Indica cuándo aparece el mensaje.",
        no_disappearance: "Indica cuándo desaparece el mensaje.",
        disappears_first: "El mensaje tiene que desaparecer después de aparecer.",
        is_over: "Ese momento ya ha pasado: el mensaje no se mostrará.",
        is_at_night: "A esa hora la tablet está en modo noche: el mensaje no se mostrará.",

        phase: |phase| match phase {
            Phase::Now => "Ahora en pantalla",
            Phase::Later => "Próximos mensajes",
            Phase::Over => "Mensajes anteriores",
        },
        none: "No hay mensajes previstos.",
        on_screen_until: |end, today| format!("En pantalla hasta {}.", spanish::moment(end, today)),
        on_screen_between: |start, end, today| {
            let end = spanish::moment(end, start.date());
            let start = spanish::moment(start, today);
            format!("En pantalla desde {start} hasta {end}.")
        },
        written_by: |author| format!("Escrito por {author}."),
        day_and_month: spanish::day_and_month,
        short_weekday: spanish::short_weekday,
        unbroken: str::to_owned,
    },
    photos: PhotoTexts {
        count: |count| match count {
            1 => "1 foto".to_owned(),
            _ => format!("{count} fotos"),
        },
        refused: |file| {
            format!("«{file}» no es una foto JPEG, PNG o WebP válida, o supera los 25 MB.")
        },
        sending: |current, count| format!("Enviando la foto {current} de {count}…"),
        none: "Aún no hay fotos",
        none_hint: "La tablet solo muestra el reloj. Arrastra fotos aquí o elígelas.",
        choose: "Elegir fotos",
        add: "Añadir fotos",
        drop: "o arrástralas aquí",
        privacy: "El lugar y la fecha guardados en las fotos se borran al enviarlas.",
        on_screen: "En pantalla",
        edit_caption: "Editar el pie de foto",
        add_caption: "+ Añadir un pie de foto",
        caption: "Pie de foto",
        delete: "Eliminar la foto",
        confirm_delete: "¿Eliminar esta foto?",
        interval: "Cada foto se muestra durante",
        interval_choice: |choice| match choice {
            IntervalChoice::ThirtySeconds => "30 segundos",
            IntervalChoice::OneMinute => "1 minuto",
            IntervalChoice::FiveMinutes => "5 minutos",
            IntervalChoice::FifteenMinutes => "15 minutos",
            IntervalChoice::OneHour => "1 hora",
            IntervalChoice::SixHours => "6 horas",
            IntervalChoice::OneDay => "1 día",
        },
    },
    contacts: ContactTexts {
        count: |count, most| {
            format!("{count} de {most}, para que los botones de la tablet sean grandes")
        },
        new: "Nuevo contacto",
        needs_account: "Para poder llamar a alguien, esa persona necesita una cuenta, que se crea en el servidor.",
        add: "Añadir un contacto",
        account: "Cuenta a la que llamar",
        choose_account: "Elige…",
        name: "Nombre en el botón",
        no_account: "Elige la cuenta a la que llamar.",
        wrong_name: |most| format!("El nombre debe tener entre 1 y {most} caracteres."),
        rings_on: |account| format!("Llama a la cuenta de {account}"),
        add_photo: "Añadir una foto",
        change_photo: "Cambiar la foto",
        adjust_photo: "Encuadrar la foto",
        adjust_help: "Mueve la foto dentro del círculo y amplíala si hace falta.",
        photo_size: "Tamaño de la foto",
        unreadable_photo: "No se puede leer esta foto.",
        refused_photo: "Este archivo no es una foto válida, o supera los 25 MB.",
        delete: "Eliminar este contacto",
        confirm_delete: |name| format!("¿Quitar a {name} de la tablet?"),
    },
    settings: SettingsTexts {
        tablet_language: "Idioma de la tablet",
        tablet_language_hint: "Con «Automático», la pantalla usa el idioma de la propia tablet. Esta página usa el de tu navegador.",
        automatic: "Automático",
        night_calls: "Permitir llamadas por la noche",
        night_calls_hint: "Si no, la pantalla nocturna muestra la hora, sin botones de llamada.",
        no_hang_up: "No permitir colgar desde la tablet",
        no_hang_up_hint: "Una vez contestada, solo puede colgar la persona que recibe la llamada. Hasta entonces, siempre se puede cancelar desde la tablet.",
        your_account: "Tu cuenta",
    },
    tablets: TabletTexts {
        connect: "Conectar una tablet",
        connect_hint: |path| {
            rsx! {
                "En la tablet, abre la dirección de esta web seguida de "
                code { "{path}" }
                " y escribe el código."
            }
        },
        code_hint: "Sirve una sola vez y caduca en 10 minutos.",
        get_code: "Obtener un código",
        name: "Nombre de la tablet",
        name_example: "Salón",
        connected_since: |moment, today| {
            format!("Tablet conectada desde {}", spanish::moment(moment, today))
        },
        rename: "Cambiar el nombre",
        disconnect: "Desconectar",
    },
    unlock: UnlockTexts {
        title: "Desbloquear la tablet",
        hint: "Para cambiar el wifi u otro ajuste en la propia tablet.",
        corner: "1. Toca la esquina superior izquierda",
        corner_text: "Siete veces, en menos de cinco segundos.",
        app_title: "Solo para la familia",
        app_word: "familia",
        word: "2. Escribe «familia»",
        word_text: "No es un secreto: solo sirve para evitar errores.",
        app_settings: "Abrir los ajustes de Android",
        settings: "3. Abre los ajustes de Android",
        settings_text: "El wifi está en «Conexiones» o en «Redes e Internet».",
        home: "4. Vuelve a la pantalla de inicio",
        home_text: "La tablet se vuelve a bloquear sola.",
        no_answer: "¿La tablet no responde?",
        no_answer_text: "Mantén pulsado el botón de encendido unos diez segundos: se reinicia y vuelve sola a su pantalla.",
    },
    phone_app: PhoneAppTexts {
        download: "Aplicación para teléfonos Android",
        download_rings: "El teléfono suena cuando la tablet te llama, aunque esté bloqueado.",
        download_hint: "Instala el archivo en los próximos 30 minutos y toca «Abrir»: la aplicación se abrirá con tu sesión iniciada. Este archivo es solo para ti: no lo compartas.",
        open: "Abrir la aplicación",
        ringing: "Llamadas en este teléfono",
        ringing_hint: "Para revisar los permisos y hacer una llamada de prueba.",
        check_ringing: "Comprobar que suena",
        app: "Aplicación de este teléfono",
        version: |version| format!("Versión {version}. Se actualiza sola una vez al día."),
        search_update: "Buscar actualizaciones",
        too_old: "Actualiza la aplicación",
        too_old_text: "Esta versión de la aplicación es demasiado antigua.",
        too_old_update: |address| {
            rsx! {
                "Abre "
                b { "{address}" }
                " en el navegador de este teléfono. Luego entra en «Ajustes», toca «Descargar» y abre el archivo."
            }
        },
    },
    devices: DeviceTexts {
        title: "Avanzado",
        hint: "Los dispositivos de la familia, y si su aplicación está al día.",
        none: "Aún no hay dispositivos.",
        state: |state| match state {
            AppState::UpToDate => "Al día".to_owned(),
            AppState::UpdateToCome => "Actualización pendiente".to_owned(),
            AppState::Stuck => "Actualización bloqueada".to_owned(),
            AppState::Old => "Versión antigua".to_owned(),
            AppState::Unknown => "Versión desconocida".to_owned(),
            AppState::Unseen { days } => format!("Sin conexión desde hace {days} días"),
        },
        phone_of: |owner| format!("Teléfono de {owner}"),
        version: |app, version| format!("{app}, versión {version}."),
        seen: |moment, today| format!("Última conexión: {}.", spanish::past_moment(moment, today)),
        tablet: "Tablet.",
        tablet_without_app: "Tablet, en un navegador o con una aplicación antigua.",
        to_do: "Qué hacer en este teléfono:",
        update_by_search: "abre Family Desk, entra en «Ajustes» y toca «Buscar actualizaciones».",
        update_by_download: "abre esta web en el navegador, entra en «Ajustes», toca «Descargar» y abre el archivo.",
        update_to_come: "No hay que hacer nada: se instala automáticamente en el plazo de un día.",
        gone: "Está apagado, no tiene internet o ya no tiene la aplicación.",
        old_tablet: "Hay que actualizarla con un ordenador.",
        remove_from_list: "Quitar de la lista",
        confirm_removal: "¿Quitar este teléfono?",
        confirm_removal_text: "Dejará de sonar y tendrá que volver a iniciar sesión.",
        remove: "Quitar",
    },
    calls: CallTexts {
        page_title: |tablet| format!("☎ Te llama {tablet}"),
        incoming: "Llamada entrante",
        calls_you: "te llama",
        answer: "Contestar",
        decline: "Rechazar",
        call: "Llamada",
        camera: "Cámara de la tablet",
        in_progress: "Llamada en curso",
        camera_refused: "El navegador de la tablet no permite usar su cámara.",
        turn_camera_on: "Ver por la cámara",
        turn_camera_off: "Apagar la cámara",
        hang_up: "Colgar",
        close: "Cerrar",
        over: "Llamada terminada",
        already_over: "La llamada ya ha terminado.",
        failed: "No se ha podido conectar con la tablet.",
        no_microphone_in_app: "La aplicación no puede usar el micrófono. Permítelo en los ajustes del teléfono.",
        no_microphone_in_browser: "El navegador no puede usar el micrófono. Permítelo y vuelve a llamar.",
    },
    history: HistoryTexts {
        title: "Llamadas",
        called: |tablet, contact| {
            rsx! {
                b { "{tablet}" }
                " llamó a "
                b { "{contact}" }
            }
        },
        time: |moment, today| capitalized(&spanish::past_moment(moment, today)),
        talk_time: |hours, minutes| match (hours, minutes) {
            (0, 0) => "Menos de un minuto".to_owned(),
            (0, _) => format!("{minutes}\u{a0}min"),
            _ => format!("{hours}\u{a0}h\u{a0}{minutes}\u{a0}min"),
        },
        cancelled: "Cancelada desde la tablet",
        declined: |contact| format!("Rechazada por {contact}"),
        unanswered: |contact| format!("{contact} no contestó"),
        failed: "No se pudo conectar",
        hung_up_on_tablet: "terminada desde la tablet",
        hung_up_by: |contact| format!("terminada por {contact}"),
        show_more: "Ver más",
        show_less: "Ver menos",
    },
    sign_in: SignInTexts {
        first_name: "Nombre",
        password: "Contraseña",
        wrong: "El nombre o la contraseña no son correctos.",
    },
    invitation: InvitationTexts {
        dead_link: "Este enlace ya no funciona",
        dead_link_text: "Cada enlace sirve una sola vez y caduca en 6 horas.",
        ask_again: "Pide uno nuevo a la persona que te lo envió.",
        already_chosen: "¿Ya has elegido tu contraseña?",

        hello: |name| format!("Hola, {name}"),
        purpose: "Podrás enviar mensajes y fotos a la tablet y contestar sus llamadas.",
        your_password: "Tu contraseña",
        propose_another: "Sugerir otra",
        keep_it_safe: "Guárdala en un gestor de contraseñas.",
        accept_saving: "Si tu teléfono te ofrece guardarla, acepta.",
        use_it: "Usar esta contraseña",
        choose_own: "Prefiero elegirla yo",

        choose_yours: "Elige tu contraseña.",
        password: "Contraseña",
        phrase_hint: "Una frase corta es fácil de recordar.",
        keep_phrase_safe: "Guárdala en un gestor de contraseñas.",
        rule: |rule| match rule {
            PasswordRule::Length => format!("al menos {} caracteres", NewPassword::MIN_CHARACTERS),
            PasswordRule::Uppercase => "una mayúscula".to_owned(),
            PasswordRule::Lowercase => "una minúscula".to_owned(),
            PasswordRule::Digit => "un número".to_owned(),
            PasswordRule::Sign => "un símbolo o un espacio".to_owned(),
        },
        so_far: |count| format!("({count} por ahora)"),
        rule_met: ": correcto",
        proceed: "Continuar",
        propose_one: "Sugerirme una",
    },
    welcome: WelcomeTexts {
        no_place_left: "Ya no queda sitio para ti entre los contactos de la tablet. Díselo a la persona que te envió el enlace.",

        install_app: "Instala la aplicación",
        app_rings: "Tu teléfono sonará cuando la tablet te llame, aunque esté bloqueado.",
        for_you_only: "Este archivo es solo para ti: no lo compartas.",
        open_file: "Abre el archivo. Android te muestra un aviso: es normal, la aplicación no viene de Play Store.",
        android: AndroidTexts {
            unknown_apps: "Instalar aplicaciones desconocidas",
            allow_source: "Autorizar de esta fuente",
            allowed: "activado",
            install_question: "¿Quieres instalar esta aplicación?",
            install: "Instalar",
            open: "Abrir",
            installed: "Aplicación instalada.",
        },
        touch_open: "Toca «Abrir» al final de la instalación: la aplicación se abrirá con tu sesión iniciada.",
        already_installed: "¿Ya tienes la aplicación, o te pide iniciar sesión?",
        without_app: "Continuar sin la aplicación",

        ready: |name| format!("Todo listo, {name}"),
        keep_page: "Ten esta página siempre a mano.",
        add_to_home_screen: || {
            rsx! {
                "Toca "
                b { "Compartir" }
                " y luego "
                b { "Añadir a pantalla de inicio" }
                "."
            }
        },
        add_to_favorites: "Añádela a los favoritos de tu navegador.",
        rings_when_open_on_iphone: "En el iPhone, las llamadas solo suenan cuando esta página está abierta.",
        rings_when_open: "Las llamadas solo suenan cuando esta página está abierta.",
        always_works: "Los mensajes y las fotos funcionan siempre.",
        go_home: "Ir al inicio",
    },
};

fn titles(titles: &[ShownTitle]) -> String {
    let titles: Vec<String> = titles
        .iter()
        .map(|title| {
            let from = if title.lasts { "desde el" } else { "el" };
            let day = spanish::day_and_month(title.first_day);
            format!("«{}» {from} {day}", title.text)
        })
        .collect();
    format!("Título: {}.", titles.join(", luego "))
}
