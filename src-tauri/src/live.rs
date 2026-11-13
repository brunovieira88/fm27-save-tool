use std::path::PathBuf;
use std::sync::Mutex;

use fm_live::memory::Memory;
use fm_live::protocol::{self, PROTOCOL_VERSION};
use fm_save::{ATTRIBUTE_COUNT, POSITION_COUNT};
use serde::{Deserialize, Serialize};

use crate::undo::{self, Change, Snapshot, UndoLog};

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
}

/// Answers requests here, with the protocol code the macOS module also runs.
struct ProtocolLink<M: Memory>(M);

impl<M: Memory> Link for ProtocolLink<M> {
    fn ask(&mut self, line: &str) -> Result<String, LiveError> {
        Ok(protocol::handle(&self.0, line))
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

/// Remembers the marker of the running game, which changes on every launch,
/// and what the app changed in it.
pub struct LiveSession {
    game: Mutex<Option<(String, Vec<u8>)>>,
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
        session.as_ref().filter(|(known, _)| known == pid).map(|(_, marker)| marker.clone())
    }

    fn remember(&self, pid: String, marker: Vec<u8>) {
        if let Ok(mut session) = self.game.lock() {
            *session = Some((pid, marker));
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
pub struct LivePlayer {
    address: String,
    positions: Vec<u8>,
    attributes: Vec<u8>,
    current_ability: u16,
    potential_ability: u16,
}

impl LivePlayer {
    fn new(address: u64, state: &Snapshot) -> Self {
        Self {
            address: format!("{address:x}"),
            positions: state.block[..POSITION_COUNT].to_vec(),
            attributes: state.block[POSITION_COUNT..].to_vec(),
            current_ability: state.current,
            potential_ability: state.potential,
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
    Ok(LivePlayer::new(address, &read_state(client, address)?))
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
    let change = Change {
        key: edit.key.clone(),
        name: edit.name.clone(),
        address,
        original: live.clone(),
        applied: after.clone(),
    };
    session.record(&pid, &marker, change)?;
    write_state(client, address, &live, &after)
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

fn restore_change(
    client: &mut Client,
    change: &Change,
    marker: &[u8],
) -> Result<Snapshot, LiveError> {
    if !has_marker(client, change.address, marker) {
        return Err(LiveError::Changed);
    }
    let live = read_state(client, change.address)?;
    let target = undo::restored(change, &live).ok_or(LiveError::Changed)?;
    write_state(client, change.address, &live, &target)?;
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
        match restore_change(client, change, &marker) {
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
    use fm_live::memory::Region;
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
    }

    impl Memory for FakeGame {
        fn data_regions(&self) -> Vec<Region> {
            let len = self.bytes.lock().unwrap().len() as u64;
            vec![Region { start: FIRST_PLAYER - MARKER_LEN as u64, len }]
        }

        fn read(&self, address: u64, buffer: &mut [u8]) -> bool {
            let start = (address - self.data_regions()[0].start) as usize;
            match self.bytes.lock().unwrap().get(start..start + buffer.len()) {
                Some(source) => {
                    buffer.copy_from_slice(source);
                    true
                }
                None => false,
            }
        }

        fn write(&self, address: u64, bytes: &[u8]) -> bool {
            let start = (address - self.data_regions()[0].start) as usize;
            self.bytes.lock().unwrap()[start..start + bytes.len()].copy_from_slice(bytes);
            true
        }
    }

    impl FakeGame {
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
        Arc::new(FakeGame { bytes: Mutex::new(bytes) })
    }

    /// The test keeps its own handle on the game to check what changed.
    struct Shared(Arc<FakeGame>);

    impl Memory for Shared {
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
