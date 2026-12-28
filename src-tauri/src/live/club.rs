//! A club's money, reputation, facilities, stadium, attendances, colours and captains,
//! read and changed in the running game.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::people::{full_name, Step};
use super::roster::marker_of;
use super::state;
use super::{
    all_teams, apply_all, current_changes, find_team, is_background_club, read_team_id,
    read_text, read_u64, staff_shift,
    Client, LiveError, LiveSession, MARKER_LEN,
};
use crate::club::{self, ClubChange};
use crate::condition::StateChange;
use crate::person::{self, Base, Field};
use crate::transfer::{self, Team};

/// Where the parts of one club are.
struct Places {
    team: u64,
    facilities: u64,
    crowd: u64,
    finance: u64,
    detailed: bool,
    stadium: Option<u64>,
}

impl Places {
    fn read(client: &mut Client, team: &Team) -> Result<Self, LiveError> {
        let mut part = |offset| match read_u64(client, team.club + offset)? {
            0 => Err(LiveError::Changed),
            part => Ok(part),
        };
        Ok(Self {
            team: team.address,
            facilities: part(club::FACILITIES_OFFSET)?,
            crowd: part(club::CROWD_OFFSET)?,
            finance: part(transfer::CLUB_FINANCE_OFFSET)?,
            stadium: Some(read_u64(client, team.address + club::STADIUM_OFFSET)?).filter(|&at| at != 0),
            detailed: !is_background_club(client, team.club),
        })
    }

    fn base(&self, base: Base) -> Option<u64> {
        match base {
            Base::Team => Some(self.team),
            Base::Facilities => Some(self.facilities),
            Base::Crowd => Some(self.crowd),
            Base::Finance => Some(self.finance),
            Base::Budget => self.detailed.then_some(self.finance),
            Base::Stadium => self.stadium,
            _ => None,
        }
    }
}

/// The club of a team and the objects that hold its values.
fn parts(client: &mut Client, team: u64) -> Result<Vec<u64>, LiveError> {
    let club = read_u64(client, team + transfer::TEAM_CLUB_OFFSET as u64)?;
    let mut parts = vec![club];
    for offset in [club::FACILITIES_OFFSET, club::CROWD_OFFSET, transfer::CLUB_FINANCE_OFFSET] {
        parts.push(read_u64(client, club + offset)?);
    }
    Ok(parts)
}

