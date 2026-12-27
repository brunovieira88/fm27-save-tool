//! Shirt numbers and registrations, on the same small world as transfers.

use super::*;
use crate::live::roster::{
    edit_roster_with, roster_with, NumberEdit, PlayerEdit, RegistrationEdit, RosterEdit, RosterView,
};
use crate::squad::{self, tests::other_entry, Entry};

const STATUSES: u64 = WORLD + 0x7000;
const STATUS_STEP: u64 = 0x100;
const MATE_CONTRACT: u64 = YOUTH_CONTRACT;
const TEAM_ID: u32 = 10;
const WORLD_CUP: u8 = 27;

fn entry(team: u64, group: u8) -> Entry {
    squad::wanted(&[], team, group, true)[0]
}

fn set_statuses(game: &FakeGame, player: u64, index: u64, entries: &[Entry], room: usize) {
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

fn statuses(client: &mut Client, player: u64) -> Vec<Entry> {
    let list = read_u64(client, player + squad::PLAYER_STATUSES_OFFSET).unwrap();
    let mut read = squad::StatusList::read(list, &client.read(list, squad::LIST_LEN).unwrap()).unwrap();
    read.buffer = client.read(read.begin, read.room() * squad::ENTRY_LEN).unwrap();
    read.entries().unwrap()
}

fn uid(player: u64) -> u32 {
    (player - WORLD) as u32
}

/// The mover wears 10 and is registered at home. The teammate wears 7, has a
/// full list and is registered for the World Cup. Only the third team's
/// player has room for more.
fn game_with_roster() -> Arc<FakeGame> {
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
    }
}

struct World {
    game: Arc<FakeGame>,
    client: Client,
    session: LiveSession,
    _folder: tempfile::TempDir,
}

impl World {
    fn new(game: Arc<FakeGame>) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        Self { game, client, session, _folder: folder }
    }

    fn view(&mut self) -> RosterView {
        roster_with(&mut self.client, &self.session, TEAM_ID, &[]).unwrap()
    }

    fn apply(&mut self, players: Vec<PlayerEdit>) -> Result<(), LiveError> {
        edit_roster_with(&mut self.client, &self.session, &RosterEdit { team: TEAM_ID, players })
    }

    fn numbers(&self) -> (u8, u8) {
        let number = |contract| self.game.value(contract + squad::NUMBER_OFFSET);
        (number(OWN_CONTRACT), number(MATE_CONTRACT))
    }

    fn changes(&mut self) -> usize {
        changes_with(&mut self.client, &self.session).len()
    }

    fn restore(&mut self, player: Option<u64>) -> (usize, usize) {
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
