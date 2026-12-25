use std::any::Any;
use std::path::PathBuf;
use std::sync::Mutex;

use fm_live::memory::Memory;
use fm_live::protocol::{self, PROTOCOL_VERSION};
use fm_save::{ATTRIBUTE_COUNT, POSITION_COUNT};
use serde::{Deserialize, Serialize};

use crate::contract::{self, Layout, Values};
use crate::transfer::{self, Placement, Room, Team};
use crate::undo::{self, Change, ContractChange, Snapshot, TransferChange, UndoLog};

const STEAM_APP_ID: &str = "4530370";
const UNDO_FILE: &str = "com.brunovieira.fm27savetool/originals.json";
const BLOCK_LEN: usize = POSITION_COUNT + ATTRIBUTE_COUNT;
const MARKER_LEN: usize = 8;
/// Bytes that may differ from the save, for values training has changed.
const MATCH_TOLERANCE: usize = 24;
/// Live object offsets, counted from the start of the position ratings.
const ABILITY_OFFSET: u64 = 276;
const ABILITY_LEN: usize = 4;
const PEAK_ABILITY_OFFSET: u64 = 282;
const MAX_ABILITY: u16 = 200;
/// Code addresses of the game image start above this value.
const MIN_MARKER: u64 = 1 << 32;
const MAX_MARKER: u64 = 1 << 47;
const MARKER_ALIGN: u64 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveError {
    NotConnected,
    Outdated,
    NotFound,
    Ambiguous,
    Changed,
    GameOpen,
    NotInstalled,
    UndoFailed,
    NoContract,
    OnLoan,
    OtherGender,
    SameClub,
    ClubNotFound,
    NoRoom,
    CannotPause,
}

impl LiveError {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotConnected => "live_not_connected",
            Self::Outdated => "live_outdated",
            Self::NotFound => "live_not_found",
            Self::Ambiguous => "live_ambiguous",
            Self::Changed => "live_changed",
            Self::GameOpen => "live_game_open",
            Self::NotInstalled => "live_not_installed",
            Self::UndoFailed => "live_undo_failed",
            Self::NoContract => "live_no_contract",
            Self::OnLoan => "live_on_loan",
            Self::OtherGender => "live_other_gender",
            Self::SameClub => "live_same_club",
            Self::ClubNotFound => "live_club_not_found",
            Self::NoRoom => "live_no_room",
            Self::CannotPause => "live_cannot_pause",
        }
    }
}

/// On macOS the module runs inside the game and answers over a local socket.
#[cfg(target_os = "macos")]
mod mac {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::Duration;

    use super::{Link, LiveError, STEAM_APP_ID};

    const SOCKET_NAME: &str = "fm27-live.sock";
    const GAME_APP: &str = "Steam/steamapps/common/Football Manager 27/fm.app";
    const REPLY_TIMEOUT: Duration = Duration::from_secs(60);

    fn socket_path() -> PathBuf {
        std::env::temp_dir().join(SOCKET_NAME)
    }

    fn game_app() -> Option<PathBuf> {
        Some(dirs::data_dir()?.join(GAME_APP))
    }

    /// Starts the game through macOS with the module, leaving its files untouched.
    pub fn start_game(module: &Path) -> Result<(), LiveError> {
        let app = game_app().filter(|app| app.exists()).ok_or(LiveError::NotInstalled)?;
        if !module.exists() {
            return Err(LiveError::NotInstalled);
        }
        let socket = socket_path();
        let _ = std::fs::remove_file(&socket);
        let status = Command::new("/usr/bin/open")
            .arg("-n")
            .arg("--env")
            .arg(format!("DYLD_INSERT_LIBRARIES={}", module.display()))
            .arg("--env")
            .arg(format!("SteamAppId={STEAM_APP_ID}"))
            .arg("--env")
            .arg(format!("SteamGameId={STEAM_APP_ID}"))
            .arg("--env")
            .arg(format!("FM27_LIVE_SOCKET={}", socket.display()))
            .arg(app)
            .status();
        match status {
            Ok(status) if status.success() => Ok(()),
            _ => Err(LiveError::NotInstalled),
        }
    }

    pub struct SocketLink {
        writer: UnixStream,
        reader: BufReader<UnixStream>,
    }

    impl SocketLink {
        pub fn connect() -> Result<Self, LiveError> {
            let stream = UnixStream::connect(socket_path()).map_err(|_| LiveError::NotConnected)?;
            stream.set_read_timeout(Some(REPLY_TIMEOUT)).map_err(|_| LiveError::NotConnected)?;
            let reader = stream.try_clone().map_err(|_| LiveError::NotConnected)?;
            Ok(Self { writer: stream, reader: BufReader::new(reader) })
        }
    }

    impl Link for SocketLink {
        fn ask(&mut self, line: &str) -> Result<String, LiveError> {
            writeln!(self.writer, "{line}").map_err(|_| LiveError::NotConnected)?;
            let mut reply = String::new();
            self.reader.read_line(&mut reply).map_err(|_| LiveError::NotConnected)?;
            if reply.is_empty() {
                return Err(LiveError::NotConnected);
            }
            Ok(reply.trim().to_string())
        }
    }
}

#[cfg(target_os = "macos")]
pub use mac::start_game;

