//! Fitness, morale, injuries, bans and complaints, read and changed in the
//! running game.

use super::{read_u64, staff_shift, Client, LiveError, MARKER_LEN};
use crate::condition::{self, Fitness, Shown, StateChange, StateEdit};
use crate::contract::{self, Date, Write};
use crate::squad;
use crate::transfer;

const AGREEMENTS: u64 = 4;

/// Injuries or bans: pointers from `begin` to `end`.
struct Records {
    list: u64,
    begin: u64,
    end: u64,
    pointers: Vec<u8>,
}

struct Reason {
    address: u64,
    dates: Vec<u8>,
}

struct Mood {
    contract: u64,
    content: u8,
    open: Vec<Reason>,
}

pub(super) struct PlayerState {
    pub shown: Shown,
    fitness: Fitness,
    injuries: Option<Records>,
    bans: Option<Records>,
    moods: Vec<Mood>,
    marks_at: u64,
    marks: u8,
}

fn records(client: &mut Client, holder: u64, offset: u64) -> Result<Option<Records>, LiveError> {
    if holder == 0 {
        return Ok(None);
    }
    let list = holder + offset;
    let (begin, end) = (read_u64(client, list)?, read_u64(client, list + MARKER_LEN as u64)?);
    let length = end.checked_sub(begin).ok_or(LiveError::Changed)?;
    if length % MARKER_LEN as u64 != 0 || length / MARKER_LEN as u64 > condition::MAX_RECORDS {
        return Err(LiveError::Changed);
    }
    if length == 0 {
        return Ok(None);
    }
    let pointers = client.read(begin, length as usize)?;
    Ok(Some(Records { list, begin, end, pointers }))
}

fn mood(client: &mut Client, contract: u64, person: u64) -> Result<Option<Mood>, LiveError> {
    if contract == 0 {
        return Ok(None);
    }
    let object = client.read(contract, contract::LEN)?;
    let link = |at: usize| u64::from_le_bytes(object[at..at + 8].try_into().unwrap_or_default());
    if link(contract::PERSON_OFFSET) != person {
        return Err(LiveError::Changed);
    }
    let ring = link(condition::REASONS_OFFSET);
    if object[contract::TYPE_OFFSET] == squad::FUTURE_CONTRACT || ring == 0 {
        return Ok(None);
    }
    let ring = client.read(ring, condition::REASONS_LEN)?;
    let mut open = Vec::new();
    for address in condition::reasons(&ring).ok_or(LiveError::Changed)? {
        let dates = client.read(address, condition::REASON_DATES_LEN)?;
        if condition::closing_date(&dates, None).is_some() {
            open.push(Reason { address, dates });
        }
    }
    let content = client.read(contract + condition::CONTENT_OFFSET, 1)?[0];
    Ok((!open.is_empty()).then_some(Mood { contract, content, open }))
}

pub(super) fn read(client: &mut Client, player: u64) -> Result<PlayerState, LiveError> {
    let shift = staff_shift(client, player);
    let fitness =
        Fitness::read(&client.read(player + condition::FITNESS_OFFSET, condition::FITNESS_LEN)?)
            .ok_or(LiveError::Changed)?;
    let morale = client.read(player + condition::MORALE_OFFSET, 1)?[0];
    if morale > condition::MAX_MORALE {
        return Err(LiveError::Changed);
    }
    let holder = read_u64(client, player - condition::RECORD_BACK_OFFSET)?;
    let injuries = records(client, holder, condition::INJURIES_OFFSET)?;
    let bans = records(client, holder, condition::BANS_OFFSET)?;

    let person = player + transfer::PLAYER_PERSON_OFFSET + shift;
    let mut contracts = vec![read_u64(client, player + contract::POINTER_OFFSET + shift)?];
    let agreements = read_u64(client, player + transfer::PLAYER_AGREEMENTS_OFFSET + shift)?;
    if agreements != 0 {
        for i in 0..AGREEMENTS {
            contracts.push(read_u64(client, agreements + i * MARKER_LEN as u64)?);
        }
    }
    let mut moods = Vec::new();
    for contract in contracts {
        moods.extend(mood(client, contract, person)?);
    }
    let marks_at = player + condition::MARKS_OFFSET + shift;
    let marks = client.read(marks_at, 1)?[0];
    let shown = Shown {
        condition: condition::percent(fitness.condition),
        sharpness: condition::percent(fitness.sharpness),
        morale,
        injured: injuries.is_some(),
        banned: bans.is_some(),
        unhappy: !moods.is_empty(),
    };
    Ok(PlayerState { shown, fitness, injuries, bans, moods, marks_at, marks })
}

