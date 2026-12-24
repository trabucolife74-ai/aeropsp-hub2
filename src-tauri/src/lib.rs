mod android; mod cheats; mod download; mod emulator; mod library;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(android::init())
        .setup(|_app| {
            #[cfg(desktop)]
            _app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            library::list_games, library::scan, library::update_game,
            download::fetch_catalog, download::download,
            cheats::parse_cheats, cheats::load_cheats, cheats::save_cheats,
            emulator::apply_preset, emulator::hardware, emulator::launch,
            android::android_pick, android::android_open
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o AeroPSP Hub");
}
