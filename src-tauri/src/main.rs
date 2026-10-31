#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use fm_save::{analyze, create_visible_copy, read_players, MaskState, Player, SaveError};
use serde::Serialize;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

const GAME_FOLDER: &str = "Sports Interactive/Football Manager 27";
const SAVE_FOLDERS: &[&str] = &["cloud/games", "games"];
const GAME_MARKER: &str = "football manager 27";
const WINDOWS_GAME_EXE: &str = "fm.exe";
const MAX_RESULTS: usize = 60;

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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayerView {
    name: String,
    birth_year: u16,
    current_ability: u16,
    potential_ability: u16,
    positions: Vec<u8>,
    attributes: Vec<u8>,
    personality: Vec<u8>,
}

impl From<&Player> for PlayerView {
    fn from(player: &Player) -> Self {
        Self {
            name: player.name.clone(),
            birth_year: player.birth_year,
            current_ability: player.current_ability,
            potential_ability: player.potential_ability,
            positions: player.positions.to_vec(),
            attributes: player.attributes.to_vec(),
            personality: player.personality.to_vec(),
        }
    }
}

struct LoadedPlayers {
    path: String,
    /// Sorted by current ability, each with its name folded for searching.
    players: Vec<(String, Player)>,
}

#[derive(Default)]
struct PlayerStore(Mutex<Option<Arc<LoadedPlayers>>>);

impl PlayerStore {
    fn current(&self) -> Option<Arc<LoadedPlayers>> {
        self.0.lock().ok()?.clone()
    }

    fn set(&self, loaded: Arc<LoadedPlayers>) {
        if let Ok(mut current) = self.0.lock() {
            *current = Some(loaded);
        }
    }
}

/// Lets "joao" find "João".
fn fold(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

fn load_from_save(path: String) -> Result<LoadedPlayers, SaveError> {
    let mut players: Vec<(String, Player)> = read_players(Path::new(&path))?
        .into_iter()
        .map(|player| (fold(&player.name), player))
        .collect();
    players.sort_by_key(|(_, player)| std::cmp::Reverse(player.current_ability));
    Ok(LoadedPlayers { path, players })
}

fn search(loaded: &LoadedPlayers, query: &str) -> Vec<PlayerView> {
    let terms: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    loaded
        .players
        .iter()
        .filter(|(name, _)| terms.iter().all(|term| name.contains(term)))
        .take(MAX_RESULTS)
        .map(|(_, player)| player.into())
        .collect()
}

#[tauri::command]
fn show_save_name(app: AppHandle, name: String) -> Result<(), ApiError> {
    let window = app.get_webview_window("main").ok_or_else(internal_error)?;
    window.set_title(&name).map_err(|_| internal_error())
}

#[tauri::command]
async fn load_players(path: String, store: State<'_, PlayerStore>) -> Result<usize, ApiError> {
    if let Some(loaded) = store.current().filter(|loaded| loaded.path == path) {
        return Ok(loaded.players.len());
    }
    let loaded = spawn_blocking(move || load_from_save(path))
        .await
        .map_err(|_| internal_error())??;
    let count = loaded.players.len();
    store.set(Arc::new(loaded));
    Ok(count)
}

/// Runs off the main thread so typing never waits for a search.
#[tauri::command]
async fn search_players(
    query: String,
    store: State<'_, PlayerStore>,
) -> Result<Vec<PlayerView>, ApiError> {
    let Some(loaded) = store.current() else {
        return Ok(Vec::new());
    };
    spawn_blocking(move || search(&loaded, &query))
        .await
        .map_err(|_| internal_error())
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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(PlayerStore::default())
        .invoke_handler(tauri::generate_handler![
            list_saves,
            game_running,
            pick_save,
            create_visible,
            show_save_name,
            load_players,
            search_players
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
    fn folds_accents_and_case() {
        assert_eq!(fold("João Félix"), "joao felix");
    }

    /// Runs against a real save: FM27_SAVE=/path/save.fm cargo test -- --ignored
    #[test]
    #[ignore = "needs a real save in FM27_SAVE"]
    fn measures_load_and_search() {
        let started = std::time::Instant::now();
        let loaded = load_from_save(std::env::var("FM27_SAVE").unwrap()).unwrap();
        println!("load: {:?}", started.elapsed());
        for query in ["", "a", "silva", "joao felix", "otamendi"] {
            let started = std::time::Instant::now();
            let results = search(&loaded, query).len();
            println!("search {query:?}: {results} in {:?}", started.elapsed());
        }
    }

    #[test]
    fn finds_the_running_game() {
        // Informational: only meaningful with the game open.
        println!("game running: {}", game_is_running());
    }
}
