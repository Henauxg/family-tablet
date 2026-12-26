//! The back-end's texts, with one file for each language.

mod admin_texts;
mod english;
mod french;
mod german;
mod italian;
mod spanish;

pub use admin_texts::{
    AdminTexts, ContactTexts, DeviceTexts, EventTexts, HistoryTexts, PageTexts, reader_language,
};
