//! The page the tablet shows.

mod app;
mod connection;
mod line;
mod page_parameters;
mod pairing_form;
mod photo_cache;
mod saved_state;
mod tablet_app;

use family_tablet_screen::browser_language;

fn main() {
    browser_language::declare(browser_language::current());
    dioxus::launch(app::App);
}
