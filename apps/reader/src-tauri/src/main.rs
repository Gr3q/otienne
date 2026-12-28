#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    otienne_reader_lib::run().expect("error while running Otienne");
}
