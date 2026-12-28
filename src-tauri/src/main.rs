#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod club;
mod condition;
mod contract;
mod live;
mod nations;
mod person;
mod records;
mod squad;
mod transfer;
mod undo;

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use fm_save::{
    analyze, create_visible_copy, plays_any, read_database, stat_value, AbilityModel, Condition,
    GameDate, Gender, MaskState, Player, SaveError, ATTRIBUTE_COUNT, POSITION_COUNT, STAT_CURRENT_ABILITY,
    STAT_WAGE,
};
use club::Subject;
use live::club::{ClubEdit, ClubView, Listed};
use live::freeze::{self, FreezeEdit, FrozenPlayer};
use live::people::{PersonEdit, PersonRef, PersonView, StaffMember};
use live::roster::{RosterEdit, RosterGroup, RosterPlayer};
use live::swap::SwapRequest;
use live::{LiveChange, LiveEdit, LiveError, LivePlayer, LiveSession, RestoreResult, TransferRequest, TransferResult};
use nations::nation_name;
use serde::{Deserialize, Serialize};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::async_runtime::spawn_blocking;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

const GAME_FOLDER: &str = "Sports Interactive/Football Manager 27";
const SAVE_FOLDERS: &[&str] = &["cloud/games", "games"];
const LAST_SAVED_PREFERENCE: &str = "Preferences/version 6/last_saved_game.xml";
const AUTO_SAVE_NAME: &str = "auto save";
const BACKUP_SAVE_NAME: &str = "last save overwrite backup";
const GAME_MARKER: &str = "football manager 27";
const WINDOWS_GAME_EXE: &str = "fm.exe";
const PAGE_SIZE: usize = 50;
/// Sort key that follows the interface's stat numbering after the stats.
const SORT_BY_NAME: usize = STAT_WAGE + 1;

#[derive(Debug, Serialize)]
struct ApiError {
    code: String,
}

impl From<SaveError> for ApiError {
    fn from(error: SaveError) -> Self {
        Self { code: error.code().into() }
    }
}

impl From<LiveError> for ApiError {
    fn from(error: LiveError) -> Self {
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
    kind: &'static str,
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
        kind: "save",
        error,
        game_version,
        version_tested,
    }
}

/// The Windows locations are candidates: they have not been confirmed on a
/// real install, which is why the interface also offers a file picker.
fn game_folders() -> Vec<PathBuf> {
    [dirs::data_local_dir(), dirs::document_dir()]
        .into_iter()
        .flatten()
        .map(|root| root.join(GAME_FOLDER))
        .collect()
}

fn save_folders() -> Vec<PathBuf> {
    game_folders()
        .iter()
        .flat_map(|game| SAVE_FOLDERS.iter().map(move |folder| game.join(folder)))
        .collect()
}

/// The preference is a small XML record: `<string id="value" value="..."/>`.
fn parse_saved_name(xml: &str) -> Option<String> {
    const VALUE: &str = "value=\"";
    let start = xml.rfind(VALUE)? + VALUE.len();
    let end = xml[start..].find('"')?;
    let name = xml[start..start + end]
        .replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    Some(name)
}

fn last_saved_name() -> Option<String> {
    game_folders()
        .iter()
        .find_map(|game| fs::read_to_string(game.join(LAST_SAVED_PREFERENCE)).ok())
        .and_then(|xml| parse_saved_name(&xml))
}

fn save_kind(name: &str, last_saved: Option<&str>) -> &'static str {
    let lower = name.to_lowercase();
    if last_saved == Some(name) {
        "latest"
    } else if lower == BACKUP_SAVE_NAME {
        "backup"
    } else if lower.starts_with(AUTO_SAVE_NAME) {
        "auto"
    } else {
        "save"
    }
}

fn kind_rank(kind: &str) -> u8 {
    match kind {
        "latest" => 0,
        "backup" => 2,
        _ => 1,
    }
}

fn find_saves() -> Vec<SaveInfo> {
    let last_saved = last_saved_name();
    let mut saves: Vec<SaveInfo> = save_folders()
        .iter()
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("fm")))
        .map(|path| describe(&path))
        .map(|save| SaveInfo { kind: save_kind(&save.name, last_saved.as_deref()), ..save })
        .collect();
    saves.sort_by_key(|save| (kind_rank(save.kind), std::cmp::Reverse(save.modified_ms)));
    saves
}

