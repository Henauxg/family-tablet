use family_tablet_model::{AppVersion, FamilyPhone, Tablet};
use family_tablet_screen::french;

use crate::app::APP_NAME;
use crate::tablet_title::tablet_title;

const TABLET_APP_NAME: &str = "Family Screen";

/// A phone or a tablet of the family, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyDevice {
    pub title: String,
    pub state: AppState,
    pub detail: String,
    pub advice: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    UpToDate,
    /// A phone's app updates itself.
    UpdateToCome,
    /// A tablet's app does not.
    Old,
    Unknown,
}

impl AppState {
    pub fn words(self) -> &'static str {
        match self {
            Self::UpToDate => "À jour",
            Self::UpdateToCome => "Mise à jour à venir",
            Self::Old => "Ancienne version",
            Self::Unknown => "Version inconnue",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::UpToDate => "sentence",
            Self::UpdateToCome | Self::Old | Self::Unknown => "state",
        }
    }
}

/// The version of this page, which its server and the apps of the same release share.
pub fn latest_version() -> Option<AppVersion> {
    AppVersion::try_new(env!("CARGO_PKG_VERSION")).ok()
}

impl FamilyDevice {
    /// `seen` is when the phone last spoke to the server, in words.
    pub fn phone(phone: &FamilyPhone, seen: Option<&str>, latest: Option<AppVersion>) -> Self {
        let state = state(phone.app_version, latest, AppState::UpdateToCome);
        let app = app(APP_NAME, phone.app_version);
        Self {
            title: format!("Téléphone {}", french::of(&phone.owner)),
            state,
            detail: match seen {
                Some(seen) => format!("{app} Vu {seen}."),
                None => app,
            },
            advice: (state == AppState::UpdateToCome)
                .then_some("Rien à faire\u{a0}: le téléphone l’installe tout seul, en un jour."),
        }
    }

    pub fn tablet(tablet: &Tablet, latest: Option<AppVersion>) -> Self {
        let state = state(tablet.app_version, latest, AppState::Old);
        let name = tablet_title(tablet.id, tablet.name.as_ref());
        let is_named_tablet = name.to_lowercase().starts_with("tablette");
        Self {
            title: if is_named_tablet {
                name
            } else {
                format!("Tablette {name}")
            },
            state,
            detail: match tablet.app_version {
                Some(_) => app(TABLET_APP_NAME, tablet.app_version),
                None => "Dans un navigateur, ou avec une ancienne application.".to_owned(),
            },
            advice: (state == AppState::Old).then_some("Elle se met à jour avec un ordinateur."),
        }
    }
}

fn state(version: Option<AppVersion>, latest: Option<AppVersion>, behind: AppState) -> AppState {
    match version {
        None => AppState::Unknown,
        Some(_) if version >= latest => AppState::UpToDate,
        Some(_) => behind,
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
    use family_tablet_model::{TabletId, TabletName};
    use jiff::Timestamp;

    const LATEST: Option<AppVersion> = Some(AppVersion::new(0, 2, 10));

    fn phone(app_version: Option<AppVersion>) -> FamilyPhone {
        FamilyPhone {
            owner: "Paul".to_owned(),
            app_version,
            last_contact: None,
        }
    }

    fn tablet(name: Option<&str>, app_version: Option<AppVersion>) -> Tablet {
        Tablet {
            id: TabletId::new(3),
            name: name.map(|name| TabletName::try_new(name).unwrap()),
            paired_at: Timestamp::UNIX_EPOCH,
            app_version,
        }
    }

    #[test]
    fn the_page_knows_its_version() {
        assert!(latest_version().is_some());
    }

    #[test]
    fn a_phone_says_whether_its_app_is_up_to_date() {
        let device = FamilyDevice::phone(&phone(LATEST), Some("hier à 18\u{a0}h"), LATEST);
        assert_eq!(device.title, "Téléphone de Paul");
        assert_eq!(device.state, AppState::UpToDate);
        assert_eq!(
            device.detail,
            "Family Desk, version 0.2.10. Vu hier à 18\u{a0}h."
        );
        assert_eq!(device.advice, None);

        let old = phone(Some(AppVersion::new(0, 2, 9)));
        let device = FamilyDevice::phone(&old, None, LATEST);
        assert_eq!(device.state, AppState::UpdateToCome);
        assert_eq!(device.detail, "Family Desk, version 0.2.9.");
        assert!(device.advice.is_some());

        // This page was opened before the server's last update.
        let newer = phone(Some(AppVersion::new(0, 3, 0)));
        assert_eq!(
            FamilyDevice::phone(&newer, None, LATEST).state,
            AppState::UpToDate
        );

        let device = FamilyDevice::phone(&phone(None), None, LATEST);
        assert_eq!(device.state, AppState::Unknown);
        assert_eq!(device.detail, "Family Desk.");
    }

    #[test]
    fn an_old_tablet_needs_a_computer() {
        let old = Some(AppVersion::new(0, 2, 9));
        let device = FamilyDevice::tablet(&tablet(Some("Salon"), old), LATEST);
        assert_eq!(device.state, AppState::Old);
        assert_eq!(device.detail, "Family Screen, version 0.2.9.");
        assert!(device.advice.is_some());

        let device = FamilyDevice::tablet(&tablet(None, None), LATEST);
        assert_eq!(device.state, AppState::Unknown);
        assert_eq!(device.advice, None);
    }

    #[test]
    fn a_tablet_is_called_a_tablet_once() {
        let title = |name| FamilyDevice::tablet(&tablet(name, LATEST), LATEST).title;
        assert_eq!(title(Some("Salon")), "Tablette Salon");
        assert_eq!(title(Some("Tablette du salon")), "Tablette du salon");
        assert_eq!(title(None), "Tablette 3");
    }
}
