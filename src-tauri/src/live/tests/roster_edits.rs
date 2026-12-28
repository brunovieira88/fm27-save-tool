//! Shirt numbers and registrations, on the same small world as transfers.

use std::collections::HashMap;

use super::*;
use crate::condition;
use crate::live::roster::{
    edit_roster_with, roster_with, NumberEdit, PlayerEdit, RegistrationEdit, RosterEdit, RosterView,
};
use crate::squad::{self, tests::other_entry, Entry};

const STATUSES: u64 = WORLD + 0x7000;
const STATUS_STEP: u64 = 0x100;
const MATE_CONTRACT: u64 = YOUTH_CONTRACT;
pub(super) const TEAM_ID: u32 = 10;
const WORLD_CUP: u8 = 27;

fn entry(team: u64, group: u8) -> Entry {
    squad::wanted(&[], team, group, true)[0]
}

pub(super) fn set_statuses(game: &FakeGame, player: u64, index: u64, entries: &[Entry], room: usize) {
    let list = STATUSES + index * STATUS_STEP;
    let begin = list + 0x20;
    put(game, player + squad::PLAYER_STATUSES_OFFSET, list);
    for (i, count) in [0, entries.len(), room].into_iter().enumerate() {
        put(game, list + i as u64 * 8, begin + (count * squad::ENTRY_LEN) as u64);
    }
    for (i, entry) in entries.iter().enumerate() {
        game.write(begin + (i * squad::ENTRY_LEN) as u64, &entry.0);
    }
}

pub(super) fn statuses(client: &mut Client, player: u64) -> Vec<Entry> {
    let list = read_u64(client, player + squad::PLAYER_STATUSES_OFFSET).unwrap();
    let mut read = squad::StatusList::read(list, &client.read(list, squad::LIST_LEN).unwrap()).unwrap();
    read.buffer = client.read(read.begin, read.room() * squad::ENTRY_LEN).unwrap();
    read.entries().unwrap()
}

pub(super) fn uid(player: u64) -> u32 {
    (player - WORLD) as u32
}

/// The mover wears 10 and is registered at home. The teammate wears 7, has a
/// full list and is registered for the World Cup. Only the third team's
/// player has room for more.
pub(super) fn game_with_roster() -> Arc<FakeGame> {
    let game = game_with_teams(2);
    for (i, player) in [MOVER, TEAMMATE, RIVAL, THIRD].into_iter().enumerate() {
        let id = uid(player).to_le_bytes();
        let person = player + transfer::PLAYER_PERSON_OFFSET;
        game.write(person + transfer::PERSON_UID_OFFSET, &[id, id].concat());
        set_statuses(&game, player, i as u64, &[other_entry(i as u8)], 1);
    }
    set_contract(&game, MATE_CONTRACT, TEAMMATE, OLD_TEAM);
    game.set(OWN_CONTRACT + squad::NUMBER_OFFSET, 10);
    game.set(MATE_CONTRACT + squad::NUMBER_OFFSET, 7);
    set_statuses(&game, MOVER, 0, &[other_entry(0), entry(OLD_TEAM, squad::DOMESTIC)], 2);
    set_statuses(&game, TEAMMATE, 1, &[other_entry(1), entry(OLD_TEAM, WORLD_CUP)], 2);
    set_statuses(&game, THIRD, 3, &[other_entry(3)], 4);
    game
}

fn edit_of(player: u64, number: Option<(u8, Option<u8>)>, groups: &[(u8, bool)]) -> PlayerEdit {
    PlayerEdit {
        key: format!("player-{player:x}"),
        name: "Someone".into(),
        address: format!("{player:x}"),
        uid: uid(player),
        number: number.map(|(before, after)| NumberEdit { before: Some(before), after }),
        registrations: groups
            .iter()
            .map(|&(group, registered)| RegistrationEdit { group, registered })
            .collect(),
        state: None,
    }
}

