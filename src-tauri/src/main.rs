// No console window for end users.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    dropdock_lib::run();
}
