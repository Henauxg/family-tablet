use family_tablet_model::{AppVersion, FamilyPhone, PhoneId, Tablet, TabletId};
use family_tablet_screen::french;
use jiff::{SignedDuration, Timestamp};

use crate::app::APP_NAME;
use crate::phone_app_settings::FIRST_WITH_UPDATE_SEARCH;
use crate::tablet_title::tablet_title;

const TABLET_APP_NAME: &str = "Family Screen";
/// A phone installs an update within a day of its next connection.
const STUCK_AFTER: SignedDuration = SignedDuration::from_hours(5 * 24);

/// A phone or a tablet of the family, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyDevice {
    pub id: DeviceId,
    pub title: String,
    pub state: AppState,
    pub detail: String,
    pub advice: Option<&'static str>,
    /// The server lets the family remove it.
    pub is_gone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceId {
    Phone(PhoneId),
    Tablet(TabletId),
}

impl DeviceId {
    pub fn key(&self) -> String {
        match self {
            Self::Phone(id) => format!("phone-{}", id.0),
            Self::Tablet(id) => format!("tablet-{}", id.get()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    UpToDate,
    /// A phone's app updates itself.
    UpdateToCome,
    /// It had the time to, and did not.
    Stuck,
    /// A tablet's app does not update itself.
    Old,
    Unknown,
    Unseen {
        days: i64,
    },
}

impl AppState {
    pub fn words(self) -> String {
        let words = match self {
            Self::UpToDate => "À jour",
            Self::UpdateToCome => "Mise à jour à venir",
            Self::Stuck => "Mise à jour bloquée",
            Self::Old => "Ancienne version",
            Self::Unknown => "Version inconnue",
            Self::Unseen { days } => return format!("Pas vu depuis {days}\u{a0}jours"),
        };
        words.to_owned()
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::UpToDate => "sentence",
            Self::Stuck => "problem",
            Self::UpdateToCome | Self::Old | Self::Unknown | Self::Unseen { .. } => "state",
        }
    }
}

/// What the server gives: its pages and the apps of a release share their version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Release {
    version: Option<AppVersion>,
    installed_at: Option<Timestamp>,
}

impl Release {
    pub fn of_this_page(installed_at: Option<Timestamp>) -> Self {
        Self {
            version: AppVersion::try_new(env!("CARGO_PKG_VERSION")).ok(),
            installed_at,
        }
    }

    fn is_older_than(self, age: SignedDuration, now: Timestamp) -> bool {
        self.installed_at
            .is_some_and(|installed_at| now.duration_since(installed_at) > age)
    }
}

impl FamilyDevice {
    /// `seen` is when the phone last spoke to the server, in words.
    pub fn phone(phone: FamilyPhone, seen: Option<&str>, release: Release, now: Timestamp) -> Self {
        let silence = phone
            .last_contact
            .map(|contact| now.duration_since(contact));
        let is_gone = silence.is_none_or(|silence| silence > FamilyPhone::GONE_AFTER);
        let state = match (silence, phone.app_version) {
            (Some(silence), _) if is_gone => AppState::Unseen {
                days: silence.as_hours() / 24,
            },
            (_, None) => AppState::Unknown,
            (_, version) if version >= release.version => AppState::UpToDate,
            _ if release.is_older_than(STUCK_AFTER, now) => AppState::Stuck,
            _ => AppState::UpdateToCome,
        };
        let advice = match state {
            _ if is_gone => Some("Il est éteint, sans internet, ou l’application n’y est plus."),
            AppState::UpdateToCome => {
                Some("Rien à faire\u{a0}: le téléphone l’installe tout seul, en un jour.")
            }
            AppState::Stuck if phone.app_version >= Some(FIRST_WITH_UPDATE_SEARCH) => Some(
                "ouvrez Family Desk, puis Réglages, et touchez «\u{a0}Rechercher une mise à jour\u{a0}».",
            ),
            AppState::Stuck => Some(
                "ouvrez ce site dans le navigateur, puis Réglages, touchez «\u{a0}Télécharger\u{a0}», et ouvrez le fichier.",
            ),
            AppState::UpToDate | AppState::Old | AppState::Unknown | AppState::Unseen { .. } => {
                None
            }
        };
        let app = app(APP_NAME, phone.app_version);
        Self {
            title: format!("Téléphone {}", french::of(&phone.owner)),
            id: DeviceId::Phone(phone.id),
            state,
            detail: match seen {
                Some(seen) => format!("{app} Vu {seen}."),
                None => app,
            },
            advice,
            is_gone,
        }
    }

