use family_tablet_link::LinkClosed;
use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CallError {
    #[error("the browser refused: {0}")]
    Browser(String),
    #[error(transparent)]
    Link(#[from] LinkClosed),
}

impl From<JsValue> for CallError {
    fn from(error: JsValue) -> Self {
        Self::Browser(format!("{error:?}"))
    }
}