fn is_game_process(name: &str, exe: Option<&Path>) -> bool {
    let name = name.to_lowercase();
    let exe = exe.map(|path| path.to_string_lossy().to_lowercase());
    name.contains(GAME_MARKER)
        || name == WINDOWS_GAME_EXE
        || exe.is_some_and(|path| path.ends_with(WINDOWS_GAME_EXE) && path.contains(GAME_MARKER))
}

/// The process id of the running game, if it is open.
fn game_pid() -> Option<u32> {
    let mut system = System::new();
    let refresh = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
    system
        .processes()
        .values()
        .find(|process| is_game_process(&process.name().to_string_lossy(), process.exe()))
        .map(|process| process.pid().as_u32())
}

fn game_is_running() -> bool {
    game_pid().is_some()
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
    birth_date: DateView,
    age: u16,
    height_cm: u16,
    nation: Option<&'static str>,
    club: Option<String>,
    free_agent: bool,
    joined: Option<DateView>,
    contract_end: Option<DateView>,
    wage_euros: Option<u32>,
    current_ability: u16,
    potential_ability: u16,
    positions: Vec<u8>,
    attributes: Vec<u8>,
    personality: Vec<u8>,
    value_euros: Option<u32>,
    not_for_sale: bool,
    /// Unknown for a few players, who are then offered every club.
    female: Option<bool>,
    uid: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize)]
struct DateView {
    year: u16,
    day: u16,
}

impl From<GameDate> for DateView {
    fn from(date: GameDate) -> Self {
        Self { year: date.year, day: date.day }
    }
}

impl From<&Player> for PlayerView {
    fn from(player: &Player) -> Self {
        Self {
            name: player.name.clone(),
            birth_year: player.birth_year,
            birth_date: player.birth_date.into(),
            age: player.age,
            height_cm: player.height_cm,
            nation: nation_name(player.nation_id),
            club: player.club.clone(),
            free_agent: player.club.is_none() && player.contract_end.is_none(),
            joined: player.joined.map(Into::into),
            contract_end: player.contract_end.map(Into::into),
            wage_euros: player.wage_euros,
            current_ability: player.current_ability,
            potential_ability: player.potential_ability,
            positions: player.positions.to_vec(),
            attributes: player.attributes.to_vec(),
            personality: player.personality.to_vec(),
            value_euros: player.value_euros,
            not_for_sale: player.not_for_sale,
            female: player.gender.map(|gender| gender == Gender::Female),
            uid: player.uid,
        }
    }
}

struct LoadedPlayers {
    path: String,
    modified: u64,
    /// Sorted by current ability.
    players: Vec<PlayerEntry>,
    model: AbilityModel,
    clubs: Vec<String>,
    club_keys: HashSet<String>,
    /// Euros per pound, for money the game keeps in pounds.
    euro_rate: Option<f32>,
    destinations: Vec<Destination>,
    today: Option<GameDate>,
}

/// A club a player can be transferred to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Destination {
    team: u32,
    name: String,
    female: bool,
}

