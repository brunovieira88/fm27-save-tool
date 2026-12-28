//! National teams, competitions and records on the same small world.

use std::collections::BTreeMap;

use super::roster_edits::{game_with_roster, World, TEAM_ID};
use super::*;
use crate::club::{self, Subject};
use crate::live::club::{club_with, edit_with, list_with, ClubEdit, ClubView};
use crate::live::people::Step;
use crate::records;

const CLASSES: u64 = IMAGE + 0x500;
const NATION: u64 = WORLD + 0x8000;
const TEXTS: u64 = NATION + 0x300;
const MEN: u64 = WORLD + 0x8400;
const SIDE: u64 = WORLD + 0x8600;
const LEAGUE: u64 = WORLD + 0x9000;
const CUP: u64 = LEAGUE + 0x200;
const SEASON: u64 = WORLD + 0x9400;
const NUMBERS: u64 = WORLD + 0x9800;
const BLOCK: u64 = WORLD + 0xb000;
const CROWD: u64 = WORLD + 0xb800;
const LIST: u64 = WORLD + 0xba00;
const MEN_ID: u32 = 630;
const CUP_ID: u32 = 900;

fn text(game: &FakeGame, pointer: u64, slot: u64, name: &str) {
    let at = TEXTS + slot * 0x20;
    game.write(at, &(name.len() as u32).to_le_bytes());
    game.write(at + 4, name.as_bytes());
    put(game, pointer, at);
}

/// Two records, the attendance and the best place, and then something else.
fn set_records(game: &FakeGame, holder: u64, block: u64, class: u64) {
    put(game, block, set_class(game, CLASSES + 0x400, ".?AVTC_EXTENDED_CLUB_RECORDS@@"));
    for (at, code) in [(block + 8, 13), (block + 0x48, 1)] {
        put(game, at, class);
        game.write(at + 8, &[1, code]);
    }
    game.write(block + 8 + 0x38, &500i32.to_le_bytes());
    game.write(block + 0x48 + 0x22, &[4]);
    put(game, block + 0x70, class);
    put(game, block + 0x78, class);
    put(game, holder, block);
}

fn game_with_world() -> Arc<FakeGame> {
    let game = game_with_roster();
    let class = |slot: u64, name: &str| set_class(&game, CLASSES + slot * 0x100, name);
    let (nation, competition) = (class(0, ".?AVNATION@db@@"), class(1, ".?AVCOMP@db@@"));
    let (season, player) = (class(2, ".?AVGAME_COMP_STATS@@"), class(3, ".?AVACTUAL_PLAYER@db@@"));
    let record = class(5, ".?AVMOST_LEAGUE_APPEARANCES_FOR_CLUB_RECORD@@");

    put(&game, NATION, nation);
    put(&game, club_of(OLD_TEAM) + club::NATION_OFFSET, NATION);
    text(&game, NATION + club::NATION_NAME_OFFSET, 0, "Germany");
    game.set(NATION + 0x1ed, 5);
    put(&game, NATION + club::NATION_SIDES[0], SIDE);
    put(&game, SIDE + transfer::CLUB_TEAMS_OFFSET, LIST);
    put(&game, LIST, MEN);
    put(&game, SIDE + club::CROWD_OFFSET, CROWD);
    game.set(SIDE + 0x889, 11);
    let squad = LIST + 0x20;
    game.write(MEN, &transfer::tests::team_object(MEN_ID, SIDE, 0, [squad, squad + 16, squad + 16]));
    for (i, one) in [MOVER, RIVAL].into_iter().enumerate() {
        put(&game, squad + i as u64 * 8, one - transfer::PLAYER_START_OFFSET);
        put(&game, one - transfer::PLAYER_START_OFFSET, player);
        put(&game, person(one), 0x1_7000_0020);
    }
    put(&game, MEN + transfer::TEAM_CAPTAINS_OFFSET, person(MOVER));
    set_records(&game, CROWD + records::BLOCK_OFFSET, BLOCK, record);

    put(&game, OLD_TEAM + club::TEAM_COMPETITION_OFFSET, LEAGUE);
    for (i, (at, id)) in [(LEAGUE, 800u32), (CUP, CUP_ID)].into_iter().enumerate() {
        put(&game, at, competition);
        game.write(at + club::COMPETITION_ID_OFFSET, &id.to_le_bytes());
        text(&game, at + club::COMPETITION_NAME_OFFSET, 1 + i as u64, "Cup");
        game.write(at + 0x188, &[100, 0]);
    }
    put(&game, CUP + club::COMPETITION_NATION_OFFSET, NATION);
    let [to_season, to_numbers, to_block] = records::COMPETITION_CHAIN;
    put(&game, CUP + to_season, SEASON);
    put(&game, SEASON + to_numbers, NUMBERS);
    put(&game, NUMBERS, season);
    set_records(&game, NUMBERS + to_block, BLOCK + 0x400, record);
    game
}

fn person(player: u64) -> u64 {
    player + transfer::PLAYER_PERSON_OFFSET
}

fn view(world: &mut World, subject: Subject, id: u32) -> ClubView {
    club_with(&mut world.client, &world.session, subject, id, &[]).unwrap()
}

