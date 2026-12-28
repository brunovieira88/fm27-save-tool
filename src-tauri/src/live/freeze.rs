//! Attributes the editor keeps still. The game has a mark for this, but its
//! training ignores it, so while the editor is open it puts back whatever
//! training and age changed.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use fm_save::POSITION_COUNT;
use serde::{Deserialize, Serialize};

use super::{
    check_person, has_marker, parse_address, read_state, read_uid, write_state, Client, LiveError,
    LiveSession, MARKER_LEN,
};
use crate::undo::Snapshot;

/// The most an attribute may be from its frozen value, on the game's scale
/// to 100. Real players have the same id in every career, and one that is
/// further away than this belongs to another.
const MAX_DRIFT: u8 = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Frozen {
    uid: u32,
    name: String,
    /// None until the player is found again, after the game or the career was
    /// opened anew.
    address: Option<u64>,
    attributes: Vec<u8>,
    ability: u16,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct FreezeList {
    pid: String,
    #[serde(default)]
    marker: Vec<u8>,
    players: Vec<Frozen>,
}

/// The list and the file that keeps it.
pub(super) struct Freezes {
    list: Mutex<FreezeList>,
    path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FrozenPlayer {
    pub uid: u32,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Deserialize)]
pub struct FreezeEdit {
    pub name: String,
    pub address: String,
    pub uid: u32,
    pub frozen: bool,
}

impl FreezeList {
    fn load(path: &Path) -> Self {
        fs::read(path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec(self)?)?;
        fs::rename(temporary, path)
    }

    /// Addresses mean nothing in another run of the game.
    fn enter(&mut self, pid: &str) {
        if self.pid != pid {
            self.pid = pid.to_string();
            self.marker = Vec::new();
            self.players.iter_mut().for_each(|player| player.address = None);
        }
    }

    fn view(&self) -> Vec<FrozenPlayer> {
        self.players
            .iter()
            .map(|player| FrozenPlayer {
                uid: player.uid,
                name: player.name.clone(),
                active: player.address.is_some(),
            })
            .collect()
    }
}

impl Freezes {
    pub fn at(path: PathBuf) -> Self {
        Self { list: Mutex::new(FreezeList::load(&path)), path }
    }

    fn lock(&self) -> Result<MutexGuard<'_, FreezeList>, LiveError> {
        self.list.lock().map_err(|_| LiveError::UndoFailed)
    }

    /// Runs an edit of attributes with nothing being put back meanwhile. If
    /// it works, the new values are the ones to keep.
    pub fn around<T>(
        &self,
        edit: impl FnOnce() -> Result<(T, Vec<(u64, Snapshot)>), LiveError>,
    ) -> Result<T, LiveError> {
        let mut list = self.lock()?;
        let (result, edited) = edit()?;
        let mut changed = false;
        for (address, state) in edited {
            for player in list.players.iter_mut().filter(|player| player.address == Some(address)) {
                player.attributes = state.block[POSITION_COUNT..].to_vec();
                player.ability = state.current;
                changed = true;
            }
        }
        if changed {
            list.save(&self.path).map_err(|_| LiveError::UndoFailed)?;
        }
        Ok(result)
    }

    pub fn uids(&self) -> Vec<u32> {
        self.lock().map_or_else(|_| Vec::new(), |list| {
            list.players.iter().filter(|player| player.address.is_some()).map(|player| player.uid).collect()
        })
    }
}

/// The player with the frozen values, or none for someone who changed too
/// much to be the same person in the same career.
fn kept(frozen: &Frozen, live: &Snapshot) -> Option<Snapshot> {
    let now = live.block.get(POSITION_COUNT..)?;
    let near = now.len() == frozen.attributes.len()
        && now.iter().zip(&frozen.attributes).all(|(now, kept)| now.abs_diff(*kept) <= MAX_DRIFT);
    near.then(|| {
        let mut block = live.block.clone();
        block[POSITION_COUNT..].copy_from_slice(&frozen.attributes);
        Snapshot { block, current: frozen.ability.min(live.potential), ..live.clone() }
    })
}

/// What the game has and what it should have, if the same player is there.
fn drift(
    client: &mut Client,
    marker: &[u8],
    frozen: &Frozen,
    address: u64,
) -> Result<(Snapshot, Snapshot), LiveError> {
    if marker.is_empty() || !has_marker(client, address, marker) {
        return Err(LiveError::Changed);
    }
    check_person(client, address, Some(frozen.uid))?;
    let live = read_state(client, address)?;
    let target = kept(frozen, &live).ok_or(LiveError::Changed)?;
    Ok((live, target))
}

