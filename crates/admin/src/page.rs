use crate::icon::Shape;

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

    pub fn title(self) -> &'static str {
        match self {
            Self::Home => "Accueil",
            Self::Events => "Messages",
            Self::Photos => "Photos",
            Self::Contacts => "Contacts",
            Self::Settings => "Réglages",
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
