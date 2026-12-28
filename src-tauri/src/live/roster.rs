//! A club's shirt numbers, registrations and player states, read and changed in the running
//! game.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::state;
use super::{
    all_teams, apply_all, check_person, class_name, current_changes, find_team, has_marker,
    learn_marker, parse_address, read_name, read_state, read_team, read_team_id, read_u64, read_uid,
    staff_shift, team_vtable, Client, LiveError, LiveSession, MARKER_LEN,
};
use crate::condition::{Shown, StateChange, StateEdit};
use crate::contract::{self, Date, Write};
use crate::squad::{self, Entry, Lists, Need, StatusList};
use crate::transfer::{self, Team};
use crate::undo::{Change, NumberChange, RegistrationChange, SquadChange};

/// Counted from a team: the division, and whether the team is a women's one.
const TEAM_DIVISION_OFFSET: u64 = 80;
const TEAM_RESTRICTED_OFFSET: u64 = 40;
/// The id the game's caches use for a team, next to the one the save uses.
const TEAM_CACHE_ID_OFFSET: u64 = 12;
/// From a division to the rules it is played by now.
const DIVISION_RUNNING_OFFSET: u64 = 0xb0;
const RUNNING_CLASS: &str = "ACTUAL_COMP";
const RUNNING_RULE_OFFSET: u64 = 0x31;
const RUNNING_MANAGER_OFFSET: u64 = 0x370;
const MANAGER_RULES_OFFSET: u64 = 0x1e0;
const RULES_LIST_OFFSET: u64 = 0x60;
const RULE_GROUP_OFFSET: u64 = 0x125;
const RULE_LIMIT_OFFSET: u64 = 0xf0;
/// Totals the game keeps for a team's domestic registrations. An empty date
/// makes the game work them out again, as it does after its own changes.
const CLUB_NOTES_OFFSET: u64 = 0xb0;
const MAX_CLUB_NOTES: u64 = 400;
const TOTALS_CLASS: &str = "TEAM_DIVISION_SQUAD_SELECTION_TOTAL";
const TOTALS_TEAM_OFFSET: u64 = 0x18;
const TOTALS_DATE_OFFSET: u64 = 0x1c;
const NO_DATE: [u8; 4] = [1, 0, 0x6c, 7];
/// The contract itself, then the loan and the B team contract.
const NUMBERED_AGREEMENTS: u64 = 2;
/// Among the agreements, after the loan.
const B_TEAM_AGREEMENT: u64 = 1;
/// A list of the club's B teams, which are clubs of their own in the game.
const CLUB_B_TEAMS_OFFSET: u64 = 0x30;
/// How many times to look for lists to trade with before giving up. What is
/// found the first time is nearly always enough.
const DONOR_ROUNDS: usize = 5;

/// One player of the club, as read just now.
#[derive(Debug, Clone)]
struct Member {
    player: u64,
    uid: u32,
    /// In the chosen team, and not in another of the club's.
    in_team: bool,
    /// The address of the number, for players with a contract with the club.
    number_at: Option<u64>,
    number: Option<u8>,
    /// None for the few players the game keeps no list for.
    entries: Vec<Entry>,
    /// None when the data makes no sense, and then it cannot be changed.
    state: Option<Shown>,
}