fn put_back(client: &mut Client, marker: &[u8], frozen: &Frozen, address: u64) -> Result<(), LiveError> {
    let _paused = client.link.pause();
    let (live, target) = drift(client, marker, frozen, address)?;
    write_state(client, address, &live, &target)
}

/// Puts back what changed. Someone who is no longer there stays on the list
/// without an address, and only the user can say to look for them again.
pub fn keep(session: &LiveSession) -> Result<(), LiveError> {
    if session.freezes.uids().is_empty() {
        return Ok(());
    }
    keep_with(&mut Client::connect()?, session)
}

pub(super) fn keep_with(client: &mut Client, session: &LiveSession) -> Result<(), LiveError> {
    let pid = client.pid()?;
    let mut list = session.freezes.lock()?;
    let before = list.view();
    list.enter(&pid);
    let marker = list.marker.clone();
    let active = list.players.iter().filter(|player| player.address.is_some()).count();
    let mut drifted = Vec::new();
    for player in &mut list.players {
        let Some(address) = player.address else {
            continue;
        };
        match drift(client, &marker, player, address) {
            Ok((live, target)) if live != target => drifted.push((player.clone(), address)),
            Ok(_) => {}
            Err(_) => player.address = None,
        }
    }
    // Another career was opened, where someone may be at the old address by
    // chance.
    let left = list.players.iter().filter(|player| player.address.is_some()).count();
    if (active - left) * 2 >= active {
        list.players.iter_mut().for_each(|player| player.address = None);
        drifted.clear();
    }
    for (player, address) in drifted {
        // A value that changed again just now waits for the next round.
        let _ = put_back(client, &marker, &player, address);
    }
    if list.view() != before {
        list.save(&session.freezes.path).map_err(|_| LiveError::UndoFailed)?;
    }
    Ok(())
}

pub fn frozen(session: &LiveSession) -> Vec<FrozenPlayer> {
    session.freezes.lock().map_or_else(|_| Vec::new(), |list| list.view())
}

pub fn freeze(session: &LiveSession, edits: &[FreezeEdit]) -> Result<(), LiveError> {
    freeze_with(&mut Client::connect()?, session, edits)
}

pub(super) fn freeze_with(
    client: &mut Client,
    session: &LiveSession,
    edits: &[FreezeEdit],
) -> Result<(), LiveError> {
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    let mut list = session.freezes.lock()?;
    let mut next = list.clone();
    next.enter(&pid);
    next.marker.clone_from(&marker);
    for edit in edits {
        next.players.retain(|player| player.uid != edit.uid);
        if !edit.frozen {
            continue;
        }
        let address = parse_address(&edit.address).ok_or(LiveError::Changed)?;
        if !has_marker(client, address, &marker) {
            return Err(LiveError::Changed);
        }
        check_person(client, address, Some(edit.uid))?;
        let live = read_state(client, address)?;
        next.players.push(Frozen {
            uid: edit.uid,
            name: edit.name.clone(),
            address: Some(address),
            attributes: live.block[POSITION_COUNT..].to_vec(),
            ability: live.current,
        });
    }
    next.save(&session.freezes.path).map_err(|_| LiveError::UndoFailed)?;
    *list = next;
    Ok(())
}

/// Forgets the players that were lost, which needs no game.
pub fn forget_lost(session: &LiveSession) -> Result<(), LiveError> {
    let mut list = session.freezes.lock()?;
    list.players.retain(|player| player.address.is_some());
    list.save(&session.freezes.path).map_err(|_| LiveError::UndoFailed)
}

pub fn resume(session: &LiveSession) -> Result<(), LiveError> {
    resume_with(&mut Client::connect()?, session)
}

/// Looks for the lost players in the career that is open now.
pub(super) fn resume_with(client: &mut Client, session: &LiveSession) -> Result<(), LiveError> {
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    let mut list = session.freezes.lock()?;
    list.enter(&pid);
    list.marker.clone_from(&marker);
    let mut lost: HashMap<u32, &mut Frozen> = list
        .players
        .iter_mut()
        .filter(|player| player.address.is_none())
        .map(|player| (player.uid, player))
        .collect();
    let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&marker)))?;
    for player in reply.split_whitespace().skip(2).filter_map(parse_address) {
        if lost.is_empty() {
            break;
        }
        let address = player + MARKER_LEN as u64;
        let Some(frozen) = read_uid(client, address).ok().and_then(|uid| lost.get_mut(&uid)) else {
            continue;
        };
        if put_back(client, &marker, frozen, address).is_ok() {
            frozen.address = Some(address);
            let uid = frozen.uid;
            lost.remove(&uid);
        }
    }
    drop(lost);
    list.save(&session.freezes.path).map_err(|_| LiveError::UndoFailed)
}
