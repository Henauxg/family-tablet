//! The tablet's screen, as a web page. Its data is made up, and its calls are simulated.

mod app;
mod call;
mod call_screen;
mod clock_face;
mod contact;
mod contact_bar;
mod day_part;
mod french;
mod home_screen;
mod night_screen;
mod page_parameters;
mod sample;
mod schedule;

fn main() {
    dioxus::launch(app::App);
}