pub(super) struct World {
    pub game: Arc<FakeGame>,
    pub client: Client,
    pub session: LiveSession,
    _folder: tempfile::TempDir,
}

impl World {
    pub(super) fn new(game: Arc<FakeGame>) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        Self { game, client, session, _folder: folder }
    }

    fn view(&mut self) -> RosterView {
        roster_with(&mut self.client, &self.session, TEAM_ID, &[]).unwrap()
    }

    fn apply(&mut self, players: Vec<PlayerEdit>) -> Result<(), LiveError> {
        edit_roster_with(&mut self.client, &self.session, &RosterEdit { team: TEAM_ID, players }, None)
    }

    fn numbers(&self) -> (u8, u8) {
        let number = |contract| self.game.value(contract + squad::NUMBER_OFFSET);
        (number(OWN_CONTRACT), number(MATE_CONTRACT))
    }

    pub(super) fn changes(&mut self) -> usize {
        changes_with(&mut self.client, &self.session).len()
    }

    pub(super) fn restore(&mut self, player: Option<u64>) -> (usize, usize) {
        let only = player.map(|player| format!("{player:x}"));
        let result = restore_with(&mut self.client, &self.session, only.as_deref()).unwrap();
        (result.restored.len(), result.failed)
    }
}

#[test]
fn shows_numbers_and_registrations() {
    let mut world = World::new(game_with_roster());
    let view = world.view();
    let groups: Vec<_> = view.groups.iter().map(|group| (group.id, group.limit)).collect();
    assert_eq!(groups, [(squad::DOMESTIC, None), (WORLD_CUP, Some(30))]);
    let players: Vec<_> = view
        .players
        .iter()
        .map(|player| (player.uid, player.number, player.registered.clone()))
        .collect();
    let mover = (uid(MOVER), Some(10), vec![squad::DOMESTIC]);
    assert_eq!(players, [(uid(TEAMMATE), Some(7), vec![WORLD_CUP]), mover]);
}

const RECORD: u64 = WORLD + 0x7800;
const INJURIES: u64 = RECORD + 0x80;
const INJURY: u64 = RECORD + 0xa0;
const RING: u64 = RECORD + 0xc0;
const REASON: u64 = RECORD + 0x140;
const TODAY: contract::Date = contract::Date { year: 2029, day: 249 };
const OPEN_REASON: [u8; 8] = [0xe7, 0, 0xed, 7, 1, 0, 0x6c, 7];

/// The mover is injured, has a complaint about the club and low morale.
fn game_with_trouble() -> Arc<FakeGame> {
    let game = game_with_roster();
    game.write(MOVER + condition::FITNESS_OFFSET, &fitness(4000, 300, 6000));
    game.set(MOVER + condition::MORALE_OFFSET, 5);
    put(&game, MOVER - condition::RECORD_BACK_OFFSET, RECORD);
    for (i, end) in [INJURIES, INJURIES + 8, INJURIES + 8].into_iter().enumerate() {
        put(&game, RECORD + i as u64 * 8, end);
    }
    put(&game, INJURIES, INJURY);
    put(&game, INJURY, 0x1234);
    put(&game, OWN_CONTRACT + condition::REASONS_OFFSET as u64, RING);
    game.set(RING, 1);
    put(&game, RING + 8, REASON);
    game.write(REASON, &OPEN_REASON);
    game.set(OWN_CONTRACT + condition::CONTENT_OFFSET, -54i8 as u8);
    game
}

fn fitness(sharpness: i16, fatigue: i16, condition: i16) -> [u8; condition::FITNESS_LEN] {
    condition::Fitness { sharpness, fatigue, condition }.bytes()
}

fn state_of(world: &mut World, player: u64) -> condition::Shown {
    let view = world.view();
    view.players.iter().find(|found| found.uid == uid(player)).unwrap().state.unwrap()
}

