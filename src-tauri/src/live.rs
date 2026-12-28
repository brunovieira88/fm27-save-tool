pub mod club;
pub mod freeze;
pub mod people;
pub mod roster;
mod state;
pub mod swap;

use std::any::Any;
use std::path::PathBuf;
use std::sync::Mutex;

use fm_live::memory::Memory;
use fm_live::protocol::{self, PROTOCOL_VERSION};
use fm_save::{ATTRIBUTE_COUNT, POSITION_COUNT};
use serde::{Deserialize, Serialize};

use crate::club::ClubChange;
use crate::contract::{self, Layout, Values};
use crate::person::PersonChange;
use crate::transfer::{self, Need, Placement, Squads, Team};
use crate::undo::{
    self, Change, ContractChange, Payment, Signing, Snapshot, SquadChange, StaffChange, StaffSwap,
    TransferChange, UndoLog,
};

const STEAM_APP_ID: &str = "4530370";
const UNDO_FILE: &str = "com.brunovieira.fm27savetool/originals.json";
const FREEZE_FILE: &str = "frozen.json";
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
const CLASS_NAME_LEN: usize = 40;
const BASIC_FINANCE_CLASS: &str = "CLUB_FINANCE_BASE";
/// Enough to find a weak one without reading every contract.
const MAX_AMATEURS: usize = 300;
const MAX_DONORS: usize = 4;
const MAX_NAME_LEN: usize = 64;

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
    NoAmateur,
    BadFee,
    NumberTaken,
    AlreadyRelated,
    BadOrder,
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
            Self::NoAmateur => "live_no_amateur",
            Self::BadFee => "live_bad_fee",
            Self::NumberTaken => "live_number_taken",
            Self::AlreadyRelated => "live_already_related",
            Self::BadOrder => "live_bad_order",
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
    team_vtable: Option<Vec<u8>>,
    /// Where every team is.
    teams: Vec<u64>,
}

/// Remembers the markers of the running game, which change on every launch,
/// and what the app changed in it.
pub struct LiveSession {
    game: Mutex<Option<GameRun>>,
    undo: Mutex<UndoLog>,
    undo_path: PathBuf,
    freezes: freeze::Freezes,
}

impl LiveSession {
    pub fn load() -> Self {
        Self::with_log(dirs::data_dir().unwrap_or_default().join(UNDO_FILE))
    }

    fn with_log(undo_path: PathBuf) -> Self {
        let undo = Mutex::new(UndoLog::load(&undo_path));
        let freezes = freeze::Freezes::at(undo_path.with_file_name(FREEZE_FILE));
        Self { game: Mutex::default(), undo, undo_path, freezes }
    }

    fn cached(&self, pid: &str) -> Option<Vec<u8>> {
        let session = self.game.lock().ok()?;
        session.as_ref().filter(|run| run.pid == pid).map(|run| run.marker.clone())
    }

    fn remember(&self, pid: String, marker: Vec<u8>) {
        if let Ok(mut session) = self.game.lock() {
            let known = session.as_ref().is_some_and(|run| run.pid == pid && run.marker == marker);
            if !known {
                let (contract_vtable, team_vtable, teams) = (None, None, Vec::new());
                *session = Some(GameRun { pid, marker, contract_vtable, team_vtable, teams });
            }
        }
    }

    fn team_vtable(&self, pid: &str) -> Option<Vec<u8>> {
        let session = self.game.lock().ok()?;
        session.as_ref().filter(|run| run.pid == pid).and_then(|run| run.team_vtable.clone())
    }

    fn teams(&self, pid: &str) -> Vec<u64> {
        let Ok(session) = self.game.lock() else {
            return Vec::new();
        };
        let run = session.as_ref().filter(|run| run.pid == pid);
        run.map_or_else(Vec::new, |run| run.teams.clone())
    }

    fn remember_teams(&self, pid: &str, vtable: Vec<u8>, teams: Vec<u64>) {
        if let Ok(mut session) = self.game.lock() {
            if let Some(run) = session.as_mut().filter(|run| run.pid == pid) {
                run.team_vtable = Some(vtable);
                run.teams = teams;
            }
        }
    }

