use family_tablet_model::{TabletId, TabletName};

use crate::texts::AdminTexts;

/// The tablet's name, or its number until it has one.
pub fn tablet_title(id: TabletId, name: Option<&TabletName>) -> String {
    tablet_title_in(AdminTexts::of_reader(), id, name)
}

pub fn tablet_title_in(texts: &AdminTexts, id: TabletId, name: Option<&TabletName>) -> String {
    match name {
        Some(name) => name.as_str().to_owned(),
        None => (texts.common.tablet)(id.get()),
    }
}