fn cure(world: &mut World) -> Result<(), LiveError> {
    let before = state_of(world, MOVER);
    let after =
        condition::Shown { morale: 20, injured: false, unhappy: false, condition: 100, sharpness: 100, ..before };
    let edit = PlayerEdit {
        state: Some(condition::StateEdit { before, after }),
        ..edit_of(MOVER, None, &[])
    };
    let edit = RosterEdit { team: TEAM_ID, players: vec![edit] };
    edit_roster_with(&mut world.client, &world.session, &edit, Some(TODAY))
}

fn trouble_bytes(world: &mut World) -> Vec<Vec<u8>> {
    [
        (MOVER + condition::FITNESS_OFFSET, condition::FITNESS_LEN),
        (MOVER + condition::MORALE_OFFSET, 1),
        (MOVER + condition::MARKS_OFFSET, 1),
        (RECORD, 24),
        (REASON, 8),
        (OWN_CONTRACT + condition::CONTENT_OFFSET, 1),
    ]
    .into_iter()
    .map(|(at, len)| world.client.read(at, len).unwrap())
    .collect()
}

#[test]
fn cures_a_player_and_brings_the_trouble_back() {
    let mut world = World::new(game_with_trouble());
    let shown = state_of(&mut world, MOVER);
    assert_eq!((shown.condition, shown.sharpness, shown.morale), (60, 40, 5));
    assert_eq!((shown.injured, shown.banned, shown.unhappy), (true, false, true));
    let before = trouble_bytes(&mut world);

    cure(&mut world).unwrap();
    let shown = state_of(&mut world, MOVER);
    assert_eq!((shown.condition, shown.sharpness, shown.morale), (100, 100, 20));
    assert_eq!((shown.injured, shown.banned, shown.unhappy), (false, false, false));
    let after = trouble_bytes(&mut world);
    assert_eq!(after[0], fitness(10_000, -500, 10_000));
    assert_eq!(after[4], [0xe7, 0, 0xed, 7, 249, 0, 0xed, 7]);
    assert_eq!((world.changes(), &after[5]), (1, &vec![80]));

    assert_eq!(world.restore(Some(MOVER)), (1, 0));
    assert_eq!((trouble_bytes(&mut world), world.changes()), (before, 0));
}

#[test]
fn a_restore_keeps_what_the_game_changed_since() {
    let mut world = World::new(game_with_trouble());
    cure(&mut world).unwrap();
    // A new injury took the place of the old one, and a match the morale.
    put(&world.game, INJURIES, INJURY + 8);
    put(&world.game, RECORD + 8, INJURIES + 8);
    world.game.set(MOVER + condition::MORALE_OFFSET, 14);
    assert_eq!(world.restore(None), (1, 0));
    let shown = state_of(&mut world, MOVER);
    assert_eq!((shown.injured, shown.morale, shown.condition), (true, 14, 60));
    assert_eq!(read_u64(&mut world.client, INJURIES), Ok(INJURY + 8));
}

#[test]
fn refuses_a_state_that_is_no_longer_the_one_shown() {
    let mut world = World::new(game_with_trouble());
    let before = state_of(&mut world, MOVER);
    let mut edit = edit_of(MOVER, None, &[]);
    edit.state = Some(condition::StateEdit { before, after: condition::Shown { morale: 20, ..before } });
    world.game.set(MOVER + condition::MORALE_OFFSET, 9);
    assert_eq!(world.apply(vec![edit]), Err(LiveError::Changed));
    assert_eq!((world.game.value(MOVER + condition::MORALE_OFFSET), world.changes()), (9, 0));
}

#[test]
fn two_players_trade_numbers_and_one_restore_brings_both_back() {
    for restored in [MOVER, TEAMMATE] {
        let mut world = World::new(game_with_roster());
        let trade =
            vec![edit_of(MOVER, Some((10, Some(7))), &[]), edit_of(TEAMMATE, Some((7, Some(10))), &[])];
        world.apply(trade).unwrap();
        assert_eq!((world.numbers(), world.changes()), ((7, 10), 2));
        assert_eq!(world.restore(Some(restored)), (1, 0));
        assert_eq!((world.numbers(), world.changes()), ((10, 7), 0));
    }
}

