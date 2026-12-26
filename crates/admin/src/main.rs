//! The family's back-end: what the tablet shows, and which tablets may show it.

mod advanced_settings;
mod answered_card;
mod api;
mod app;
mod app_too_old_page;
mod call_desk;
mod call_history;
mod call_page;
mod contact_form;
mod contact_tile;
mod contacts_page;
mod device;
mod event_fields;
mod event_form;
mod event_list;
mod events_page;
mod family_device;
mod feed;
mod home_page;
mod icon;
mod invitation_page;
mod invitation_password;
mod live_screens;
mod live_tablets;
mod open_app_button;
mod page;
mod paired_tablets;
mod phone_app;
mod phone_app_download;
mod phone_app_settings;
mod photo_interval_choice;
mod photo_picker;
mod photo_tile;
mod photos_page;
mod proposed_password;
mod saved_events;
mod saved_settings;
mod setting_switch;
mod settings_page;
mod sidebar;
mod sign_in_page;
mod stay;
mod steps;
mod tablet_title;
mod texts;
mod unlock_help;
mod welcome_page;

fn main() {
    dioxus::launch(app::App);
}
