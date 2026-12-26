use crate::icon::Shape;
use crate::texts::PageTexts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Events,
    Photos,
    Contacts,
    Settings,
}

impl Page {
    pub const ALL: [Self; 5] = [
        Self::Home,
        Self::Events,
        Self::Photos,
        Self::Contacts,
        Self::Settings,
    ];

    pub fn title(self, texts: &PageTexts) -> &'static str {
        match self {
            Self::Home => texts.home,
            Self::Events => texts.events,
            Self::Photos => texts.photos,
            Self::Contacts => texts.contacts,
            Self::Settings => texts.settings,
        }
    }

    pub fn icon(self) -> Shape {
        match self {
            Self::Home => Shape::House,
            Self::Events => Shape::Bubble,
            Self::Photos => Shape::Picture,
            Self::Contacts => Shape::People,
            Self::Settings => Shape::Sliders,
        }
    }
}