    /// Loading a career moves every team, and nothing tells when that happens.
    fn forget_teams(&self) {
        if let Some(run) = self.game.lock().ok().as_mut().and_then(|game| game.as_mut()) {
            run.teams.clear();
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
        self.add_to_log(pid, marker, |log| log.record(change))
    }

    fn add_to_log(
        &self,
        pid: &str,
        marker: &[u8],
        add: impl FnOnce(&mut UndoLog),
    ) -> Result<(), LiveError> {
        let mut log = self.undo.lock().map_err(|_| LiveError::UndoFailed)?;
        if log.pid != pid || log.marker != marker {
            *log = UndoLog::for_game(pid.to_string(), marker.to_vec());
        }
        add(&mut log);
        log.save(&self.undo_path).map_err(|_| LiveError::UndoFailed)
    }

    fn record_staff(&self, pid: &str, marker: &[u8], change: StaffChange) -> Result<(), LiveError> {
        self.add_to_log(pid, marker, |log| log.record_staff(change))
    }

    fn record_swap(&self, pid: &str, marker: &[u8], swap: StaffSwap) -> Result<(), LiveError> {
        self.add_to_log(pid, marker, |log| log.record_swap(swap))
    }

    fn forget_swap(&self, swap: &StaffSwap) {
        if let Ok(mut log) = self.undo.lock() {
            log.forget_swap(swap);
            let _ = log.save(&self.undo_path);
        }
    }

    /// The trades of this game between people who are still there.
    fn current_swaps(&self, client: &mut Client, pid: &str) -> Vec<StaffSwap> {
        let mut swaps = match self.undo.lock() {
            Ok(log) if log.pid == pid => log.swaps.clone(),
            _ => return Vec::new(),
        };
        swaps.retain(|swap| {
            let current = swap.people.iter().all(|one| people::is_staff(client, one.person, one.uid));
            if !current {
                self.forget_swap(swap);
            }
            current
        });
        swaps
    }

    /// Changed staff of this game who are still there. The others are dropped,
    /// like players are.
    fn current_staff(&self, client: &mut Client, pid: &str) -> Vec<StaffChange> {
        let mut staff = match self.undo.lock() {
            Ok(log) if log.pid == pid => log.staff.clone(),
            _ => return Vec::new(),
        };
        staff.retain(|change| {
            let current = people::is_staff(client, change.address, change.uid);
            if !current {
                self.forget(change.address);
            }
            current
        });
        staff
    }

    fn record_club(&self, pid: &str, marker: &[u8], change: ClubChange) -> Result<(), LiveError> {
        self.add_to_log(pid, marker, |log| log.record_club(change))
    }

    /// Changed clubs of the career that is open. The others are dropped.
    fn current_clubs(&self, client: &mut Client, pid: &str) -> Vec<ClubChange> {
        let mut clubs = match self.undo.lock() {
            Ok(log) if log.pid == pid => log.clubs.clone(),
            _ => return Vec::new(),
        };
        clubs.retain(|change| {
            let current = club::is_current(client, change);
            if !current {
                self.forget(change.team);
            }
            current
        });
        clubs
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

/// How much further the person is in players who are also staff. The unique
/// id, stored twice in a row, shows where the person starts.
fn staff_shift(client: &mut Client, player: u64) -> u64 {
    let uid = player + transfer::PLAYER_PERSON_OFFSET + transfer::PERSON_UID_OFFSET;
    let mut is_uid = |address: u64| {
        client.read(address, 8).is_ok_and(|bytes| bytes[..4] == bytes[4..] && bytes[..4] != [0; 4])
    };
    if !is_uid(uid) && is_uid(uid + transfer::STAFF_LEN) { transfer::STAFF_LEN } else { 0 }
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
    let pointer = player + contract::POINTER_OFFSET + staff_shift(client, player);
    let address = read_u64(client, pointer)?;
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

/// The unique id of the person at a player's address.
fn read_uid(client: &mut Client, player: u64) -> Result<u32, LiveError> {
    let person = player + transfer::PLAYER_PERSON_OFFSET + staff_shift(client, player);
    let bytes = client.read(person + transfer::PERSON_UID_OFFSET, 4)?;
    Ok(u32::from_le_bytes(bytes.try_into().map_err(|_| LiveError::Changed)?))
}

/// Refuses an address that holds someone else. The save lacks the id of very
/// few players, who are only checked by their ratings.
fn check_person(client: &mut Client, player: u64, uid: Option<u32>) -> Result<(), LiveError> {
    match uid {
        Some(uid) if read_uid(client, player)? != uid => Err(LiveError::Changed),
        _ => Ok(()),
    }
}

fn read_team_id(client: &mut Client, team: u64) -> Result<u32, LiveError> {
    let bytes = client.read(team + transfer::TEAM_ID_OFFSET as u64, 4)?;
    Ok(u32::from_le_bytes(bytes.try_into().map_err(|_| LiveError::Changed)?))
}

/// Whether the change still describes the career in the game. Loading another
/// one gives the addresses to other players and teams.
fn is_current(client: &mut Client, marker: &[u8], change: &Change) -> bool {
    has_marker(client, change.address, marker)
        && change.uid.is_some_and(|uid| read_uid(client, change.address) == Ok(uid))
        && change.transfer.as_ref().is_none_or(|transfer| {
            !transfer.teams.is_empty()
                && transfer.teams.iter().all(|&(team, id)| read_team_id(client, team) == Ok(id))
        })
        && change.squad.registrations.iter().all(|registration| {
            read_team_id(client, registration.team) == Ok(registration.team_id)
        })
}

/// The changes that can still be undone. The others are dropped from the log,
/// or a new change at the same address would be added to them.
fn current_changes(client: &mut Client, session: &LiveSession, pid: &str) -> (Vec<u8>, Vec<Change>) {
    let (marker, mut changes) = session.pending(pid);
    changes.retain(|change| {
        let current = is_current(client, &marker, change);
        if !current {
            session.forget(change.address);
        }
        current
    });
    session.current_staff(client, pid);
    session.current_swaps(client, pid);
    session.current_clubs(client, pid);
    (marker, changes)
}

/// Finds a player in the running game and returns what the game holds now. An
/// edited player is reached through the log, because many edits can leave it
/// too far from the save. Otherwise the values in the save are used, and the
/// candidates are the known fallbacks for the marker.
pub fn locate(
    session: &LiveSession,
    key: &str,
    block: &[u8],
    uid: Option<u32>,
    candidates: &[Vec<u8>],
) -> Result<LivePlayer, LiveError> {
    locate_with(&mut Client::connect()?, session, key, block, uid, candidates)
}

fn locate_with(
    client: &mut Client,
    session: &LiveSession,
    key: &str,
    block: &[u8],
    uid: Option<u32>,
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
    let (_, changes) = current_changes(client, session, &pid);
    let known = changes.iter().find(|change| change.key == key).map(|change| change.address);
    let address = match known.filter(|address| has_marker(client, *address, &marker)) {
        Some(address) => address,
        None => pick_match(&client.ask(&format!(
            "NEAR {} {} {MATCH_TOLERANCE}",
            fm_live::hex::encode(&marker),
            fm_live::hex::encode(block)
        ))?)?,
    };
    check_person(client, address, uid).map_err(|_| LiveError::NotFound)?;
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
    #[serde(default)]
    uid: Option<u32>,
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
    session.freezes.around(|| apply_edit(client, session, edit))
}

fn apply_edit(
    client: &mut Client,
    session: &LiveSession,
    edit: &LiveEdit,
) -> Result<((), Vec<(u64, Snapshot)>), LiveError> {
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
    check_person(client, address, edit.uid)?;
    current_changes(client, session, &pid);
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
        uid: Some(read_uid(client, address)?),
        original: live.clone(),
        applied: after.clone(),
        contract,
        transfer: None,
        squad: SquadChange::default(),
        person: PersonChange::default(),
    };
    session.record(&pid, &marker, change)?;
    write_state(client, address, &live, &after)?;
    apply_writes(client, &writes.unwrap_or_default())?;
    Ok(((), vec![(address, after)]))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferRequest {
    pub key: String,
    pub name: String,
    pub address: String,
    /// The id of the new club's main team, as in the save.
    pub team: u32,
    /// Pounds the new club pays the old one.
    #[serde(default)]
    pub fee: u32,
    #[serde(default)]
    pub uid: Option<u32>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct TransferResult {
    /// The amateur left without a club, whose contract a free agent now has.
    released: Option<String>,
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

/// The vtable of teams, taken from the club of any player with a contract.
fn team_vtable(client: &mut Client, session: &LiveSession, pid: &str) -> Result<Vec<u8>, LiveError> {
    if let Some(vtable) = session.team_vtable(pid) {
        return Ok(vtable);
    }
    let marker = session.cached(pid).ok_or(LiveError::NotFound)?;
    let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&marker)))?;
    for player in reply.split_whitespace().skip(2).filter_map(parse_address) {
        let player = player + MARKER_LEN as u64;
        if read_abilities(client, player).is_err() {
            continue;
        }
        let Ok(found) = read_contract(client, session, pid, player) else {
            continue;
        };
        let vtable = client.read(found.layout.club, MARKER_LEN)?;
        if is_object_marker(&vtable) && read_team(client, found.layout.club, &vtable).is_ok() {
            session.remember_teams(pid, vtable.clone(), Vec::new());
            return Ok(vtable);
        }
    }
    Err(LiveError::NotFound)
}

/// The addresses of all teams. The game keeps them where they are, so they
/// are searched for once. Each is checked again whenever it is read.
fn all_teams(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    fresh: bool,
) -> Result<Vec<u64>, LiveError> {
    let known = session.teams(pid);
    if !known.is_empty() && !fresh {
        return Ok(known);
    }
    let vtable = team_vtable(client, session, pid)?;
    let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&vtable)))?;
    let teams: Vec<u64> = reply.split_whitespace().skip(2).filter_map(parse_address).collect();
    session.remember_teams(pid, vtable, teams.clone());
    Ok(teams)
}

/// The club's teams that list this player.
fn squads_with(client: &mut Client, club: u64, player: u64, vtable: &[u8]) -> Vec<u64> {
    let list = club + transfer::CLUB_TEAMS_OFFSET;
    let (Ok(begin), Ok(end)) = (read_u64(client, list), read_u64(client, list + MARKER_LEN as u64))
    else {
        return Vec::new();
    };
    let count = end.saturating_sub(begin) / MARKER_LEN as u64;
    if count > transfer::MAX_CLUB_TEAMS {
        return Vec::new();
    }
    let start = player - transfer::PLAYER_START_OFFSET;
    let mut squads = Vec::new();
    for i in 0..count {
        let Ok(team) = read_u64(client, begin + i * MARKER_LEN as u64) else {
            continue;
        };
        if read_team(client, team, vtable).is_ok_and(|team| team.players().contains(&start)) {
            squads.push(team);
        }
    }
    squads
}

/// The current loan and B team contracts, and whether there is a loan. Every
/// agreement must be with this player, or the object is something else.
fn read_agreements(
    client: &mut Client,
    address: u64,
    person: u64,
) -> Result<(Vec<u64>, bool), LiveError> {
    let (mut current, mut on_loan) = (Vec::new(), false);
    for i in 0..transfer::AGREEMENT_COUNT {
        let agreement = read_u64(client, address + (i * MARKER_LEN) as u64)?;
        if agreement == 0 {
            continue;
        }
        if read_u64(client, agreement + contract::PERSON_OFFSET as u64)? != person {
            return Err(LiveError::Changed);
        }
        if i < transfer::CURRENT_AGREEMENTS {
            current.push(agreement);
        }
        on_loan |= i == transfer::LOAN_INDEX;
    }
    Ok((current, on_loan))
}

/// Where the player is now, for free agents and loans too. Refuses anything
/// that does not fit together, as it would be left half moved.
fn read_placement(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
) -> Result<Placement, LiveError> {
    let shift = staff_shift(client, player);
    let person = player + transfer::PLAYER_PERSON_OFFSET + shift;
    let address = read_u64(client, player - transfer::PLAYER_TEAM_OFFSET)?;
    let player_joined = read_date(client, player + transfer::PLAYER_JOINED_OFFSET)?;
    let agreements = read_u64(client, player + transfer::PLAYER_AGREEMENTS_OFFSET + shift)?;
    let (current, on_loan) = match agreements {
        0 => (Vec::new(), false),
        _ => read_agreements(client, agreements, person)?,
    };
    if read_u64(client, player + contract::POINTER_OFFSET + shift)? == 0 {
        if address != 0 || !current.is_empty() {
            return Err(LiveError::NoContract);
        }
        return Ok(Placement { agreements, ..Placement::free(player_joined) });
    }
    let found = read_contract(client, session, pid, player).map_err(|_| LiveError::NoContract)?;
    if found.layout.person != person || address == 0 {
        return Err(LiveError::NoContract);
    }
    let contract_team = found.layout.club;
    let vtable = client.read(contract_team, MARKER_LEN)?;
    if !is_object_marker(&vtable) {
        return Err(LiveError::Changed);
    }
    let team = read_team(client, address, &vtable)?;
    let contracted = read_team(client, contract_team, &vtable)?;
    if session.team_vtable(pid).is_none() {
        session.remember_teams(pid, vtable.clone(), Vec::new());
    }
    if !team.players().contains(&(player - transfer::PLAYER_START_OFFSET)) {
        return Err(LiveError::Changed);
    }
    let mut squads = vec![address];
    if !current.is_empty() || contracted.club != team.club {
        let mut clubs = vec![contracted.club, team.club];
        for agreement in current {
            let with = read_u64(client, agreement + contract::CLUB_OFFSET as u64)?;
            clubs.push(read_team(client, with, &vtable)?.club);
        }
        clubs.sort_unstable();
        clubs.dedup();
        let mut others: Vec<u64> = Vec::new();
        for club in clubs {
            others.extend(squads_with(client, club, player, &vtable));
        }
        others.retain(|&team| team != address);
        others.sort_unstable();
        others.dedup();
        squads.extend(others);
    }
    if on_loan && squads.len() == 1 {
        // The owner lists the player too, in a team that was not found.
        return Err(LiveError::OnLoan);
    }
    Ok(Placement {
        team: address,
        squads,
        contract: found.address,
        contract_team,
        contract_second: read_u64(client, found.address + contract::SECOND_CLUB_OFFSET)?,
        contract_joined: read_date(client, found.address + contract::JOINED_OFFSET as u64)?,
        player_joined,
        agreements,
    })
}

