//! Clubs, national teams and competitions, with their records, read and
//! changed in the running game.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::people::{full_name, is_class, Step};
use super::roster::marker_of;
use super::state;
use super::{
    all_teams, apply_all, class_name, current_changes, find_team, is_background_club,
    parse_address, read_team, read_team_id, read_text, read_u64, staff_shift,
    Client, LiveError, LiveSession, MARKER_LEN,
};
use crate::club::{self, ClubChange, Subject};
use crate::condition::StateChange;
use crate::person::{self, Base, Field};
use crate::records;
use crate::transfer::{self, Team};

const NATION_CLASS: &str = "NATION@";
const COMPETITION_CLASS: &str = "COMP@";
const SEASON_CLASS: &str = "GAME_COMP_STATS";
const RECORDS_CLASS: &str = "_RECORDS";
const PLAYER_CLASS: &str = "ACTUAL_PLAYER";

/// Where the parts of a club, a national team or a competition are.
#[derive(Default)]
struct Places {
    team: Option<u64>,
    facilities: Option<u64>,
    crowd: Option<u64>,
    finance: Option<u64>,
    detailed: bool,
    stadium: Option<u64>,
    nation: Option<u64>,
    national: Option<u64>,
    competition: Option<u64>,
    records: BTreeMap<u8, u64>,
}

impl Places {
    fn of_club(client: &mut Client, team: &Team) -> Result<Self, LiveError> {
        let mut part = |offset| match read_u64(client, team.club + offset)? {
            0 => Err(LiveError::Changed),
            part => Ok(part),
        };
        let crowd = part(club::CROWD_OFFSET)?;
        Ok(Self {
            team: Some(team.address),
            facilities: Some(part(club::FACILITIES_OFFSET)?),
            crowd: Some(crowd),
            finance: Some(part(transfer::CLUB_FINANCE_OFFSET)?),
            stadium: Some(read_u64(client, team.address + club::STADIUM_OFFSET)?).filter(|&at| at != 0),
            detailed: !is_background_club(client, team.club),
            records: read_records(client, crowd + records::BLOCK_OFFSET)?,
            ..Self::default()
        })
    }

    fn of_nation(client: &mut Client, team: &Team, nation: Option<u64>) -> Result<Self, LiveError> {
        let crowd = match read_u64(client, team.club + club::CROWD_OFFSET)? {
            0 => return Err(LiveError::Changed),
            crowd => crowd,
        };
        Ok(Self {
            team: Some(team.address),
            crowd: Some(crowd),
            nation,
            national: Some(team.club),
            records: read_records(client, crowd + records::BLOCK_OFFSET)?,
            ..Self::default()
        })
    }

    /// Only the competitions being played have records.
    fn of_competition(client: &mut Client, competition: u64) -> Result<Self, LiveError> {
        let [season, numbers, block] = records::COMPETITION_CHAIN;
        let mut records = BTreeMap::new();
        let season = read_u64(client, competition + season)?;
        if season != 0 {
            let numbers = read_u64(client, season + numbers).unwrap_or(0);
            if is_class(client, numbers, SEASON_CLASS) {
                records = read_records(client, numbers + block)?;
            }
        }
        Ok(Self { competition: Some(competition), records, ..Self::default() })
    }

    fn base(&self, base: Base) -> Option<u64> {
        match base {
            Base::Team => self.team,
            Base::Facilities => self.facilities,
            Base::Crowd => self.crowd,
            Base::Finance => self.finance,
            Base::Budget => self.finance.filter(|_| self.detailed),
            Base::Stadium => self.stadium,
            Base::Nation => self.nation,
            Base::National => self.national,
            Base::Competition => self.competition,
            Base::Record(code) => self.records.get(&code).copied(),
            _ => None,
        }
    }
}

