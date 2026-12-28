//! Players and staff as people: personal details, reputation, moves,
//! languages, relations, loans and staff attributes, read and changed in the
//! running game.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::roster::{self, marker_of, read_pointers, Plan};
use super::state;
use super::{
    apply_all, check_person, class_name, current_changes, find_team, has_marker, parse_address,
    read_name, read_state, read_text, read_u64, staff_shift, Client, LiveError, LiveSession, MARKER_LEN,
};
use crate::condition::StateChange;
use crate::contract;
use crate::person::{self, Base, Feeling, Field, PersonChange, Relation, RelationChange};
use crate::squad::{self, Entry};
use crate::transfer;
use crate::undo::{Change, StaffChange};

const STAFF_CLASS: &str = "NON_PLAYER";
const LANGUAGE_CLASS: &str = "LANGUAGE";
const CONTRACT_CLASS: &str = "FULL_CONTRACT";
const LOAN_CLASS: &str = "LOAN_CONTRACT";
/// Lists of a club's staff: medical, coaching and recruitment.
pub(super) const CLUB_STAFF_OFFSETS: [u64; 3] = [0x78, 0x90, 0x60];
pub(super) const TEAM_COACH_OFFSET: u64 = 0x80;
pub(super) const MAX_STAFF: u64 = 500;

/// Where the parts of one person are.
struct Places {
    player: Option<u64>,
    person: u64,
    staff: bool,
    contract: Option<u64>,
    loan: Option<u64>,
}

