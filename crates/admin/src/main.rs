//! The family's back-end: what the tablet shows, and which tablets may show it.

mod api;
mod app;
mod event_fields;
mod event_form;
mod event_list;
mod events_page;
mod live_page;
mod photos_page;
mod settings_page;
mod sign_in_page;
mod tablets_page;

fn main() {
    dioxus::launch(app::App);
}
