#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod components;
mod theme;
mod views;

fn main() {
    app::run();
}
