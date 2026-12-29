// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod commands;
mod database;
pub mod domain;
pub mod errors;
mod repositories;
mod services;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

fn ipc_builder() -> tauri_specta::Builder<tauri::Wry> {
    use commands::library::{library_add_manual, library_list, library_remove, library_update};
    use tauri_specta::{Builder, collect_commands};

    Builder::new()
        .commands(collect_commands![
            greet,
            library_list,
            library_add_manual,
            library_update,
            library_remove
        ])
        .error_handling(tauri_specta::ErrorHandlingMode::Result)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let ipc = ipc_builder();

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
        .invoke_handler(ipc.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod binding_tests {
    use specta_typescript::Typescript;

    #[test]
    fn export_typescript_bindings() {
        let bindings_path = std::env::var_os("GAMEVAULT_BINDINGS_OUT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../src/integrations/tauri/bindings.ts")
            });
        std::fs::create_dir_all(bindings_path.parent().expect("bindings path has a parent"))
            .expect("bindings directory should be created");

        super::ipc_builder()
            .export(
                Typescript::default(),
                bindings_path
                    .to_str()
                    .expect("bindings path should be valid UTF-8"),
            )
            .expect("TypeScript bindings should be generated");
    }
}
