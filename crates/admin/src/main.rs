//! The family's back-end: what the tablet shows, and which tablets may show it.

mod answered_card;
mod api;
mod app;
mod call_desk;
mod call_history;
mod call_page;
mod contact_form;
mod contact_tile;
mod contacts_page;
mod event_fields;
mod event_form;
mod event_list;
mod events_page;
mod feed;
mod home_page;
mod icon;
mod live_screens;
mod live_tablets;
mod page;
mod paired_tablets;
mod phone_app;
mod phone_app_download;
mod photo_interval_choice;
mod photo_picker;
mod photo_tile;
mod photos_page;
mod saved_events;
mod saved_settings;
mod settings_page;
mod sidebar;
mod sign_in_page;
mod stay;
mod tablet_title;
mod unlock_help;

fn main() {
    dioxus::launch(app::App);
}