/// The records in the block a pointer leads to, by number. Small clubs and
/// competitions that are not played have none.
fn read_records(client: &mut Client, pointer: u64) -> Result<BTreeMap<u8, u64>, LiveError> {
    let block = read_u64(client, pointer)?;
    let mut found = BTreeMap::new();
    if !is_class(client, block, RECORDS_CLASS) {
        return Ok(found);
    }
    let mut at = block + records::FIRST;
    // The block says nothing about its length: it ends where the next thing
    // is not another record.
    while let Ok(head) = client.read(at, records::HEAD_LEN) {
        let Some((code, len)) = records::read_head(&head) else { break };
        // Long class names are cut, so the end of the name cannot be checked.
        if found.contains_key(&code) || class_name(client, at).is_err() {
            break;
        }
        found.insert(code, at);
        at += len;
    }
    Ok(found)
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

fn read_id(client: &mut Client, address: u64) -> Result<u32, LiveError> {
    let bytes = client.read(address, 4)?;
    Ok(u32::from_le_bytes(bytes.try_into().map_err(|_| LiveError::Changed)?))
}

/// Whether the change still describes the career in the game.
pub(super) fn is_current(client: &mut Client, change: &ClubChange) -> bool {
    if change.subject == Subject::Competition {
        return read_id(client, change.team + club::COMPETITION_ID_OFFSET) == Ok(change.id)
            && read_u64(client, change.team).is_ok_and(|class| change.parts == [class]);
    }
    read_team_id(client, change.team) == Ok(change.id)
        && parts(client, change.team).is_ok_and(|parts| parts == change.parts)
}

/// Every object of the class of the first one that `next` reaches from a team.
fn all_of(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    class: &str,
    next: impl Fn(&mut Client, u64) -> Result<u64, LiveError>,
) -> Result<Vec<u64>, LiveError> {
    for team in all_teams(client, session, pid, false)? {
        let Ok(object) = next(client, team) else {
            continue;
        };
        if is_class(client, object, class) {
            let vtable = client.read(object, MARKER_LEN)?;
            let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&vtable)))?;
            return Ok(reply.split_whitespace().skip(2).filter_map(parse_address).collect());
        }
    }
    Err(LiveError::NotFound)
}

/// The main team of a nation, for men or for women.
struct Side {
    name: String,
    team: Team,
    female: bool,
    /// Edited with the men's team, so that it is in one place only.
    nation: Option<u64>,
}

fn sides(client: &mut Client, session: &LiveSession, pid: &str) -> Result<Vec<Side>, LiveError> {
    let nations = all_of(client, session, pid, NATION_CLASS, |client, team| {
        let club = read_u64(client, team + transfer::TEAM_CLUB_OFFSET as u64)?;
        read_u64(client, club + club::NATION_OFFSET)
    })?;
    let mut found = Vec::new();
    for nation in nations {
        let Some(name) = read_text(client, nation + club::NATION_NAME_OFFSET) else {
            continue;
        };
        for (i, offset) in club::NATION_SIDES.into_iter().enumerate() {
            let Some(team) = main_side(client, nation + offset) else {
                continue;
            };
            let nation = (i == 0).then_some(nation);
            found.push(Side { name: name.clone(), team, female: i == 1, nation });
        }
    }
    Ok(found)
}

/// The first team of a nation's side is its main one.
fn main_side(client: &mut Client, pointer: u64) -> Option<Team> {
    let side = read_u64(client, pointer).ok().filter(|&side| side != 0)?;
    let first = read_u64(client, side + transfer::CLUB_TEAMS_OFFSET).ok()?;
    let address = read_u64(client, first).ok()?;
    let vtable = client.read(address, MARKER_LEN).ok()?;
    let team = read_team(client, address, &vtable).ok()?;
    (team.club == side && team.is_main()).then_some(team)
}

fn competitions(client: &mut Client, session: &LiveSession, pid: &str) -> Result<Vec<u64>, LiveError> {
    all_of(client, session, pid, COMPETITION_CLASS, |client, team| {
        read_u64(client, team + club::TEAM_COMPETITION_OFFSET)
    })
}

/// What the screen can open, by the id the game gives it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    pub team: u32,
    pub name: String,
    pub female: bool,
}

pub fn list(
    session: &LiveSession,
    subject: Subject,
    candidates: &[Vec<u8>],
) -> Result<Vec<Listed>, LiveError> {
    list_with(&mut Client::connect()?, session, subject, candidates)
}

