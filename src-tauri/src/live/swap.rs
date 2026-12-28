//! Two staff members who trade clubs, jobs and contracts. The lists of a
//! club's staff never have room for one more, so nobody can only join.

use serde::Deserialize;

use super::people::{is_staff, staff_contract, PersonRef, CLUB_STAFF_OFFSETS, MAX_STAFF, TEAM_COACH_OFFSET};
use super::roster::{club_teams, read_pointers};
use super::{
    apply_all, current_changes, parse_address, read_team, read_u64, team_vtable, Client, LiveError,
    LiveSession, MARKER_LEN,
};
use crate::contract::{self, Write};
use crate::person;
use crate::undo::{StaffSwap, Swapped};

#[derive(Debug, Deserialize)]
pub struct SwapRequest {
    pub name: String,
    pub person: PersonRef,
    pub other_name: String,
    pub other: PersonRef,
}

/// Where the lists and teams of a club name this person.
fn slots(client: &mut Client, club: u64, person: u64) -> Result<Vec<u64>, LiveError> {
    let start = person - person::STAFF_PART;
    let mut slots = Vec::new();
    for offset in CLUB_STAFF_OFFSETS {
        let begin = read_u64(client, club + offset)?;
        let listed = read_pointers(client, club + offset, MAX_STAFF)?;
        let places = listed.iter().enumerate().filter(|(_, &listed)| listed == start);
        slots.extend(places.map(|(i, _)| begin + (i * MARKER_LEN) as u64));
    }
    for team in club_teams(client, club)? {
        if read_u64(client, team + TEAM_COACH_OFFSET)? == start {
            slots.push(team + TEAM_COACH_OFFSET);
        }
    }
    Ok(slots)
}

fn find(
    client: &mut Client,
    vtable: &[u8],
    wanted: &PersonRef,
) -> Result<(Swapped, Vec<u64>), LiveError> {
    let person = parse_address(&wanted.address).ok_or(LiveError::Changed)?;
    if wanted.player || !is_staff(client, person, wanted.uid) {
        return Err(LiveError::Changed);
    }
    let contract = staff_contract(client, person)?.ok_or(LiveError::NoContract)?;
    let team = read_u64(client, contract + contract::CLUB_OFFSET as u64)?;
    let club = read_team(client, team, vtable).map_err(|_| LiveError::NoContract)?.club;
    let slots = slots(client, club, person)?;
    if slots.is_empty() {
        return Err(LiveError::NoContract);
    }
    Ok((Swapped { person, uid: wanted.uid, contract }, slots))
}

/// Every write of a trade, and what to remember of it.
fn plan(
    client: &mut Client,
    vtable: &[u8],
    a: &PersonRef,
    b: &PersonRef,
) -> Result<(Vec<Write>, Swapped, Swapped), LiveError> {
    let (a, a_slots) = find(client, vtable, a)?;
    let (b, b_slots) = find(client, vtable, b)?;
    if a.person == b.person {
        return Err(LiveError::SameClub);
    }
    let link = |at: u64, from: u64, to: u64| Write::new(at, &from.to_le_bytes(), &to.to_le_bytes());
    let mut writes = Vec::new();
    for (from, to, slots) in [(&a, &b, a_slots), (&b, &a, b_slots)] {
        writes.push(link(from.person + person::CONTRACT_OFFSET, from.contract, to.contract));
        writes.push(link(from.contract + contract::PERSON_OFFSET as u64, from.person, to.person));
        let (old, new) = (from.person - person::STAFF_PART, to.person - person::STAFF_PART);
        writes.extend(slots.into_iter().map(|slot| link(slot, old, new)));
    }
    Ok((writes, a, b))
}

pub fn swap(session: &LiveSession, request: &SwapRequest) -> Result<(), LiveError> {
    swap_with(&mut Client::connect()?, session, request)
}

pub(super) fn swap_with(
    client: &mut Client,
    session: &LiveSession,
    request: &SwapRequest,
) -> Result<(), LiveError> {
    let pid = client.pid()?;
    let marker = session.cached(&pid).ok_or(LiveError::NotFound)?;
    let vtable = team_vtable(client, session, &pid)?;
    current_changes(client, session, &pid);
    let _paused = client.link.pause();
    let (writes, a, b) = plan(client, &vtable, &request.person, &request.other)?;
    let before = session.log()?;
    let name = format!("{} ↔ {}", request.name, request.other_name);
    session
        .record_swap(&pid, &marker, StaffSwap { name, people: [a, b] })
        .and_then(|()| apply_all(client, &writes))
        .inspect_err(|_| session.reset_log(before))
}

/// Trades the two back, if both still have what the other one had.
pub(super) fn restore(
    client: &mut Client,
    session: &LiveSession,
    pid: &str,
    swap: &StaffSwap,
) -> Result<(), LiveError> {
    let vtable = team_vtable(client, session, pid)?;
    let _paused = client.link.pause();
    let [a, b] = &swap.people;
    let known = |one: &Swapped| PersonRef {
        address: format!("{:x}", one.person),
        uid: one.uid,
        player: false,
    };
    let (writes, now_a, now_b) = plan(client, &vtable, &known(a), &known(b))?;
    if (now_a.contract, now_b.contract) != (b.contract, a.contract) {
        return Err(LiveError::Changed);
    }
    apply_all(client, &writes)
}