/// The team with this id. The save's id must lead to one main team only.
fn find_team(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    id: u32,
) -> Result<Team, LiveError> {
    let vtable = team_vtable(client, session, pid)?;
    for fresh in [false, true] {
        let mut found = Vec::new();
        for address in all_teams(client, session, pid, fresh)? {
            let Ok(object) = client.read(address, transfer::TEAM_LEN) else {
                continue;
            };
            if object[transfer::TEAM_ID_OFFSET..].starts_with(&id.to_le_bytes()) {
                let team = Team::read(address, &object);
                found.extend(team.filter(|team| team.vtable == vtable && team.is_main()));
            }
        }
        if let [team] = found.as_slice() {
            return read_team(client, team.address, &vtable).map_err(|_| LiveError::ClubNotFound);
        }
    }
    Err(LiveError::ClubNotFound)
}

fn is_female(client: &mut Client, player: u64) -> Result<bool, LiveError> {
    let person = player + transfer::PLAYER_PERSON_OFFSET + staff_shift(client, player);
    let flags = client.read(person + transfer::PERSON_FLAGS_OFFSET, 1)?;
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

/// The name the compiler stored for an object's class, found through its
/// vtable: Microsoft's layout on Windows and Apple's on macOS.
fn class_name(client: &mut Client, object: u64) -> Result<String, LiveError> {
    let vtable = read_u64(client, object)?;
    let before = vtable.checked_sub(MARKER_LEN as u64).ok_or(LiveError::Changed)?;
    let kind = read_u64(client, before)?;
    let name = if cfg!(target_os = "macos") {
        // The top bit is a flag, not part of the address.
        read_u64(client, kind + MARKER_LEN as u64)? & (u64::MAX >> 1)
    } else {
        let mut field = |offset: u64| -> Result<u64, LiveError> {
            let bytes = client.read(kind + offset, 4)?.try_into().map_err(|_| LiveError::Changed)?;
            Ok(u64::from(u32::from_le_bytes(bytes)))
        };
        let image = kind.checked_sub(field(20)?).ok_or(LiveError::Changed)?;
        image + field(12)? + 2 * MARKER_LEN as u64
    };
    let bytes = client.read(name, CLASS_NAME_LEN)?;
    Ok(bytes.iter().take_while(|byte| **byte != 0).map(|&byte| char::from(byte)).collect())
}

/// Clubs in the leagues being played, and the user's, have detailed finances.
/// The others have the basic kind, so a club with it is not the user's.
fn is_background_club(client: &mut Client, club: u64) -> bool {
    read_u64(client, club + transfer::CLUB_FINANCE_OFFSET)
        .and_then(|finance| class_name(client, finance))
        .is_ok_and(|name| name.contains(BASIC_FINANCE_CLASS))
}

/// The team with the fewest players that can trade lists.
fn find_donor(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    need: Need,
    exclude: &[u64],
) -> Result<u64, LiveError> {
    let vtable = team_vtable(client, session, pid)?;
    let mut donors: Vec<Team> = Vec::new();
    for address in all_teams(client, session, pid, false)? {
        if exclude.contains(&address) {
            continue;
        }
        let Ok(object) = client.read(address, transfer::TEAM_LEN) else {
            continue;
        };
        let team = Team::read(address, &object).filter(|team| team.vtable == vtable);
        donors.extend(team.filter(|team| team.count() > 0 && transfer::can_donate(team, need)));
    }
    donors.sort_by_key(|team| (team.count(), team.room()));
    for donor in donors {
        if !is_background_club(client, donor.club) {
            continue;
        }
        let donor = read_team(client, donor.address, &vtable);
        if let Some(donor) = donor.ok().filter(|donor| is_in_use(client, donor)) {
            return Ok(donor.address);
        }
    }
    Err(LiveError::NoRoom)
}

/// The places where these teams name the person captain or vice-captain.
fn captaincies(client: &mut Client, teams: &[u64], person: u64) -> Result<Vec<u64>, LiveError> {
    let mut places = Vec::new();
    for team in teams {
        for i in 0..transfer::CAPTAIN_COUNT {
            let place = team + transfer::TEAM_CAPTAINS_OFFSET + i * MARKER_LEN as u64;
            if read_u64(client, place)? == person {
                places.push(place);
            }
        }
    }
    Ok(places)
}

/// The weakest of the first amateurs found whose contract a free agent can
/// take: at a background club, in one squad, and unknown to the editor's log.
fn find_amateur(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    exclude: u64,
) -> Result<(u64, Placement), LiveError> {
    let marker = session.cached(pid).ok_or(LiveError::NotFound)?;
    let vtable = team_vtable(client, session, pid)?;
    let contracts = session.contract_vtable(pid).ok_or(LiveError::NoAmateur)?;
    let edited: Vec<u64> = session.pending(pid).1.iter().map(|change| change.address).collect();
    let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&contracts)))?;
    let mut amateurs = Vec::new();
    for address in reply.split_whitespace().skip(2).filter_map(parse_address) {
        if amateurs.len() == MAX_AMATEURS {
            break;
        }
        let Ok(object) = client.read(address, contract::LEN) else {
            continue;
        };
        let Some(layout) = Layout::read(&object).filter(Layout::can_be_reused) else {
            continue;
        };
        let player = layout.person.saturating_sub(transfer::PLAYER_PERSON_OFFSET);
        let linked = player > transfer::PLAYER_START_OFFSET
            && !edited.contains(&player)
            && has_marker(client, player, &marker)
            && read_u64(client, player + contract::POINTER_OFFSET).is_ok_and(|own| own == address)
            && read_u64(client, player + transfer::PLAYER_AGREEMENTS_OFFSET).is_ok_and(|a| a == 0);
        if let (true, Ok((_, potential))) = (linked, read_abilities(client, player)) {
            amateurs.push((potential, player));
        }
    }
    amateurs.sort_unstable();
    for (_, player) in amateurs {
        let Ok(placement) = read_placement(client, session, pid, player) else {
            continue;
        };
        let team = read_team(client, placement.team, &vtable)?;
        let person = player + transfer::PLAYER_PERSON_OFFSET;
        let named = captaincies(client, &[placement.team, placement.contract_team], person)?;
        if team.count() > 1
            && placement.team != exclude
            && named.is_empty()
            && is_background_club(client, team.club)
        {
            return Ok((player, placement));
        }
    }
    Err(LiveError::NoAmateur)
}

/// What the squad's middle earner makes, to start a new contract with.
fn usual_wage(client: &mut Client, team: &Team) -> u32 {
    let mut wages: Vec<u32> = Vec::new();
    for start in team.players() {
        let player = start + transfer::PLAYER_START_OFFSET;
        let pointer = player + contract::POINTER_OFFSET + staff_shift(client, player);
        let wage = read_u64(client, pointer)
            .and_then(|contract| client.read(contract + contract::WAGE_OFFSET as u64, 4));
        wages.extend(wage.ok().and_then(|bytes| bytes.try_into().ok()).map(u32::from_le_bytes));
    }
    wages.sort_unstable();
    wages.get(wages.len() / 2).copied().unwrap_or(0)
}

/// The name of a person, which the game keeps in a list of names.
fn read_name(client: &mut Client, address: u64) -> Option<String> {
    let name = read_u64(client, address).ok()?;
    read_text(client, name)
}