/// Whether the change still describes the career in the game.
pub(super) fn is_current(client: &mut Client, change: &ClubChange) -> bool {
    read_team_id(client, change.team) == Ok(change.id)
        && parts(client, change.team).is_ok_and(|parts| parts == change.parts)
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Member {
    /// Of the person, as the game keeps a captain.
    pub address: String,
    pub name: Option<String>,
}

/// The captain and the vice-captain.
type Captains = [Option<String>; 2];

#[derive(Debug, Serialize)]
pub struct ClubView {
    pub fields: BTreeMap<&'static str, i64>,
    /// The least and the most each field may be.
    pub limits: BTreeMap<&'static str, (i64, i64)>,
    pub captains: Captains,
    pub players: Vec<Member>,
    pub stadium: Option<String>,
    /// Other clubs that play in the same stadium.
    pub sharing: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ClubEdit {
    /// The id of the club's main team, as in the save.
    pub team: u32,
    pub name: String,
    #[serde(default)]
    pub fields: BTreeMap<String, Step<i64>>,
    #[serde(default)]
    pub captains: Option<Step<Captains>>,
}

fn read_field(client: &mut Client, places: &Places, field: &Field) -> Result<Option<i64>, LiveError> {
    let Some(base) = places.base(field.base) else {
        return Ok(None);
    };
    Ok(field.read(&client.read(field.address(base), field.kind.len())?))
}

/// The person of each player in the squad, and where the player's team is kept.
fn squad(client: &mut Client, team: &Team) -> Vec<(u64, u64)> {
    team.players()
        .into_iter()
        .map(|start| {
            let player = start + transfer::PLAYER_START_OFFSET;
            let person = player + transfer::PLAYER_PERSON_OFFSET + staff_shift(client, player);
            (person, player - transfer::PLAYER_TEAM_OFFSET)
        })
        .collect()
}

fn read_captains(client: &mut Client, team: u64) -> Result<Captains, LiveError> {
    let mut read = |slot: u64| {
        let person = read_u64(client, team + transfer::TEAM_CAPTAINS_OFFSET + slot * MARKER_LEN as u64)?;
        Ok((person != 0).then(|| format!("{person:x}")))
    };
    Ok([read(0)?, read(1)?])
}

/// The other clubs whose main team plays here.
fn sharing(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    places: &Places,
) -> Result<Vec<String>, LiveError> {
    let Some(stadium) = places.stadium else {
        return Ok(Vec::new());
    };
    let mut clubs = Vec::new();
    for address in all_teams(client, session, pid, false)? {
        let Ok(object) = client.read(address, transfer::TEAM_LEN) else {
            continue;
        };
        let here = object[club::STADIUM_OFFSET as usize..].starts_with(&stadium.to_le_bytes());
        if !here || address == places.team {
            continue;
        }
        let team = Team::read(address, &object).filter(Team::is_main);
        clubs.extend(team.and_then(|team| read_text(client, team.club + person::CLUB_NAME_OFFSET)));
    }
    Ok(clubs)
}

pub fn club(session: &LiveSession, team: u32, candidates: &[Vec<u8>]) -> Result<ClubView, LiveError> {
    club_with(&mut Client::connect()?, session, team, candidates)
}

pub(super) fn club_with(
    client: &mut Client,
    session: &LiveSession,
    team: u32,
    candidates: &[Vec<u8>],
) -> Result<ClubView, LiveError> {
    let pid = client.pid()?;
    marker_of(client, session, &pid, candidates)?;
    session.forget_teams();
    let team = find_team(client, session, &pid, team)?;
    let places = Places::read(client, &team)?;
    let (mut fields, mut limits) = (BTreeMap::new(), BTreeMap::new());
    for field in club::FIELDS {
        if let Some(value) = read_field(client, &places, field)? {
            fields.insert(field.key, value);
            limits.insert(field.key, (field.min, field.max));
        }
    }
    let captains = read_captains(client, team.address)?;
    let players = squad(client, &team)
        .into_iter()
        .map(|(person, _)| Member { address: format!("{person:x}"), name: full_name(client, person) })
        .collect();
    let stadium = places.stadium.and_then(|at| read_text(client, at + club::STADIUM_NAME_OFFSET));
    let sharing = sharing(client, session, &pid, &places)?;
    Ok(ClubView { fields, limits, captains, players, stadium, sharing })
}

fn field_change(
    client: &mut Client,
    places: &Places,
    field: &Field,
    step: &Step<i64>,
) -> Result<StateChange, LiveError> {
    let address = field.address(places.base(field.base).ok_or(LiveError::Changed)?);
    let original = client.read(address, field.kind.len())?;
    if field.read(&original) != Some(step.before) {
        return Err(LiveError::Changed);
    }
    let applied = field.bytes(step.after, &original).ok_or(LiveError::Changed)?;
    Ok(StateChange { address, original, applied, needs: Vec::new() })
}

/// The captains must play for the team, now and when they are put back.
fn captain_changes(
    client: &mut Client,
    team: &Team,
    step: &Step<Captains>,
) -> Result<Vec<StateChange>, LiveError> {
    let same = step.after[0].is_some() && step.after[0] == step.after[1];
    if same || read_captains(client, team.address)? != step.before {
        return Err(LiveError::Changed);
    }
    let squad = squad(client, team);
    let mut changes = Vec::new();
    for (slot, (before, after)) in step.before.iter().zip(&step.after).enumerate() {
        if before == after {
            continue;
        }
        let person = |text: &Option<String>| match text {
            None => Ok(0),
            Some(text) => super::parse_address(text).ok_or(LiveError::Changed),
        };
        let (old, new) = (person(before)?, person(after)?);
        if new != 0 && !squad.iter().any(|&(person, _)| person == new) {
            return Err(LiveError::Changed);
        }
        let needs = squad.iter().filter(|(person, _)| *person == old);
        changes.push(StateChange {
            address: team.address + transfer::TEAM_CAPTAINS_OFFSET + (slot * MARKER_LEN) as u64,
            original: old.to_le_bytes().to_vec(),
            applied: new.to_le_bytes().to_vec(),
            needs: needs.map(|&(_, link)| (link, team.address.to_le_bytes().to_vec())).collect(),
        });
    }
    Ok(changes)
}

pub fn edit(session: &LiveSession, edit: &ClubEdit) -> Result<(), LiveError> {
    edit_with(&mut Client::connect()?, session, edit)
}

pub(super) fn edit_with(
    client: &mut Client,
    session: &LiveSession,
    edit: &ClubEdit,
) -> Result<(), LiveError> {
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    session.forget_teams();
    let team = find_team(client, session, &pid, edit.team)?;
    let places = Places::read(client, &team)?;

    let mut values = BTreeMap::new();
    for field in club::FIELDS {
        let live = read_field(client, &places, field)?;
        values.insert(field.key, edit.fields.get(field.key).map(|step| step.after).or(live));
    }
    if !club::in_order(|key| edit.fields.contains_key(key), |key| values.get(key).copied().flatten()) {
        return Err(LiveError::BadOrder);
    }
    let mut states = Vec::new();
    for (key, step) in &edit.fields {
        let field = club::field_named(key).ok_or(LiveError::Changed)?;
        let change = field_change(client, &places, field, step)?;
        // Several switches live in the same byte.
        match states.iter_mut().find(|known: &&mut StateChange| known.address == change.address) {
            Some(known) => {
                known.applied = field.bytes(step.after, &known.applied).ok_or(LiveError::Changed)?;
            }
            None => states.push(change),
        }
    }
    if let Some(step) = &edit.captains {
        states.extend(captain_changes(client, &team, step)?);
    }
    states.retain(|change| change.original != change.applied);
    if states.is_empty() {
        return Ok(());
    }

    current_changes(client, session, &pid);
    let before = session.log()?;
    let change = ClubChange {
        name: edit.name.clone(),
        team: team.address,
        id: edit.team,
        parts: parts(client, team.address)?,
        states: states.clone(),
    };
    session.record_club(&pid, &marker, change)?;
    write(client, &states).inspect_err(|_| session.reset_log(before))
}

fn write(client: &mut Client, states: &[StateChange]) -> Result<(), LiveError> {
    let _paused = client.link.pause();
    let writes = state::writes(client, states)?;
    apply_all(client, &writes)
}

/// Puts a club back. What the game changed since stays as the game has it.
pub(super) fn restore(client: &mut Client, change: &ClubChange) -> Result<(), LiveError> {
    let object = client.read(change.team, transfer::TEAM_LEN)?;
    let team = Team::read(change.team, &object).ok_or(LiveError::Changed)?;
    let places = Places::read(client, &team)?;
    let mut back = Vec::new();
    for state in &change.states {
        let field = club::FIELDS.iter().find(|field| {
            field.drifts() && places.base(field.base).map(|base| field.address(base)) == Some(state.address)
        });
        match field.and_then(|field| field.drifted_back(state, &client.read(state.address, field.kind.len()).ok()?)) {
            Some(state) => back.push(state),
            None => back.extend(state::undone(client, std::slice::from_ref(state))),
        }
    }
    write(client, &back)
}