#[test]
fn restores_a_chain_of_numbers() {
    let mut world = World::new(game_with_roster());
    world.apply(vec![edit_of(MOVER, Some((10, Some(9))), &[])]).unwrap();
    world.apply(vec![edit_of(TEAMMATE, Some((7, Some(10))), &[])]).unwrap();
    assert_eq!((world.numbers(), world.changes()), ((9, 10), 2));
    // The teammate gets 9 in exchange, and then their own number back.
    assert_eq!(world.restore(None), (2, 0));
    assert_eq!((world.numbers(), world.changes()), ((10, 7), 0));
}

#[test]
fn refuses_a_number_someone_else_wears() {
    let mut world = World::new(game_with_roster());
    let taken = world.apply(vec![edit_of(MOVER, Some((10, Some(7))), &[])]);
    assert_eq!(taken, Err(LiveError::NumberTaken));
    let wrong = world.apply(vec![edit_of(MOVER, Some((10, Some(100))), &[])]);
    assert_eq!(wrong, Err(LiveError::Changed));
    let stale = world.apply(vec![edit_of(MOVER, Some((11, Some(12))), &[])]);
    assert_eq!(stale, Err(LiveError::Changed));
    let mut other = edit_of(MOVER, Some((10, Some(12))), &[]);
    other.uid += 1;
    assert_eq!(world.apply(vec![other]), Err(LiveError::Changed));
    assert_eq!((world.numbers(), world.changes()), ((10, 7), 0));
    world.apply(vec![edit_of(MOVER, Some((10, None)), &[])]).unwrap();
    assert_eq!(world.numbers(), (255, 7));
    assert_eq!(world.view().players[1].number, None);
}

#[test]
fn leaves_a_number_the_game_changed_since() {
    let mut world = World::new(game_with_roster());
    world.apply(vec![edit_of(MOVER, Some((10, Some(9))), &[])]).unwrap();
    world.game.set(OWN_CONTRACT + squad::NUMBER_OFFSET, 33);
    assert_eq!(world.restore(None), (0, 1));
    assert_eq!(world.numbers(), (33, 7));
}

#[test]
fn a_loaned_player_has_the_number_in_the_loan() {
    let game = game_with_roster();
    set_team(&game, THIRD_TEAM, 30, &[THIRD, MOVER], 3);
    let mut loan = contract_object(THIRD_TEAM, 0, 0, 0);
    loan[contract::PERSON_OFFSET..][..8].copy_from_slice(&MOVER_PERSON.to_le_bytes());
    loan[squad::NUMBER_OFFSET as usize] = 21;
    game.write(LOAN, &loan);
    put(&game, AGREEMENTS, LOAN);
    put(&game, MOVER + transfer::PLAYER_AGREEMENTS_OFFSET, AGREEMENTS);
    let mut world = World::new(game);
    assert_eq!(world.view().players.len(), 1);
    let away = roster_with(&mut world.client, &world.session, 30, &[]).unwrap();
    let numbers: Vec<_> = away.players.iter().map(|player| (player.uid, player.number)).collect();
    assert_eq!(numbers, [(uid(THIRD), None), (uid(MOVER), Some(21))]);
    assert!(!away.players[0].can_have_number);
}

