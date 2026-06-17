// On iOS the entry point is `run()` (invoked via the generated Xcode/Swift glue
// and `#[tauri::mobile_entry_point]`). This `main` only matters for desktop-style
// `cargo run`/debugging of the same crate.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    simple_irc_client_ios_lib::run()
}
