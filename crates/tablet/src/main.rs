//! The page the tablet shows.

mod app;
mod connection;
mod line;
mod microphone;
mod page_parameters;
mod pairing_form;
mod phone;
mod photo_cache;
mod saved_state;

fn main() {
    dioxus::launch(app::App);
}
