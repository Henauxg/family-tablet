//! The page the tablet shows. Its calls are simulated, and its photos and contacts are made up.

mod app;
mod connection;
mod page_parameters;
mod pairing_form;
mod saved_state;

fn main() {
    dioxus::launch(app::App);
}