struct Roster {
    team: Team,
    team_id: u32,
    members: Vec<Member>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RosterPlayer {
    pub address: String,
    pub uid: u32,
    /// As the game has it, for players the open save does not know.
    pub name: Option<String>,
    pub in_team: bool,
    pub can_have_number: bool,
    pub number: Option<u8>,
    pub registered: Vec<u8>,
    pub state: Option<Shown>,
    pub frozen: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct RosterGroup {
    pub id: u8,
    /// How many players the rules allow, when they set a limit.
    pub limit: Option<u8>,
}

#[derive(Debug, Serialize)]
pub struct RosterView {
    pub players: Vec<RosterPlayer>,
    pub groups: Vec<RosterGroup>,
}

#[derive(Debug, Deserialize)]
pub struct RosterEdit {
    /// The id of the club's main team, as in the save.
    pub team: u32,
    pub players: Vec<PlayerEdit>,
}

#[derive(Debug, Deserialize)]
pub struct PlayerEdit {
    pub key: String,
    pub name: String,
    pub address: String,
    pub uid: u32,
    #[serde(default)]
    pub number: Option<NumberEdit>,
    #[serde(default)]
    pub registrations: Vec<RegistrationEdit>,
    #[serde(default)]
    pub state: Option<StateEdit>,
}

#[derive(Debug, Deserialize)]
pub struct NumberEdit {
    pub before: Option<u8>,
    pub after: Option<u8>,
}

#[derive(Debug, Deserialize)]
pub struct RegistrationEdit {
    pub group: u8,
    pub registered: bool,
}

/// What to change, decided before the game stops.
#[derive(Debug, Default)]
pub(super) struct Plan {
    /// The team whose cached totals depend on the change.
    domestic: Option<u64>,
    /// Addresses of the numbers, with the byte before and after.
    numbers: Vec<(u64, u8, u8)>,
    registrations: Vec<(u64, RegistrationChange)>,
    pub states: Vec<StateChange>,
    /// Where a person's list of statuses is named, and an entry of it before
    /// and after.
    pub relations: Vec<(u64, Option<Entry>, Option<Entry>)>,
}

pub(super) fn club_teams(client: &mut Client, club: u64) -> Result<Vec<u64>, LiveError> {
    read_pointers(client, club + transfer::CLUB_TEAMS_OFFSET, transfer::MAX_CLUB_TEAMS)
}

/// The pointers in a list, given where its begin and end are.
pub(super) fn read_pointers(client: &mut Client, list: u64, max: u64) -> Result<Vec<u64>, LiveError> {
    let begin = read_u64(client, list)?;
    let end = read_u64(client, list + MARKER_LEN as u64)?;
    let count = end.checked_sub(begin).ok_or(LiveError::Changed)? / MARKER_LEN as u64;
    if count > max {
        return Err(LiveError::Changed);
    }
    (0..count).map(|i| read_u64(client, begin + i * MARKER_LEN as u64)).collect()
}

/// The teams of the player's agreements, by kind.
fn agreement_team(client: &mut Client, player: u64, kind: u64) -> Result<Option<u64>, LiveError> {
    let shift = staff_shift(client, player);
    let agreements = read_u64(client, player + transfer::PLAYER_AGREEMENTS_OFFSET + shift)?;
    if agreements == 0 {
        return Ok(None);
    }
    match read_u64(client, agreements + kind * MARKER_LEN as u64)? {
        0 => Ok(None),
        contract => read_u64(client, contract + contract::CLUB_OFFSET as u64).map(Some),
    }
}

/// The team whose club gives the player a number: the one with the contract
/// for someone in a B team, and otherwise the one the player is in.
fn home_team(client: &mut Client, player: u64) -> Result<u64, LiveError> {
    let team = read_u64(client, player - transfer::PLAYER_TEAM_OFFSET)?;
    if agreement_team(client, player, B_TEAM_AGREEMENT)? != Some(team) {
        return Ok(team);
    }
    let shift = staff_shift(client, player);
    let contract = read_u64(client, player + contract::POINTER_OFFSET + shift)?;
    if contract == 0 {
        return Ok(team);
    }
    read_u64(client, contract + contract::CLUB_OFFSET as u64)
}

/// Where a player's list of statuses is named.
fn statuses_of(client: &mut Client, player: u64) -> u64 {
    player + squad::PLAYER_STATUSES_OFFSET + staff_shift(client, player)
}

fn status_header(client: &mut Client, holder: u64) -> Result<StatusList, LiveError> {
    let address = read_u64(client, holder)?;
    if address == 0 {
        return Err(LiveError::NoRoom);
    }
    let header = client.read(address, squad::LIST_LEN)?;
    StatusList::read(address, &header).ok_or(LiveError::Changed)
}

pub(super) fn read_statuses(client: &mut Client, holder: u64) -> Result<StatusList, LiveError> {
    let mut list = status_header(client, holder)?;
    if list.room() > 0 {
        list.buffer = client.read(list.begin, list.room() * squad::ENTRY_LEN)?;
    }
    Ok(list)
}

/// Where the number is: in the first contract with the club, as in the game.
/// A player on loan has it in the loan.
fn number_address(
    client: &mut Client,
    player: u64,
    teams: &HashSet<u64>,
) -> Result<Option<u64>, LiveError> {
    let shift = staff_shift(client, player);
    let person = player + transfer::PLAYER_PERSON_OFFSET + shift;
    let mut contracts = vec![read_u64(client, player + contract::POINTER_OFFSET + shift)?];
    let agreements = read_u64(client, player + transfer::PLAYER_AGREEMENTS_OFFSET + shift)?;
    if agreements != 0 {
        for i in 0..NUMBERED_AGREEMENTS {
            contracts.push(read_u64(client, agreements + i * MARKER_LEN as u64)?);
        }
    }
    for contract in contracts.into_iter().filter(|&contract| contract != 0) {
        let object = client.read(contract, contract::LEN)?;
        let link = |at: usize| u64::from_le_bytes(object[at..at + 8].try_into().unwrap_or_default());
        if link(contract::PERSON_OFFSET) != person {
            return Err(LiveError::Changed);
        }
        if teams.contains(&link(contract::CLUB_OFFSET))
            && object[contract::TYPE_OFFSET] != squad::FUTURE_CONTRACT
        {
            return Ok(Some(contract + squad::NUMBER_OFFSET));
        }
    }
    Ok(None)
}

fn read_member(
    client: &mut Client,
    player: u64,
    in_team: bool,
    teams: &HashSet<u64>,
) -> Result<Member, LiveError> {
    let number_at = number_address(client, player, teams)?;
    let number = match number_at {
        Some(address) => squad::read_number(client.read(address, 1)?[0]),
        None => None,
    };
    let statuses = statuses_of(client, player);
    let entries = match read_statuses(client, statuses) {
        Ok(statuses) => statuses.entries().ok_or(LiveError::Changed)?,
        Err(LiveError::NoRoom) => Vec::new(),
        Err(error) => return Err(error),
    };
    let uid = read_uid(client, player)?;
    let state = state::read(client, player).ok().map(|state| state.shown);
    Ok(Member { player, uid, in_team, number_at, number, entries, state })
}

/// Everyone who plays for one of the club's teams, B teams included. Players
/// out on loan are listed by the club too, but play for another one.
fn read_roster(
    client: &mut Client,
    team: Team,
    team_id: u32,
    marker: &[u8],
) -> Result<Roster, LiveError> {
    let teams = club_teams(client, team.club)?;
    let known: HashSet<u64> = teams.iter().copied().collect();
    let b_teams = read_pointers(client, team.club + CLUB_B_TEAMS_OFFSET, transfer::MAX_CLUB_TEAMS)?;
    let mut members: Vec<Member> = Vec::new();
    let mut seen = HashSet::new();
    for address in teams.into_iter().chain(b_teams) {
        if !seen.insert(address) {
            continue;
        }
        let squad = read_team(client, address, &team.vtable)?;
        for start in squad.players() {
            let player = start + transfer::PLAYER_START_OFFSET;
            let plays_for = read_u64(client, player - transfer::PLAYER_TEAM_OFFSET)?;
            if plays_for != address || !has_marker(client, player, marker) {
                continue;
            }
            // A B team also has players of its own.
            if !known.contains(&address) {
                match home_team(client, player) {
                    Ok(home) if known.contains(&home) => {}
                    _ => continue,
                }
            }
            // Someone whose data makes no sense cannot be changed.
            if let Ok(member) = read_member(client, player, address == team.address, &known) {
                members.push(member);
            }
        }
    }
    Ok(Roster { team, team_id, members })
}

/// The domestic limit, from the rules of the team's division.
fn domestic_limit(client: &mut Client, team: u64) -> Result<Option<u8>, LiveError> {
    let division = read_u64(client, team + TEAM_DIVISION_OFFSET)?;
    let running = read_u64(client, division + DIVISION_RUNNING_OFFSET)?;
    if !class_name(client, running)?.contains(RUNNING_CLASS) {
        return Err(LiveError::Changed);
    }
    let current = u64::from(client.read(running + RUNNING_RULE_OFFSET, 1)?[0]);
    let manager = read_u64(client, running + RUNNING_MANAGER_OFFSET)?;
    let rules = read_u64(client, manager + MANAGER_RULES_OFFSET)?;
    let rule = *read_pointers(client, rules + RULES_LIST_OFFSET, u64::from(u8::MAX))?
        .get(current as usize)
        .ok_or(LiveError::Changed)?;
    if client.read(rule + RULE_GROUP_OFFSET, 1)?[0] != squad::DOMESTIC {
        return Ok(None);
    }
    Ok(squad::rule_limit(client.read(rule + RULE_LIMIT_OFFSET, 1)?[0]))
}

/// The groups the team has someone registered in. In any other one there is
/// nothing to register for, or the time for it has not come.
fn roster_groups(client: &mut Client, roster: &Roster) -> Vec<RosterGroup> {
    let mut ids: Vec<u8> = roster
        .members
        .iter()
        .flat_map(|member| squad::groups_of(&member.entries, roster.team.address))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .map(|id| {
            let limit = match id {
                squad::DOMESTIC => domestic_limit(client, roster.team.address).unwrap_or(None),
                _ => squad::group_limit(id),
            };
            RosterGroup { id, limit }
        })
        .collect()
}

fn name_of(client: &mut Client, player: u64) -> Option<String> {
    let person = player + transfer::PLAYER_PERSON_OFFSET + staff_shift(client, player);
    let names = person + transfer::PERSON_NAMES_OFFSET;
    let parts = [read_name(client, names), read_name(client, names + MARKER_LEN as u64)];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// The marker of this run, learned from the save's players the first time.
pub(super) fn marker_of(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    candidates: &[Vec<u8>],
) -> Result<Vec<u8>, LiveError> {
    if let Some(marker) = session.cached(pid) {
        return Ok(marker);
    }
    let marker = candidates
        .iter()
        .find_map(|block| learn_marker(client, block).ok())
        .ok_or(LiveError::NotFound)?;
    session.remember(pid.to_string(), marker.clone());
    Ok(marker)
}

pub fn roster(
    session: &LiveSession,
    team: u32,
    candidates: &[Vec<u8>],
) -> Result<RosterView, LiveError> {
    roster_with(&mut Client::connect()?, session, team, candidates)
}

pub(super) fn roster_with(
    client: &mut Client,
    session: &LiveSession,
    team: u32,
    candidates: &[Vec<u8>],
) -> Result<RosterView, LiveError> {
    let pid = client.pid()?;
    let marker = marker_of(client, session, &pid, candidates)?;
    session.forget_teams();
    let main = find_team(client, session, &pid, team)?;
    let roster = read_roster(client, main, team, &marker)?;
    let groups = roster_groups(client, &roster);
    let frozen = session.freezes.uids();
    let players = roster
        .members
        .iter()
        .map(|member| RosterPlayer {
            address: format!("{:x}", member.player),
            uid: member.uid,
            name: name_of(client, member.player),
            in_team: member.in_team,
            can_have_number: member.number_at.is_some(),
            number: member.number,
            registered: squad::groups_of(&member.entries, roster.team.address),
            state: member.state,
            frozen: frozen.contains(&member.uid),
        })
        .collect();
    Ok(RosterView { players, groups })
}

/// Every write the plan needs, from what the game holds now. The outer error
/// ends it; the inner one asks for a longer list.
fn plan_writes(
    client: &mut Client,
    plan: &Plan,
    donors: &[u64],
) -> Result<Result<Vec<Write>, Vec<Need>>, LiveError> {
    let mut writes = Vec::new();
    for &(address, from, to) in &plan.numbers {
        writes.push(Write::new(address, &[from], &[to]));
    }
    writes.extend(state::writes(client, &plan.states)?);
    let registered: Vec<u64> =
        plan.registrations.iter().map(|(player, _)| statuses_of(client, *player)).collect();
    let mut holders: Vec<u64> = Vec::new();
    for holder in registered.iter().chain(plan.relations.iter().map(|(holder, _, _)| holder)).chain(donors) {
        if !holders.contains(holder) {
            holders.push(*holder);
        }
    }
    let lists = holders
        .iter()
        .map(|&holder| read_statuses(client, holder))
        .collect::<Result<Vec<_>, _>>()?;
    let owners: HashMap<u64, u64> =
        holders.iter().copied().zip(lists.iter().map(|list| list.address)).collect();
    let mut lists = Lists::new(lists).ok_or(LiveError::Changed)?;
    for (holder, (_, change)) in registered.iter().zip(&plan.registrations) {
        let list = *owners.get(holder).ok_or(LiveError::Changed)?;
        lists
            .replace(list, change.team, change.group, &change.original, &change.applied)
            .ok_or(LiveError::Changed)?;
    }
    for (holder, original, applied) in &plan.relations {
        let list = *owners.get(holder).ok_or(LiveError::Changed)?;
        lists.change(list, original.as_ref(), applied.as_ref()).ok_or(LiveError::Changed)?;
    }
    let needs = lists.make_room();
    if !needs.is_empty() {
        return Ok(Err(needs));
    }
    writes.extend(lists.writes());
    if let Some(team) = plan.domestic {
        writes.extend(totals_write(client, team)?);
    }
    writes.retain(|write| write.expected != write.new);
    Ok(Ok(writes))
}

/// Makes the game add up a team's domestic registrations again, for the few
/// teams with salary rules it does this for.
fn totals_write(client: &mut Client, team: u64) -> Result<Option<Write>, LiveError> {
    if client.read(team + TEAM_RESTRICTED_OFFSET, 1)?[0] != 0 {
        return Ok(None);
    }
    let club = read_u64(client, team + transfer::TEAM_CLUB_OFFSET as u64)?;
    let id = client.read(team + TEAM_CACHE_ID_OFFSET, 4)?;
    let notes = read_u64(client, club + CLUB_NOTES_OFFSET)?;
    if notes == 0 {
        return Ok(None);
    }
    for note in read_pointers(client, notes, MAX_CLUB_NOTES)? {
        if class_name(client, note).is_ok_and(|name| name.contains(TOTALS_CLASS))
            && client.read(note + TOTALS_TEAM_OFFSET, 4)? == id
        {
            let at = note + TOTALS_DATE_OFFSET;
            return Ok(Some(Write::new(at, &client.read(at, 4)?, &NO_DATE)));
        }
    }
    Ok(None)
}

/// Players whose lists must trade places with full ones: first at the same
/// club, then anywhere.
fn find_donors(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    club: &[u64],
    plan: &Plan,
) -> Result<Vec<u64>, LiveError> {
    let mut exclude: HashSet<u64> = plan.relations.iter().map(|(holder, _, _)| *holder).collect();
    for (player, _) in &plan.registrations {
        exclude.insert(statuses_of(client, *player));
    }
    let mut donors = Vec::new();
    for _ in 0..DONOR_ROUNDS {
        let Err(mut needs) = plan_writes(client, plan, &donors)? else {
            return Ok(donors);
        };
        for &player in club {
            take_donor(client, marker, player, &mut needs, &mut exclude, &mut donors);
        }
        if needs.is_empty() {
            continue;
        }
        let vtable = team_vtable(client, session, pid)?;
        for address in all_teams(client, session, pid, false)? {
            let Ok(team) = read_team(client, address, &vtable) else {
                continue;
            };
            for start in team.players() {
                let player = start + transfer::PLAYER_START_OFFSET;
                let plays_here = read_u64(client, player - transfer::PLAYER_TEAM_OFFSET)
                    .is_ok_and(|team| team == address);
                if plays_here {
                    take_donor(client, marker, player, &mut needs, &mut exclude, &mut donors);
                }
            }
            if needs.is_empty() {
                break;
            }
        }
        if !needs.is_empty() {
            return Err(LiveError::NoRoom);
        }
    }
    Err(LiveError::NoRoom)
}

/// Takes the player's list as a donor when that meets one of the needs.
fn take_donor(
    client: &mut Client,
    marker: &[u8],
    player: u64,
    needs: &mut Vec<Need>,
    exclude: &mut HashSet<u64>,
    donors: &mut Vec<u64>,
) {
    if needs.is_empty() || !has_marker(client, player, marker) {
        return;
    }
    let holder = statuses_of(client, player);
    if exclude.contains(&holder) {
        return;
    }
    let Ok(header) = status_header(client, holder) else {
        return;
    };
    let met = needs.iter().position(|&need| squad::can_trade(&header, need));
    let Some(met) = met else {
        return;
    };
    if read_statuses(client, holder).is_ok_and(|list| list.entries().is_some()) {
        needs.swap_remove(met);
        exclude.insert(holder);
        donors.push(holder);
    }
}

/// Finds the room first, while the game runs, and then stops it, reads
/// everything again and makes every write or none.
pub(super) fn carry_out(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    club: &[u64],
    plan: &Plan,
) -> Result<(), LiveError> {
    let donors = find_donors(client, session, pid, marker, club, plan)?;
    let _paused = client.link.pause();
    let writes = plan_writes(client, plan, &donors)?.map_err(|_| LiveError::Changed)?;
    apply_all(client, &writes)
}

fn number_change(member: &Member, to: Option<u8>) -> Result<NumberChange, LiveError> {
    Ok(NumberChange {
        contract: member.number_at.ok_or(LiveError::NoContract)? - squad::NUMBER_OFFSET,
        original: squad::number_byte(member.number),
        applied: squad::number_byte(to),
    })
}

fn planned_number(change: &NumberChange) -> (u64, u8, u8) {
    (change.contract + squad::NUMBER_OFFSET, change.original, change.applied)
}

/// What one edit changes, checked against what the game holds.
fn squad_change(roster: &Roster, member: &Member, edit: &PlayerEdit) -> Result<SquadChange, LiveError> {
    let mut change = SquadChange::default();
    if let Some(number) = &edit.number {
        let valid = number.after.is_none_or(|after| squad::read_number(after).is_some());
        if member.number != number.before || !valid {
            return Err(LiveError::Changed);
        }
        change.number = Some(number_change(member, number.after)?);
    }
    for wanted in &edit.registrations {
        if !squad::is_known_group(wanted.group) {
            return Err(LiveError::Changed);
        }
        let team = roster.team.address;
        let original = squad::registration(&member.entries, team, wanted.group);
        let applied = squad::wanted(&original, team, wanted.group, wanted.registered);
        change.registrations.push(RegistrationChange {
            team,
            team_id: roster.team_id,
            group: wanted.group,
            original,
            applied,
        });
    }
    Ok(change)
}

/// Two players of a club never share a number. A number that was already
/// shared before the edit is not the edit's fault.
fn check_numbers(roster: &Roster, plan: &Plan) -> Result<(), LiveError> {
    let changed: HashMap<u64, u8> = plan.numbers.iter().map(|&(at, _, to)| (at, to)).collect();
    let mut used: HashMap<u8, u64> = HashMap::new();
    for member in &roster.members {
        let Some(at) = member.number_at else {
            continue;
        };
        let after = changed.get(&at).copied().unwrap_or(squad::number_byte(member.number));
        if squad::read_number(after).is_none() {
            continue;
        }
        if let Some(other) = used.insert(after, at) {
            if changed.contains_key(&at) || changed.contains_key(&other) {
                return Err(LiveError::NumberTaken);
            }
        }
    }
    Ok(())
}

pub fn edit_roster(
    session: &LiveSession,
    edit: &RosterEdit,
    today: Option<Date>,
) -> Result<(), LiveError> {
    edit_roster_with(&mut Client::connect()?, session, edit, today)
}

fn change_for(
    client: &mut Client,
    key: &str,
    name: &str,
    member: &Member,
    squad: SquadChange,
) -> Result<Change, LiveError> {
    let state = read_state(client, member.player)?;
    Ok(Change {
        key: key.to_string(),
        name: name.to_string(),
        address: member.player,
        uid: Some(member.uid),
        original: state.clone(),
        applied: state,
        contract: None,
        transfer: None,
        squad,
        person: Default::default(),
    })
}

pub(super) fn edit_roster_with(
    client: &mut Client,
    session: &LiveSession,
    edit: &RosterEdit,
    today: Option<Date>,
) -> Result<(), LiveError> {
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    session.forget_teams();
    let main = find_team(client, session, &pid, edit.team)?;
    let roster = read_roster(client, main, edit.team, &marker)?;
    let mut plan = Plan::default();
    let mut changes = Vec::new();
    for player in &edit.players {
        let address = parse_address(&player.address).ok_or(LiveError::Changed)?;
        let member = roster
            .members
            .iter()
            .find(|member| member.player == address && member.uid == player.uid)
            .ok_or(LiveError::Changed)?;
        let mut change = squad_change(&roster, member, player)?;
        if let Some(edit) = &player.state {
            change.states = state::changes(client, address, edit, today)?;
        }
        plan.states.extend(change.states.iter().cloned());
        plan.numbers.extend(change.number.as_ref().map(planned_number));
        for registration in &change.registrations {
            if registration.group == squad::DOMESTIC {
                plan.domestic = Some(roster.team.address);
            }
            plan.registrations.push((address, registration.clone()));
        }
        changes.push(change_for(client, &player.key, &player.name, member, change)?);
    }
    check_numbers(&roster, &plan)?;
    current_changes(client, session, &pid);
    let club: Vec<u64> = roster.members.iter().map(|member| member.player).collect();
    let before = session.log()?;
    let recorded = changes.into_iter().try_for_each(|change| session.record(&pid, &marker, change));
    recorded
        .and_then(|()| carry_out(client, session, &pid, &marker, &club, &plan))
        .inspect_err(|_| session.reset_log(before))
}

/// Puts back a player's number and registrations. If the number went to
/// another player the editor changed, the two trade numbers, so that nobody
/// shares one.
pub(super) fn restore(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    player: u64,
) -> Result<(), LiveError> {
    // An earlier step may have changed the record, so it is read now.
    let (_, changes) = session.pending(pid);
    let Some(change) = changes.iter().find(|change| change.address == player) else {
        return Ok(());
    };
    let squad = &change.squad;
    if *squad == SquadChange::default() {
        return Ok(());
    }
    check_person(client, player, change.uid)?;
    let vtable = team_vtable(client, session, pid)?;
    let team = home_team(client, player)?;
    let team = read_team(client, team, &vtable)?;
    let id = read_team_id(client, team.address)?;
    let roster = read_roster(client, team, id, marker)?;
    let member =
        roster.members.iter().find(|member| member.player == player).ok_or(LiveError::Changed)?;

    let mut plan = Plan { states: state::undone(client, &squad.states), ..Default::default() };
    let mut traded = None;
    if let Some(number) = &squad.number {
        let live = squad::number_byte(member.number);
        if member.number_at != Some(number.contract + squad::NUMBER_OFFSET) {
            return Err(LiveError::Changed);
        }
        if live != number.original {
            if live != number.applied {
                return Err(LiveError::Changed);
            }
            let original = squad::read_number(number.original);
            plan.numbers.push(planned_number(&number_change(member, original)?));
            let holder = original.and_then(|original| {
                roster.members.iter().find(|other| other.number == Some(original))
            });
            if let Some(holder) = holder {
                let known = changes
                    .iter()
                    .find(|change| change.address == holder.player && change.squad.number.is_some())
                    .ok_or(LiveError::Changed)?;
                let number = number_change(holder, member.number)?;
                plan.numbers.push(planned_number(&number));
                let squad = SquadChange { number: Some(number), ..Default::default() };
                traded = Some(change_for(client, &known.key, &known.name, holder, squad)?);
            }
        }
    }
    for registration in &squad.registrations {
        let live =
            squad::registration(&member.entries, registration.team, registration.group);
        if live == registration.original {
            continue;
        }
        if live != registration.applied {
            return Err(LiveError::Changed);
        }
        if registration.group == squad::DOMESTIC {
            plan.domestic = Some(registration.team);
        }
        let back = RegistrationChange {
            original: registration.applied.clone(),
            applied: registration.original.clone(),
            ..registration.clone()
        };
        plan.registrations.push((player, back));
    }
    let club: Vec<u64> = roster.members.iter().map(|member| member.player).collect();
    carry_out(client, session, pid, marker, &club, &plan)?;
    match traded {
        Some(change) => session.record(pid, marker, change),
        None => Ok(()),
    }
}

/// How registering each player who is not registered would go, without
/// writing anything: how many lists each needs from others, and how often.
#[cfg(test)]
pub(super) fn plan_everyone(
    client: &mut Client,
    session: &LiveSession,
    team: u32,
) -> std::collections::BTreeMap<String, usize> {
    let pid = client.pid().unwrap();
    let marker = session.cached(&pid).unwrap();
    let main = find_team(client, session, &pid, team).unwrap();
    let roster = read_roster(client, main, team, &marker).unwrap();
    let groups = roster_groups(client, &roster);
    let club: Vec<u64> = roster.members.iter().map(|member| member.player).collect();
    let mut seen = std::collections::BTreeMap::new();
    for member in &roster.members {
        for group in &groups {
            let edit = PlayerEdit {
                key: String::new(),
                name: String::new(),
                address: String::new(),
                uid: member.uid,
                number: None,
                registrations: vec![RegistrationEdit { group: group.id, registered: true }],
                state: None,
            };
            let change = squad_change(&roster, member, &edit).unwrap();
            let registrations = vec![(member.player, change.registrations[0].clone())];
            let domestic = (group.id == squad::DOMESTIC).then_some(roster.team.address);
            let plan = Plan { domestic, registrations, ..Default::default() };
            let outcome = find_donors(client, session, &pid, &marker, &club, &plan).map(|donors| {
                let writes = plan_writes(client, &plan, &donors).unwrap().unwrap();
                format!("{} donors, {} writes", donors.len(), writes.len())
            });
            *seen.entry(format!("{outcome:?}")).or_default() += 1;
        }
    }
    seen
}
