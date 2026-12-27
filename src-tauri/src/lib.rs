// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod commands;
mod database;
pub mod domain;
pub mod errors;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

fn ipc_builder() -> tauri_specta::Builder<tauri::Wry> {
    use tauri_specta::{Builder, collect_commands};

    Builder::new()
        .commands(collect_commands![greet])
        .typ::<commands::library::CreateGameRequest>()
        .typ::<commands::library::CreateLibraryEntryRequest>()
        .typ::<commands::library::UpdateLibraryEntryRequest>()
        .typ::<commands::library::LibraryListRequest>()
        .typ::<commands::library::RemoveLibraryEntryRequest>()
        .typ::<commands::library::LibraryItemDto>()
        .typ::<commands::library::LibraryListResponse>()
        .typ::<commands::library::LibrarySort>()
        .typ::<domain::library_entry::LibraryStatus>()
        .typ::<domain::library_entry::OwnershipStatus>()
        .typ::<errors::IpcError>()
        .typ::<errors::IpcErrorCode>()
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