/// The teammate has a contract with the old team and plays for its B team,
/// which is a club of its own.
#[test]
fn a_b_team_player_counts_for_the_club_with_the_contract() {
    let game = game_with_roster();
    set_team(&game, OLD_TEAM, TEAM_ID, &[MOVER], 2);
    set_team(&game, THIRD_TEAM, 30, &[THIRD, TEAMMATE], 3);
    let mut second = contract_object(THIRD_TEAM, 0, 0, 0);
    let person = TEAMMATE + transfer::PLAYER_PERSON_OFFSET;
    second[contract::PERSON_OFFSET..][..8].copy_from_slice(&person.to_le_bytes());
    game.write(LOAN, &second);
    put(&game, AGREEMENTS + 8, LOAN);
    put(&game, TEAMMATE + transfer::PLAYER_AGREEMENTS_OFFSET, AGREEMENTS);
    let mut world = World::new(game);
    let vtable = world.client.read(OLD_TEAM, MARKER_LEN).unwrap();
    let club = read_team(&mut world.client, OLD_TEAM, &vtable).unwrap().club;
    let list = club + 0x1c0;
    put(&world.game, list, THIRD_TEAM);
    put(&world.game, club + 0x30, list);
    put(&world.game, club + 0x38, list + 8);

    let players: Vec<_> =
        world.view().players.iter().map(|p| (p.uid, p.in_team, p.number)).collect();
    assert_eq!(players, [(uid(MOVER), true, Some(10)), (uid(TEAMMATE), false, Some(7))]);
    let taken = world.apply(vec![edit_of(MOVER, Some((10, Some(7))), &[])]);
    assert_eq!(taken, Err(LiveError::NumberTaken));
    world.apply(vec![edit_of(TEAMMATE, Some((7, Some(8))), &[(squad::DOMESTIC, true)])]).unwrap();
    assert_eq!(world.numbers(), (10, 8));
    assert_eq!(world.restore(Some(TEAMMATE)), (1, 0));
    assert_eq!((world.numbers(), world.changes()), ((10, 7), 0));
}

#[test]
fn registers_with_another_clubs_room_and_puts_it_back() {
    let mut world = World::new(game_with_roster());
    let everyone = [MOVER, TEAMMATE, RIVAL, THIRD];
    let before = everyone.map(|player| statuses(&mut world.client, player));
    world
        .apply(vec![
            edit_of(MOVER, None, &[(squad::DOMESTIC, false), (WORLD_CUP, true)]),
            edit_of(TEAMMATE, Some((7, Some(8))), &[(squad::DOMESTIC, true)]),
        ])
        .unwrap();
    assert_eq!(statuses(&mut world.client, MOVER), [other_entry(0), entry(OLD_TEAM, WORLD_CUP)]);
    let mate = [other_entry(1), entry(OLD_TEAM, WORLD_CUP), entry(OLD_TEAM, squad::DOMESTIC)];
    assert_eq!(statuses(&mut world.client, TEAMMATE), mate);
    assert_eq!(statuses(&mut world.client, THIRD), before[3]);
    assert_eq!((world.numbers(), world.changes()), ((10, 8), 2));

    assert_eq!(world.restore(None), (2, 0));
    assert_eq!(everyone.map(|player| statuses(&mut world.client, player)), before);
    assert_eq!((world.numbers(), world.changes()), ((10, 7), 0));
}

#[test]
fn changes_nothing_when_one_part_fails() {
    let mut world = World::new(game_with_roster());
    let edit = || {
        let mover = edit_of(MOVER, None, &[(squad::DOMESTIC, false), (WORLD_CUP, true)]);
        vec![edit_of(TEAMMATE, Some((7, Some(8))), &[(squad::DOMESTIC, true)]), mover]
    };
    let before = world.game.bytes.lock().unwrap().clone();
    // The list that the teammate gives in exchange, among the last writes.
    world.game.broken.store(STATUSES + 3 * STATUS_STEP, Ordering::Relaxed);
    assert_eq!(world.apply(edit()), Err(LiveError::Changed));
    world.game.broken.store(0, Ordering::Relaxed);
    world.game.can_pause.store(false, Ordering::Relaxed);
    assert_eq!(world.apply(edit()), Err(LiveError::CannotPause));
    assert!(*world.game.bytes.lock().unwrap() == before);
    assert_eq!(world.changes(), 0);
}