struct PlayerEntry {
    search: String,
    club: String,
    player: Player,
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

/// Starts with the name, which the name sort relies on.
fn search_text(player: &Player) -> String {
    let club = player.club.as_deref().unwrap_or_default();
    let nation = nation_name(player.nation_id).unwrap_or_default();
    fold(&format!("{} {club} {nation}", player.name))
}

fn load_from_save(path: String) -> Result<LoadedPlayers, SaveError> {
    let modified = modified_ms(Path::new(&path));
    let database = read_database(Path::new(&path))?;
    let destinations = destinations(&database.clubs, &database.players);
    let mut loaded = prepare(path, modified, database.players);
    loaded.euro_rate = database.euro_rate;
    loaded.destinations = destinations;
    loaded.today = database.today;
    Ok(loaded)
}

/// Clubs with players, whose gender and usual nationality their players tell.
/// Clubs that share a name get the nationality, and then the id, to tell them
/// apart.
fn destinations(clubs: &[(u32, String)], players: &[Player]) -> Vec<Destination> {
    let mut squads: HashMap<u32, Vec<&Player>> = HashMap::new();
    for player in players {
        squads.entry(player.club_id).or_default().push(player);
    }
    let mut found: Vec<(Destination, &'static str)> = clubs
        .iter()
        .filter_map(|(team, name)| {
            let squad = squads.get(team)?;
            let women = squad.iter().filter(|p| p.gender == Some(Gender::Female)).count();
            let mut nations: HashMap<u16, usize> = HashMap::new();
            squad.iter().for_each(|p| *nations.entry(p.nation_id).or_default() += 1);
            let nation = nations.into_iter().max_by_key(|&(id, count)| (count, id))?.0;
            let club = Destination { team: *team, name: name.clone(), female: women * 2 > squad.len() };
            Some((club, nation_name(nation).unwrap_or_default()))
        })
        .collect();
    tell_apart(&mut found, |_, nation| (!nation.is_empty()).then(|| nation.to_string()));
    tell_apart(&mut found, |club, _| Some(club.team.to_string()));
    let mut found: Vec<Destination> = found.into_iter().map(|(club, _)| club).collect();
    found.sort_by_cached_key(|club| fold(&club.name));
    found
}

fn tell_apart(
    clubs: &mut [(Destination, &'static str)],
    detail: impl Fn(&Destination, &str) -> Option<String>,
) {
    let mut seen: HashMap<(String, bool), usize> = HashMap::new();
    for (club, _) in clubs.iter() {
        *seen.entry((club.name.clone(), club.female)).or_default() += 1;
    }
    for (club, nation) in clubs {
        if seen[&(club.name.clone(), club.female)] > 1 {
            if let Some(detail) = detail(club, nation) {
                club.name = format!("{} ({detail})", club.name);
            }
        }
    }
}

fn prepare(path: String, modified: u64, players: Vec<Player>) -> LoadedPlayers {
    let model = AbilityModel::fit(&players);
    let clubs: BTreeSet<String> = players.iter().filter_map(|p| p.club.clone()).collect();
    let club_keys = clubs.iter().map(|club| fold(club)).collect();
    let mut players: Vec<PlayerEntry> = players
        .into_iter()
        .map(|player| PlayerEntry {
            search: search_text(&player),
            club: fold(player.club.as_deref().unwrap_or_default()),
            player,
        })
        .collect();
    players.sort_by_key(|entry| std::cmp::Reverse(entry.player.current_ability));
    let clubs = clubs.into_iter().collect();
    LoadedPlayers {
        path,
        modified,
        players,
        model,
        clubs,
        club_keys,
        euro_rate: None,
        destinations: Vec::new(),
        today: None,
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConditionRequest {
    stat: usize,
    at_least: bool,
    value: i32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
enum GenderFilter {
    #[default]
    Male,
    Female,
    All,
}

impl GenderFilter {
    /// A player whose gender is unknown always passes, so nobody gets hidden.
    fn passes(self, gender: Option<Gender>) -> bool {
        match (self, gender) {
            (Self::Male, Some(gender)) => gender == Gender::Male,
            (Self::Female, Some(gender)) => gender == Gender::Female,
            (Self::All, _) | (_, None) => true,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchRequest {
    query: String,
    #[serde(default)]
    gender: GenderFilter,
    club: String,
    positions: Vec<usize>,
    conditions: Vec<ConditionRequest>,
    sort: usize,
    descending: bool,
    offset: usize,
}

#[derive(Debug, Serialize)]
struct SearchResult {
    total: usize,
    players: Vec<PlayerView>,
}

type Hit = (Option<i32>, usize);

/// Players without a value stay last; ties keep the order by current ability.
fn compare_hits(a: &Hit, b: &Hit, request: &SearchRequest, loaded: &LoadedPlayers) -> Ordering {
    let by_key = if request.sort == SORT_BY_NAME {
        loaded.players[a.1].search.cmp(&loaded.players[b.1].search)
    } else {
        match (a.0, b.0) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => return Ordering::Less,
            (None, Some(_)) => return Ordering::Greater,
            (None, None) => Ordering::Equal,
        }
    };
    let by_key = if request.descending { by_key.reverse() } else { by_key };
    by_key.then(a.1.cmp(&b.1))
}

fn search(loaded: &LoadedPlayers, request: &SearchRequest) -> SearchResult {
    let terms: Vec<String> = fold(&request.query).split_whitespace().map(str::to_string).collect();
    let conditions: Vec<Condition> = request
        .conditions
        .iter()
        .map(|c| Condition { stat: c.stat, at_least: c.at_least, value: c.value })
        .collect();
    let club = fold(request.club.trim());
    let exact_club = loaded.club_keys.contains(&club);
    let plays_for = |entry: &PlayerEntry| {
        club.is_empty() || if exact_club { entry.club == club } else { entry.club.contains(&club) }
    };
    let mut hits: Vec<Hit> = loaded
        .players
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            request.gender.passes(entry.player.gender)
                && terms.iter().all(|term| entry.search.contains(term))
                && plays_for(entry)
                && plays_any(&entry.player, &request.positions)
                && conditions.iter().all(|condition| condition.passes(&entry.player))
        })
        .map(|(index, entry)| (stat_value(&entry.player, request.sort), index))
        .collect();

    let total = hits.len();
    let order = |a: &Hit, b: &Hit| compare_hits(a, b, request, loaded);
    let page_end = request.offset.saturating_add(PAGE_SIZE);
    if total > page_end {
        hits.select_nth_unstable_by(page_end - 1, order);
        hits.truncate(page_end);
    }
    hits.sort_unstable_by(order);
    let players = hits
        .iter()
        .skip(request.offset)
        .map(|&(_, index)| (&loaded.players[index].player).into())
        .collect();
    SearchResult { total, players }
}

#[tauri::command]
async fn load_players(path: String, store: State<'_, PlayerStore>) -> Result<usize, ApiError> {
    let modified = modified_ms(Path::new(&path));
    let current = store.current();
    if let Some(loaded) = current.filter(|l| l.path == path && l.modified == modified) {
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
    request: SearchRequest,
    store: State<'_, PlayerStore>,
) -> Result<SearchResult, ApiError> {
    let Some(loaded) = store.current() else {
        return Ok(SearchResult { total: 0, players: Vec::new() });
    };
    spawn_blocking(move || search(&loaded, &request))
        .await
        .map_err(|_| internal_error())
}

const LEARNING_PLAYERS: usize = 8;

fn player_block(positions: &[u8], attributes: &[u8]) -> Vec<u8> {
    [positions, attributes].concat()
}

/// Spread out players to find the game's marker if the chosen one has changed.
fn learning_blocks(store: &PlayerStore) -> Vec<Vec<u8>> {
    let Some(loaded) = store.current() else {
        return Vec::new();
    };
    let step = (loaded.players.len() / LEARNING_PLAYERS).max(1);
    loaded
        .players
        .iter()
        .step_by(step)
        .map(|entry| player_block(&entry.player.positions, &entry.player.attributes))
        .collect()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LiveStatus {
    connected: bool,
    outdated: bool,
    game_running: bool,
    supported: bool,
    /// Nobody has tried transfers in the macOS version of the game yet.
    transfers_untested: bool,
    /// Shirt numbers and registrations are only known in the Windows version.
    squads_supported: bool,
}

#[tauri::command]
async fn live_status() -> Result<LiveStatus, ApiError> {
    spawn_blocking(|| {
        let connection = live::check_connection();
        LiveStatus {
            connected: connection.is_ok(),
            outdated: connection == Err(LiveError::Outdated),
            game_running: game_is_running(),
            supported: cfg!(any(target_os = "macos", windows)),
            transfers_untested: cfg!(target_os = "macos"),
            squads_supported: cfg!(windows),
        }
    })
    .await
    .map_err(|_| internal_error())
}

#[tauri::command]
async fn live_start(app: AppHandle) -> Result<(), ApiError> {
    let module = app
        .path()
        .resolve("libfm_live.dylib", BaseDirectory::Resource)
        .map_err(|_| internal_error())?;
    spawn_blocking(move || {
        // On macOS the module must be loaded when the game starts. On Windows
        // the editor connects to a game that is already open.
        if cfg!(target_os = "macos") && game_is_running() {
            return Err(LiveError::GameOpen.into());
        }
        live::start_game(&module).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocatedPlayer {
    #[serde(flatten)]
    player: LivePlayer,
    euro_rate: Option<f32>,
}

#[tauri::command]
async fn live_locate(
    key: String,
    positions: Vec<u8>,
    attributes: Vec<u8>,
    uid: Option<u32>,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<LocatedPlayer, ApiError> {
    let block = player_block(&positions, &attributes);
    let candidates = learning_blocks(&store);
    let euro_rate = store.current().and_then(|loaded| loaded.euro_rate);
    let session = Arc::clone(&session);
    let player = spawn_blocking(move || {
        live::locate(&session, &key, &block, uid, &candidates).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())??;
    Ok(LocatedPlayer { player, euro_rate })
}

#[tauri::command]
async fn live_apply(edit: LiveEdit, session: State<'_, Arc<LiveSession>>) -> Result<(), ApiError> {
    let session = Arc::clone(&session);
    spawn_blocking(move || live::apply(&session, &edit).map_err(ApiError::from))
        .await
        .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_transfer(
    request: TransferRequest,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<TransferResult, ApiError> {
    let today = store.current().and_then(|loaded| loaded.today).ok_or(LiveError::NotFound)?;
    let today = contract::Date { year: today.year, day: today.day };
    let session = Arc::clone(&session);
    spawn_blocking(move || live::transfer(&session, &request, today).map_err(ApiError::from))
        .await
        .map_err(|_| internal_error())?
}

#[derive(Debug, Serialize)]
struct SquadPlayer {
    #[serde(flatten)]
    live: RosterPlayer,
    /// The same person in the open save.
    player: Option<PlayerView>,
}

#[derive(Debug, Serialize)]
struct SquadView {
    players: Vec<SquadPlayer>,
    groups: Vec<RosterGroup>,
}

fn known_players(loaded: Option<&LoadedPlayers>, players: Vec<RosterPlayer>) -> Vec<SquadPlayer> {
    let wanted: HashSet<u32> = players.iter().map(|player| player.uid).collect();
    let known: HashMap<u32, &Player> = loaded
        .into_iter()
        .flat_map(|loaded| &loaded.players)
        .filter_map(|entry| Some((entry.player.uid?, &entry.player)))
        .filter(|(uid, _)| wanted.contains(uid))
        .collect();
    players
        .into_iter()
        .map(|live| SquadPlayer { player: known.get(&live.uid).map(|&player| player.into()), live })
        .collect()
}

#[tauri::command]
async fn live_squad(
    team: u32,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<SquadView, ApiError> {
    let candidates = learning_blocks(&store);
    let loaded = store.current();
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        let found = live::roster::roster(&session, team, &candidates)?;
        let players = known_players(loaded.as_deref(), found.players);
        Ok(SquadView { players, groups: found.groups })
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_squad_apply(
    edit: RosterEdit,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<(), ApiError> {
    let today = store.current().and_then(|loaded| loaded.today);
    let today = today.map(|today| contract::Date { year: today.year, day: today.day });
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::roster::edit_roster(&session, &edit, today).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_person(
    person: PersonRef,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<PersonView, ApiError> {
    let candidates = learning_blocks(&store);
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::people::person(&session, &person, &candidates).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_person_apply(
    edit: PersonEdit,
    session: State<'_, Arc<LiveSession>>,
) -> Result<(), ApiError> {
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::people::edit(&session, &edit).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_staff(
    team: u32,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<Vec<StaffMember>, ApiError> {
    let candidates = learning_blocks(&store);
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::people::staff(&session, team, &candidates).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_staff_swap(
    request: SwapRequest,
    session: State<'_, Arc<LiveSession>>,
) -> Result<(), ApiError> {
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::swap::swap(&session, &request).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_subjects(
    subject: Subject,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<Vec<Listed>, ApiError> {
    let candidates = learning_blocks(&store);
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::club::list(&session, subject, &candidates).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_club(
    subject: Subject,
    team: u32,
    store: State<'_, PlayerStore>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<ClubView, ApiError> {
    let candidates = learning_blocks(&store);
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::club::club(&session, subject, team, &candidates).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_club_apply(
    edit: ClubEdit,
    session: State<'_, Arc<LiveSession>>,
) -> Result<(), ApiError> {
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        live::club::edit(&session, &edit).map_err(ApiError::from)
    })
    .await
    .map_err(|_| internal_error())?
}

/// How often frozen attributes are checked.
const FREEZE_INTERVAL: Duration = Duration::from_secs(3);

/// Every command about frozen players answers with the list as it is then.
async fn with_freezes(
    session: State<'_, Arc<LiveSession>>,
    work: impl FnOnce(&LiveSession) -> Result<(), LiveError> + Send + 'static,
) -> Result<Vec<FrozenPlayer>, ApiError> {
    let session = Arc::clone(&session);
    spawn_blocking(move || {
        if !cfg!(windows) {
            return Err(LiveError::NotConnected.into());
        }
        work(&session)?;
        Ok(freeze::frozen(&session))
    })
    .await
    .map_err(|_| internal_error())?
}

#[tauri::command]
async fn live_frozen(session: State<'_, Arc<LiveSession>>) -> Result<Vec<FrozenPlayer>, ApiError> {
    with_freezes(session, |_| Ok(())).await
}

#[tauri::command]
async fn live_freeze(
    players: Vec<FreezeEdit>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<Vec<FrozenPlayer>, ApiError> {
    with_freezes(session, move |session| freeze::freeze(session, &players)).await
}

#[tauri::command]
async fn live_freeze_resume(
    session: State<'_, Arc<LiveSession>>,
) -> Result<Vec<FrozenPlayer>, ApiError> {
    with_freezes(session, freeze::resume).await
}

#[tauri::command]
async fn live_freeze_forget(
    session: State<'_, Arc<LiveSession>>,
) -> Result<Vec<FrozenPlayer>, ApiError> {
    with_freezes(session, freeze::forget_lost).await
}

/// Keeps frozen attributes still for as long as the app is open.
fn keep_frozen(session: Arc<LiveSession>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(FREEZE_INTERVAL);
        // The game may be closed, which the next round finds out again.
        let _ = freeze::keep(&session);
    });
}

/// Euros per pound in the open save.
#[tauri::command]
fn euro_rate(store: State<'_, PlayerStore>) -> Option<f32> {
    store.current().and_then(|loaded| loaded.euro_rate)
}

#[tauri::command]
fn list_destinations(store: State<'_, PlayerStore>) -> Vec<Destination> {
    store.current().map_or_else(Vec::new, |loaded| loaded.destinations.clone())
}

#[tauri::command]
async fn live_changes(session: State<'_, Arc<LiveSession>>) -> Result<Vec<LiveChange>, ApiError> {
    let session = Arc::clone(&session);
    spawn_blocking(move || live::changes(&session)).await.map_err(|_| internal_error())
}

#[tauri::command]
async fn live_restore(
    address: Option<String>,
    session: State<'_, Arc<LiveSession>>,
) -> Result<RestoreResult, ApiError> {
    let session = Arc::clone(&session);
    spawn_blocking(move || live::restore(&session, address.as_deref()).map_err(ApiError::from))
        .await
        .map_err(|_| internal_error())?
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AbilityRequest {
    base_ability: u16,
    base_positions: Vec<u8>,
    base_attributes: Vec<u8>,
    positions: Vec<u8>,
    attributes: Vec<u8>,
}

/// Starts from the player's real ability and adds the effect of the edit,
/// because the estimate alone understates the very best players.
fn recommended_ability(model: &AbilityModel, request: &AbilityRequest) -> Option<u16> {
    let base_positions: [u8; POSITION_COUNT] = request.base_positions.as_slice().try_into().ok()?;
    let base_attributes: [u8; ATTRIBUTE_COUNT] = request.base_attributes.as_slice().try_into().ok()?;
    let positions: [u8; POSITION_COUNT] = request.positions.as_slice().try_into().ok()?;
    let attributes: [u8; ATTRIBUTE_COUNT] = request.attributes.as_slice().try_into().ok()?;
    let before = i32::from(model.estimate(&base_positions, &base_attributes)?);
    let after = i32::from(model.estimate(&positions, &attributes)?);
    let value = i32::from(request.base_ability) + after - before;
    Some(value.clamp(1, 200) as u16)
}

#[tauri::command]
fn recommend_ability(request: AbilityRequest, store: State<'_, PlayerStore>) -> Option<u16> {
    recommended_ability(&store.current()?.model, &request)
}

#[tauri::command]
fn list_clubs(store: State<'_, PlayerStore>) -> Vec<String> {
    store.current().map_or_else(Vec::new, |loaded| loaded.clubs.clone())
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
    let session = Arc::new(LiveSession::load());
    if cfg!(windows) {
        keep_frozen(Arc::clone(&session));
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(PlayerStore::default())
        .manage(session)
        .invoke_handler(tauri::generate_handler![
            list_saves,
            game_running,
            pick_save,
            create_visible,
            load_players,
            search_players,
            list_clubs,
            list_destinations,
            euro_rate,
            live_status,
            live_start,
            live_locate,
            live_apply,
            live_transfer,
            live_squad,
            live_squad_apply,
            live_person,
            live_person_apply,
            live_staff,
            live_staff_swap,
            live_subjects,
            live_club,
            live_club_apply,
            live_frozen,
            live_freeze,
            live_freeze_resume,
            live_freeze_forget,
            live_changes,
            live_restore,
            recommend_ability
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

    fn request(query: &str) -> SearchRequest {
        SearchRequest {
            query: query.into(),
            gender: GenderFilter::default(),
            club: String::new(),
            positions: Vec::new(),
            conditions: Vec::new(),
            sort: STAT_CURRENT_ABILITY,
            descending: true,
            offset: 0,
        }
    }

    fn sample(name: &str, ability: u16, finishing: u8, position: usize) -> Player {
        let mut player = Player {
            name: name.into(),
            birth_year: 2000,
            current_ability: ability,
            potential_ability: ability,
            positions: [1; fm_save::POSITION_COUNT],
            attributes: [50; fm_save::ATTRIBUTE_COUNT],
            personality: [10; fm_save::PERSONALITY_COUNT],
            value_euros: Some(1_000_000),
            not_for_sale: false,
            birth_date: GameDate { day: 1, year: 2000 },
            age: 26,
            gender: Some(Gender::Male),
            uid: None,
            height_cm: 180,
            nation_id: 162,
            club_id: 0,
            club: Some("Sporting".into()),
            joined: None,
            contract_end: None,
            wage_euros: None,
        };
        player.attributes[2] = finishing;
        player.positions[position] = 20;
        player
    }

    fn loaded() -> LoadedPlayers {
        let mut other = sample("Alves", 130, 75, 12);
        other.club = Some("Sporting B".into());
        prepare(
            String::new(),
            0,
            vec![sample("Vieira", 150, 40, 3), sample("Costa", 140, 90, 12), other],
        )
    }

    fn names(result: &SearchResult) -> Vec<&str> {
        result.players.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn combines_position_and_attribute_filters() {
        let filtered = SearchRequest {
            positions: vec![12],
            conditions: vec![ConditionRequest { stat: 2, at_least: true, value: 16 }],
            ..request("")
        };
        let result = search(&loaded(), &filtered);
        assert_eq!(result.total, 1);
        assert_eq!(names(&result), ["Costa"]);
    }

    #[test]
    fn sorts_by_any_stat_in_both_directions() {
        let descending = SearchRequest { sort: 2, ..request("") };
        assert_eq!(names(&search(&loaded(), &descending)), ["Costa", "Alves", "Vieira"]);
        let ascending = SearchRequest { sort: 2, descending: false, ..request("") };
        assert_eq!(names(&search(&loaded(), &ascending)), ["Vieira", "Alves", "Costa"]);
    }

    #[test]
    fn shows_men_unless_asked_otherwise() {
        let mut woman = sample("Smith", 194, 90, 12);
        woman.gender = Some(Gender::Female);
        let mut unknown = sample("Unknown", 100, 50, 3);
        unknown.gender = None;
        let players = prepare(String::new(), 0, vec![sample("Costa", 140, 90, 12), woman, unknown]);
        assert_eq!(names(&search(&players, &request(""))), ["Costa", "Unknown"]);
        let women = SearchRequest { gender: GenderFilter::Female, ..request("") };
        assert_eq!(names(&search(&players, &women)), ["Smith", "Unknown"]);
        let all = SearchRequest { gender: GenderFilter::All, ..request("") };
        assert_eq!(search(&players, &all).total, 3);
    }

    #[test]
    fn sorts_by_name() {
        let by_name = SearchRequest { sort: SORT_BY_NAME, descending: false, ..request("") };
        assert_eq!(names(&search(&loaded(), &by_name)), ["Alves", "Costa", "Vieira"]);
    }

    #[test]
    fn filters_by_exact_club_or_part_of_a_name() {
        let exact = SearchRequest { club: "sporting".into(), ..request("") };
        assert_eq!(names(&search(&loaded(), &exact)), ["Vieira", "Costa"]);
        let partial = SearchRequest { club: "sport".into(), ..request("") };
        assert_eq!(search(&loaded(), &partial).total, 3);
        let unknown = SearchRequest { club: "benfica".into(), ..request("") };
        assert_eq!(search(&loaded(), &unknown).total, 0);
    }

    #[test]
    fn tells_clubs_with_the_same_name_apart() {
        let in_club = |club_id, nation_id, gender| {
            let mut player = sample("Player", 100, 50, 3);
            (player.club_id, player.nation_id, player.gender) = (club_id, nation_id, Some(gender));
            player
        };
        let players = [
            in_club(1, 162, Gender::Male),
            in_club(2, 187, Gender::Male),
            in_club(3, 162, Gender::Female),
            in_club(4, 187, Gender::Male),
        ];
        let clubs = [1, 2, 3, 4, 5].map(|id| (id, "Nacional".to_string()));
        let found = destinations(&clubs, &players);
        let names: Vec<_> = found.iter().map(|c| (c.team, c.name.as_str(), c.female)).collect();
        assert_eq!(names, [
            (3, "Nacional", true),
            (2, "Nacional (Argentina) (2)", false),
            (4, "Nacional (Argentina) (4)", false),
            (1, "Nacional (Portugal)", false),
        ]);
    }

    #[test]
    fn lists_each_club_once_in_order() {
        assert_eq!(loaded().clubs, ["Sporting", "Sporting B"]);
    }

    #[test]
    fn finds_players_by_club_and_nation() {
        assert_eq!(search(&loaded(), &request("sporting")).total, 3);
        assert_eq!(search(&loaded(), &request("portugal")).total, 3);
        assert_eq!(search(&loaded(), &request("costa sporting")).total, 1);
    }

    #[test]
    fn reports_every_match_but_returns_a_limited_list() {
        let players = (0..PAGE_SIZE as u16 + 5).map(|i| sample("Silva", 200 - i, 50, 3)).collect();
        let many = prepare(String::new(), 0, players);
        let first = search(&many, &request("silva"));
        assert_eq!(first.total, PAGE_SIZE + 5);
        assert_eq!(first.players.len(), PAGE_SIZE);
        assert_eq!(first.players[0].current_ability, 200);

        let next = SearchRequest { offset: PAGE_SIZE, ..request("silva") };
        let second = search(&many, &next);
        assert_eq!(second.total, PAGE_SIZE + 5);
        assert_eq!(second.players.len(), 5);
        assert_eq!(second.players[0].current_ability, 200 - PAGE_SIZE as u16);
    }

    #[test]
    fn returns_nothing_past_the_last_page() {
        let past = SearchRequest { offset: 500, ..request("") };
        let result = search(&loaded(), &past);
        assert_eq!(result.total, 3);
        assert!(result.players.is_empty());
    }

    #[test]
    fn reads_the_last_saved_game() {
        let xml = "<record>\n\t<string id=\"value\" value=\"Bruno &amp; Co (v02)\"/>\n</record>\n";
        assert_eq!(parse_saved_name(xml).as_deref(), Some("Bruno & Co (v02)"));
        assert_eq!(parse_saved_name("<record/>"), None);
    }

    #[test]
    fn names_nations_and_leaves_unknown_codes_empty() {
        assert_eq!(nation_name(174), Some("Ucrânia"));
        assert_eq!(nation_name(187), Some("Argentina"));
        assert_eq!(nation_name(201), None);
    }

    #[test]
    fn labels_each_kind_of_save() {
        assert_eq!(save_kind("Benfica", Some("Benfica")), "latest");
        assert_eq!(save_kind("Auto Save (v02)", None), "auto");
        assert_eq!(save_kind("last save overwrite backup", None), "backup");
        assert_eq!(save_kind("Benfica", None), "save");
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
            let results = search(&loaded, &request(query)).total;
            println!("search {query:?}: {results} in {:?}", started.elapsed());
        }
        let filtered = SearchRequest {
            positions: vec![12],
            conditions: vec![
                ConditionRequest { stat: 2, at_least: true, value: 15 },
                ConditionRequest { stat: 38, at_least: true, value: 14 },
                ConditionRequest { stat: 48, at_least: false, value: 8 },
            ],
            sort: 2,
            ..request("")
        };
        let started = std::time::Instant::now();
        let result = search(&loaded, &filtered);
        println!("filtered: {} in {:?}", result.total, started.elapsed());
        for gender in [GenderFilter::Male, GenderFilter::Female, GenderFilter::All] {
            let shown = |query| search(&loaded, &SearchRequest { gender, ..request(query) }).total;
            println!("{gender:?}: {}, Olivia Smith: {}", shown(""), shown("olivia smith"));
        }
        let unknown = loaded.players.iter().filter(|entry| entry.player.gender.is_none()).count();
        println!("unknown gender: {unknown}");
        println!("top: {:?}", result.players.iter().take(5).map(|p| &p.name).collect::<Vec<_>>());
        let club = SearchRequest { club: "Benfica".into(), ..request("") };
        let result = search(&loaded, &club);
        println!("Benfica: {} {:?}", result.total, result.players.iter().take(5).map(|p| &p.name).collect::<Vec<_>>());
        let partial = SearchRequest { club: "benf".into(), ..request("") };
        println!("benf: {}", search(&loaded, &partial).total);
        println!("clubs: {}", loaded.clubs.len());
        let by_name = SearchRequest { sort: SORT_BY_NAME, descending: false, ..request("") };
        let started = std::time::Instant::now();
        println!("by name: {} in {:?}", search(&loaded, &by_name).total, started.elapsed());
    }

    #[test]
    fn finds_the_running_game() {
        // Informational: only meaningful with the game open.
        println!("game running: {}", game_is_running());
    }
}
