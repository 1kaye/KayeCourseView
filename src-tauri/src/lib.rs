mod window_aspect_ratio;
pub mod models;
pub mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::scan_library,
            commands::scan_course_content,
            commands::list_directory,
            commands::get_vtt_subtitles
        ])
        .on_window_event(move |window, event| {
            window_aspect_ratio::handle_window_aspect_ratio(window, event);
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
