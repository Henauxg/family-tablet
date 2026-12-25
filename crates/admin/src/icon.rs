use dioxus::prelude::*;

/// What an icon draws, in lines on a square of 24 by 24.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Bin,
    Bubble,
    House,
    Pencil,
    People,
    Phone,
    Picture,
    Plus,
    SignOut,
    Sliders,
    Smartphone,
    Tablet,
}

impl Shape {
    fn path(self) -> &'static str {
        match self {
            Self::Bin => "M5 7h14M10 7V4.5h4V7M7 7l1 12.5h8L17 7",
            Self::Bubble => {
                "M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-7l-5 4v-4H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z"
            }
            Self::House => "M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z",
            Self::Pencil => "M5 19l1-4L16 5l3 3L9 18z",
            Self::People => {
                "M9 5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7zM3 19c0-3.5 2.5-5.5 6-5.5s6 2 6 5.5M16 5.5a3.5 3.5 0 0 1 0 6M17.5 14c2.2.6 3.5 2.3 3.5 5"
            }
            Self::Phone => {
                "M8 4H5a1 1 0 0 0-1 1c0 8.3 6.7 15 15 15a1 1 0 0 0 1-1v-3.2l-4.2-1.6-1.8 1.8a12 12 0 0 1-5-5l1.8-1.8z"
            }
            Self::Picture => {
                "M5.5 5h13a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM9 8.4a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2zM4 17l5-4 3 2.5 4-4.5 4.5 4"
            }
            Self::Plus => "M12 5v14M5 12h14",
            Self::SignOut => "M14 5H6v14h8M10 12h10m-3.5-3.5L20 12l-3.5 3.5",
            Self::Sliders => {
                "M4 7h9M17 7h3M4 17h3M11 17h9M15 5a2 2 0 1 0 0 4 2 2 0 0 0 0-4zM9 15a2 2 0 1 0 0 4 2 2 0 0 0 0-4z"
            }
            Self::Smartphone => {
                "M9 3h6a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM11 18h2"
            }
            Self::Tablet => {
                "M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM10 16.5h4"
            }
        }
    }
}

/// A drawing beside a text or in a button that says the same, so screen readers skip it.
#[component]
pub fn Icon(shape: Shape) -> Element {
    rsx! {
        svg { class: "icon", view_box: "0 0 24 24", "aria-hidden": "true",
            path { d: shape.path() }
        }
    }
}