#[test]
fn refuses_when_no_list_has_room() {
    let game = game_with_roster();
    set_statuses(&game, THIRD, 3, &[other_entry(3)], 1);
    let mut world = World::new(game);
    let full = world.apply(vec![edit_of(TEAMMATE, None, &[(squad::DOMESTIC, true)])]);
    assert_eq!((full, world.changes()), (Err(LiveError::NoRoom), 0));
}

/// Only reads. Prints what it finds, to compare with the game's own screens.
#[test]
#[ignore = "needs FM27 open and a save in FM27_SAVE"]
fn plans_roster_edits_in_the_running_game() {
    let save = std::env::var("FM27_SAVE").unwrap();
    let database = fm_save::read_database(std::path::Path::new(&save)).unwrap();
    let step = (database.players.len() / 8).max(1);
    let blocks: Vec<Vec<u8>> = database
        .players
        .iter()
        .step_by(step)
        .map(|p| [p.positions.as_slice(), &p.attributes].concat())
        .collect();
    let mut client = Client::connect().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let session = LiveSession::with_log(folder.path().join("log.json"));
    let teams = std::env::var("FM27_TEAMS").unwrap_or("764,1380,467,1191,713".into());
    for team in teams.split(',').map(|team| team.parse().unwrap()) {
        let started = std::time::Instant::now();
        let view = roster_with(&mut client, &session, team, &blocks).unwrap();
        println!("{team}: {} players in {:?}", view.players.len(), started.elapsed());
        for group in &view.groups {
            let count = view.players.iter().filter(|p| p.registered.contains(&group.id)).count();
            println!("  group {} has {count}, limit {:?}", group.id, group.limit);
        }
        let outcome = crate::live::roster::plan_everyone(&mut client, &session, team);
        println!("  registering each player: {outcome:?} ({:?})", started.elapsed());
    }
}

/// The running game, only read: what the editor writes stays here.
#[cfg(windows)]
struct Rehearsal {
    game: fm_live::memory::ProcessMemory,
    written: Mutex<std::collections::BTreeMap<u64, u8>>,
}

#[cfg(windows)]
impl Memory for Rehearsal {
    fn pause(&self) -> Option<Box<dyn Any>> {
        Some(Box::new(()))
    }

    fn data_regions(&self) -> Vec<Region> {
        self.game.data_regions()
    }

    fn read(&self, address: u64, buffer: &mut [u8]) -> bool {
        let read = self.game.read(address, buffer);
        for (at, byte) in self.written.lock().unwrap().range(address..address + buffer.len() as u64) {
            buffer[(at - address) as usize] = *byte;
        }
        read
    }

    fn write(&self, address: u64, bytes: &[u8]) -> bool {
        self.written.lock().unwrap().extend((address..).zip(bytes.iter().copied()));
        true
    }
}

fn learning_blocks_of_save() -> Vec<Vec<u8>> {
    let save = std::env::var("FM27_SAVE").unwrap();
    let players = fm_save::read_database(std::path::Path::new(&save)).unwrap().players;
    let blocks = players.iter().step_by((players.len() / 8).max(1));
    blocks.map(|p| [p.positions.as_slice(), &p.attributes].concat()).collect()
}

/// Everyone's statuses, to see that nobody else's change.
fn everyones_statuses(client: &mut Client, marker: &[u8]) -> HashMap<u64, Vec<Entry>> {
    let reply = client.ask(&format!("ALL {}", fm_live::hex::encode(marker))).unwrap();
    let found: Vec<u64> = reply.split_whitespace().skip(2).filter_map(parse_address).collect();
    let mut all = HashMap::new();
    for player in found.into_iter().map(|address| address + MARKER_LEN as u64) {
        let shift = staff_shift(client, player);
        let Ok(list) = read_u64(client, player + squad::PLAYER_STATUSES_OFFSET + shift) else { continue };
        let Ok(header) = client.read(list, squad::LIST_LEN) else { continue };
        let Some(mut read) = squad::StatusList::read(list, &header) else { continue };
        let len = read.room() * squad::ENTRY_LEN;
        read.buffer = if len == 0 { Vec::new() } else { client.read(read.begin, len).unwrap() };
        all.insert(player, read.entries().unwrap());
    }
    all
}