fn edit_of(subject: Subject, team: u32, fields: &[(&str, i64, i64)]) -> ClubEdit {
    let step = |&(key, before, after): &(&str, i64, i64)| (key.to_string(), Step { before, after });
    let fields: BTreeMap<_, _> = fields.iter().map(step).collect();
    ClubEdit { subject, team, name: "Name".into(), fields, captains: None }
}

fn apply(world: &mut World, edit: &ClubEdit) -> Result<(), LiveError> {
    edit_with(&mut world.client, &world.session, edit)
}

fn memory(world: &World) -> Vec<u8> {
    world.game.bytes.lock().unwrap().clone()
}

#[test]
fn lists_nations_and_competitions() {
    let mut world = World::new(game_with_world());
    let mut names = |subject| -> Vec<(u32, String)> {
        let found = list_with(&mut world.client, &world.session, subject, &[]).unwrap();
        found.into_iter().map(|one| (one.team, one.name)).collect()
    };
    assert_eq!(names(Subject::Nation), [(MEN_ID, "Germany".to_string())]);
    assert_eq!(names(Subject::Competition), [(800, "Cup".to_string()), (CUP_ID, "Cup (Germany)".to_string())]);
}

#[test]
fn changes_a_national_team_and_puts_it_back() {
    let mut world = World::new(game_with_world());
    let before = memory(&world);
    let found = view(&mut world, Subject::Nation, MEN_ID);
    assert_eq!((found.fields["nationalityYears"], found.fields["attackingStyle"]), (5, 11));
    assert_eq!((found.fields["record13"], found.fields["record1"]), (500, 5));
    assert_eq!((found.players.len(), found.captains[0].clone()), (2, Some(format!("{:x}", person(MOVER)))));

    let mut edit = edit_of(
        Subject::Nation,
        MEN_ID,
        &[("nationalityYears", 5, 2), ("attackingStyle", 11, 20), ("record1", 5, 1), ("record13", 500, 900)],
    );
    let after = [Some(format!("{:x}", person(RIVAL))), None];
    edit.captains = Some(Step { before: found.captains, after: after.clone() });
    apply(&mut world, &edit).unwrap();
    let found = view(&mut world, Subject::Nation, MEN_ID);
    assert_eq!((found.fields["record1"], found.fields["nationalityYears"]), (1, 2));
    assert_eq!((found.captains, world.changes()), (after, 1));
    assert_eq!(world.restore(Some(MEN)), (0, 0));
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn changes_a_competition_and_puts_it_back() {
    let mut world = World::new(game_with_world());
    let before = memory(&world);
    assert!(!view(&mut world, Subject::Competition, 800).fields.contains_key("record13"));
    let edit = edit_of(
        Subject::Competition,
        CUP_ID,
        &[("reputation", 100, 200), ("squadNumbers", 0, 1), ("record13", 500, 600)],
    );
    apply(&mut world, &edit).unwrap();
    let found = view(&mut world, Subject::Competition, CUP_ID);
    assert_eq!((found.fields["reputation"], found.fields["record13"]), (200, 600));
    assert!(found.players.is_empty());
    // Someone beat the record since: it stays.
    let attendance = BLOCK + 0x400 + 8 + 0x38;
    world.game.write(attendance, &700i32.to_le_bytes());
    assert_eq!(world.restore(None), (0, 0));
    assert_eq!(view(&mut world, Subject::Competition, CUP_ID).fields["record13"], 700);
    world.game.write(attendance, &500i32.to_le_bytes());
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn forgets_what_another_career_replaced() {
    let mut world = World::new(game_with_world());
    let years = edit_of(Subject::Nation, MEN_ID, &[("attackingStyle", 11, 3)]);
    apply(&mut world, &years).unwrap();
    apply(&mut world, &edit_of(Subject::Competition, CUP_ID, &[("reputation", 100, 150)])).unwrap();
    assert_eq!(world.changes(), 2);
    world.game.write(MEN + 8, &1u32.to_le_bytes());
    world.game.write(CUP + club::COMPETITION_ID_OFFSET, &1u32.to_le_bytes());
    assert_eq!(world.changes(), 0);
}

#[test]
fn refuses_what_does_not_belong() {
    let mut world = World::new(game_with_world());
    let before = memory(&world);
    for (subject, id, key, was, new) in [
        (Subject::Nation, MEN_ID, "balance", 0, 1),
        (Subject::Nation, MEN_ID, "attackingStyle", 11, 21),
        (Subject::Nation, MEN_ID, "record3", 0, 1),
        (Subject::Competition, CUP_ID, "reputation", 99, 100),
        (Subject::Competition, 800, "record13", 500, 501),
        (Subject::Club, TEAM_ID, "attackingStyle", 0, 1),
    ] {
        assert!(apply(&mut world, &edit_of(subject, id, &[(key, was, new)])).is_err(), "{key}");
    }
    assert_eq!(apply(&mut world, &edit_of(Subject::Competition, 7, &[])), Err(LiveError::ClubNotFound));
    let captains = view(&mut world, Subject::Nation, MEN_ID).captains;
    let mut edit = edit_of(Subject::Nation, MEN_ID, &[]);
    edit.captains = Some(Step { before: captains.clone(), after: [captains[0].clone(), Some(format!("{:x}", person(THIRD)))] });
    assert_eq!(apply(&mut world, &edit), Err(LiveError::Changed));
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}
