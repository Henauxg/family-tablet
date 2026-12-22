//! The page the tablet shows. Its calls are simulated, and its contacts are made up.

mod app;
mod connection;
mod page_parameters;
mod pairing_form;
mod photo_cache;
mod saved_state;

fn main() {
    dioxus::launch(app::App);
}
