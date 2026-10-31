use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;

use fm_live::protocol::PROTOCOL_VERSION;
use fm_save::{ATTRIBUTE_COUNT, POSITION_COUNT};
use serde::{Deserialize, Serialize};

const SOCKET_NAME: &str = "fm27-live.sock";
const STEAM_APP_ID: &str = "4530370";
const GAME_APP: &str = "Steam/steamapps/common/Football Manager 27/fm.app";
const REPLY_TIMEOUT: Duration = Duration::from_secs(60);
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
        }
    }
}

pub fn socket_path() -> PathBuf {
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

struct Client {
    writer: UnixStream,
    reader: BufReader<UnixStream>,
}

impl Client {
    fn connect() -> Result<Self, LiveError> {
        let stream = UnixStream::connect(socket_path()).map_err(|_| LiveError::NotConnected)?;
        stream.set_read_timeout(Some(REPLY_TIMEOUT)).map_err(|_| LiveError::NotConnected)?;
        let reader = stream.try_clone().map_err(|_| LiveError::NotConnected)?;
        Ok(Self { writer: stream, reader: BufReader::new(reader) })
    }

    fn ask(&mut self, line: &str) -> Result<String, LiveError> {
        writeln!(self.writer, "{line}").map_err(|_| LiveError::NotConnected)?;
        let mut reply = String::new();
        self.reader.read_line(&mut reply).map_err(|_| LiveError::NotConnected)?;
        if reply.is_empty() {
            return Err(LiveError::NotConnected);
        }
        Ok(reply.trim().to_string())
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

/// Remembers the marker of the running game, which changes on every launch.
#[derive(Default)]
pub struct LiveSession(Mutex<Option<(String, Vec<u8>)>>);

impl LiveSession {
    fn cached(&self, pid: &str) -> Option<Vec<u8>> {
        let session = self.0.lock().ok()?;
        session.as_ref().filter(|(known, _)| known == pid).map(|(_, marker)| marker.clone())
    }

    fn remember(&self, pid: String, marker: Vec<u8>) {
        if let Ok(mut session) = self.0.lock() {
            *session = Some((pid, marker));
        }
    }
}

fn learn_marker(client: &mut Client, block: &[u8]) -> Result<Vec<u8>, LiveError> {
    let reply = client.ask(&format!("FIND {} 0", fm_live::hex::encode(block)))?;
    for address in reply.split_whitespace().skip(2).filter_map(parse_address) {
        let marker = client.read(address - MARKER_LEN as u64, MARKER_LEN)?;
        if is_object_marker(&marker) {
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

fn read_abilities(client: &mut Client, address: u64) -> Result<(u16, u16), LiveError> {
    let bytes = client.read(address + ABILITY_OFFSET, ABILITY_LEN)?;
    let current = u16::from_le_bytes([bytes[0], bytes[1]]);
    let potential = u16::from_le_bytes([bytes[2], bytes[3]]);
    if current == 0 || current > MAX_ABILITY || potential == 0 || potential > MAX_ABILITY {
        return Err(LiveError::Changed);
    }
    Ok((current, potential))
}

/// Finds a player in the running game from the values in the save, and returns
/// what the game holds now. Candidates are the known fallbacks for the marker.
pub fn locate(
    session: &LiveSession,
    block: &[u8],
    candidates: &[Vec<u8>],
) -> Result<LivePlayer, LiveError> {
    let mut client = Client::connect()?;
    let pid = client.pid()?;
    let marker = match session.cached(&pid) {
        Some(marker) => marker,
        None => {
            let learned = std::iter::once(block)
                .chain(candidates.iter().map(Vec::as_slice))
                .find_map(|pattern| learn_marker(&mut client, pattern).ok())
                .ok_or(LiveError::NotFound)?;
            session.remember(pid, learned.clone());
            learned
        }
    };
    let reply = client.ask(&format!(
        "NEAR {} {} {MATCH_TOLERANCE}",
        fm_live::hex::encode(&marker),
        fm_live::hex::encode(block)
    ))?;
    let address = pick_match(&reply)?;
    let live = client.read(address, BLOCK_LEN)?;
    let (current_ability, potential_ability) = read_abilities(&mut client, address)?;
    Ok(LivePlayer {
        address: format!("{address:x}"),
        positions: live[..POSITION_COUNT].to_vec(),
        attributes: live[POSITION_COUNT..].to_vec(),
        current_ability,
        potential_ability,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveEdit {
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
    let address = parse_address(&edit.address).ok_or(LiveError::Changed)?;
    let valid_lengths = edit.before.len() == BLOCK_LEN && edit.after.len() == BLOCK_LEN;
    let valid_abilities = (1..=edit.potential_after).contains(&edit.current_after)
        && edit.potential_after <= MAX_ABILITY;
    if !valid_lengths || !valid_abilities {
        return Err(LiveError::Changed);
    }
    let mut client = Client::connect()?;
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    if client.read(address - MARKER_LEN as u64, MARKER_LEN)? != marker {
        return Err(LiveError::Changed);
    }
    if read_abilities(&mut client, address)? != (edit.current_before, edit.potential_before) {
        return Err(LiveError::Changed);
    }
    if edit.before != edit.after {
        client.write(address, &edit.before, &edit.after)?;
    }
    if (edit.current_before, edit.potential_before) != (edit.current_after, edit.potential_after) {
        client.write(
            address + ABILITY_OFFSET,
            &ability_bytes(edit.current_before, edit.potential_before),
            &ability_bytes(edit.current_after, edit.potential_after),
        )?;
        let peak = client.read(address + PEAK_ABILITY_OFFSET, 1)?;
        if let Ok(new_peak) = u8::try_from(edit.current_after) {
            if new_peak > peak[0] {
                client.write(address + PEAK_ABILITY_OFFSET, &peak, &[new_peak])?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