#[cfg(windows)]
fn summary(view: &RosterView) -> Vec<(u32, Option<u8>, Vec<u8>)> {
    let row = |p: &crate::live::roster::RosterPlayer| {
        let mut registered = p.registered.clone();
        registered.sort_unstable();
        (p.uid, p.number, registered)
    };
    let mut rows: Vec<_> = view.players.iter().map(row).collect();
    rows.sort_unstable();
    rows
}

/// Trades numbers and turns every registration of `count` players around.
#[cfg(windows)]
#[test]
#[ignore = "needs FM27 open and a save in FM27_SAVE"]
fn rehearses_roster_edits_on_the_running_game() {
    let blocks = learning_blocks_of_save();
    let teams = std::env::var("FM27_TEAMS").unwrap_or("764,1380,467".into());
    let count: usize = std::env::var("FM27_COUNT").map_or(8, |count| count.parse().unwrap());
    let game = fm_live::memory::ProcessMemory::open(crate::game_pid().unwrap()).unwrap();
    let mut client = Client::over(Rehearsal { game, written: Mutex::default() });
    let folder = tempfile::tempdir().unwrap();
    let session = LiveSession::with_log(folder.path().join("log.json"));
    for team in teams.split(',').map(|team| team.parse().unwrap()) {
        let before = roster_with(&mut client, &session, team, &blocks).unwrap();
        let marker = session.cached(&client.pid().unwrap()).unwrap();
        let statuses_before = everyones_statuses(&mut client, &marker);
        let groups: Vec<u8> = before.groups.iter().map(|group| group.id).collect();
        let mut players: Vec<PlayerEdit> = before.players.iter().take(count).map(|player| PlayerEdit {
            key: player.uid.to_string(),
            name: String::new(),
            address: player.address.clone(),
            uid: player.uid,
            number: None,
            state: None,
            registrations: groups
                .iter()
                .map(|&group| RegistrationEdit { group, registered: !player.registered.contains(&group) })
                .collect(),
        }).collect();
        let numbered: Vec<usize> = (0..players.len()).filter(|&i| before.players[i].number.is_some()).collect();
        for pair in numbered.chunks_exact(2) {
            let numbers = [before.players[pair[0]].number, before.players[pair[1]].number];
            players[pair[0]].number = Some(NumberEdit { before: numbers[0], after: numbers[1] });
            players[pair[1]].number = Some(NumberEdit { before: numbers[1], after: numbers[0] });
        }
        let mut expected = summary(&before);
        for edit in &players {
            let row = expected.iter_mut().find(|row| row.0 == edit.uid).unwrap();
            if let Some(number) = &edit.number {
                row.1 = number.after;
            }
            row.2 = edit.registrations.iter().filter(|r| r.registered).map(|r| r.group).collect();
        }
        expected.sort_unstable();
        let edited: Vec<u64> = players.iter().map(|p| parse_address(&p.address).unwrap()).collect();
        let started = std::time::Instant::now();
        let result = edit_roster_with(&mut client, &session, &RosterEdit { team, players }, None);
        println!("{team}: {} players, groups {groups:?}: {result:?} in {:?}", edited.len(), started.elapsed());
        if result.is_err() {
            continue;
        }
        let after = roster_with(&mut client, &session, team, &blocks).unwrap();
        assert_eq!(summary(&after), expected);
        let statuses_after = everyones_statuses(&mut client, &marker);
        assert_eq!(statuses_after.len(), statuses_before.len());
        let others = statuses_before.iter().filter(|(player, entries)| statuses_after[player] != **entries);
        assert!(others.into_iter().all(|(player, _)| edited.contains(player)));
        let restored = restore_with(&mut client, &session, None).unwrap();
        println!("  others untouched among {}; restored {}, failed {}", statuses_before.len(), restored.restored.len(), restored.failed);
        assert_eq!(summary(&roster_with(&mut client, &session, team, &blocks).unwrap()), summary(&before));
        // What was taken out comes back at the end, so the order may change.
        let sorted = |entries: &[Entry]| {
            let mut entries: Vec<_> = entries.iter().map(|entry| entry.0).collect();
            entries.sort_unstable();
            entries
        };
        let restored = everyones_statuses(&mut client, &marker);
        let moved = statuses_before.iter().filter(|(player, entries)| restored[player] != **entries).count();
        let wrong = statuses_before.iter().filter(|(player, entries)| sorted(&restored[player]) != sorted(entries));
        assert_eq!((restored.len(), wrong.count()), (statuses_before.len(), 0));
        println!("  same entries for everyone, {moved} in another order");
    }
}

