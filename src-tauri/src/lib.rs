use sic_irc::tauri_bridge::IrcState;

/// Mobile entry point. Tauri's iOS template calls this from the generated
/// Swift/Xcode glue; the `#[tauri::mobile_entry_point]` attribute exports it
/// under the symbol the Swift side loads.
///
/// This mirrors the desktop builder (`desktop/src-tauri/src/lib.rs`) minus the
/// updater plugin — iOS updates ship through the App Store, not
/// `tauri-plugin-updater`.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(IrcState::default())
        .invoke_handler(tauri::generate_handler![
            sic_irc::irc_connect,
            sic_irc::irc_send,
            sic_irc::irc_disconnect,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