/// Text as the game stores it: a pointer to a length and the letters.
fn read_text(client: &mut Client, address: u64) -> Option<String> {
    let name = read_u64(client, address).ok()?;
    let len = u32::from_le_bytes(client.read(name, 4).ok()?.try_into().ok()?) as usize;
    if !(1..=MAX_NAME_LEN).contains(&len) {
        return None;
    }
    String::from_utf8(client.read(name + 4, len).ok()?).ok()
}

fn player_name(client: &mut Client, player: u64) -> Option<String> {
    let names = player + transfer::PLAYER_PERSON_OFFSET + transfer::PERSON_NAMES_OFFSET;
    let first = read_name(client, names);
    let last = read_name(client, names + MARKER_LEN as u64);
    let parts: Vec<String> = [first, last].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// Everything a transfer changes, decided before the game stops.
#[derive(Debug, Default)]
struct Plan {
    /// Players and where they go.
    moves: Vec<(u64, Placement)>,
    /// Whole objects and fields to replace.
    fields: Vec<contract::Write>,
    /// Balances and what is added to them.
    money: Vec<(u64, i64)>,
}

#[derive(Debug)]
enum Stop {
    Room(Need),
    Error(LiveError),
}

impl From<LiveError> for Stop {
    fn from(error: LiveError) -> Self {
        Self::Error(error)
    }
}

/// Every write the plan needs, from what the game holds now.
fn plan_writes(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    plan: &Plan,
    donors: &[u64],
) -> Result<Vec<contract::Write>, Stop> {
    let vtable = team_vtable(client, session, pid)?;
    let mut moves = Vec::new();
    let mut addresses: Vec<u64> = Vec::new();
    for (player, to) in &plan.moves {
        let from = read_placement(client, session, pid, *player)?;
        addresses.extend(from.squads.iter().chain(&to.squads));
        moves.push((*player, from, to));
    }
    addresses.extend(donors);
    let mut teams: Vec<Team> = Vec::new();
    for address in addresses {
        if !teams.iter().any(|team| team.address == address) {
            teams.push(read_team(client, address, &vtable)?);
        }
    }
    let mut squads = Squads::new(teams);
    for (player, from, to) in &moves {
        let start = player - transfer::PLAYER_START_OFFSET;
        let mut left = from.squads.iter().filter(|team| !to.squads.contains(team));
        if !left.all(|&team| squads.remove(team, start)) {
            return Err(LiveError::Changed.into());
        }
    }
    for (player, from, to) in &moves {
        let start = player - transfer::PLAYER_START_OFFSET;
        for &team in to.squads.iter().filter(|team| !from.squads.contains(team)) {
            squads.add(team, start).ok_or(LiveError::Changed)?.map_err(Stop::Room)?;
        }
    }
    let mut writes = squads.writes();
    for (player, from, to) in &moves {
        let shift = staff_shift(client, *player);
        let mut link = |address: u64, from: u64, to: u64| {
            writes.push(contract::Write::new(address, &from.to_le_bytes(), &to.to_le_bytes()));
        };
        link(player - transfer::PLAYER_TEAM_OFFSET, from.team, to.team);
        link(player + contract::POINTER_OFFSET + shift, from.contract, to.contract);
        link(player + transfer::PLAYER_AGREEMENTS_OFFSET + shift, from.agreements, to.agreements);
        let joined = player + transfer::PLAYER_JOINED_OFFSET;
        if from.contract == to.contract && !to.is_free() {
            let contract = from.contract;
            link(contract + contract::CLUB_OFFSET as u64, from.contract_team, to.contract_team);
            let second = contract + contract::SECOND_CLUB_OFFSET;
            link(second, from.contract_second, to.contract_second);
            let joined = contract + contract::JOINED_OFFSET as u64;
            writes.push(contract::Write::new(joined, &from.contract_joined, &to.contract_joined));
        }
        writes.push(contract::Write::new(joined, &from.player_joined, &to.player_joined));
    }
    writes.extend(plan.fields.iter().cloned());
    for &(address, change) in &plan.money {
        let bytes = client.read(address, 4)?.try_into().map_err(|_| LiveError::Changed)?;
        let balance = i32::from_le_bytes(bytes);
        let after = i32::try_from(i64::from(balance) + change).map_err(|_| LiveError::BadFee)?;
        writes.push(contract::Write::new(address, &balance.to_le_bytes(), &after.to_le_bytes()));
    }
    writes.retain(|write| write.expected != write.new);
    Ok(writes)
}

/// Makes every write with the game stopped, or none of them.
fn apply_all(client: &mut Client, writes: &[contract::Write]) -> Result<(), LiveError> {
    let mut line = String::from("APPLY");
    for write in writes {
        let (expected, new) = (&write.expected, &write.new);
        line.push_str(&format!(
            " {:x}:{}:{}",
            write.address,
            fm_live::hex::encode(expected),
            fm_live::hex::encode(new)
        ));
    }
    match client.ask(&line)?.as_str() {
        "OK" => Ok(()),
        "ERR CannotPause" => Err(LiveError::CannotPause),
        _ => Err(LiveError::Changed),
    }
}

/// Teams that must trade lists with a full one, found while the game runs.
fn find_donors(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    plan: &Plan,
) -> Result<Vec<u64>, LiveError> {
    let mut donors = Vec::new();
    loop {
        let need = match plan_writes(client, session, pid, plan, &donors) {
            Ok(_) => return Ok(donors),
            Err(Stop::Error(error)) => return Err(error),
            Err(Stop::Room(need)) => need,
        };
        if donors.len() == MAX_DONORS {
            return Err(LiveError::NoRoom);
        }
        let mut exclude = donors.clone();
        for (player, to) in &plan.moves {
            exclude.extend(&to.squads);
            exclude.extend(read_placement(client, session, pid, *player)?.squads);
        }
        donors.push(find_donor(client, session, pid, need, &exclude)?);
    }
}

/// Carries out a plan. The slow searches come first, and everything is read
/// again once nothing can change it. On macOS the game only stops for the
/// writes, which are refused when anything they replace has changed.
fn carry_out(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    plan: &Plan,
) -> Result<(), LiveError> {
    let donors = find_donors(client, session, pid, plan)?;
    let _paused = client.link.pause();
    let writes = match plan_writes(client, session, pid, plan, &donors) {
        Ok(writes) => writes,
        Err(Stop::Error(error)) => return Err(error),
        Err(Stop::Room(_)) => return Err(LiveError::Changed),
    };
    apply_all(client, &writes)
}

/// Moves a player to a club's main team.
pub fn transfer(
    session: &LiveSession,
    request: &TransferRequest,
    today: contract::Date,
) -> Result<TransferResult, LiveError> {
    transfer_with(&mut Client::connect()?, session, request, today)
}

fn balance_address(client: &mut Client, club: u64) -> Result<u64, LiveError> {
    match read_u64(client, club + transfer::CLUB_FINANCE_OFFSET)? {
        0 => Err(LiveError::BadFee),
        finance => Ok(finance + transfer::BALANCE_OFFSET),
    }
}

/// Decides a transfer without changing anything. A loan ends, and a contract
/// agreed for later is dropped, or the game would move the player again.
fn prepare_transfer(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
    request: &TransferRequest,
    today: contract::Date,
) -> Result<(Plan, TransferChange), LiveError> {
    let original = read_placement(client, session, pid, player)?;
    let to = find_team(client, session, pid, request.team)?;
    let person = player + transfer::PLAYER_PERSON_OFFSET + staff_shift(client, player);
    let mut plan = Plan::default();
    let mut payments = Vec::new();
    if !original.is_free() {
        let owner = read_team(client, original.contract_team, &to.vtable)?.club;
        if owner == to.club && original.squads == [original.team] {
            return Err(LiveError::SameClub);
        }
        if request.fee > 0 && owner != to.club {
            let buyer = balance_address(client, to.club)?;
            let seller = balance_address(client, owner)?;
            plan.money = vec![(buyer, -i64::from(request.fee)), (seller, i64::from(request.fee))];
            payments.push(Payment { buyer, seller, fee: request.fee });
        }
    }
    let start = player - transfer::PLAYER_START_OFFSET;
    if let Some(teammate) = to.players().into_iter().find(|&other| other != start) {
        let teammate = teammate + transfer::PLAYER_START_OFFSET;
        if is_female(client, teammate)? != is_female(client, player)? {
            return Err(LiveError::OtherGender);
        }
    }
    let mut applied = Placement {
        team: to.address,
        squads: vec![to.address],
        contract: original.contract,
        contract_team: to.address,
        contract_second: to.address,
        contract_joined: today.over(original.contract_joined),
        player_joined: today.over(original.player_joined),
        agreements: 0,
    };
    let mut captain_of = Vec::new();
    let mut signing = None;
    if original.is_free() {
        let (amateur, placement) = find_amateur(client, session, pid, to.address)?;
        let contract = placement.contract;
        let object = client.read(contract, contract::LEN)?;
        let wage = usual_wage(client, &to);
        let signed = contract::signed(&object, person, to.address, wage, today);
        plan.fields.push(contract::Write::new(contract, &object, &signed));
        plan.moves.push((amateur, Placement::free(placement.player_joined)));
        applied.contract = contract;
        applied.contract_joined = today.over([0; contract::DATE_LEN]);
        signing = Some(Signing { contract, original: object, amateur, placement });
    } else {
        let mut left = original.squads.clone();
        left.push(original.contract_team);
        left.retain(|&team| team != to.address);
        left.sort_unstable();
        left.dedup();
        captain_of = captaincies(client, &left, person)?;
        for &place in &captain_of {
            plan.fields.push(contract::Write::new(place, &person.to_le_bytes(), &[0; MARKER_LEN]));
        }
    }
    plan.moves.push((player, applied.clone()));
    let mut teams = Vec::new();
    for place in [Some(&original), Some(&applied), signing.as_ref().map(|signing| &signing.placement)]
        .into_iter()
        .flatten()
    {
        for team in [place.team, place.contract_team].iter().chain(&place.squads) {
            if *team != 0 && !teams.iter().any(|(known, _)| known == team) {
                teams.push((*team, read_team_id(client, *team)?));
            }
        }
    }
    Ok((plan, TransferChange { original, applied, signing, captain_of, payments, teams }))
}

fn transfer_with(
    client: &mut Client,
    session: &LiveSession,
    request: &TransferRequest,
    today: contract::Date,
) -> Result<TransferResult, LiveError> {
    let player = parse_address(&request.address).ok_or(LiveError::Changed)?;
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    if !has_marker(client, player, &marker) {
        return Err(LiveError::Changed);
    }
    check_person(client, player, request.uid)?;
    current_changes(client, session, &pid);
    session.forget_teams();
    let (plan, transfer) = prepare_transfer(client, session, &pid, player, request, today)?;
    let amateur = transfer.signing.as_ref().map(|signing| signing.amateur);
    let released = amateur.and_then(|amateur| player_name(client, amateur));
    let state = read_state(client, player)?;
    let change = Change {
        key: request.key.clone(),
        name: request.name.clone(),
        address: player,
        uid: Some(read_uid(client, player)?),
        original: state.clone(),
        applied: state,
        contract: None,
        transfer: Some(transfer),
        squad: SquadChange::default(),
        person: PersonChange::default(),
    };
    let before = session.log()?;
    session.record(&pid, &marker, change)?;
    carry_out(client, session, &pid, &plan).inspect_err(|_| session.reset_log(before))?;
    Ok(TransferResult { released })
}

/// Takes a player back to the first club, with the loan, captaincy and money
/// of then, and gives an amateur's contract back. An arrival date changed
/// since then stays as it is.
fn restore_transfer(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    player: u64,
    change: &TransferChange,
) -> Result<(), LiveError> {
    let now = read_placement(client, session, pid, player)?;
    let person = player + transfer::PLAYER_PERSON_OFFSET + staff_shift(client, player);
    let (applied, original) = (&change.applied, &change.original);
    let kept = |now, applied, original| if now == applied { original } else { now };
    let mut target = Placement {
        contract_joined: kept(now.contract_joined, applied.contract_joined, original.contract_joined),
        player_joined: kept(now.player_joined, applied.player_joined, original.player_joined),
        agreements: now.agreements,
        // The game may have replaced the contract with a renewed one.
        contract: now.contract,
        ..original.clone()
    };
    if now.agreements == applied.agreements {
        if original.agreements != 0 {
            read_agreements(client, original.agreements, person)?;
        }
        target.agreements = original.agreements;
    } else if original.squads.len() > 1 || original.is_free() {
        return Err(LiveError::Changed);
    }
    let mut plan = Plan::default();
    if let Some(signing) = &change.signing {
        let amateur = read_placement(client, session, pid, signing.amateur)?;
        if now.contract != signing.contract || !amateur.is_free() || amateur.agreements != 0 {
            return Err(LiveError::Changed);
        }
        let object = client.read(signing.contract, contract::LEN)?;
        let clauses = Layout::read(&object).is_some_and(|layout| layout.clauses_begin != 0);
        if clauses {
            // The game added a list of its own, which must not be lost.
            return Err(LiveError::Changed);
        }
        plan.fields.push(contract::Write::new(signing.contract, &object, &signing.original));
        plan.moves.push((signing.amateur, signing.placement.clone()));
        target = Placement { contract: 0, ..target };
    }
    for &place in &change.captain_of {
        if read_u64(client, place)? == 0 {
            plan.fields.push(contract::Write::new(place, &[0; MARKER_LEN], &person.to_le_bytes()));
        }
    }
    // One change per balance: a club can pay in one transfer and be paid in
    // the next.
    let mut money = std::collections::BTreeMap::new();
    for payment in &change.payments {
        *money.entry(payment.buyer).or_insert(0) += i64::from(payment.fee);
        *money.entry(payment.seller).or_insert(0) -= i64::from(payment.fee);
    }
    plan.money = money.into_iter().collect();
    plan.moves.push((player, target));
    carry_out(client, session, pid, &plan)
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
    uid: Option<u32>,
    /// Not a player: staff, or a club.
    staff: bool,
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
    let (marker, changes) = current_changes(client, session, &pid);
    let staff = session.current_staff(client, &pid);
    if changes.iter().any(|change| has_marker(client, change.address, &marker)) {
        session.remember(pid.clone(), marker);
    }
    let staff = staff.into_iter().map(|change| LiveChange {
        key: format!("staff|{}", change.uid),
        name: change.name,
        address: format!("{:x}", change.address),
        uid: Some(change.uid),
        staff: true,
    });
    let swaps = session.current_swaps(client, &pid).into_iter().enumerate().flat_map(|(i, swap)| {
        swap.people.map(|one| LiveChange {
            key: format!("swap|{i}|{}", one.uid),
            name: swap.name.clone(),
            address: format!("{:x}", one.person),
            uid: Some(one.uid),
            staff: true,
        })
    });
    let clubs = session.current_clubs(client, &pid).into_iter().map(|change| LiveChange {
        key: format!("{}|{}", change.subject.name(), change.id),
        name: change.name,
        address: format!("{:x}", change.team),
        uid: None,
        staff: true,
    });
    changes
        .into_iter()
        .map(|change| LiveChange {
            key: change.key,
            name: change.name,
            address: format!("{:x}", change.address),
            uid: change.uid,
            staff: false,
        })
        .chain(staff)
        .chain(swaps)
        .chain(clubs)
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
    let pointer = player + contract::POINTER_OFFSET + staff_shift(client, player);
    if read_u64(client, pointer)? != change.address {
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
    roster::restore(client, session, pid, marker, change.address)?;
    people::restore_player(client, session, pid, marker, change.address, change)?;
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
    session.freezes.around(|| restore_changes(client, session, address))
}

fn restore_changes(
    client: &mut Client,
    session: &LiveSession,
    address: Option<&str>,
) -> Result<(RestoreResult, Vec<(u64, Snapshot)>), LiveError> {
    let only = address.map(|text| parse_address(text).ok_or(LiveError::Changed)).transpose()?;
    let pid = client.pid()?;
    let (marker, changes) = current_changes(client, session, &pid);
    session.forget_teams();
    let mut result = RestoreResult::default();
    let mut states = Vec::new();
    for change in changes.iter().filter(|change| only.is_none_or(|only| only == change.address)) {
        match restore_change(client, session, &pid, change, &marker) {
            Ok(target) => {
                session.forget(change.address);
                result.restored.push(RestoredPlayer {
                    key: change.key.clone(),
                    player: LivePlayer::new(change.address, &target),
                });
                states.push((change.address, target));
            }
            Err(_) => result.failed += 1,
        }
    }
    let marker = session.cached(&pid).unwrap_or(marker);
    let mut swaps = session.current_swaps(client, &pid);
    swaps.retain(|swap| only.is_none_or(|only| swap.involves(only)));
    if !swaps.is_empty() {
        // What was changed in a contract after a trade needs its owner of then.
        for change in session.current_staff(client, &pid) {
            if only.is_none_or(|only| only == change.address) {
                let _ = people::restore(client, session, &pid, &marker, change.address, &change.change);
            }
        }
    }
    for swap in swaps.iter().rev() {
        match swap::restore(client, session, &pid, swap) {
            Ok(()) => session.forget_swap(swap),
            Err(_) => result.failed += 1,
        }
    }
    let staff = session.current_staff(client, &pid);
    for change in staff.iter().filter(|change| only.is_none_or(|only| only == change.address)) {
        match people::restore(client, session, &pid, &marker, change.address, &change.change) {
            Ok(()) => session.forget(change.address),
            Err(_) => result.failed += 1,
        }
    }
    let clubs = session.current_clubs(client, &pid);
    for change in clubs.iter().filter(|change| only.is_none_or(|only| only == change.team)) {
        match club::restore(client, change) {
            Ok(()) => session.forget(change.team),
            Err(_) => result.failed += 1,
        }
    }
    Ok((result, states))
}

#[cfg(test)]
mod tests {
    mod club_edits;
    mod world_edits;
    mod freezes;
    mod people_edits;
    mod roster_edits;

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
            uid: None,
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
        let found = locate_with(&mut client, &session, "player", &block, None, &[]).unwrap();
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
        locate_with(client, session, "first", &block, None, &[]).unwrap()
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
    /// A small world after the two players: contracts, teams, clubs and lists.
    const WORLD: u64 = SECOND_PLAYER + OBJECT_LEN;
    const WORLD_LEN: usize = 0xc000;
    const OWN_CONTRACT: u64 = WORLD + 0x100;
    const YOUTH_CONTRACT: u64 = WORLD + 0x200;
    const AGREEMENTS: u64 = WORLD + 0x600;
    const LOAN: u64 = WORLD + 0x700;
    const OLD_TEAM: u64 = WORLD + 0x1000;
    const NEW_TEAM: u64 = OLD_TEAM + 0x100;
    const THIRD_TEAM: u64 = OLD_TEAM + 0x200;
    const YOUTH_TEAM: u64 = OLD_TEAM + 0x300;
    const LISTS: u64 = 0x800;
    const CLUBS: u64 = WORLD + 0x2000;
    /// The game's code, with the names of the two kinds of finances.
    const IMAGE: u64 = WORLD + 0x3000;
    const DETAILED: u64 = IMAGE + 0x400;
    const FINANCES: u64 = WORLD + 0x4000;
    const PEOPLE: u64 = WORLD + 0x5000;
    const NEW_ID: u32 = 1191;

    /// The player to move, away from the others so that nothing overlaps.
    const MOVER: u64 = PEOPLE + 0x400;
    const TEAMMATE: u64 = PEOPLE + 0x800;
    const RIVAL: u64 = PEOPLE + 0xc00;
    const THIRD: u64 = PEOPLE + 0x1000;
    const YOUTH: u64 = PEOPLE + 0x1400;
    const YOUTH_FRIEND: u64 = PEOPLE + 0x1800;
    const MOVER_PERSON: u64 = MOVER + transfer::PLAYER_PERSON_OFFSET;

    fn put(game: &FakeGame, address: u64, value: u64) {
        game.write(address, &value.to_le_bytes());
    }

    /// Lays out a class the way this system's compiler does. Returns its vtable.
    fn set_class(game: &FakeGame, at: u64, name: &str) -> u64 {
        let (kind, vtable) = (at + 0x40, at + 0x10);
        put(game, vtable - 8, kind);
        if cfg!(target_os = "macos") {
            put(game, kind + 8, (at + 0x80) | 1 << 63);
        } else {
            game.write(kind + 12, &((at + 0x70 - IMAGE) as u32).to_le_bytes());
            game.write(kind + 20, &((kind - IMAGE) as u32).to_le_bytes());
        }
        game.write(at + 0x80, name.as_bytes());
        vtable
    }

    fn club_of(team: u64) -> u64 {
        CLUBS + (team - OLD_TEAM) * 2
    }

    fn balance_of(team: u64) -> u64 {
        FINANCES + (team - OLD_TEAM) + transfer::BALANCE_OFFSET
    }

    fn set_finance(game: &FakeGame, team: u64, class: u64) {
        let finance = balance_of(team) - transfer::BALANCE_OFFSET;
        put(game, finance, class + 0x10);
        put(game, club_of(team) + transfer::CLUB_FINANCE_OFFSET, finance);
    }

    fn set_team(game: &FakeGame, address: u64, id: u32, players: &[u64], room: u64) {
        let club = club_of(address);
        put(game, club, 0x1_7000_0010);
        set_finance(game, address, IMAGE);
        let teams = club + 0x180;
        put(game, teams, address);
        put(game, club + transfer::CLUB_TEAMS_OFFSET, teams);
        put(game, club + transfer::CLUB_TEAMS_OFFSET + 8, teams + 8);
        let list = address + LISTS;
        let end = list + players.len() as u64 * 8;
        game.write(address, &team_object(id, club, 0, [list, end, list + room * 8]));
        for (i, player) in players.iter().enumerate() {
            put(game, list + i as u64 * 8, player - transfer::PLAYER_START_OFFSET);
            put(game, player - transfer::PLAYER_TEAM_OFFSET, address);
        }
    }

    fn set_contract(game: &FakeGame, address: u64, player: u64, team: u64) {
        let person = player + transfer::PLAYER_PERSON_OFFSET;
        let mut object = contract_object(team, 0, 0, 0);
        object[8..16].copy_from_slice(&person.to_le_bytes());
        object[24..32].copy_from_slice(&team.to_le_bytes());
        game.write(address, &object);
        put(game, player + contract::POINTER_OFFSET, address);
        put(game, person, 0x1_7000_0020);
        game.write(player + transfer::PLAYER_JOINED_OFFSET, &[1, 0, 0xea, 7]);
    }

    /// The new team's list has `room` places, one of them taken.
    fn game_with_teams(room: u64) -> Arc<FakeGame> {
        let small = game();
        let mut bytes = std::mem::take(&mut *small.bytes.lock().unwrap());
        let player = bytes[..OBJECT_LEN as usize].to_vec();
        bytes.resize((WORLD - FIRST_PLAYER) as usize + MARKER_LEN + WORLD_LEN, 0);
        let game = FakeGame::new(bytes);
        let everyone = [MOVER, TEAMMATE, RIVAL, THIRD, YOUTH, YOUTH_FRIEND];
        for (i, address) in everyone.into_iter().enumerate() {
            game.write(address - MARKER_LEN as u64, &player);
            game.set(address + 20, 30 + i as u8);
        }
        set_class(&game, IMAGE, ".?AVCLUB_FINANCE_BASE@db@@");
        set_class(&game, DETAILED, ".?AVCLUB_FINANCE@db@@");
        set_contract(&game, OWN_CONTRACT, MOVER, OLD_TEAM);
        set_team(&game, OLD_TEAM, 10, &[TEAMMATE, MOVER], 2);
        set_team(&game, NEW_TEAM, NEW_ID, &[RIVAL], room);
        set_team(&game, THIRD_TEAM, 30, &[THIRD], 3);
        game
    }

    fn request() -> TransferRequest {
        let address = format!("{MOVER:x}");
        TransferRequest { key: "mover".into(), name: "Mover".into(), address, team: NEW_ID, fee: 0, uid: None }
    }

    fn squad(client: &mut Client, team: u64) -> Vec<u64> {
        let vtable = client.read(OLD_TEAM, MARKER_LEN).unwrap();
        let players = read_team(client, team, &vtable).unwrap().players();
        players.iter().map(|start| start + transfer::PLAYER_START_OFFSET).collect()
    }

    fn placement(client: &mut Client, session: &LiveSession, player: u64) -> Placement {
        let pid = client.pid().unwrap();
        read_placement(client, session, &pid, player).unwrap()
    }

    /// Runs a transfer, checks what it did, then takes the player back. The
    /// lists may have traded places, but everyone must be where they were.
    fn moves_and_returns(
        game: &Arc<FakeGame>,
        request: &TransferRequest,
        check: impl Fn(&FakeGame, &TransferResult, &Placement),
    ) {
        let folder = tempfile::tempdir().unwrap();
        let mut client = connect(game);
        let session = session_in(&folder, &mut client);
        let teams = [OLD_TEAM, NEW_TEAM, THIRD_TEAM];
        let sorted = |client: &mut Client| {
            teams.map(|team| {
                let mut players = squad(client, team);
                players.sort_unstable();
                players
            })
        };
        let (original, before) = (placement(&mut client, &session, MOVER), sorted(&mut client));
        let result = transfer_with(&mut client, &session, request, TODAY).unwrap();
        let now = placement(&mut client, &session, MOVER);
        assert_eq!((now.contract_team, &now.squads), (now.team, &vec![now.team]));
        for team in teams {
            let listed = squad(&mut client, team).iter().filter(|&&player| player == MOVER).count();
            assert_eq!(listed, usize::from(team == now.team));
        }
        assert_eq!(changes_with(&mut client, &session).len(), 1);
        check(game, &result, &now);

        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (1, 0));
        assert_eq!(placement(&mut client, &session, MOVER), original);
        assert_eq!(sorted(&mut client), before);
        assert!(changes_with(&mut client, &session).is_empty());
    }

    #[test]
    fn transfers_a_player_and_takes_the_player_back() {
        let joined = |_: &FakeGame, result: &TransferResult, now: &Placement| {
            let today = [200, 0, 0xeb, 7];
            assert_eq!((now.team, now.contract_joined, now.player_joined), (NEW_TEAM, today, today));
            assert_eq!(result.released, None);
        };
        // With room in the new team, by trading with the old one, which has
        // two places, and by trading with the third one.
        moves_and_returns(&game_with_teams(2), &request(), joined);
        moves_and_returns(&game_with_teams(1), &request(), joined);
        let full = game_with_teams(1);
        set_team(&full, NEW_TEAM, NEW_ID, &[RIVAL, YOUTH], 2);
        moves_and_returns(&full, &request(), joined);
    }

    /// The mover belongs to the old team and plays for the third one.
    fn game_with_loan() -> Arc<FakeGame> {
        let game = game_with_teams(1);
        set_team(&game, THIRD_TEAM, 30, &[THIRD, MOVER], 3);
        put(&game, MOVER + transfer::PLAYER_AGREEMENTS_OFFSET, AGREEMENTS);
        put(&game, AGREEMENTS, LOAN);
        put(&game, LOAN + contract::PERSON_OFFSET as u64, MOVER_PERSON);
        put(&game, LOAN + contract::CLUB_OFFSET as u64, THIRD_TEAM);
        game
    }

    #[test]
    fn ends_a_loan_and_brings_it_back() {
        moves_and_returns(&game_with_loan(), &request(), |_, _, now| {
            assert_eq!((now.team, now.agreements), (NEW_TEAM, 0));
        });
    }

    #[test]
    fn sells_a_loaned_player_to_either_club() {
        for (id, team) in [(30, THIRD_TEAM), (10, OLD_TEAM)] {
            let request = TransferRequest { team: id, ..request() };
            moves_and_returns(&game_with_loan(), &request, |_, _, now| {
                assert_eq!((now.team, now.agreements), (team, 0));
            });
        }
    }

    #[test]
    fn transfers_from_a_team_of_another_club() {
        // Some reserve teams are clubs of their own, without a loan.
        let game = game_with_teams(2);
        set_team(&game, OLD_TEAM, 10, &[TEAMMATE], 2);
        set_team(&game, THIRD_TEAM, 30, &[THIRD, MOVER], 3);
        put(&game, OWN_CONTRACT + contract::SECOND_CLUB_OFFSET, THIRD_TEAM);
        moves_and_returns(&game, &request(), |_, _, now| {
            assert_eq!((now.team, now.contract_second), (NEW_TEAM, NEW_TEAM));
        });
    }

    #[test]
    fn drops_a_contract_agreed_for_later() {
        let game = game_with_teams(2);
        put(&game, MOVER + transfer::PLAYER_AGREEMENTS_OFFSET, AGREEMENTS);
        put(&game, AGREEMENTS + 2 * 8, LOAN);
        put(&game, LOAN + contract::PERSON_OFFSET as u64, MOVER_PERSON);
        moves_and_returns(&game, &request(), |_, _, now| assert_eq!(now.agreements, 0));
    }

    #[test]
    fn transfers_a_player_who_is_also_staff() {
        let game = game_with_teams(2);
        let person = MOVER_PERSON + transfer::STAFF_LEN;
        put(&game, MOVER + contract::POINTER_OFFSET, 0x33);
        put(&game, MOVER + contract::POINTER_OFFSET + transfer::STAFF_LEN, OWN_CONTRACT);
        put(&game, OWN_CONTRACT + contract::PERSON_OFFSET as u64, person);
        put(&game, person, 0x1_7000_0020);
        game.write(person + transfer::PERSON_UID_OFFSET, &[7, 1, 0, 0, 7, 1, 0, 0]);
        moves_and_returns(&game, &request(), |_, _, now| {
            assert_eq!((now.team, now.contract), (NEW_TEAM, OWN_CONTRACT));
        });
    }

    #[test]
    fn leaves_the_old_team_without_its_captain() {
        let game = game_with_teams(2);
        let vice = OLD_TEAM + transfer::TEAM_CAPTAINS_OFFSET + 8;
        let captain = OLD_TEAM + transfer::TEAM_CAPTAINS_OFFSET;
        let other = TEAMMATE + transfer::PLAYER_PERSON_OFFSET;
        put(&game, vice, MOVER_PERSON);
        put(&game, captain, other);
        moves_and_returns(&game, &request(), |game, _, _| {
            assert_eq!((read_u64_at(game, captain), read_u64_at(game, vice)), (other, 0));
        });
        assert_eq!(read_u64_at(&game, vice), MOVER_PERSON);
    }

    /// The mover has no club, and a youth team has an amateur.
    fn game_with_free_agent() -> Arc<FakeGame> {
        let game = game_with_teams(1);
        set_team(&game, OLD_TEAM, 10, &[TEAMMATE], 2);
        put(&game, MOVER - transfer::PLAYER_TEAM_OFFSET, 0);
        put(&game, MOVER + contract::POINTER_OFFSET, 0);
        // Any contract teaches the vtables. This one is not an amateur's.
        set_contract(&game, OWN_CONTRACT, TEAMMATE, OLD_TEAM);
        set_contract(&game, WORLD + 0x300, RIVAL, NEW_TEAM);
        game.write(WORLD + 0x300 + contract::WAGE_OFFSET as u64, &900u32.to_le_bytes());
        set_contract(&game, YOUTH_CONTRACT, YOUTH, YOUTH_TEAM);
        game.write(YOUTH_CONTRACT + contract::WAGE_OFFSET as u64, &[0; 4]);
        game.set(YOUTH_CONTRACT + 195, 2);
        set_team(&game, YOUTH_TEAM, 40, &[YOUTH, YOUTH_FRIEND], 2);
        let name = WORLD + 0x900;
        put(&game, YOUTH + transfer::PLAYER_PERSON_OFFSET + transfer::PERSON_NAMES_OFFSET, name);
        put(&game, name, name + 8);
        game.write(name + 8, &[3, 0, 0, 0, b'R', b'u', b'i']);
        game
    }

    #[test]
    fn signs_a_free_agent_and_gives_the_contract_back() {
        let game = game_with_free_agent();
        let mut contract = vec![0; contract::LEN];
        game.read(YOUTH_CONTRACT, &mut contract);
        moves_and_returns(&game, &request(), |game, result, now| {
            assert_eq!((now.team, now.contract), (NEW_TEAM, YOUTH_CONTRACT));
            assert_eq!(result.released.as_deref(), Some("Rui"));
            assert_eq!(read_u64_at(game, YOUTH + contract::POINTER_OFFSET), 0);
            assert_eq!(read_u64_at(game, YOUTH - transfer::PLAYER_TEAM_OFFSET), 0);
            let mut wage = [0; 4];
            game.read(YOUTH_CONTRACT + contract::WAGE_OFFSET as u64, &mut wage);
            assert_eq!(u32::from_le_bytes(wage), 900);
        });
        let mut after = vec![0; contract::LEN];
        game.read(YOUTH_CONTRACT, &mut after);
        assert_eq!(after, contract);
        let mut client = connect(&game);
        assert_eq!(squad(&mut client, YOUTH_TEAM), [YOUTH_FRIEND, YOUTH]);
    }

    #[test]
    fn refuses_a_free_agent_without_an_amateur() {
        let game = game_with_free_agent();
        set_finance(&game, YOUTH_TEAM, DETAILED);
        assert_eq!(refused(&game), LiveError::NoAmateur);
    }

    fn money(game: &FakeGame, team: u64) -> i32 {
        let mut bytes = [0; 4];
        game.read(balance_of(team), &mut bytes);
        i32::from_le_bytes(bytes)
    }

    #[test]
    fn pays_the_old_club_and_undoes_it() {
        let game = game_with_teams(2);
        game.write(balance_of(NEW_TEAM), &5_000i32.to_le_bytes());
        let request = TransferRequest { fee: 7_000, ..request() };
        moves_and_returns(&game, &request, |game, _, _| {
            assert_eq!((money(game, NEW_TEAM), money(game, OLD_TEAM)), (-2_000, 7_000));
        });
        assert_eq!((money(&game, NEW_TEAM), money(&game, OLD_TEAM)), (5_000, 0));
    }

    fn set_uid(game: &FakeGame, player: u64, uid: u32) {
        let person = player + transfer::PLAYER_PERSON_OFFSET;
        game.write(person + transfer::PERSON_UID_OFFSET, &uid.to_le_bytes());
    }

    /// Loading a career without closing the game leaves the log as it was,
    /// with someone else at the address of the player.
    #[test]
    fn forgets_changes_from_a_career_that_was_closed() {
        let (game, folder) = (game_with_teams(2), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        set_uid(&game, MOVER, 7);
        let request = TransferRequest { uid: Some(7), ..request() };
        transfer_with(&mut client, &session, &request, TODAY).unwrap();
        assert_eq!(changes_with(&mut client, &session).len(), 1);

        set_uid(&game, MOVER, 8);
        let before = game.bytes.lock().unwrap().clone();
        let block = client.read(TEAMMATE, BLOCK_LEN).unwrap();
        let found = locate_with(&mut client, &session, "mover", &block, None, &[]).unwrap();
        assert_eq!(found.address, format!("{TEAMMATE:x}"));
        assert!(session.log().unwrap().changes.is_empty());
        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (0, 0));
        assert!(*game.bytes.lock().unwrap() == before, "the game was changed");
    }

    #[test]
    fn forgets_a_transfer_between_teams_that_moved() {
        let (game, folder) = (game_with_teams(2), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        transfer_with(&mut client, &session, &request(), TODAY).unwrap();
        game.write(OLD_TEAM + transfer::TEAM_ID_OFFSET as u64, &99u32.to_le_bytes());
        assert!(changes_with(&mut client, &session).is_empty());
        assert!(session.log().unwrap().changes.is_empty());
    }

    #[test]
    fn never_changes_another_person() {
        let (game, folder) = (game_with_teams(2), tempfile::tempdir().unwrap());
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        set_uid(&game, MOVER, 8);
        let before = game.bytes.lock().unwrap().clone();
        let request = TransferRequest { uid: Some(7), ..request() };
        let refused = transfer_with(&mut client, &session, &request, TODAY).unwrap_err();
        assert_eq!(refused, LiveError::Changed);
        let edit = LiveEdit { uid: Some(7), ..edit(&game, MOVER, 20, 99, 150) };
        assert_eq!(apply_with(&mut client, &session, &edit), Err(LiveError::Changed));
        let block = client.read(MOVER, BLOCK_LEN).unwrap();
        let found = locate_with(&mut client, &session, "mover", &block, Some(7), &[]);
        assert_eq!(found.err(), Some(LiveError::NotFound));
        assert!(*game.bytes.lock().unwrap() == before, "the game was changed");
        assert!(session.log().unwrap().changes.is_empty());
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
        let half_free = game_with_teams(2);
        put(&half_free, MOVER + contract::POINTER_OFFSET, 0);
        assert_eq!(refused(&half_free), LiveError::NoContract);

        let owner_unknown = game_with_loan();
        set_team(&owner_unknown, OLD_TEAM, 10, &[TEAMMATE], 2);
        assert_eq!(refused(&owner_unknown), LiveError::OnLoan);

        let not_agreements = game_with_loan();
        put(&not_agreements, LOAN + contract::PERSON_OFFSET as u64, 0x77);
        assert_eq!(refused(&not_agreements), LiveError::Changed);

        let other_gender = game_with_teams(2);
        let flags = RIVAL + transfer::PLAYER_PERSON_OFFSET + transfer::PERSON_FLAGS_OFFSET;
        other_gender.set(flags, transfer::FEMALE_FLAG);
        assert_eq!(refused(&other_gender), LiveError::OtherGender);

        let unknown = game_with_teams(2);
        unknown.write(NEW_TEAM + transfer::TEAM_ID_OFFSET as u64, &[1, 1, 1, 1]);
        assert_eq!(refused(&unknown), LiveError::ClubNotFound);

        let same = game_with_teams(2);
        put(&same, NEW_TEAM + 48, club_of(OLD_TEAM));
        assert_eq!(refused(&same), LiveError::SameClub);

        let running = game_with_teams(2);
        running.can_pause.store(false, Ordering::Relaxed);
        assert_eq!(refused(&running), LiveError::CannotPause);
    }

    #[test]
    fn refuses_a_transfer_without_room_anywhere() {
        let full = || {
            let game = game_with_teams(1);
            set_team(&game, NEW_TEAM, NEW_ID, &[RIVAL, YOUTH], 2);
            game
        };
        // A team no player points back to may be memory the game gave up.
        let unused = full();
        put(&unused, THIRD - transfer::PLAYER_TEAM_OFFSET, 0);
        assert_eq!(refused(&unused), LiveError::NoRoom);
        // The user's own club is never the one that trades lists.
        let users = full();
        set_finance(&users, THIRD_TEAM, DETAILED);
        assert_eq!(refused(&users), LiveError::NoRoom);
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
        put(&game, MOVER - transfer::PLAYER_TEAM_OFFSET, THIRD_TEAM);
        let result = restore_with(&mut client, &session, None).unwrap();
        assert_eq!((result.restored.len(), result.failed), (0, 1));
        assert_eq!(changes_with(&mut client, &session).len(), 1);
    }

    /// Plans transfers in the running game without changing it, and reports
    /// what each would do. FM27_STEP takes one player in so many, and
    /// FM27_LOANS=1 only those that two teams list:
    /// FM27_SAVE=/path/save.fm cargo test plans_transfers -- --ignored --nocapture
    #[test]
    #[cfg(windows)]
    #[ignore = "needs FM27 open and a save in FM27_SAVE"]
    fn plans_transfers_in_the_running_game() {
        let save = std::env::var("FM27_SAVE").unwrap();
        let database = fm_save::read_database(std::path::Path::new(&save)).unwrap();
        let today = database.today.unwrap();
        let today = contract::Date { year: today.year, day: today.day };
        let players: Vec<_> = database
            .players
            .iter()
            .filter(|p| p.gender == Some(fm_save::Gender::Male))
            .map(|p| [p.positions.as_slice(), &p.attributes].concat())
            .collect();
        let mut client = Client::connect().unwrap();
        let folder = tempfile::tempdir().unwrap();
        let session = LiveSession::with_log(folder.path().join("log.json"));
        players.iter().step_by(players.len() / 40).find_map(|block| {
            locate_with(&mut client, &session, "probe", block, None, &[]).ok()
        });
        let pid = client.pid().unwrap();
        let marker = session.cached(&pid).unwrap();
        let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&marker))).unwrap();
        let all: Vec<u64> = reply
            .split_whitespace()
            .skip(2)
            .filter_map(parse_address)
            .map(|address| address + MARKER_LEN as u64)
            .collect();
        let step = std::env::var("FM27_STEP").map_or(97, |step| step.parse().unwrap());
        let mut seen: std::collections::BTreeMap<(String, String), usize> = Default::default();
        let mut slowest = std::time::Duration::ZERO;
        for &player in all.iter().step_by(step) {
            if read_abilities(&mut client, player).is_err()
                || is_female(&mut client, player).unwrap_or(true)
            {
                continue;
            }
            let now = read_placement(&mut client, &session, &pid, player);
            let in_two = now.as_ref().is_ok_and(|now| now.squads.len() > 1)
                || now == Err(LiveError::OnLoan);
            if std::env::var("FM27_LOANS").is_ok() && !in_two {
                continue;
            }
            let kind = match now {
                Ok(now) if now.is_free() => "free".to_string(),
                Ok(now) if now.agreements != 0 => format!("agreements, {} squads", now.squads.len()),
                Ok(_) => "plain".to_string(),
                Err(error) => format!("{error:?}"),
            };
            let started = std::time::Instant::now();
            let request = TransferRequest { team: 602, fee: 1_000_000, ..request() };
            let plan = prepare_transfer(&mut client, &session, &pid, player, &request, today)
                .and_then(|(plan, _)| {
                    assert_eq!(plan.money.iter().map(|&(_, change)| change).sum::<i64>(), 0);
                    let donors = find_donors(&mut client, &session, &pid, &plan)?;
                    plan_writes(&mut client, &session, &pid, &plan, &donors)
                        .map_err(|_| LiveError::Changed)?;
                    Ok(donors.len())
                });
            slowest = slowest.max(started.elapsed());
            *seen.entry((kind, format!("{plan:?}"))).or_default() += 1;
        }
        for ((kind, plan), count) in &seen {
            println!("{count:6}  {kind}: {plan}");
        }
        println!("slowest {slowest:?}");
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
            let Ok(found) = locate_with(&mut client, &session, "probe", &block, None, &candidates) else {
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
        let found = locate_with(&mut client, &session, &key, &save_block, None, &[]).unwrap();
        assert_eq!(found.address, format!("{FIRST_PLAYER:x}"));
        assert_eq!(found.attributes, vec![50; ATTRIBUTE_COUNT]);
    }
}