pub(super) fn list_with(
    client: &mut Client,
    session: &LiveSession,
    subject: Subject,
    candidates: &[Vec<u8>],
) -> Result<Vec<Listed>, LiveError> {
    let pid = client.pid()?;
    marker_of(client, session, &pid, candidates)?;
    session.forget_teams();
    let (mut found, mut nations) = (Vec::new(), BTreeMap::new());
    if subject == Subject::Nation {
        for Side { name, team, female, .. } in sides(client, session, &pid)? {
            found.push(Listed { team: read_team_id(client, team.address)?, name, female });
        }
    } else {
        for at in competitions(client, session, &pid)? {
            let Some(name) = read_text(client, at + club::COMPETITION_NAME_OFFSET) else {
                continue;
            };
            let team = read_id(client, at + club::COMPETITION_ID_OFFSET)?;
            nations.insert(team, read_u64(client, at + club::COMPETITION_NATION_OFFSET)?);
            found.push(Listed { team, name, female: false });
        }
    }
    tell_apart(client, &mut found, &nations);
    found.sort_by(|a, b| (&a.name, a.female, a.team).cmp(&(&b.name, b.female, b.team)));
    found.dedup();
    Ok(found)
}

/// Adds the nation to those with the same name, and then the id.
fn tell_apart(client: &mut Client, found: &mut [Listed], nations: &BTreeMap<u32, u64>) {
    for by_nation in [true, false] {
        let mut seen: BTreeMap<(String, bool), usize> = BTreeMap::new();
        for one in found.iter() {
            *seen.entry((one.name.clone(), one.female)).or_default() += 1;
        }
        for one in found.iter_mut() {
            if seen[&(one.name.clone(), one.female)] < 2 {
                continue;
            }
            let nation = nations.get(&one.team).copied().filter(|&nation| by_nation && nation != 0);
            let nation = nation.and_then(|at| read_text(client, at + club::NATION_NAME_OFFSET));
            match nation {
                Some(nation) => one.name = format!("{} ({nation})", one.name),
                None if !by_nation => one.name = format!("{} ({})", one.name, one.team),
                None => {}
            }
        }
    }
}

/// What the screen opened, as the game has it now.
struct Found {
    address: u64,
    team: Option<Team>,
    places: Places,
}

