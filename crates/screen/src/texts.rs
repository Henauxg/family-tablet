//! The tablet's texts, with one file for each language.

mod capitalized;
pub mod french;
mod screen_texts;

pub use capitalized::capitalized;
pub use screen_texts::{CallTexts, PairingTexts, ScreenTexts};