impl Places {
    fn base(&self, base: Base) -> Option<u64> {
        match base {
            Base::Player => self.player,
            Base::Person => Some(self.person),
            Base::Staff => self.staff.then_some(self.person),
            Base::Contract => self.contract,
            Base::Loan => self.loan,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    /// Where the game keeps it.
    pub address: String,
    pub language: String,
    pub level: u8,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Language {
    pub address: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct RelationView {
    pub entry: Entry,
    pub feeling: Feeling,
    pub name: Option<String>,
    pub reason: u8,
    pub level: u8,
}

#[derive(Debug, Serialize)]
pub struct PersonView {
    pub fields: BTreeMap<&'static str, i64>,
    /// The least and the most each field may be.
    pub limits: BTreeMap<&'static str, (i64, i64)>,
    /// None for people who only work as staff.
    pub moves: Option<Vec<u8>>,
    pub skills: Vec<Skill>,
    pub languages: Vec<Language>,
    pub relations: Vec<RelationView>,
}

#[derive(Debug, Serialize)]
pub struct StaffMember {
    pub address: String,
    pub uid: u32,
    pub name: Option<String>,
    pub job: Option<u8>,
}

/// A player by the address of the ratings, or staff by the person's own.
#[derive(Debug, Clone, Deserialize)]
pub struct PersonRef {
    pub address: String,
    pub uid: u32,
    pub player: bool,
}

#[derive(Debug, Deserialize)]
pub struct Step<T> {
    pub before: T,
    pub after: T,
}

#[derive(Debug, Deserialize)]
pub struct RelationStep {
    pub entry: Entry,
    /// None takes it out.
    pub level: Option<u8>,
}

#[derive(Debug, Deserialize)]
pub struct NewRelation {
    pub feeling: Feeling,
    /// The id of the club's main team, as in the save.
    pub team: Option<u32>,
    pub person: Option<PersonRef>,
    pub reason: u8,
    pub level: u8,
}

#[derive(Debug, Deserialize)]
pub struct PersonEdit {
    pub person: PersonRef,
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub fields: BTreeMap<String, Step<i64>>,
    #[serde(default)]
    pub moves: Option<Step<Vec<u8>>>,
    #[serde(default)]
    pub skills: Vec<Step<Skill>>,
    #[serde(default)]
    pub relations: Vec<RelationStep>,
    #[serde(default)]
    pub added: Vec<NewRelation>,
}

fn uid_at(client: &mut Client, person: u64) -> Option<u32> {
    let ids = client.read(person + transfer::PERSON_UID_OFFSET, 8).ok()?;
    let uid = u32::from_le_bytes(ids[..4].try_into().ok()?);
    (ids[..4] == ids[4..] && uid != 0).then_some(uid)
}

fn is_class(client: &mut Client, object: u64, class: &str) -> bool {
    object != 0 && class_name(client, object).is_ok_and(|name| name.contains(class))
}

/// Whether this is still the staff member with this id.
pub(super) fn is_staff(client: &mut Client, person: u64, uid: u32) -> bool {
    uid_at(client, person) == Some(uid) && is_class(client, person, STAFF_CLASS)
}

/// The contract, when it is this person's and of this kind.
fn contract_of(client: &mut Client, contract: u64, person: u64, class: &str) -> Option<u64> {
    let owner = contract + contract::PERSON_OFFSET as u64;
    (is_class(client, contract, class) && read_u64(client, owner) == Ok(person)).then_some(contract)
}

/// The contract of a staff member. Directors and doctors have a simpler kind,
/// which is not this one.
pub(super) fn staff_contract(client: &mut Client, person: u64) -> Result<Option<u64>, LiveError> {
    let contract = read_u64(client, person + person::CONTRACT_OFFSET)?;
    Ok(contract_of(client, contract, person, CONTRACT_CLASS))
}

fn find(client: &mut Client, wanted: &PersonRef, marker: &[u8]) -> Result<Places, LiveError> {
    let address = parse_address(&wanted.address).ok_or(LiveError::Changed)?;
    if !wanted.player {
        if !is_staff(client, address, wanted.uid) {
            return Err(LiveError::Changed);
        }
        let contract = staff_contract(client, address)?;
        return Ok(Places { player: None, person: address, staff: true, contract, loan: None });
    }
    if !has_marker(client, address, marker) {
        return Err(LiveError::Changed);
    }
    check_person(client, address, Some(wanted.uid))?;
    let shift = staff_shift(client, address);
    let person = address + transfer::PLAYER_PERSON_OFFSET + shift;
    // The loan comes first among the agreements.
    let agreements = read_u64(client, address + transfer::PLAYER_AGREEMENTS_OFFSET + shift)?;
    let loan = if agreements == 0 { 0 } else { read_u64(client, agreements)? };
    let loan = contract_of(client, loan, person, LOAN_CLASS);
    Ok(Places { player: Some(address), person, staff: shift != 0, contract: None, loan })
}

fn full_name(client: &mut Client, person: u64) -> Option<String> {
    let names = person + transfer::PERSON_NAMES_OFFSET;
    let parts = [read_name(client, names), read_name(client, names + MARKER_LEN as u64)];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn read_skills(client: &mut Client, person: u64) -> Result<Vec<Skill>, LiveError> {
    let mut skills = Vec::new();
    for skill in read_pointers(client, person + person::LANGUAGES_OFFSET, person::MAX_LANGUAGES)? {
        let language = read_u64(client, skill)?;
        let level = client.read(skill + person::SKILL_LEVEL_OFFSET, 1)?[0];
        if is_class(client, language, LANGUAGE_CLASS) && level <= person::MAX_LANGUAGE_LEVEL {
            let (address, language) = (format!("{skill:x}"), format!("{language:x}"));
            skills.push(Skill { address, language, level });
        }
    }
    Ok(skills)
}

/// Every language, found through one that someone speaks.
fn all_languages(client: &mut Client, skills: &[Skill]) -> Result<Vec<Language>, LiveError> {
    let Some(known) = skills.first().and_then(|skill| parse_address(&skill.language)) else {
        return Ok(Vec::new());
    };
    let vtable = client.read(known, MARKER_LEN)?;
    let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(&vtable)))?;
    let mut languages: Vec<Language> = Vec::new();
    for address in reply.split_whitespace().skip(2).filter_map(parse_address) {
        // An address the game does not use holds no name.
        if let Some(name) = read_text(client, address + person::LANGUAGE_NAME_OFFSET) {
            languages.push(Language { address: format!("{address:x}"), name });
        }
    }
    Ok(languages)
}

fn relation_name(client: &mut Client, relation: &Relation) -> Option<String> {
    if relation.feeling.is_about_club() {
        return read_text(client, relation.target + person::CLUB_NAME_OFFSET);
    }
    full_name(client, relation.target)
}

fn read_entries(client: &mut Client, person: u64) -> Result<Vec<Entry>, LiveError> {
    match roster::read_statuses(client, person + person::STATUSES_OFFSET) {
        Ok(list) => list.entries().ok_or(LiveError::Changed),
        Err(LiveError::NoRoom) => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

pub fn person(
    session: &LiveSession,
    wanted: &PersonRef,
    candidates: &[Vec<u8>],
) -> Result<PersonView, LiveError> {
    person_with(&mut Client::connect()?, session, wanted, candidates)
}

pub(super) fn person_with(
    client: &mut Client,
    session: &LiveSession,
    wanted: &PersonRef,
    candidates: &[Vec<u8>],
) -> Result<PersonView, LiveError> {
    let pid = client.pid()?;
    let marker = marker_of(client, session, &pid, candidates)?;
    let places = find(client, wanted, &marker)?;
    let (mut fields, mut limits) = (BTreeMap::new(), BTreeMap::new());
    for field in person::FIELDS {
        let Some(base) = places.base(field.base) else {
            continue;
        };
        let bytes = client.read(field.address(base), field.kind.len())?;
        if let Some(value) = field.read(&bytes) {
            fields.insert(field.key, value);
            limits.insert(field.key, (field.min, field.max));
        }
    }
    let moves = match places.player {
        Some(_) => Some(person::moves(read_u64(client, places.person + person::MOVES_OFFSET)?)),
        None => None,
    };
    let skills = read_skills(client, places.person)?;
    let languages = all_languages(client, &skills)?;
    let relations = read_entries(client, places.person)?
        .iter()
        .filter_map(|entry| {
            let relation = Relation::read(entry)?;
            let name = relation_name(client, &relation);
            let Relation { feeling, reason, level, .. } = relation;
            Some(RelationView { entry: *entry, feeling, name, reason, level })
        })
        .collect();
    Ok(PersonView { fields, limits, moves, skills, languages, relations })
}

pub fn staff(
    session: &LiveSession,
    team: u32,
    candidates: &[Vec<u8>],
) -> Result<Vec<StaffMember>, LiveError> {
    staff_with(&mut Client::connect()?, session, team, candidates)
}

/// The manager of the club's main team and everyone who works for the club.
/// The user is a manager of another kind, without attributes, and is left out.
pub(super) fn staff_with(
    client: &mut Client,
    session: &LiveSession,
    team: u32,
    candidates: &[Vec<u8>],
) -> Result<Vec<StaffMember>, LiveError> {
    let pid = client.pid()?;
    marker_of(client, session, &pid, candidates)?;
    session.forget_teams();
    let team = find_team(client, session, &pid, team)?;
    let mut starts = vec![read_u64(client, team.address + TEAM_COACH_OFFSET)?];
    for offset in CLUB_STAFF_OFFSETS {
        starts.extend(read_pointers(client, team.club + offset, MAX_STAFF)?);
    }
    let mut members: Vec<StaffMember> = Vec::new();
    for start in starts.into_iter().filter(|&start| start != 0) {
        let person = start + person::STAFF_PART;
        let Some(uid) = uid_at(client, person).filter(|&uid| is_staff(client, person, uid)) else {
            continue;
        };
        if members.iter().any(|member| member.uid == uid) {
            continue;
        }
        let contract = read_u64(client, person + person::CONTRACT_OFFSET)?;
        let job = match contract {
            0 => None,
            contract => Some(client.read(contract + person::JOB_OFFSET, 1)?[0]),
        };
        let name = full_name(client, person);
        members.push(StaffMember { address: format!("{person:x}"), uid, name, job });
    }
    Ok(members)
}

fn field_changes(
    client: &mut Client,
    places: &Places,
    field: &Field,
    step: &Step<i64>,
) -> Result<Vec<StateChange>, LiveError> {
    let base = places.base(field.base).ok_or(LiveError::Changed)?;
    let address = field.address(base);
    let original = client.read(address, field.kind.len())?;
    if field.read(&original) != Some(step.before) {
        return Err(LiveError::Changed);
    }
    let applied = field.bytes(step.after, &original).ok_or(LiveError::Changed)?;
    // A contract is an object of its own, which can end up being someone else's.
    let needs = if matches!(field.base, Base::Contract | Base::Loan) {
        let owner = base + contract::PERSON_OFFSET as u64;
        vec![(owner, client.read(owner, MARKER_LEN)?)]
    } else {
        Vec::new()
    };
    let mut changes = Vec::new();
    if field.key == person::LOAN_WAGE {
        let address = base + person::LOAN_WAGE_COPY;
        if client.read(address, original.len())? == original {
            let (original, applied, needs) = (original.clone(), applied.clone(), needs.clone());
            changes.push(StateChange { address, original, applied, needs });
        }
    }
    changes.push(StateChange { address, original, applied, needs });
    Ok(changes)
}

fn skill_change(
    client: &mut Client,
    person: u64,
    step: &Step<Skill>,
) -> Result<StateChange, LiveError> {
    let (before, after) = (&step.before, &step.after);
    let known = read_skills(client, person)?;
    let valid = (1..=person::MAX_LANGUAGE_LEVEL).contains(&after.level);
    let twice = after.language != before.language
        && known.iter().any(|skill| skill.language == after.language);
    if !known.contains(before) || !valid || twice {
        return Err(LiveError::Changed);
    }
    let address = parse_address(&before.address).ok_or(LiveError::Changed)?;
    let old = parse_address(&before.language).ok_or(LiveError::Changed)?;
    let new = parse_address(&after.language).ok_or(LiveError::Changed)?;
    if !is_class(client, new, LANGUAGE_CLASS) {
        return Err(LiveError::Changed);
    }
    let bytes = |language: u64, level: u8| [&language.to_le_bytes()[..], &[level]].concat();
    // The original language must still be the same one when it goes back.
    let id = old + MARKER_LEN as u64;
    Ok(StateChange {
        address,
        original: bytes(old, before.level),
        applied: bytes(new, after.level),
        needs: vec![(id, client.read(id, MARKER_LEN)?)],
    })
}

/// What tells whether an address still holds the same club or person.
fn target_id(client: &mut Client, entry: &Entry) -> Result<u32, LiveError> {
    let relation = Relation::read(entry).ok_or(LiveError::Changed)?;
    let id = client.read(relation.target + transfer::PERSON_UID_OFFSET, 4)?;
    Ok(u32::from_le_bytes(id.try_into().map_err(|_| LiveError::Changed)?))
}

fn new_relation(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    places: &Places,
    wanted: &NewRelation,
) -> Result<Entry, LiveError> {
    let target = match (wanted.feeling.is_about_club(), wanted.team, &wanted.person) {
        (true, Some(team), None) => find_team(client, session, pid, team)?.club,
        (false, None, Some(other)) => find(client, other, marker)?.person,
        _ => return Err(LiveError::Changed),
    };
    if target == places.person {
        return Err(LiveError::Changed);
    }
    let NewRelation { feeling, reason, level, .. } = *wanted;
    Relation { feeling, target, reason, level }.entry().ok_or(LiveError::Changed)
}

fn relation_changes(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    places: &Places,
    edit: &PersonEdit,
) -> Result<Vec<RelationChange>, LiveError> {
    if edit.relations.is_empty() && edit.added.is_empty() {
        return Ok(Vec::new());
    }
    let mut live = read_entries(client, places.person)?;
    let mut steps = Vec::new();
    for step in &edit.relations {
        let applied = match step.level {
            Some(level) => Some(person::with_level(&step.entry, level).ok_or(LiveError::Changed)?),
            None => None,
        };
        steps.push((Some(step.entry), applied));
    }
    for wanted in &edit.added {
        let entry = new_relation(client, session, pid, marker, places, wanted)?;
        if live.iter().any(|known| person::same_relation(known, &entry)) {
            return Err(LiveError::AlreadyRelated);
        }
        live.push(entry);
        steps.push((None, Some(entry)));
    }
    let mut changes = Vec::new();
    for (original, applied) in steps {
        let entry = original.or(applied).ok_or(LiveError::Changed)?;
        let target_id = target_id(client, &entry)?;
        changes.push(RelationChange { target_id, original, applied });
    }
    Ok(changes)
}

fn person_change(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    places: &Places,
    edit: &PersonEdit,
) -> Result<PersonChange, LiveError> {
    let mut states = Vec::new();
    for (key, step) in &edit.fields {
        let field = person::field_named(key).ok_or(LiveError::Changed)?;
        states.extend(field_changes(client, places, field, step)?);
    }
    if let Some(step) = &edit.moves {
        let address = places.person + person::MOVES_OFFSET;
        let bits = read_u64(client, address)?;
        if places.player.is_none() || person::moves(bits) != step.before {
            return Err(LiveError::Changed);
        }
        let new = person::with_moves(bits, &step.after).ok_or(LiveError::Changed)?;
        let (original, applied) = (bits.to_le_bytes().to_vec(), new.to_le_bytes().to_vec());
        states.push(StateChange { address, original, applied, needs: Vec::new() });
    }
    for step in &edit.skills {
        states.push(skill_change(client, places.person, step)?);
    }
    states.retain(|change| change.original != change.applied);
    let relations = relation_changes(client, session, pid, marker, places, edit)?;
    Ok(PersonChange { states, relations })
}

fn plan(person: u64, change: &PersonChange) -> Plan {
    let statuses = person + person::STATUSES_OFFSET;
    let mut plan = Plan::default();
    plan.states.extend(change.states.iter().cloned());
    plan.relations
        .extend(change.relations.iter().map(|change| (statuses, change.original, change.applied)));
    plan
}

pub fn edit(session: &LiveSession, edit: &PersonEdit) -> Result<(), LiveError> {
    edit_with(&mut Client::connect()?, session, edit)
}

pub(super) fn edit_with(
    client: &mut Client,
    session: &LiveSession,
    edit: &PersonEdit,
) -> Result<(), LiveError> {
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    session.forget_teams();
    let places = find(client, &edit.person, &marker)?;
    let change = person_change(client, session, &pid, &marker, &places, edit)?;
    if change.is_empty() {
        return Ok(());
    }
    let plan = plan(places.person, &change);
    current_changes(client, session, &pid);
    let before = session.log()?;
    let (key, name, uid) = (edit.key.clone(), edit.name.clone(), edit.person.uid);
    let recorded = match places.player {
        Some(address) => {
            let state = read_state(client, address)?;
            let change = Change {
                key,
                name,
                address,
                uid: Some(uid),
                original: state.clone(),
                applied: state,
                contract: None,
                transfer: None,
                squad: Default::default(),
                person: change,
            };
            session.record(&pid, &marker, change)
        }
        None => {
            let address = places.person;
            session.record_staff(&pid, &marker, StaffChange { name, address, uid, change })
        }
    };
    recorded
        .and_then(|()| roster::carry_out(client, session, &pid, &marker, &[], &plan))
        .inspect_err(|_| session.reset_log(before))
}

/// Puts a person back. What the game changed since stays as the game has it.
pub(super) fn restore(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    person: u64,
    change: &PersonChange,
) -> Result<(), LiveError> {
    let places = Places { player: None, person, staff: true, contract: None, loan: None };
    restore_places(client, session, pid, marker, &places, change)
}

/// The state that puts this one back, when it is a value the game itself
/// moved since the edit.
fn drifted_back(client: &mut Client, places: &Places, change: &StateChange) -> Option<StateChange> {
    let field = person::FIELDS.iter().filter(|field| field.drifts()).find(|field| {
        places.base(field.base).is_some_and(|base| field.address(base) == change.address)
    })?;
    let live = client.read(change.address, field.kind.len()).ok()?;
    let read = |bytes: &[u8]| field.read(bytes);
    let value = field.undone(read(&change.original)?, read(&change.applied)?, read(&live)?);
    let applied = field.bytes(value, &live)?;
    Some(StateChange { address: change.address, original: live, applied, needs: Vec::new() })
}

fn restore_places(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    places: &Places,
    change: &PersonChange,
) -> Result<(), LiveError> {
    if change.is_empty() {
        return Ok(());
    }
    let person = places.person;
    let mut back = PersonChange::default();
    for state in &change.states {
        match drifted_back(client, places, state) {
            Some(state) => back.states.push(state),
            None => back.states.extend(state::undone(client, std::slice::from_ref(state))),
        }
    }
    let live = if change.relations.is_empty() { Vec::new() } else { read_entries(client, person)? };
    for relation in &change.relations {
        let (original, applied) = relation.undone(&live);
        if original.is_none() && applied.is_none() {
            continue;
        }
        if let Some(entry) = &applied {
            if target_id(client, entry)? != relation.target_id {
                return Err(LiveError::Changed);
            }
        }
        back.relations.push(RelationChange { original, applied, ..relation.clone() });
    }
    if back.relations.is_empty() {
        let _paused = client.link.pause();
        let writes = state::writes(client, &back.states)?;
        return apply_all(client, &writes);
    }
    roster::carry_out(client, session, pid, marker, &[], &plan(person, &back))
}

pub(super) fn restore_player(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    marker: &[u8],
    player: u64,
    change: &Change,
) -> Result<(), LiveError> {
    if change.person.is_empty() {
        return Ok(());
    }
    check_person(client, player, change.uid)?;
    let shift = staff_shift(client, player);
    let person = player + transfer::PLAYER_PERSON_OFFSET + shift;
    let places =
        Places { player: Some(player), person, staff: shift != 0, contract: None, loan: None };
    restore_places(client, session, pid, marker, &places, &change.person)
}

const _: () = assert!(
    squad::PLAYER_STATUSES_OFFSET == transfer::PLAYER_PERSON_OFFSET + person::STATUSES_OFFSET
);