fn find(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    subject: Subject,
    id: u32,
) -> Result<Found, LiveError> {
    match subject {
        Subject::Club => {
            let team = find_team(client, session, pid, id)?;
            let places = Places::of_club(client, &team)?;
            Ok(Found { address: team.address, team: Some(team), places })
        }
        Subject::Nation => {
            for side in sides(client, session, pid)? {
                if read_team_id(client, side.team.address)? == id {
                    let places = Places::of_nation(client, &side.team, side.nation)?;
                    return Ok(Found { address: side.team.address, team: Some(side.team), places });
                }
            }
            Err(LiveError::ClubNotFound)
        }
        Subject::Competition => {
            for address in competitions(client, session, pid)? {
                let same = read_id(client, address + club::COMPETITION_ID_OFFSET) == Ok(id);
                if same && read_text(client, address + club::COMPETITION_NAME_OFFSET).is_some() {
                    let places = Places::of_competition(client, address)?;
                    return Ok(Found { address, team: None, places });
                }
            }
            Err(LiveError::ClubNotFound)
        }
    }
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
    #[serde(default)]
    pub subject: Subject,
    /// The id of the club's main team, as in the save, or of the competition.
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
/// National teams that are not followed closely have made-up players.
fn squad(client: &mut Client, subject: Subject, team: &Team) -> Vec<(u64, u64)> {
    team.players()
        .into_iter()
        .filter_map(|start| {
            if subject != Subject::Club && !is_class(client, start, PLAYER_CLASS) {
                return None;
            }
            let player = start + transfer::PLAYER_START_OFFSET;
            let person = player + transfer::PLAYER_PERSON_OFFSET + staff_shift(client, player);
            Some((person, player - transfer::PLAYER_TEAM_OFFSET))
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
        if !here || Some(address) == places.team {
            continue;
        }
        let team = Team::read(address, &object).filter(Team::is_main);
        clubs.extend(team.and_then(|team| read_text(client, team.club + person::CLUB_NAME_OFFSET)));
    }
    Ok(clubs)
}

pub fn club(
    session: &LiveSession,
    subject: Subject,
    team: u32,
    candidates: &[Vec<u8>],
) -> Result<ClubView, LiveError> {
    club_with(&mut Client::connect()?, session, subject, team, candidates)
}

pub(super) fn club_with(
    client: &mut Client,
    session: &LiveSession,
    subject: Subject,
    team: u32,
    candidates: &[Vec<u8>],
) -> Result<ClubView, LiveError> {
    let pid = client.pid()?;
    marker_of(client, session, &pid, candidates)?;
    session.forget_teams();
    let Found { team, places, .. } = find(client, session, &pid, subject, team)?;
    let (mut fields, mut limits) = (BTreeMap::new(), BTreeMap::new());
    for field in subject.fields() {
        if let Some(value) = read_field(client, &places, field)? {
            fields.insert(field.key, value);
            limits.insert(field.key, (field.min, field.max));
        }
    }
    let (mut captains, mut players) = (Captains::default(), Vec::new());
    if let Some(team) = &team {
        captains = read_captains(client, team.address)?;
        for (person, _) in squad(client, subject, team) {
            players.push(Member { address: format!("{person:x}"), name: full_name(client, person) });
        }
    }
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
    subject: Subject,
    team: &Team,
    step: &Step<Captains>,
) -> Result<Vec<StateChange>, LiveError> {
    let same = step.after[0].is_some() && step.after[0] == step.after[1];
    if same || read_captains(client, team.address)? != step.before {
        return Err(LiveError::Changed);
    }
    let squad = squad(client, subject, team);
    let mut changes = Vec::new();
    for (slot, (before, after)) in step.before.iter().zip(&step.after).enumerate() {
        if before == after {
            continue;
        }
        let person = |text: &Option<String>| match text {
            None => Ok(0),
            Some(text) => parse_address(text).ok_or(LiveError::Changed),
        };
        let (old, new) = (person(before)?, person(after)?);
        if new != 0 && !squad.iter().any(|&(person, _)| person == new) {
            return Err(LiveError::Changed);
        }
        // The player must still be there when this is undone. Players of a
        // national team belong to their clubs.
        let mut needs = Vec::new();
        for &(person, link) in squad.iter().filter(|(person, _)| *person == old) {
            needs.push(match subject {
                Subject::Club => (link, team.address.to_le_bytes().to_vec()),
                _ => (person, client.read(person, MARKER_LEN)?),
            });
        }
        changes.push(StateChange {
            address: team.address + transfer::TEAM_CAPTAINS_OFFSET + (slot * MARKER_LEN) as u64,
            original: old.to_le_bytes().to_vec(),
            applied: new.to_le_bytes().to_vec(),
            needs,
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
    let subject = edit.subject;
    let Found { address, team, places } = find(client, session, &pid, subject, edit.team)?;

    let mut values = BTreeMap::new();
    for field in subject.fields() {
        let live = read_field(client, &places, field)?;
        values.insert(field.key, edit.fields.get(field.key).map(|step| step.after).or(live));
    }
    if !club::in_order(|key| edit.fields.contains_key(key), |key| values.get(key).copied().flatten()) {
        return Err(LiveError::BadOrder);
    }
    let mut states = Vec::new();
    for (key, step) in &edit.fields {
        let field = subject.field_named(key).ok_or(LiveError::Changed)?;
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
        let team = team.as_ref().ok_or(LiveError::Changed)?;
        states.extend(captain_changes(client, subject, team, step)?);
    }
    states.retain(|change| change.original != change.applied);
    if states.is_empty() {
        return Ok(());
    }

    current_changes(client, session, &pid);
    let before = session.log()?;
    let change = ClubChange {
        subject,
        name: edit.name.clone(),
        team: address,
        id: edit.team,
        parts: match team {
            Some(_) => parts(client, address)?,
            None => vec![read_u64(client, address)?],
        },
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

/// Puts one back. What the game changed since stays as the game has it.
pub(super) fn restore(client: &mut Client, change: &ClubChange) -> Result<(), LiveError> {
    let places = if change.subject == Subject::Competition {
        Places::of_competition(client, change.team)?
    } else {
        let object = client.read(change.team, transfer::TEAM_LEN)?;
        let team = Team::read(change.team, &object).ok_or(LiveError::Changed)?;
        match change.subject {
            Subject::Nation => Places::of_nation(client, &team, None)?,
            _ => Places::of_club(client, &team)?,
        }
    };
    let mut back = Vec::new();
    for state in &change.states {
        let field = change.subject.fields().find(|field| {
            field.drifts() && places.base(field.base).map(|base| field.address(base)) == Some(state.address)
        });
        match field.and_then(|field| field.drifted_back(state, &client.read(state.address, field.kind.len()).ok()?)) {
            Some(state) => back.push(state),
            None => back.extend(state::undone(client, std::slice::from_ref(state))),
        }
    }
    write(client, &back)
}
