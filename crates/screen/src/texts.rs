//! The tablet's texts, with one file for each language.

mod capitalized;
pub mod english;
pub mod french;
pub mod german;
pub mod italian;
mod screen_texts;
pub mod spanish;
mod unbroken;

pub use capitalized::capitalized;
pub use screen_texts::{CallTexts, PairingTexts, ScreenTexts};
use unbroken::{is_quantity, unbroken};
