use dioxus::prelude::Asset;

/// Someone the tablet can call.
#[derive(Debug, Clone, PartialEq)]
pub struct Contact {
    pub name: String,
    pub face: Asset,
}