fn value(address: u64, original: &[u8], applied: &[u8]) -> StateChange {
    StateChange {
        address,
        original: original.to_vec(),
        applied: applied.to_vec(),
        needs: Vec::new(),
    }
}

/// Empties a list by moving its end. The records stay in memory, so the end
/// can go back while the list still holds the same ones.
fn emptied(client: &mut Client, records: &Records) -> Result<StateChange, LiveError> {
    let mut needs = vec![
        (records.list, records.begin.to_le_bytes().to_vec()),
        (records.begin, records.pointers.clone()),
    ];
    for pointer in records.pointers.chunks_exact(MARKER_LEN) {
        let record = u64::from_le_bytes(pointer.try_into().map_err(|_| LiveError::Changed)?);
        needs.push((record, client.read(record, MARKER_LEN)?));
    }
    Ok(StateChange {
        address: records.list + MARKER_LEN as u64,
        original: records.end.to_le_bytes().to_vec(),
        applied: records.begin.to_le_bytes().to_vec(),
        needs,
    })
}

/// Everything an edit writes, checked against what the game holds.
pub(super) fn changes(
    client: &mut Client,
    player: u64,
    edit: &StateEdit,
    today: Option<Date>,
) -> Result<Vec<StateChange>, LiveError> {
    let live = read(client, player)?;
    let (before, after) = (&edit.before, &edit.after);
    if live.shown != *before || !edit.is_valid() {
        return Err(LiveError::Changed);
    }
    let mut changes = Vec::new();
    let lists =
        [(before.injured && !after.injured, &live.injuries), (before.banned && !after.banned, &live.bans)];
    for records in lists.into_iter().filter(|(cleared, _)| *cleared).filter_map(|(_, list)| list.as_ref()) {
        changes.push(emptied(client, records)?);
    }
    // Each value on its own, or one the game changed would keep the others
    // from being put back.
    let (old, new) = (live.fitness.bytes(), edit.fitness(live.fitness).bytes());
    for at in (0..condition::FITNESS_LEN).step_by(2) {
        let address = player + condition::FITNESS_OFFSET + at as u64;
        changes.push(value(address, &old[at..at + 2], &new[at..at + 2]));
    }
    if before.morale != after.morale {
        changes.push(value(player + condition::MORALE_OFFSET, &[before.morale], &[after.morale]));
        changes.push(value(live.marks_at, &[live.marks], &[condition::free_morale(live.marks)]));
    }
    if before.unhappy && !after.unhappy {
        for mood in &live.moods {
            for reason in &mood.open {
                let end = condition::closing_date(&reason.dates, today).ok_or(LiveError::Changed)?;
                changes.push(StateChange {
                    address: reason.address + 4,
                    original: reason.dates[4..].to_vec(),
                    applied: end.to_vec(),
                    needs: vec![(reason.address, reason.dates[..4].to_vec())],
                });
            }
            let content = condition::content_after(mood.content as i8, after.morale) as u8;
            let person = client.read(mood.contract + contract::PERSON_OFFSET as u64, MARKER_LEN)?;
            changes.push(StateChange {
                address: mood.contract + condition::CONTENT_OFFSET,
                original: vec![mood.content],
                applied: vec![content],
                needs: vec![(mood.contract + contract::PERSON_OFFSET as u64, person)],
            });
        }
    }
    changes.retain(|change| change.original != change.applied);
    Ok(changes)
}

fn holds(client: &mut Client, change: &StateChange) -> bool {
    change.needs.iter().all(|(at, bytes)| client.read(*at, bytes.len()).is_ok_and(|now| now == *bytes))
}

/// The writes for changes decided earlier, if nothing they rest on moved.
pub(super) fn writes(client: &mut Client, changes: &[StateChange]) -> Result<Vec<Write>, LiveError> {
    changes
        .iter()
        .map(|change| if holds(client, change) { Ok(change.write()) } else { Err(LiveError::Changed) })
        .collect()
}

/// What puts the player back. Whatever the game changed since stays as the
/// game has it: a new injury, or the morale after another match.
pub(super) fn undone(client: &mut Client, changes: &[StateChange]) -> Vec<StateChange> {
    changes
        .iter()
        .filter(|change| {
            holds(client, change)
                && client.read(change.address, change.applied.len()).is_ok_and(|now| now == change.applied)
        })
        .map(|change| StateChange {
            original: change.applied.clone(),
            applied: change.original.clone(),
            ..change.clone()
        })
        .collect()
}