    pub fn tablet(tablet: &Tablet, release: Release) -> Self {
        let state = match tablet.app_version {
            None => AppState::Unknown,
            version if version >= release.version => AppState::UpToDate,
            Some(_) => AppState::Old,
        };
        Self {
            id: DeviceId::Tablet(tablet.id),
            title: tablet_title(tablet.id, tablet.name.as_ref()),
            state,
            detail: match tablet.app_version {
                Some(_) => format!("Tablette. {}", app(TABLET_APP_NAME, tablet.app_version)),
                None => "Tablette, dans un navigateur ou avec une ancienne application.".to_owned(),
            },
            advice: (state == AppState::Old).then_some("Elle se met à jour avec un ordinateur."),
            is_gone: false,
        }
    }
}

fn app(name: &str, version: Option<AppVersion>) -> String {
    match version {
        Some(version) => format!("{name}, version {version}."),
        None => format!("{name}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use family_tablet_model::TabletName;

    const LATEST: AppVersion = AppVersion::new(0, 2, 10);
    const OLD: AppVersion = AppVersion::new(0, 2, 9);
    const NOW: Timestamp = Timestamp::constant(1_800_000_000, 0);

    fn hours_ago(hours: i64) -> Timestamp {
        NOW - SignedDuration::from_hours(hours)
    }

    fn release(age_in_hours: i64) -> Release {
        Release {
            version: Some(LATEST),
            installed_at: Some(hours_ago(age_in_hours)),
        }
    }

    fn phone(app_version: Option<AppVersion>, silent_hours: Option<i64>) -> FamilyPhone {
        FamilyPhone {
            id: PhoneId("AB".to_owned()),
            owner: "Paul".to_owned(),
            app_version,
            last_contact: silent_hours.map(hours_ago),
        }
    }

    fn device(version: AppVersion, silent_hours: i64, release_hours: i64) -> FamilyDevice {
        let phone = phone(Some(version), Some(silent_hours));
        FamilyDevice::phone(phone, Some("hier à 18\u{a0}h"), release(release_hours), NOW)
    }

    fn tablet(name: Option<&str>, app_version: Option<AppVersion>) -> FamilyDevice {
        let tablet = Tablet {
            id: TabletId::new(3),
            name: name.map(|name| TabletName::try_new(name).unwrap()),
            paired_at: Timestamp::UNIX_EPOCH,
            app_version,
        };
        FamilyDevice::tablet(&tablet, release(0))
    }

    #[test]
    fn the_page_knows_its_version() {
        assert!(Release::of_this_page(None).version.is_some());
    }

    #[test]
    fn a_phone_with_the_last_version_is_up_to_date() {
        let current = device(LATEST, 1, 1000);
        assert_eq!(current.title, "Téléphone de Paul");
        assert_eq!(current.state, AppState::UpToDate);
        assert_eq!(
            current.detail,
            "Family Desk, version 0.2.10. Vu hier à 18\u{a0}h."
        );
        assert_eq!(current.advice, None);
        // This page was opened before the server's last update.
        let newer = device(AppVersion::new(0, 3, 0), 1, 1000);
        assert_eq!(newer.state, AppState::UpToDate);
    }

    #[test]
    fn a_phone_has_five_days_to_update_itself() {
        let device_after = |hours| device(OLD, 1, hours);
        assert_eq!(device_after(1).state, AppState::UpdateToCome);
        assert_eq!(device_after(120).state, AppState::UpdateToCome);
        assert_eq!(device_after(121).state, AppState::Stuck);
        let unknown_date = Release {
            installed_at: None,
            ..release(0)
        };
        let phone = phone(Some(OLD), Some(1));
        let phone = FamilyDevice::phone(phone, None, unknown_date, NOW);
        assert_eq!(phone.state, AppState::UpdateToCome);
    }

    #[test]
    fn a_stuck_phone_is_told_of_a_button_that_it_has() {
        let advice = |version| device(version, 1, 1000).advice.unwrap();
        assert!(advice(OLD).contains("Rechercher une mise à jour"));
        assert!(advice(AppVersion::new(0, 2, 3)).contains("Télécharger"));
    }

    #[test]
    fn a_silent_phone_can_be_removed_whatever_its_version() {
        for version in [LATEST, OLD] {
            assert!(!device(version, 48, 1000).is_gone);
            let gone = device(version, 5 * 24 + 3, 1000);
            assert!(gone.is_gone);
            assert_eq!(gone.state.words(), "Pas vu depuis 5\u{a0}jours");
            assert!(gone.advice.is_some());
        }
        assert_eq!(device(LATEST, 49, 0).state, AppState::Unseen { days: 2 });
    }

    #[test]
    fn a_phone_that_was_never_seen_can_be_removed() {
        let device = FamilyDevice::phone(phone(None, None), None, release(0), NOW);
        assert_eq!(device.state, AppState::Unknown);
        assert_eq!(device.detail, "Family Desk.");
        assert!(device.is_gone);
        assert!(device.advice.is_some());
    }

    #[test]
    fn a_tablet_keeps_its_name() {
        assert_eq!(tablet(Some("Salon"), Some(LATEST)).title, "Salon");
        assert_eq!(tablet(None, Some(LATEST)).title, "Tablette 3");
    }

    #[test]
    fn an_old_tablet_needs_a_computer() {
        let old = tablet(None, Some(OLD));
        assert_eq!(old.state, AppState::Old);
        assert_eq!(old.detail, "Tablette. Family Screen, version 0.2.9.");
        assert!(old.advice.is_some());

        let browser = tablet(None, None);
        assert_eq!(browser.state, AppState::Unknown);
        assert_eq!(browser.advice, None);
    }
}
