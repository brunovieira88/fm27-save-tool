#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use fm_save::{analyze, create_visible_copy, MaskState, SaveError};
use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::async_runtime::spawn_blocking;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const GAME_FOLDER: &str = "Sports Interactive/Football Manager 27";
const SAVE_FOLDERS: &[&str] = &["cloud/games", "games"];
const GAME_MARKER: &str = "football manager 27";
const WINDOWS_GAME_EXE: &str = "fm.exe";

#[derive(Debug, Serialize)]
struct ApiError {
    code: String,
}

impl From<SaveError> for ApiError {
    fn from(error: SaveError) -> Self {
        Self { code: error.code().into() }
    }
}

fn internal_error() -> ApiError {
    ApiError { code: "io".into() }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SaveInfo {
    path: String,
    name: String,
    modified_ms: u64,
    state: &'static str,
    error: Option<String>,
    game_version: Option<String>,
    version_tested: bool,
}

fn modified_ms(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn describe(path: &Path) -> SaveInfo {
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let analysis = analyze(path);
    let (state, error, game_version, version_tested) = match analysis {
        Ok(analysis) => {
            let state = match analysis.state {
                MaskState::Hidden => "hidden",
                MaskState::Visible => "visible",
            };
            (state, None, analysis.game_version, analysis.version_tested)
        }
        Err(error) => ("unknown", Some(error.code().to_string()), None, false),
    };
    SaveInfo {
        path: path.to_string_lossy().into_owned(),
        name,
        modified_ms: modified_ms(path),
        state,
        error,
        game_version,
        version_tested,
    }
}

/// The Windows locations are candidates: they have not been confirmed on a
/// real install, which is why the interface also offers a file picker.
fn save_folders() -> Vec<PathBuf> {
    [dirs::data_local_dir(), dirs::document_dir()]
        .into_iter()
        .flatten()
        .flat_map(|root| {
            SAVE_FOLDERS.iter().map(move |folder| root.join(GAME_FOLDER).join(folder))
        })
        .collect()
}

fn find_saves() -> Vec<SaveInfo> {
    let mut saves: Vec<SaveInfo> = save_folders()
        .iter()
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("fm")))
        .map(|path| describe(&path))
        .collect();
    saves.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
    saves
}

fn is_game_process(name: &str, exe: Option<&Path>) -> bool {
    let name = name.to_lowercase();
    let exe = exe.map(|path| path.to_string_lossy().to_lowercase());
    name.contains(GAME_MARKER)
        || name == WINDOWS_GAME_EXE
        || exe.is_some_and(|path| path.ends_with(WINDOWS_GAME_EXE) && path.contains(GAME_MARKER))
}

fn game_is_running() -> bool {
    let mut system = System::new();
    let refresh = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
    system.processes().values().any(|process| {
        is_game_process(&process.name().to_string_lossy(), process.exe())
    })
}

fn copy_suffix(lang: &str) -> &'static str {
    if lang.starts_with("pt") {
        "atributos visiveis"
    } else {
        "attributes visible"
    }
}

#[tauri::command]
async fn list_saves() -> Result<Vec<SaveInfo>, ApiError> {
    spawn_blocking(find_saves).await.map_err(|_| internal_error())
}

#[tauri::command]
async fn game_running() -> Result<bool, ApiError> {
    spawn_blocking(game_is_running).await.map_err(|_| internal_error())
}

#[tauri::command]
async fn pick_save(app: AppHandle) -> Result<Option<SaveInfo>, ApiError> {
    spawn_blocking(move || {
        let file = app
            .dialog()
            .file()
            .add_filter("Football Manager", &["fm"])
            .blocking_pick_file()?;
        file.into_path().ok().map(|path| describe(&path))
    })
    .await
    .map_err(|_| internal_error())
}

#[tauri::command]
async fn create_visible(path: String, lang: String) -> Result<SaveInfo, ApiError> {
    spawn_blocking(move || {
        let output = create_visible_copy(Path::new(&path), copy_suffix(&lang))?;
        Ok(describe(&output))
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
fn show_in_folder(app: AppHandle, path: String) -> Result<(), ApiError> {
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|_| internal_error())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_saves,
            game_running,
            pick_save,
            create_visible,
            show_in_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_the_game_on_each_system() {
        let mac = Path::new("/Steam/Football Manager 27/fm.app/Contents/MacOS/Football Manager 27");
        assert!(is_game_process("Football Manager 27", Some(mac)));
        assert!(is_game_process("Football Manager 27.exe", None));
        assert!(is_game_process("fm.exe", None));
    }

    #[test]
    fn ignores_other_programs() {
        assert!(!is_game_process("FM27 Save Tool", Some(Path::new("/Applications/FM27 Save Tool"))));
        assert!(!is_game_process("Steam", None));
    }

    #[test]
    fn names_the_copy_in_the_interface_language() {
        assert_eq!(copy_suffix("pt"), "atributos visiveis");
        assert_eq!(copy_suffix("en"), "attributes visible");
    }

    #[test]
    fn finds_the_running_game() {
        // Informational: only meaningful with the game open.
        println!("game running: {}", game_is_running());
    }
}
