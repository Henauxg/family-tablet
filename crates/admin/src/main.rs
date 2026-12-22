//! The family's back-end: what the tablet shows, and which tablets may show it.

mod api;
mod app;
mod call_desk;
mod contact_form;
mod contacts_page;
mod event_fields;
mod event_form;
mod event_list;
mod events_page;
mod feed;
mod live_page;
mod live_tablets;
mod photo_interval_choice;
mod photo_picker;
mod photo_tile;
mod photos_page;
mod saved_settings;
mod settings_page;
mod sign_in_page;
mod stay;
mod tablet_title;
mod tablets_page;

fn main() {
    dioxus::launch(app::App);
}