/// Writes to the game. FM27_WRITE says what: `look`, `apply` or `restore`.
/// The record is kept in FM27_LOG, so that a restore works in a later run.
#[test]
#[ignore = "writes to the open FM27; needs FM27_SAVE, FM27_LOG and FM27_WRITE"]
fn trades_numbers_and_registers_in_the_running_game() {
    let step = std::env::var("FM27_WRITE").unwrap();
    let blocks = learning_blocks_of_save();
    let mut client = Client::connect().unwrap();
    let session = LiveSession::with_log(std::env::var("FM27_LOG").unwrap().into());
    let ids: Vec<u32> =
        std::env::var("FM27_UIDS").unwrap().split(',').map(|uid| uid.parse().unwrap()).collect();
    let show = |when: &str, view: &RosterView| {
        for player in view.players.iter().filter(|player| ids.contains(&player.uid)) {
            println!("{when}: {} {:?} {:?} {:?}", player.uid, player.name, player.number, player.registered);
        }
        for group in &view.groups {
            let count = view.players.iter().filter(|p| p.registered.contains(&group.id)).count();
            println!("{when}: group {} has {count} of {:?}", group.id, group.limit);
        }
    };
    let view = roster_with(&mut client, &session, 764, &blocks).unwrap();
    show("before", &view);
    let find = |uid: u32| view.players.iter().find(|player| player.uid == uid).unwrap();
    let edit = |uid: u32, number: Option<NumberEdit>, registrations: Vec<RegistrationEdit>| PlayerEdit {
        key: uid.to_string(),
        name: find(uid).name.clone().unwrap(),
        address: find(uid).address.clone(),
        uid,
        number,
        registrations,
        state: None,
    };
    let marker = session.cached(&client.pid().unwrap()).unwrap();
    let statuses = everyones_statuses(&mut client, &marker);
    match step.as_str() {
        "apply" => {
            let [first, second] = [find(ids[0]).number, find(ids[1]).number];
            assert!(first.is_some() && second.is_some());
            let group = std::env::var("FM27_GROUP").map_or(WORLD_CUP, |group| group.parse().unwrap());
            assert!(!find(ids[2]).registered.contains(&group));
            let players = vec![
                edit(ids[0], Some(NumberEdit { before: first, after: second }), Vec::new()),
                edit(ids[1], Some(NumberEdit { before: second, after: first }), Vec::new()),
                edit(ids[2], None, vec![RegistrationEdit { group, registered: true }]),
            ];
            edit_roster_with(&mut client, &session, &RosterEdit { team: 764, players }, None).unwrap();
        }
        "restore" => {
            let result = restore_with(&mut client, &session, None).unwrap();
            println!("restored {}, failed {}", result.restored.len(), result.failed);
        }
        _ => return,
    }
    let after = everyones_statuses(&mut client, &marker);
    let changed: Vec<_> = after.iter().filter(|(player, now)| statuses.get(player) != Some(*now)).collect();
    println!("statuses changed for {} of {}", changed.len(), after.len());
    show("after", &roster_with(&mut client, &session, 764, &blocks).unwrap());
}
