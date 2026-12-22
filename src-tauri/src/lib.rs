// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod database;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            use tauri::Manager;

            let database_dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&database_dir)?;
            let database_path = database_dir.join("gamevault.sqlite3");
            let pool = tauri::async_runtime::block_on(database::initialize(&database_path))
                .map_err(std::io::Error::other)?;

            app.manage(pool);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
