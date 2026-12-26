//! The back-end's texts, with one file for each language.

mod admin_texts;
mod french;

pub use admin_texts::{AdminTexts, ContactTexts, DeviceTexts, EventTexts, HistoryTexts, PageTexts};