/// On Windows the app reads and changes the running game from outside, so the
/// game is started normally and the editor connects while it is open.
#[cfg(windows)]
pub fn start_game(_module: &std::path::Path) -> Result<(), LiveError> {
    if crate::game_pid().is_some() {
        return Ok(());
    }
    let status = std::process::Command::new("cmd")
        .args(["/C", "start", "", &format!("steam://rungameid/{STEAM_APP_ID}")])
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        _ => Err(LiveError::NotInstalled),
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn start_game(_module: &std::path::Path) -> Result<(), LiveError> {
    Err(LiveError::NotInstalled)
}

/// One request and its reply, in the module's text protocol.
trait Link {
    fn ask(&mut self, line: &str) -> Result<String, LiveError>;

    /// Stops the game until the returned value is dropped, where possible.
    fn pause(&mut self) -> Option<Box<dyn Any>> {
        None
    }
}

/// Answers requests here, with the protocol code the macOS module also runs.
struct ProtocolLink<M: Memory>(M);

impl<M: Memory> Link for ProtocolLink<M> {
    fn ask(&mut self, line: &str) -> Result<String, LiveError> {
        Ok(protocol::handle(&self.0, line))
    }

    fn pause(&mut self) -> Option<Box<dyn Any>> {
        self.0.pause()
    }
}

struct Client {
    link: Box<dyn Link>,
}

impl Client {
    #[cfg(target_os = "macos")]
    fn connect() -> Result<Self, LiveError> {
        Ok(Self { link: Box::new(mac::SocketLink::connect()?) })
    }

    #[cfg(windows)]
    fn connect() -> Result<Self, LiveError> {
        let memory = crate::game_pid()
            .and_then(fm_live::memory::ProcessMemory::open)
            .ok_or(LiveError::NotConnected)?;
        Ok(Self::over(memory))
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    fn connect() -> Result<Self, LiveError> {
        Err(LiveError::NotConnected)
    }

    #[cfg_attr(not(any(windows, test)), allow(dead_code))]
    fn over(memory: impl Memory + 'static) -> Self {
        Self { link: Box::new(ProtocolLink(memory)) }
    }

    fn ask(&mut self, line: &str) -> Result<String, LiveError> {
        self.link.ask(line)
    }

    fn read(&mut self, address: u64, len: usize) -> Result<Vec<u8>, LiveError> {
        let reply = self.ask(&format!("READ {address:x} {len}"))?;
        reply
            .strip_prefix("OK ")
            .and_then(fm_live::hex::decode)
            .filter(|bytes| bytes.len() == len)
            .ok_or(LiveError::Changed)
    }

    fn write(&mut self, address: u64, expected: &[u8], new: &[u8]) -> Result<(), LiveError> {
        let line = format!(
            "WRITE {address:x} {} {}",
            fm_live::hex::encode(expected),
            fm_live::hex::encode(new)
        );
        match self.ask(&line)?.as_str() {
            "OK" => Ok(()),
            _ => Err(LiveError::Changed),
        }
    }

    fn pid(&mut self) -> Result<String, LiveError> {
        parse_ping(&self.ask("PING")?)
    }
}

/// `OK <pid> <version>`. Modules from before versions existed send no version.
fn parse_ping(reply: &str) -> Result<String, LiveError> {
    let mut parts = reply.split_whitespace();
    let (Some("OK"), Some(pid)) = (parts.next(), parts.next()) else {
        return Err(LiveError::NotConnected);
    };
    match parts.next().and_then(|version| version.parse().ok()) {
        Some(PROTOCOL_VERSION) => Ok(pid.to_string()),
        _ => Err(LiveError::Outdated),
    }
}

pub fn check_connection() -> Result<(), LiveError> {
    Client::connect()?.pid().map(|_| ())
}

fn parse_address(text: &str) -> Option<u64> {
    u64::from_str_radix(text, 16).ok()
}

/// Live player objects start with a pointer into the game's image. Copies in
/// match snapshots do not, which is how the two are told apart.
fn is_object_marker(bytes: &[u8]) -> bool {
    let Ok(bytes) = <[u8; MARKER_LEN]>::try_from(bytes) else {
        return false;
    };
    let value = u64::from_le_bytes(bytes);
    (MIN_MARKER..MAX_MARKER).contains(&value) && value.is_multiple_of(MARKER_ALIGN)
}

/// `NEAR` replies list `address:differences`; the closest match must be unique.
fn pick_match(reply: &str) -> Result<u64, LiveError> {
    let mut hits: Vec<(usize, u64)> = reply
        .split_whitespace()
        .skip(2)
        .filter_map(|hit| {
            let (address, differences) = hit.split_once(':')?;
            Some((differences.parse().ok()?, parse_address(address)?))
        })
        .collect();
    hits.sort_unstable();
    match hits.as_slice() {
        [] => Err(LiveError::NotFound),
        [only] => Ok(only.1),
        [best, next, ..] if best.0 < next.0 => Ok(best.1),
        _ => Err(LiveError::Ambiguous),
    }
}

/// What was learned about one run of the game.
struct GameRun {
    pid: String,
    marker: Vec<u8>,
    contract_vtable: Option<Vec<u8>>,
}

/// Remembers the markers of the running game, which change on every launch,
/// and what the app changed in it.
pub struct LiveSession {
    game: Mutex<Option<GameRun>>,
    undo: Mutex<UndoLog>,
    undo_path: PathBuf,
}

impl LiveSession {
    pub fn load() -> Self {
        Self::with_log(dirs::data_dir().unwrap_or_default().join(UNDO_FILE))
    }

    fn with_log(undo_path: PathBuf) -> Self {
        let undo = Mutex::new(UndoLog::load(&undo_path));
        Self { game: Mutex::default(), undo, undo_path }
    }

    fn cached(&self, pid: &str) -> Option<Vec<u8>> {
        let session = self.game.lock().ok()?;
        session.as_ref().filter(|run| run.pid == pid).map(|run| run.marker.clone())
    }

    fn remember(&self, pid: String, marker: Vec<u8>) {
        if let Ok(mut session) = self.game.lock() {
            let contract_vtable = session
                .take()
                .filter(|run| run.pid == pid && run.marker == marker)
                .and_then(|run| run.contract_vtable);
            *session = Some(GameRun { pid, marker, contract_vtable });
        }
    }

    fn contract_vtable(&self, pid: &str) -> Option<Vec<u8>> {
        let session = self.game.lock().ok()?;
        session.as_ref().filter(|run| run.pid == pid).and_then(|run| run.contract_vtable.clone())
    }

    fn remember_contract(&self, pid: &str, vtable: Vec<u8>) {
        if let Ok(mut session) = self.game.lock() {
            if let Some(run) = session.as_mut().filter(|run| run.pid == pid) {
                run.contract_vtable = Some(vtable);
            }
        }
    }

    /// Stored before the game is touched, so an edit is never left without its
    /// original, even if the app closes straight after.
    fn record(&self, pid: &str, marker: &[u8], change: Change) -> Result<(), LiveError> {
        let mut log = self.undo.lock().map_err(|_| LiveError::UndoFailed)?;
        if log.pid != pid || log.marker != marker {
            *log = UndoLog::for_game(pid.to_string(), marker.to_vec());
        }
        log.record(change);
        log.save(&self.undo_path).map_err(|_| LiveError::UndoFailed)
    }

    /// The log of this game, which is empty after the game was restarted.
    fn pending(&self, pid: &str) -> (Vec<u8>, Vec<Change>) {
        match self.undo.lock() {
            Ok(log) if log.pid == pid => (log.marker.clone(), log.changes.clone()),
            _ => (Vec::new(), Vec::new()),
        }
    }

    fn log(&self) -> Result<UndoLog, LiveError> {
        self.undo.lock().map(|log| log.clone()).map_err(|_| LiveError::UndoFailed)
    }

    /// Puts the log back as it was, after a change that was not made.
    fn reset_log(&self, before: UndoLog) {
        if let Ok(mut log) = self.undo.lock() {
            *log = before;
            let _ = log.save(&self.undo_path);
        }
    }

    fn forget(&self, address: u64) {
        if let Ok(mut log) = self.undo.lock() {
            log.forget(address);
            // A leftover entry only repeats a restore that changes nothing.
            let _ = log.save(&self.undo_path);
        }
    }
}

/// Other objects can hold a copy of a player's ratings after a pointer too,
/// such as those the game keeps for the manager's own squad. Only a player
/// object has valid abilities at the right place.
fn learn_marker(client: &mut Client, block: &[u8]) -> Result<Vec<u8>, LiveError> {
    let reply = client.ask(&format!("FIND {} 0", fm_live::hex::encode(block)))?;
    for address in reply.split_whitespace().skip(2).filter_map(parse_address) {
        let marker = client.read(address - MARKER_LEN as u64, MARKER_LEN)?;
        if is_object_marker(&marker) && read_abilities(client, address).is_ok() {
            return Ok(marker);
        }
    }
    Err(LiveError::NotFound)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveContract {
    address: String,
    /// How many bonuses and clauses fit without the game making room.
    capacity: usize,
    /// The contract type's code, shown but not edited.
    kind: u8,
    #[serde(flatten)]
    values: Values,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePlayer {
    address: String,
    positions: Vec<u8>,
    attributes: Vec<u8>,
    current_ability: u16,
    potential_ability: u16,
    /// Missing for players without a contract, or when the object does not
    /// look like a contract.
    contract: Option<LiveContract>,
}

impl LivePlayer {
    fn new(address: u64, state: &Snapshot) -> Self {
        Self {
            address: format!("{address:x}"),
            positions: state.block[..POSITION_COUNT].to_vec(),
            attributes: state.block[POSITION_COUNT..].to_vec(),
            current_ability: state.current,
            potential_ability: state.potential,
            contract: None,
        }
    }
}

/// A contract in the running game, as read just now.
struct FoundContract {
    address: u64,
    layout: Layout,
    values: Values,
}

impl FoundContract {
    fn view(&self) -> LiveContract {
        LiveContract {
            address: format!("{:x}", self.address),
            capacity: self.layout.capacity(),
            kind: self.layout.kind,
            values: self.values.clone(),
        }
    }
}

fn read_u64(client: &mut Client, address: u64) -> Result<u64, LiveError> {
    let bytes = client.read(address, 8)?;
    Ok(u64::from_le_bytes(bytes.try_into().map_err(|_| LiveError::Changed)?))
}

fn read_contract_at(client: &mut Client, address: u64) -> Result<FoundContract, LiveError> {
    let layout = Layout::read(&client.read(address, contract::LEN)?).ok_or(LiveError::Changed)?;
    let count = layout.clause_count();
    let clauses = if count == 0 {
        Vec::new()
    } else {
        contract::read_clauses(&client.read(layout.clauses_begin, count * contract::CLAUSE_LEN)?)
    };
    let values = layout.values(clauses);
    Ok(FoundContract { address, layout, values })
}

fn points_to_object(client: &mut Client, address: u64) -> bool {
    address != 0 && client.read(address, MARKER_LEN).is_ok_and(|vtable| is_object_marker(&vtable))
}

/// The first contract seen in a run teaches the contract vtable: it must
/// itself look like one, and point to a person and a club. The club can differ
/// from the save, for reserve teams, loans and transfers since. Later
/// contracts must share the vtable.
fn read_contract(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
) -> Result<FoundContract, LiveError> {
    let address = read_u64(client, player + contract::POINTER_OFFSET)?;
    if address == 0 {
        return Err(LiveError::NotFound);
    }
    let found = read_contract_at(client, address)?;
    match session.contract_vtable(pid) {
        Some(vtable) if vtable == found.layout.vtable => Ok(found),
        Some(_) => Err(LiveError::Changed),
        None => {
            let linked = points_to_object(client, found.layout.person)
                && points_to_object(client, found.layout.club);
            if !is_object_marker(&found.layout.vtable) || !linked {
                return Err(LiveError::NotFound);
            }
            session.remember_contract(pid, found.layout.vtable.clone());
            Ok(found)
        }
    }
}

fn read_abilities(client: &mut Client, address: u64) -> Result<(u16, u16), LiveError> {
    let bytes = client.read(address + ABILITY_OFFSET, ABILITY_LEN)?;
    let current = u16::from_le_bytes([bytes[0], bytes[1]]);
    let potential = u16::from_le_bytes([bytes[2], bytes[3]]);
    if current == 0 || current > MAX_ABILITY || potential == 0 || potential > MAX_ABILITY {
        return Err(LiveError::Changed);
    }
    Ok((current, potential))
}

fn read_state(client: &mut Client, address: u64) -> Result<Snapshot, LiveError> {
    let block = client.read(address, BLOCK_LEN)?;
    let (current, potential) = read_abilities(client, address)?;
    let peak = client.read(address + PEAK_ABILITY_OFFSET, 1)?[0];
    Ok(Snapshot { block, current, potential, peak })
}

fn has_marker(client: &mut Client, address: u64, marker: &[u8]) -> bool {
    client.read(address - MARKER_LEN as u64, MARKER_LEN).is_ok_and(|found| found == marker)
}

fn write_state(
    client: &mut Client,
    address: u64,
    from: &Snapshot,
    to: &Snapshot,
) -> Result<(), LiveError> {
    if from.block != to.block {
        client.write(address, &from.block, &to.block)?;
    }
    if (from.current, from.potential) != (to.current, to.potential) {
        client.write(
            address + ABILITY_OFFSET,
            &ability_bytes(from.current, from.potential),
            &ability_bytes(to.current, to.potential),
        )?;
    }
    if from.peak != to.peak {
        client.write(address + PEAK_ABILITY_OFFSET, &[from.peak], &[to.peak])?;
    }
    Ok(())
}

/// Finds a player in the running game and returns what the game holds now. An
/// edited player is reached through the log, because many edits can leave it
/// too far from the save. Otherwise the values in the save are used, and the
/// candidates are the known fallbacks for the marker.
pub fn locate(
    session: &LiveSession,
    key: &str,
    block: &[u8],
    candidates: &[Vec<u8>],
) -> Result<LivePlayer, LiveError> {
    locate_with(&mut Client::connect()?, session, key, block, candidates)
}

fn locate_with(
    client: &mut Client,
    session: &LiveSession,
    key: &str,
    block: &[u8],
    candidates: &[Vec<u8>],
) -> Result<LivePlayer, LiveError> {
    let pid = client.pid()?;
    let marker = match session.cached(&pid) {
        Some(marker) => marker,
        None => {
            let learned = std::iter::once(block)
                .chain(candidates.iter().map(Vec::as_slice))
                .find_map(|pattern| learn_marker(client, pattern).ok())
                .ok_or(LiveError::NotFound)?;
            session.remember(pid.clone(), learned.clone());
            learned
        }
    };
    let (_, changes) = session.pending(&pid);
    let known = changes.iter().find(|change| change.key == key).map(|change| change.address);
    let address = match known.filter(|address| has_marker(client, *address, &marker)) {
        Some(address) => address,
        None => pick_match(&client.ask(&format!(
            "NEAR {} {} {MATCH_TOLERANCE}",
            fm_live::hex::encode(&marker),
            fm_live::hex::encode(block)
        ))?)?,
    };
    let mut player = LivePlayer::new(address, &read_state(client, address)?);
    player.contract = read_contract(client, session, &pid, address).ok().map(|found| found.view());
    Ok(player)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveEdit {
    key: String,
    name: String,
    address: String,
    before: Vec<u8>,
    after: Vec<u8>,
    current_before: u16,
    potential_before: u16,
    current_after: u16,
    potential_after: u16,
    #[serde(default)]
    contract: Option<ContractEdit>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractEdit {
    address: String,
    before: Values,
    after: Values,
}

/// The writes that take a contract from what the game holds to `target`.
fn contract_writes(
    client: &mut Client,
    found: &FoundContract,
    target: &Values,
) -> Result<Vec<contract::Write>, LiveError> {
    if !contract::is_valid_change(&found.layout, target) {
        return Err(LiveError::Changed);
    }
    let added = target.clauses.len().saturating_sub(found.values.clauses.len());
    let spare = if added == 0 {
        Vec::new()
    } else {
        client.read(found.layout.clauses_end, added * contract::CLAUSE_LEN)?
    };
    contract::writes(found.address, &found.layout, &found.values, target, &spare)
        .ok_or(LiveError::Changed)
}

fn apply_writes(client: &mut Client, writes: &[contract::Write]) -> Result<(), LiveError> {
    writes.iter().try_for_each(|write| client.write(write.address, &write.expected, &write.new))
}

fn ability_bytes(current: u16, potential: u16) -> [u8; ABILITY_LEN] {
    let (a, b) = (current.to_le_bytes(), potential.to_le_bytes());
    [a[0], a[1], b[0], b[1]]
}

/// Applies an edit, refusing it if the game no longer holds the old values or
/// the object at that address is no longer a player.
pub fn apply(session: &LiveSession, edit: &LiveEdit) -> Result<(), LiveError> {
    apply_with(&mut Client::connect()?, session, edit)
}

fn apply_with(
    client: &mut Client,
    session: &LiveSession,
    edit: &LiveEdit,
) -> Result<(), LiveError> {
    let address = parse_address(&edit.address).ok_or(LiveError::Changed)?;
    let valid_lengths = edit.before.len() == BLOCK_LEN && edit.after.len() == BLOCK_LEN;
    let valid_abilities = (1..=edit.potential_after).contains(&edit.current_after)
        && edit.potential_after <= MAX_ABILITY;
    if !valid_lengths || !valid_abilities {
        return Err(LiveError::Changed);
    }
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    if !has_marker(client, address, &marker) {
        return Err(LiveError::Changed);
    }
    let contract_edit = match &edit.contract {
        Some(change) if change.before != change.after => {
            let found = read_contract(client, session, &pid, address)?;
            let expected = parse_address(&change.address).ok_or(LiveError::Changed)?;
            if found.address != expected || found.values != change.before {
                return Err(LiveError::Changed);
            }
            let writes = contract_writes(client, &found, &change.after)?;
            let record = ContractChange {
                address: found.address,
                vtable: found.layout.vtable,
                original: found.values,
                applied: change.after.clone(),
            };
            Some((record, writes))
        }
        _ => None,
    };
    let live = read_state(client, address)?;
    let expected = Snapshot {
        block: edit.before.clone(),
        current: edit.current_before,
        potential: edit.potential_before,
        peak: live.peak,
    };
    if live != expected {
        return Err(LiveError::Changed);
    }
    let abilities_changed =
        (edit.current_before, edit.potential_before) != (edit.current_after, edit.potential_after);
    let peak = match u8::try_from(edit.current_after) {
        Ok(current) if abilities_changed => live.peak.max(current),
        _ => live.peak,
    };
    let after = Snapshot {
        block: edit.after.clone(),
        current: edit.current_after,
        potential: edit.potential_after,
        peak,
    };
    let (contract, writes) = contract_edit.unzip();
    let change = Change {
        key: edit.key.clone(),
        name: edit.name.clone(),
        address,
        original: live.clone(),
        applied: after.clone(),
        contract,
        transfer: None,
    };
    session.record(&pid, &marker, change)?;
    write_state(client, address, &live, &after)?;
    apply_writes(client, &writes.unwrap_or_default())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferRequest {
    pub key: String,
    pub name: String,
    pub address: String,
    /// The id of the new club's main team, as in the save.
    pub team: u32,
}

fn read_date(client: &mut Client, address: u64) -> Result<[u8; contract::DATE_LEN], LiveError> {
    let bytes = client.read(address, contract::DATE_LEN)?;
    bytes.try_into().map_err(|_| LiveError::Changed)
}

fn read_team(client: &mut Client, address: u64, vtable: &[u8]) -> Result<Team, LiveError> {
    let object = client.read(address, transfer::TEAM_LEN)?;
    let mut team = Team::read(address, &object)
        .filter(|team| team.vtable == vtable)
        .ok_or(LiveError::Changed)?;
    if team.room() > 0 {
        team.buffer = client.read(team.begin, team.room() * MARKER_LEN)?;
    }
    Ok(team)
}

/// Where the player is now. The contract must be the player's own and with the
/// club of the player's team, which leaves out loans and free agents.
fn read_placement(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
) -> Result<(Placement, Team, u64), LiveError> {
    let found = read_contract(client, session, pid, player).map_err(|_| LiveError::NoContract)?;
    if found.layout.person != player + transfer::PLAYER_PERSON_OFFSET {
        return Err(LiveError::NoContract);
    }
    let address = read_u64(client, player - transfer::PLAYER_TEAM_OFFSET)?;
    if address == 0 {
        return Err(LiveError::NoContract);
    }
    let contract_team = found.layout.club;
    let vtable = client.read(contract_team, MARKER_LEN)?;
    if !is_object_marker(&vtable) {
        return Err(LiveError::Changed);
    }
    let team = read_team(client, address, &vtable)?;
    let contracted = read_team(client, contract_team, &vtable)?;
    let second = read_u64(client, found.address + contract::SECOND_CLUB_OFFSET)?;
    if contracted.club != team.club || second != contract_team {
        return Err(LiveError::OnLoan);
    }
    let placement = Placement {
        team: address,
        contract_team,
        contract_joined: read_date(client, found.address + contract::JOINED_OFFSET as u64)?,
        player_joined: read_date(client, player + transfer::PLAYER_JOINED_OFFSET)?,
    };
    Ok((placement, team, found.address))
}

/// The team with this id. The save's id must lead to one main team only.
fn find_team(client: &mut Client, vtable: &[u8], id: u32) -> Result<Team, LiveError> {
    let reply = client.ask(&format!(
        "NEAR {} {} 0",
        fm_live::hex::encode(vtable),
        fm_live::hex::encode(&id.to_le_bytes())
    ))?;
    let address = pick_match(&reply).map_err(|_| LiveError::ClubNotFound)?;
    read_team(client, address - transfer::TEAM_ID_OFFSET as u64, vtable)
        .ok()
        .filter(Team::is_main)
        .ok_or(LiveError::ClubNotFound)
}

fn is_female(client: &mut Client, player: u64) -> Result<bool, LiveError> {
    let flags = client.read(player + transfer::PLAYER_FLAGS_OFFSET, 1)?;
    Ok(flags[0] & transfer::FEMALE_FLAG != 0)
}

/// Every player of a donor must point back to it. A team object the game no
/// longer uses would not pass, and its list may belong to something else.
fn is_in_use(client: &mut Client, team: &Team) -> bool {
    let players = team.players();
    !players.is_empty()
        && players.iter().all(|player| {
            let link = player + transfer::PLAYER_START_OFFSET - transfer::PLAYER_TEAM_OFFSET;
            read_u64(client, link).is_ok_and(|owner| owner == team.address)
        })
}

/// The team with the fewest players that can trade lists with `to`.
fn find_donor(client: &mut Client, from: &Team, to: &Team) -> Result<Team, LiveError> {
    let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&to.vtable)))?;
    let mut donors: Vec<Team> = Vec::new();
    for address in reply.split_whitespace().skip(2).filter_map(parse_address) {
        if address == from.address || address == to.address {
            continue;
        }
        let Ok(object) = client.read(address, transfer::TEAM_LEN) else {
            continue;
        };
        let team = Team::read(address, &object);
        donors.extend(team.filter(|team| team.count() > 0 && transfer::can_donate(team, to)));
    }
    donors.sort_by_key(|team| (team.count(), team.room()));
    for donor in donors {
        let donor = read_team(client, donor.address, &to.vtable);
        if let Some(donor) = donor.ok().filter(|donor| is_in_use(client, donor)) {
            return Ok(donor);
        }
    }
    Err(LiveError::NoRoom)
}

/// Every write that takes a player to `target`, from what the game holds now.
fn transfer_writes(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
    target: &Placement,
    donor: Option<u64>,
) -> Result<Vec<contract::Write>, LiveError> {
    let (now, from, contract_address) = read_placement(client, session, pid, player)?;
    let to = read_team(client, target.team, &from.vtable)?;
    let donor = donor.map(|address| read_team(client, address, &from.vtable)).transpose()?;
    let start = player - transfer::PLAYER_START_OFFSET;
    let mut writes =
        transfer::list_writes(start, &from, &to, donor.as_ref()).ok_or(LiveError::Changed)?;
    let mut link = |address: u64, expected: &[u8], new: &[u8]| {
        if expected != new {
            writes.push(contract::Write { address, expected: expected.to_vec(), new: new.to_vec() });
        }
    };
    let (old, new) = (now.contract_team.to_le_bytes(), target.contract_team.to_le_bytes());
    link(player - transfer::PLAYER_TEAM_OFFSET, &now.team.to_le_bytes(), &target.team.to_le_bytes());
    link(contract_address + contract::CLUB_OFFSET as u64, &old, &new);
    link(contract_address + contract::SECOND_CLUB_OFFSET, &old, &new);
    let joined = contract_address + contract::JOINED_OFFSET as u64;
    link(joined, &now.contract_joined, &target.contract_joined);
    link(player + transfer::PLAYER_JOINED_OFFSET, &now.player_joined, &target.player_joined);
    Ok(writes)
}

/// Makes every write or none: a refused one undoes those before it.
fn apply_all(client: &mut Client, writes: &[contract::Write]) -> Result<(), LiveError> {
    for (done, write) in writes.iter().enumerate() {
        if let Err(error) = client.write(write.address, &write.expected, &write.new) {
            for write in writes[..done].iter().rev() {
                let _ = client.write(write.address, &write.new, &write.expected);
            }
            return Err(error);
        }
    }
    Ok(())
}

/// Moves a player with the game stopped. The slow searches come first, and
/// everything is read again once nothing can change it.
fn move_player(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
    target: &Placement,
) -> Result<(), LiveError> {
    let (_, from, _) = read_placement(client, session, pid, player)?;
    let to = read_team(client, target.team, &from.vtable)?;
    let donor = match transfer::room_without_donor(&from, &to) {
        Some(Room::Own | Room::Origin) => None,
        _ => Some(find_donor(client, &from, &to)?.address),
    };
    let _paused = client.link.pause().ok_or(LiveError::CannotPause)?;
    let writes = transfer_writes(client, session, pid, player, target, donor)?;
    apply_all(client, &writes)
}

/// Moves a player to a club's main team, keeping the contract.
pub fn transfer(
    session: &LiveSession,
    request: &TransferRequest,
    today: contract::Date,
) -> Result<(), LiveError> {
    transfer_with(&mut Client::connect()?, session, request, today)
}

/// Checks a transfer without changing anything.
fn prepare_transfer(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
    team: u32,
    today: contract::Date,
) -> Result<(Placement, Placement), LiveError> {
    let (original, from, _) = read_placement(client, session, pid, player)?;
    let to = find_team(client, &from.vtable, team)?;
    if to.club == from.club {
        return Err(LiveError::SameClub);
    }
    if let Some(first) = to.players().first() {
        let teammate = first + transfer::PLAYER_START_OFFSET;
        if is_female(client, teammate)? != is_female(client, player)? {
            return Err(LiveError::OtherGender);
        }
    }
    let applied = Placement {
        team: to.address,
        contract_team: to.address,
        contract_joined: today.over(original.contract_joined),
        player_joined: today.over(original.player_joined),
    };
    Ok((original, applied))
}

fn transfer_with(
    client: &mut Client,
    session: &LiveSession,
    request: &TransferRequest,
    today: contract::Date,
) -> Result<(), LiveError> {
    let player = parse_address(&request.address).ok_or(LiveError::Changed)?;
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    if !has_marker(client, player, &marker) {
        return Err(LiveError::Changed);
    }
    let (original, applied) =
        prepare_transfer(client, session, &pid, player, request.team, today)?;
    let state = read_state(client, player)?;
    let change = Change {
        key: request.key.clone(),
        name: request.name.clone(),
        address: player,
        original: state.clone(),
        applied: state,
        contract: None,
        transfer: Some(TransferChange { original, applied }),
    };
    let before = session.log()?;
    session.record(&pid, &marker, change)?;
    move_player(client, session, &pid, player, &applied).inspect_err(|_| session.reset_log(before))
}

/// Takes a player back to the first club. An arrival date changed since then
/// stays as it is.
fn restore_transfer(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
    change: &TransferChange,
) -> Result<(), LiveError> {
    let (now, _, _) = read_placement(client, session, pid, player)?;
    let kept = |now, applied, original| if now == applied { original } else { now };
    let (applied, original) = (&change.applied, &change.original);
    let target = Placement {
        contract_joined: kept(now.contract_joined, applied.contract_joined, original.contract_joined),
        player_joined: kept(now.player_joined, applied.player_joined, original.player_joined),
        ..*original
    };
    move_player(client, session, pid, player, &target)
}

/// Whether the player must still go back. Fails when the game has moved the
/// player somewhere else since.
fn needs_move(client: &mut Client, player: u64, change: &TransferChange) -> Result<bool, LiveError> {
    let team = read_u64(client, player - transfer::PLAYER_TEAM_OFFSET)?;
    if team == change.applied.team {
        Ok(true)
    } else if team == change.original.team {
        Ok(false)
    } else {
        Err(LiveError::Changed)
    }
}

#[derive(Debug, Serialize)]
pub struct LiveChange {
    key: String,
    name: String,
    address: String,
}

/// The players changed in the running game. Process ids get reused, so the
/// marker confirms that the log still belongs to this run.
pub fn changes(session: &LiveSession) -> Vec<LiveChange> {
    Client::connect().map_or_else(|_| Vec::new(), |mut client| changes_with(&mut client, session))
}

fn changes_with(client: &mut Client, session: &LiveSession) -> Vec<LiveChange> {
    let Ok(pid) = client.pid() else {
        return Vec::new();
    };
    let (marker, changes) = session.pending(&pid);
    if !changes.iter().any(|change| has_marker(client, change.address, &marker)) {
        return Vec::new();
    }
    session.remember(pid, marker);
    changes
        .into_iter()
        .map(|change| LiveChange {
            key: change.key,
            name: change.name,
            address: format!("{:x}", change.address),
        })
        .collect()
}

#[derive(Debug, Serialize)]
pub struct RestoredPlayer {
    key: String,
    #[serde(flatten)]
    player: LivePlayer,
}

#[derive(Debug, Default, Serialize)]
pub struct RestoreResult {
    restored: Vec<RestoredPlayer>,
    failed: usize,
}

/// The writes that put an edited contract back. The player must still point
/// to the same object, and the object must still be a contract.
fn contract_restore_writes(
    client: &mut Client,
    player: u64,
    change: &ContractChange,
) -> Result<Vec<contract::Write>, LiveError> {
    if read_u64(client, player + contract::POINTER_OFFSET)? != change.address {
        return Err(LiveError::Changed);
    }
    let found = read_contract_at(client, change.address)?;
    if found.layout.vtable != change.vtable {
        return Err(LiveError::Changed);
    }
    let target = contract::restored(&change.original, &change.applied, &found.values);
    contract_writes(client, &found, &target)
}

fn restore_change(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    change: &Change,
    marker: &[u8],
) -> Result<Snapshot, LiveError> {
    if !has_marker(client, change.address, marker) {
        return Err(LiveError::Changed);
    }
    let live = read_state(client, change.address)?;
    let target = undo::restored(change, &live).ok_or(LiveError::Changed)?;
    let contract = match &change.contract {
        Some(contract) => contract_restore_writes(client, change.address, contract)?,
        None => Vec::new(),
    };
    let moved = match &change.transfer {
        Some(transfer) if needs_move(client, change.address, transfer)? => Some(transfer),
        _ => None,
    };
    write_state(client, change.address, &live, &target)?;
    apply_writes(client, &contract)?;
    if let Some(transfer) = moved {
        restore_transfer(client, session, pid, change.address, transfer)?;
    }
    Ok(target)
}

/// Puts back one player, or every changed player when no address is given.
/// A player that cannot be restored stays in the log and is counted as failed.
pub fn restore(session: &LiveSession, address: Option<&str>) -> Result<RestoreResult, LiveError> {
    restore_with(&mut Client::connect()?, session, address)
}

fn restore_with(
    client: &mut Client,
    session: &LiveSession,
    address: Option<&str>,
) -> Result<RestoreResult, LiveError> {
    let only = address.map(|text| parse_address(text).ok_or(LiveError::Changed)).transpose()?;
    let pid = client.pid()?;
    let (marker, changes) = session.pending(&pid);
    let mut result = RestoreResult::default();
    for change in changes.iter().filter(|change| only.is_none_or(|only| only == change.address)) {
        match restore_change(client, session, &pid, change, &marker) {
            Ok(target) => {
                session.forget(change.address);
                result.restored.push(RestoredPlayer {
                    key: change.key.clone(),
                    player: LivePlayer::new(change.address, &target),
                });
            }
            Err(_) => result.failed += 1,
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::tests::{clause, object as contract_object};
    use fm_live::memory::Region;
    use crate::transfer::tests::team_object;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::Arc;

    #[test]
    fn tells_objects_from_snapshots() {
        assert!(is_object_marker(&0x1_654f_cbb8u64.to_le_bytes()));
        assert!(!is_object_marker(&0x0100_0000_0000_0000u64.to_le_bytes()));
        assert!(!is_object_marker(&0u64.to_le_bytes()));
        assert!(!is_object_marker(&0x1_654f_cbb9u64.to_le_bytes()));
    }

    #[test]
    fn accepts_only_the_current_module() {
        let current = format!("OK 7324 {PROTOCOL_VERSION}");
        assert_eq!(parse_ping(&current), Ok("7324".to_string()));
        assert_eq!(parse_ping("OK 7324"), Err(LiveError::Outdated));
        assert_eq!(parse_ping("OK 7324 0"), Err(LiveError::Outdated));
        assert_eq!(parse_ping("ERR request"), Err(LiveError::NotConnected));
    }

    #[test]
    fn takes_the_closest_match() {
        assert_eq!(pick_match("NEAR 2 1000:0 2000:3"), Ok(0x1000));
        assert_eq!(pick_match("NEAR 1 2000:3"), Ok(0x2000));
    }

    #[test]
    fn refuses_tied_or_missing_matches() {
        assert_eq!(pick_match("NEAR 2 1000:3 2000:3"), Err(LiveError::Ambiguous));
        assert_eq!(pick_match("NEAR 0"), Err(LiveError::NotFound));
    }

    #[test]
    fn stores_abilities_in_game_order() {
        assert_eq!(ability_bytes(146, 155), [146, 0, 155, 0]);
    }

    const OBJECT_LEN: u64 = 512;
    const FIRST_PLAYER: u64 = 0x1_0000;
    const SECOND_PLAYER: u64 = FIRST_PLAYER + OBJECT_LEN;
    const MARKER: [u8; MARKER_LEN] = 0x1_654f_cbb8u64.to_le_bytes();

    /// The game's memory, served through the module's own protocol code.
    struct FakeGame {
        bytes: Mutex<Vec<u8>>,
        can_pause: AtomicBool,
        /// Writes to this address fail.
        broken: AtomicU64,
    }

    impl Memory for FakeGame {
        fn data_regions(&self) -> Vec<Region> {
            let len = self.bytes.lock().unwrap().len() as u64;
            vec![Region { start: FIRST_PLAYER - MARKER_LEN as u64, len }]
        }

        fn read(&self, address: u64, buffer: &mut [u8]) -> bool {
            let Some(start) = address.checked_sub(self.data_regions()[0].start) else {
                return false;
            };
            let start = start as usize;
            match self.bytes.lock().unwrap().get(start..start + buffer.len()) {
                Some(source) => {
                    buffer.copy_from_slice(source);
                    true
                }
                None => false,
            }
        }

        fn write(&self, address: u64, bytes: &[u8]) -> bool {
            if address == self.broken.load(Ordering::Relaxed) {
                return false;
            }
            let start = (address - self.data_regions()[0].start) as usize;
            self.bytes.lock().unwrap()[start..start + bytes.len()].copy_from_slice(bytes);
            true
        }
    }

    impl FakeGame {
        fn new(bytes: Vec<u8>) -> Arc<Self> {
            let bytes = Mutex::new(bytes);
            Arc::new(Self { bytes, can_pause: AtomicBool::new(true), broken: AtomicU64::new(0) })
        }

        fn value(&self, address: u64) -> u8 {
            let mut byte = [0];
            self.read(address, &mut byte);
            byte[0]
        }

        fn set(&self, address: u64, value: u8) {
            self.write(address, &[value]);
        }
    }

    fn game() -> Arc<FakeGame> {
        let mut bytes = vec![0; 2 * OBJECT_LEN as usize + MARKER_LEN];
        for (player, start) in [0usize, OBJECT_LEN as usize].into_iter().enumerate() {
            bytes[start..start + MARKER_LEN].copy_from_slice(&MARKER);
            let block = start + MARKER_LEN;
            for (i, byte) in bytes[block..block + BLOCK_LEN].iter_mut().enumerate() {
                *byte = 20 + (i * (player + 2)) as u8;
            }
            bytes[block + ABILITY_OFFSET as usize..][..ABILITY_LEN]
                .copy_from_slice(&ability_bytes(150, 160));
            bytes[block + PEAK_ABILITY_OFFSET as usize] = 150;
        }
        FakeGame::new(bytes)
    }

    /// The test keeps its own handle on the game to check what changed.
    struct Shared(Arc<FakeGame>);

    impl Memory for Shared {
        fn pause(&self) -> Option<Box<dyn Any>> {
            self.0.can_pause.load(Ordering::Relaxed).then(|| Box::new(()) as Box<dyn Any>)
        }

        fn data_regions(&self) -> Vec<Region> {
            self.0.data_regions()
        }

        fn read(&self, address: u64, buffer: &mut [u8]) -> bool {
            self.0.read(address, buffer)
        }

        fn write(&self, address: u64, bytes: &[u8]) -> bool {
            self.0.write(address, bytes)
        }
    }

    fn connect(game: &Arc<FakeGame>) -> Client {
        Client::over(Shared(Arc::clone(game)))
    }

    fn session_in(folder: &tempfile::TempDir, client: &mut Client) -> LiveSession {
        let session = LiveSession::with_log(folder.path().join("originals.json"));
        session.remember(client.pid().unwrap(), MARKER.to_vec());
        session
    }

    fn edit(game: &FakeGame, address: u64, index: usize, value: u8, current: u16) -> LiveEdit {
        let mut before = vec![0; BLOCK_LEN];
        game.read(address, &mut before);
        let mut abilities = [0; ABILITY_LEN];
        game.read(address + ABILITY_OFFSET, &mut abilities);
        let current_before = u16::from_le_bytes([abilities[0], abilities[1]]);
        let mut after = before.clone();
        after[index] = value;
        LiveEdit {
            key: format!("player-{address:x}"),
            name: "Otamendi".into(),
            address: format!("{address:x}"),
            before,
            after,
            current_before,
            potential_before: 160,
            current_after: current,
            potential_after: 160,
            contract: None,
        }
    }

    #[test]
    fn writes_the_original_before_touching_the_game() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        apply_with(&mut client, &session, &edit(&game, FIRST_PLAYER, 20, 99, 155)).unwrap();
        assert_eq!(game.value(FIRST_PLAYER + 20), 99);
        let log = UndoLog::load(&folder.path().join("originals.json"));
        assert_eq!(log.changes[0].original.current, 150);
        assert_eq!(log.changes[0].original.block[20], 20 + 40);
    }

    #[test]
    fn leaves_no_record_when_the_game_changed_first() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let stale = edit(&game, FIRST_PLAYER, 20, 99, 150);
        game.set(FIRST_PLAYER + 21, 1);
        assert_eq!(apply_with(&mut client, &session, &stale), Err(LiveError::Changed));
        assert!(changes_with(&mut client, &session).is_empty());
        assert_eq!(game.value(FIRST_PLAYER + 20), 20 + 40);
    }

    #[test]
    fn restores_one_player_with_abilities_and_peak() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        apply_with(&mut client, &session, &edit(&game, FIRST_PLAYER, 20, 99, 158)).unwrap();
        apply_with(&mut client, &session, &edit(&game, SECOND_PLAYER, 20, 99, 150)).unwrap();
        assert_eq!(game.value(FIRST_PLAYER + PEAK_ABILITY_OFFSET), 158);
        let only = format!("{FIRST_PLAYER:x}");
        let result = restore_with(&mut client, &session, Some(&only)).unwrap();
        assert_eq!((result.restored.len(), result.failed), (1, 0));
        assert_eq!(game.value(FIRST_PLAYER + 20), 20 + 40);
        assert_eq!(game.value(FIRST_PLAYER + ABILITY_OFFSET), 150);
        assert_eq!(game.value(FIRST_PLAYER + PEAK_ABILITY_OFFSET), 150);
        assert_eq!(game.value(SECOND_PLAYER + 20), 99);
        assert_eq!(changes_with(&mut client, &session).len(), 1);
    }

    #[test]
    fn restores_everyone_and_clears_the_log() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        apply_with(&mut client, &session, &edit(&game, FIRST_PLAYER, 20, 99, 150)).unwrap();
        apply_with(&mut client, &session, &edit(&game, SECOND_PLAYER, 20, 99, 150)).unwrap();
        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (2, 0));
        assert_eq!(game.value(FIRST_PLAYER + 20), 20 + 40);
        assert_eq!(game.value(SECOND_PLAYER + 20), 20 + 60);
        assert!(changes_with(&mut client, &session).is_empty());
        assert!(UndoLog::load(&folder.path().join("originals.json")).changes.is_empty());
    }

    #[test]
    fn keeps_a_player_that_is_no_longer_in_memory() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        apply_with(&mut client, &session, &edit(&game, FIRST_PLAYER, 20, 99, 150)).unwrap();
        apply_with(&mut client, &session, &edit(&game, SECOND_PLAYER, 20, 99, 150)).unwrap();
        for i in 0..BLOCK_LEN as u64 {
            game.set(FIRST_PLAYER + i, 3);
        }
        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (1, 1));
        assert_eq!(game.value(FIRST_PLAYER + 20), 3);
        assert_eq!(changes_with(&mut client, &session).len(), 1);
    }

    #[test]
    fn survives_the_app_closing() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        apply_with(&mut client, &session, &edit(&game, FIRST_PLAYER, 20, 99, 150)).unwrap();
        drop(session);
        let reopened = LiveSession::with_log(folder.path().join("originals.json"));
        assert_eq!(changes_with(&mut client, &reopened).len(), 1);
        let result = restore_with(&mut client, &reopened, None).unwrap();
        assert_eq!(result.restored.len(), 1);
        assert_eq!(game.value(FIRST_PLAYER + 20), 20 + 40);
    }

    #[test]
    fn ignores_a_log_from_another_run_of_the_game() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        apply_with(&mut client, &session, &edit(&game, FIRST_PLAYER, 20, 99, 150)).unwrap();
        let path = folder.path().join("originals.json");
        let mut log = UndoLog::load(&path);
        log.pid = "1".into();
        log.save(&path).unwrap();
        let other = LiveSession::with_log(path.clone());
        assert!(changes_with(&mut client, &other).is_empty());
        assert_eq!(restore_with(&mut client, &other, None).unwrap().restored.len(), 0);
        assert_eq!(game.value(FIRST_PLAYER + 20), 99);

        let mut log = UndoLog::load(&path);
        log.pid = client.pid().unwrap();
        log.marker = vec![9; MARKER_LEN];
        log.save(&path).unwrap();
        assert!(changes_with(&mut client, &LiveSession::with_log(path)).is_empty());
    }

    #[test]
    fn learns_the_marker_from_a_player_and_not_from_a_copy() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut block = vec![0; BLOCK_LEN];
        game.read(SECOND_PLAYER, &mut block);
        // A copy of the second player's ratings in front of it, behind another
        // pointer and without abilities, like the game's own squad copies.
        let copy = FIRST_PLAYER - MARKER_LEN as u64;
        game.write(copy, &0x1_7000_0000u64.to_le_bytes());
        game.write(FIRST_PLAYER, &block);
        game.write(FIRST_PLAYER + ABILITY_OFFSET, &[0x67, 0x65, 0x68, 0x66]);
        let mut client = connect(&game);
        let session = LiveSession::with_log(folder.path().join("originals.json"));
        let found = locate_with(&mut client, &session, "player", &block, &[]).unwrap();
        assert_eq!(found.address, format!("{SECOND_PLAYER:x}"));
        assert_eq!(session.cached(&client.pid().unwrap()), Some(MARKER.to_vec()));
    }

    const CONTRACT: u64 = SECOND_PLAYER + OBJECT_LEN;
    const CLUB: u64 = CONTRACT + 256;
    const CLAUSES: u64 = CLUB + 64;

    /// The first player has a contract with two of three clause slots used.
    fn game_with_contract() -> Arc<FakeGame> {
        let game = game();
        let mut bytes = std::mem::take(&mut *game.bytes.lock().unwrap());
        bytes.resize((CLAUSES - FIRST_PLAYER) as usize + MARKER_LEN + 64, 0);
        let game = FakeGame::new(bytes);
        game.write(FIRST_PLAYER + contract::POINTER_OFFSET, &CONTRACT.to_le_bytes());
        game.write(CONTRACT, &contract_object(CLUB, CLAUSES, 2, 3));
        game.write(CLUB, &0x1_7000_0010u64.to_le_bytes());
        let clauses = [clause(0x20, 9968), clause(0x26, 2492), clause(0x99, 7)];
        game.write(CLAUSES, &contract::clause_bytes(&clauses));
        game
    }

    fn contract_edit(game: &FakeGame, found: &LivePlayer, change: impl Fn(&mut Values)) -> LiveEdit {
        let live = found.contract.as_ref().unwrap();
        let mut edit = edit(game, FIRST_PLAYER, 20, 20 + 40, 150);
        let mut after = live.values.clone();
        change(&mut after);
        edit.contract = Some(ContractEdit {
            address: live.address.clone(),
            before: live.values.clone(),
            after,
        });
        edit
    }

    fn locate_first(client: &mut Client, session: &LiveSession, game: &FakeGame) -> LivePlayer {
        let mut block = vec![0; BLOCK_LEN];
        game.read(FIRST_PLAYER, &mut block);
        locate_with(client, session, "first", &block, &[]).unwrap()
    }

    fn read_u64_at(game: &FakeGame, address: u64) -> u64 {
        let mut bytes = [0; 8];
        game.read(address, &mut bytes);
        u64::from_le_bytes(bytes)
    }

    #[test]
    fn reads_the_contract_of_the_players_club() {
        let (game, folder) = (game_with_contract(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let found = locate_first(&mut client, &session, &game);
        let contract = found.contract.unwrap();
        assert_eq!(contract.address, format!("{CONTRACT:x}"));
        assert_eq!(contract.values.wage, 47_247);
        assert_eq!(contract.values.clauses, [clause(0x20, 9968), clause(0x26, 2492)]);
        assert_eq!(contract.capacity, 3);
    }

    #[test]
    fn leaves_out_a_contract_that_points_to_no_club() {
        let (game, folder) = (game_with_contract(), tempfile::tempdir().unwrap());
        game.write(CLUB, &[0; 8]);
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let found = locate_first(&mut client, &session, &game);
        assert!(found.contract.is_none());
        assert_eq!(found.attributes.len(), ATTRIBUTE_COUNT);
    }

    #[test]
    fn edits_and_restores_a_contract() {
        let (game, folder) = (game_with_contract(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let found = locate_first(&mut client, &session, &game);
        let edit = contract_edit(&game, &found, |values| {
            values.wage = 60_000;
            values.end = Some(contract::Date { year: 2034, day: 182 });
            values.clauses.remove(0);
        });
        apply_with(&mut client, &session, &edit).unwrap();
        let after = read_contract_at(&mut client, CONTRACT).unwrap().values;
        assert_eq!((after.wage, after.end.map(|end| end.year)), (60_000, Some(2034)));
        assert_eq!(after.clauses, [clause(0x26, 2492)]);
        assert_eq!(changes_with(&mut client, &session).len(), 1);

        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (1, 0));
        let back = read_contract_at(&mut client, CONTRACT).unwrap().values;
        assert_eq!((back.wage, back.end.map(|end| end.year)), (47_247, Some(2032)));
        assert_eq!(back.clauses, [clause(0x20, 9968), clause(0x26, 2492)]);
        assert_eq!(read_u64_at(&game, CONTRACT + 112), CLAUSES + 16);
    }

    #[test]
    fn adds_a_clause_only_where_there_is_room() {
        let (game, folder) = (game_with_contract(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let found = locate_first(&mut client, &session, &game);
        let added = contract_edit(&game, &found, |values| values.clauses.push(clause(0x27, 5)));
        apply_with(&mut client, &session, &added).unwrap();
        assert_eq!(read_contract_at(&mut client, CONTRACT).unwrap().values.clauses.len(), 3);

        let found = locate_first(&mut client, &session, &game);
        let full = contract_edit(&game, &found, |values| values.clauses.push(clause(0x27, 6)));
        assert_eq!(apply_with(&mut client, &session, &full), Err(LiveError::Changed));
    }

    #[test]
    fn refuses_a_contract_the_game_changed_first() {
        let (game, folder) = (game_with_contract(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let found = locate_first(&mut client, &session, &game);
        let edit = contract_edit(&game, &found, |values| values.wage = 60_000);
        game.write(CONTRACT + 32, &50_000u32.to_le_bytes());
        assert_eq!(apply_with(&mut client, &session, &edit), Err(LiveError::Changed));
        assert!(changes_with(&mut client, &session).is_empty());
    }

    const TODAY: contract::Date = contract::Date { year: 2027, day: 200 };
    /// A small world after the two players: contracts, clubs, teams and lists.
    const WORLD: u64 = SECOND_PLAYER + OBJECT_LEN;
    const WORLD_LEN: usize = 0x4000;
    const PEOPLE: u64 = WORLD + 0x2000;
    const OLD_TEAM: u64 = WORLD + 0x1000;
    const NEW_TEAM: u64 = OLD_TEAM + 0x100;
    const THIRD_TEAM: u64 = OLD_TEAM + 0x200;
    const NEW_ID: u32 = 1191;

    fn set_team(game: &FakeGame, address: u64, id: u32, players: &[u64], room: u64) {
        let club = WORLD + 0x800 + u64::from(id) * 8 % 0x100;
        game.write(club, &0x1_7000_0010u64.to_le_bytes());
        let list = address + 0x800;
        let end = list + players.len() as u64 * 8;
        game.write(address, &team_object(id, club, 0, [list, end, list + room * 8]));
        for (i, player) in players.iter().enumerate() {
            let start = player - transfer::PLAYER_START_OFFSET;
            game.write(list + i as u64 * 8, &start.to_le_bytes());
            game.write(player - transfer::PLAYER_TEAM_OFFSET, &address.to_le_bytes());
        }
    }

    /// The player to move, away from the others so that nothing overlaps.
    const MOVER: u64 = PEOPLE + 0x400;
    const TEAMMATE: u64 = PEOPLE + 0x800;
    const RIVAL: u64 = PEOPLE + 0xc00;
    const THIRD: u64 = PEOPLE + 0x1000;

    /// The new team's list has `room` places, one of them taken.
    fn game_with_teams(room: u64) -> Arc<FakeGame> {
        let small = game();
        let mut bytes = std::mem::take(&mut *small.bytes.lock().unwrap());
        let player = bytes[..OBJECT_LEN as usize].to_vec();
        bytes.resize((WORLD - FIRST_PLAYER) as usize + MARKER_LEN + WORLD_LEN, 0);
        let game = FakeGame::new(bytes);
        for (i, address) in [MOVER, TEAMMATE, RIVAL, THIRD].into_iter().enumerate() {
            game.write(address - MARKER_LEN as u64, &player);
            game.set(address + 20, 30 + i as u8);
        }
        let contract = WORLD + 0x100;
        let mut object = contract_object(OLD_TEAM, 0, 0, 0);
        object[8..16].copy_from_slice(&(MOVER + transfer::PLAYER_PERSON_OFFSET).to_le_bytes());
        object[24..32].copy_from_slice(&OLD_TEAM.to_le_bytes());
        game.write(contract, &object);
        game.write(MOVER + contract::POINTER_OFFSET, &contract.to_le_bytes());
        game.write(MOVER + transfer::PLAYER_PERSON_OFFSET, &0x1_7000_0020u64.to_le_bytes());
        game.write(MOVER + transfer::PLAYER_JOINED_OFFSET, &[1, 0, 0xea, 7]);
        set_team(&game, OLD_TEAM, 10, &[TEAMMATE, MOVER], 2);
        set_team(&game, NEW_TEAM, NEW_ID, &[RIVAL], room);
        set_team(&game, THIRD_TEAM, 30, &[THIRD], 3);
        game
    }

    fn request() -> TransferRequest {
        let address = format!("{MOVER:x}");
        TransferRequest { key: "mover".into(), name: "Mover".into(), address, team: NEW_ID }
    }

    fn squad(client: &mut Client, team: u64) -> Vec<u64> {
        let vtable = client.read(OLD_TEAM, MARKER_LEN).unwrap();
        let players = read_team(client, team, &vtable).unwrap().players();
        players.iter().map(|start| start + transfer::PLAYER_START_OFFSET).collect()
    }

    fn placement(client: &mut Client, session: &LiveSession) -> Placement {
        let pid = client.pid().unwrap();
        read_placement(client, session, &pid, MOVER).unwrap().0
    }

    /// Runs a transfer, then takes the player back.
    fn moves_and_returns(game: &Arc<FakeGame>) {
        let folder = tempfile::tempdir().unwrap();
        let mut client = connect(game);
        let session = session_in(&folder, &mut client);
        let original = placement(&mut client, &session);
        transfer_with(&mut client, &session, &request(), TODAY).unwrap();
        assert_eq!(squad(&mut client, OLD_TEAM), [TEAMMATE]);
        assert_eq!(squad(&mut client, NEW_TEAM), [RIVAL, MOVER]);
        assert_eq!(squad(&mut client, THIRD_TEAM), [THIRD]);
        let now = placement(&mut client, &session);
        assert_eq!((now.team, now.contract_team), (NEW_TEAM, NEW_TEAM));
        assert_eq!((now.contract_joined, now.player_joined), ([200, 0, 0xeb, 7], [200, 0, 0xeb, 7]));
        assert_eq!(changes_with(&mut client, &session).len(), 1);

        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (1, 0));
        assert_eq!(placement(&mut client, &session), original);
        assert_eq!(squad(&mut client, OLD_TEAM), [TEAMMATE, MOVER]);
        assert_eq!(squad(&mut client, NEW_TEAM), [RIVAL]);
        assert_eq!(squad(&mut client, THIRD_TEAM), [THIRD]);
        assert!(changes_with(&mut client, &session).is_empty());
    }

    #[test]
    fn transfers_a_player_and_takes_the_player_back() {
        // With room in the new team, by trading with the old one, which has
        // two places, and by trading with the third one.
        moves_and_returns(&game_with_teams(2));
        moves_and_returns(&game_with_teams(1));
        let full = game_with_teams(1);
        set_team(&full, NEW_TEAM, NEW_ID, &[RIVAL, SECOND_PLAYER], 2);
        let folder = tempfile::tempdir().unwrap();
        let mut client = connect(&full);
        let session = session_in(&folder, &mut client);
        transfer_with(&mut client, &session, &request(), TODAY).unwrap();
        assert_eq!(squad(&mut client, NEW_TEAM), [RIVAL, SECOND_PLAYER, MOVER]);
        assert_eq!(squad(&mut client, THIRD_TEAM), [THIRD]);
    }

    /// The error of a transfer that must leave the game and the log alone.
    fn refused(game: &Arc<FakeGame>) -> LiveError {
        let folder = tempfile::tempdir().unwrap();
        let mut client = connect(game);
        let session = session_in(&folder, &mut client);
        let before = game.bytes.lock().unwrap().clone();
        let error = transfer_with(&mut client, &session, &request(), TODAY).unwrap_err();
        assert!(*game.bytes.lock().unwrap() == before, "the game was changed");
        assert!(session.log().unwrap().changes.is_empty());
        error
    }

    #[test]
    fn refuses_transfers_it_cannot_make() {
        let free = game_with_teams(2);
        free.write(MOVER + contract::POINTER_OFFSET, &[0; 8]);
        assert_eq!(refused(&free), LiveError::NoContract);

        let loaned = game_with_teams(2);
        loaned.write(MOVER - transfer::PLAYER_TEAM_OFFSET, &THIRD_TEAM.to_le_bytes());
        assert_eq!(refused(&loaned), LiveError::OnLoan);

        let other_gender = game_with_teams(2);
        other_gender.set(RIVAL + transfer::PLAYER_FLAGS_OFFSET, transfer::FEMALE_FLAG);
        assert_eq!(refused(&other_gender), LiveError::OtherGender);

        let unknown = game_with_teams(2);
        unknown.write(NEW_TEAM + transfer::TEAM_ID_OFFSET as u64, &[1, 1, 1, 1]);
        assert_eq!(refused(&unknown), LiveError::ClubNotFound);

        let same = game_with_teams(2);
        let club = read_u64_at(&same, OLD_TEAM + 48);
        same.write(NEW_TEAM + 48, &club.to_le_bytes());
        assert_eq!(refused(&same), LiveError::SameClub);

        let running = game_with_teams(2);
        running.can_pause.store(false, Ordering::Relaxed);
        assert_eq!(refused(&running), LiveError::CannotPause);
    }

    #[test]
    fn refuses_a_transfer_without_room_anywhere() {
        let full = game_with_teams(1);
        set_team(&full, NEW_TEAM, NEW_ID, &[RIVAL, SECOND_PLAYER], 2);
        // A team no player points back to may be memory the game gave up.
        full.write(THIRD - transfer::PLAYER_TEAM_OFFSET, &[0; 8]);
        assert_eq!(refused(&full), LiveError::NoRoom);
    }

    #[test]
    fn undoes_a_transfer_that_fails_halfway() {
        let game = game_with_teams(2);
        game.broken.store(MOVER + transfer::PLAYER_JOINED_OFFSET, Ordering::Relaxed);
        assert_eq!(refused(&game), LiveError::Changed);
    }

    #[test]
    fn does_not_take_back_a_player_the_game_moved_again() {
        let (game, folder) = (game_with_teams(2), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        transfer_with(&mut client, &session, &request(), TODAY).unwrap();
        game.write(MOVER - transfer::PLAYER_TEAM_OFFSET, &THIRD_TEAM.to_le_bytes());
        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (0, 1));
        assert_eq!(changes_with(&mut client, &session).len(), 1);
    }

    /// Plans transfers in the running game without changing it, and reports
    /// how each would find room:
    /// FM27_SAVE=/path/save.fm cargo test plans_transfers -- --ignored --nocapture
    #[test]
    #[cfg(windows)]
    #[ignore = "needs FM27 open and a save in FM27_SAVE"]
    fn plans_transfers_in_the_running_game() {
        let save = std::env::var("FM27_SAVE").unwrap();
        let database = fm_save::read_database(std::path::Path::new(&save)).unwrap();
        let today = database.today.unwrap();
        let today = contract::Date { year: today.year, day: today.day };
        let block = |p: &fm_save::Player| [p.positions.as_slice(), &p.attributes].concat();
        let men = |p: &&fm_save::Player| p.gender == Some(fm_save::Gender::Male);
        let players: Vec<_> = database.players.iter().filter(men).collect();
        let blocks: Vec<Vec<u8>> =
            players.iter().step_by(players.len() / 40).map(|p| block(p)).collect();
        let teams: Vec<&(u32, String)> = ["Freiburg", "Benfica", "Arsenal", "Real Madrid"]
            .iter()
            .filter_map(|name| {
                database.clubs.iter().filter(|(_, club)| club.contains(name)).max_by_key(|(id, _)| {
                    let squad = players.iter().filter(|p| p.club_id == *id);
                    squad.map(|p| u32::from(p.current_ability)).sum::<u32>()
                })
            })
            .collect();
        let mut client = Client::connect().unwrap();
        let folder = tempfile::tempdir().unwrap();
        let session = LiveSession::with_log(folder.path().join("log.json"));
        let mut chosen: Vec<_> = players.iter().filter(|p| p.contract_end.is_some()).collect();
        chosen.sort_by_key(|p| std::cmp::Reverse(p.current_ability));
        for (i, player) in chosen.iter().step_by(97).take(12).enumerate() {
            let (id, club) = teams[i % teams.len()];
            let started = std::time::Instant::now();
            let found = locate_with(&mut client, &session, "probe", &block(player), &blocks);
            let Ok(found) = found else {
                println!("{}: not found", player.name);
                continue;
            };
            let pid = client.pid().unwrap();
            let address = parse_address(&found.address).unwrap();
            let plan = prepare_transfer(&mut client, &session, &pid, address, *id, today)
                .and_then(|(_, target)| {
                    let (_, from, _) = read_placement(&mut client, &session, &pid, address)?;
                    let to = read_team(&mut client, target.team, &from.vtable)?;
                    let room = transfer::room_without_donor(&from, &to);
                    let donor = match room {
                        Some(_) => None,
                        None => Some(find_donor(&mut client, &from, &to)?.address),
                    };
                    let writes =
                        transfer_writes(&mut client, &session, &pid, address, &target, donor)?;
                    Ok((from.count(), to.count(), to.room(), room, writes.len()))
                });
            println!("{} ({:?}) -> {club}: {plan:?} in {:?}", player.name, player.club, started.elapsed());
        }
    }

    /// Reads a player's contract from the running game, without changing it:
    /// FM27_SAVE=/path/save.fm FM27_PLAYER=Sudakov cargo test -- --ignored --nocapture
    #[test]
    #[cfg(windows)]
    #[ignore = "needs FM27 open and a save in FM27_SAVE"]
    fn reads_a_contract_from_the_running_game() {
        let save = std::env::var("FM27_SAVE").unwrap();
        let players = fm_save::read_players(std::path::Path::new(&save)).unwrap();
        let step = players.len() / 40;
        let candidates: Vec<Vec<u8>> = players
            .iter()
            .step_by(step)
            .map(|p| [p.positions.as_slice(), &p.attributes].concat())
            .collect();
        let mut client = Client::connect().unwrap();
        for wanted in std::env::var("FM27_PLAYER").unwrap().to_lowercase().split(',') {
            let Some(player) = players.iter().find(|p| p.name.to_lowercase().contains(wanted)) else {
                continue;
            };
            let block = [player.positions.as_slice(), &player.attributes].concat();
            let session = LiveSession::with_log(tempfile::tempdir().unwrap().path().join("log.json"));
            let Ok(found) = locate_with(&mut client, &session, "probe", &block, &candidates) else {
                println!("{}: not found in the game", player.name);
                continue;
            };
            let pid = client.pid().unwrap();
            let address = parse_address(&found.address).unwrap();
            let contract = read_contract(&mut client, &session, &pid, address);
            let values = contract.as_ref().map(|found| (found.layout.kind, &found.values));
            println!("{} ({:?}): {values:?}", player.name, player.club);
            if contract.is_err() {
                let pointer = read_u64(&mut client, address + contract::POINTER_OFFSET).unwrap();
                let bytes = client.read(pointer, contract::LEN).unwrap_or_default();
                println!("  {pointer:x}: {}", fm_live::hex::encode(&bytes));
            }
        }
    }

    #[test]
    fn reaches_a_heavily_edited_player_through_the_log() {
        let (game, folder) = (game(), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let change = edit(&game, FIRST_PLAYER, 20, 99, 150);
        let save_block = change.before.clone();
        let mut heavy = change;
        heavy.after = vec![50; BLOCK_LEN];
        apply_with(&mut client, &session, &heavy).unwrap();
        let key = format!("player-{FIRST_PLAYER:x}");
        let found = locate_with(&mut client, &session, &key, &save_block, &[]).unwrap();
        assert_eq!(found.address, format!("{FIRST_PLAYER:x}"));
        assert_eq!(found.attributes, vec![50; ATTRIBUTE_COUNT]);
    }
}
