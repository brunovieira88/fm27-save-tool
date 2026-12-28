//! Personal details, relations, loans and staff, on the same small world.

use std::collections::BTreeMap;

use super::roster_edits::{game_with_roster, set_statuses, statuses, uid, World, TEAM_ID};
use super::*;
use crate::live::people::{
    edit_with, person_with, staff_with, NewRelation, PersonEdit, PersonRef, PersonView,
    RelationStep, Skill, Step,
};
use crate::live::swap::{swap_with, SwapRequest};
use crate::person::{self, Feeling, Relation};
use crate::squad::{tests::other_entry, Entry};

const COACH_START: u64 = WORLD + 0x7a00;
const COACH: u64 = COACH_START + person::STAFF_PART;
const COACH_ID: u32 = 7777;
const COACH_CONTRACT: u64 = WORLD + 0x7600;
const BOSS: u64 = WORLD + 0x6e00;
const BOSS_ID: u32 = 8888;
const BOSS_CONTRACT: u64 = WORLD + 0x6b00;
const LANGUAGES: u64 = WORLD + 0x7480;
const LANGUAGE_STEP: u64 = 0x40;
const NAMES: u64 = WORLD + 0x7500;
const SKILLS: u64 = WORLD + 0x7580;
const MOVES: u64 = 1 << 48 | 1 << 3;

fn set_text(game: &FakeGame, holder: u64, slot: u64, name: &str) {
    let at = NAMES + slot * 0x18;
    game.write(at, &(name.len() as u32).to_le_bytes());
    game.write(at + 4, name.as_bytes());
    put(game, holder, at);
}

fn language(index: u64) -> u64 {
    LANGUAGES + index * LANGUAGE_STEP
}

fn field_at(key: &str, base: u64) -> u64 {
    person::field_named(key).unwrap().address(base)
}

/// The mover is on loan, speaks one language and has a favourite person. The
/// coach works for the club.
fn game_with_people() -> Arc<FakeGame> {
    let game = game_with_roster();
    let class = |index: u64, name: &str| set_class(&game, IMAGE + 0x600 + index * 0x100, name);

    let language_class = class(0, ".?AVLANGUAGE@db@@");
    for (i, name) in ["Deutsch", "English"].into_iter().enumerate() {
        put(&game, language(i as u64), language_class);
        put(&game, language(i as u64) + 8, i as u64 + 1);
        set_text(&game, language(i as u64) + person::LANGUAGE_NAME_OFFSET, i as u64, name);
    }
    put(&game, SKILLS, SKILLS + 0x10);
    put(&game, SKILLS + 0x10, language(0));
    game.set(SKILLS + 0x10 + person::SKILL_LEVEL_OFFSET, 6);
    put(&game, MOVER_PERSON + person::LANGUAGES_OFFSET, SKILLS);
    put(&game, MOVER_PERSON + person::LANGUAGES_OFFSET + 8, SKILLS + 8);
    put(&game, MOVER_PERSON + person::MOVES_OFFSET, MOVES);
    game.write(field_at("height", MOVER), &[191, 0]);
    game.write(field_at("birth", MOVER_PERSON), &[0x13, 0x20, 0xca, 7]);
    game.set(field_at("ambition", MOVER_PERSON), 12);

    let loan = class(1, ".?AVLOAN_CONTRACT@db@@");
    put(&game, MOVER + transfer::PLAYER_AGREEMENTS_OFFSET, AGREEMENTS);
    put(&game, AGREEMENTS, LOAN);
    put(&game, LOAN, loan);
    put(&game, LOAN + 8, MOVER_PERSON);
    put(&game, LOAN + 16, OLD_TEAM);
    game.write(field_at("loanWage", LOAN), &900u32.to_le_bytes());
    game.write(LOAN + person::LOAN_WAGE_COPY, &900u32.to_le_bytes());
    game.write(field_at("loanBuyFee", LOAN), &[0xff; 4]);

    put(&game, COACH, class(2, ".?AVACTUAL_NON_PLAYER@db@@"));
    game.write(COACH + transfer::PERSON_UID_OFFSET, &[COACH_ID.to_le_bytes(); 2].concat());
    put(&game, COACH + transfer::PERSON_NAMES_OFFSET, NAMES + 0x60);
    set_text(&game, NAMES + 0x60, 2, "Coach");
    game.set(field_at("tactical", COACH), 55);
    put(&game, COACH + person::CONTRACT_OFFSET, COACH_CONTRACT);
    put(&game, COACH_CONTRACT, class(3, ".?AVFULL_CONTRACT@db@@"));
    put(&game, COACH_CONTRACT + 8, COACH);
    game.set(COACH_CONTRACT + person::JOB_OFFSET, 20);
    game.write(field_at("wage", COACH_CONTRACT), &5000u32.to_le_bytes());
    put(&game, COACH_CONTRACT + contract::CLUB_OFFSET as u64, OLD_TEAM);
    let list = COACH_CONTRACT + 0x120;
    put(&game, list, COACH_START);
    put(&game, club_of(OLD_TEAM) + 0x78, list);
    put(&game, club_of(OLD_TEAM) + 0x80, list + 8);
    game
}

/// Another club's manager, who is in its list and leads its team.
fn add_boss(game: &FakeGame) {
    let object = game_bytes(game, COACH_START, person::STAFF_PART + 0x150);
    game.write(BOSS - person::STAFF_PART, &object);
    game.write(BOSS + transfer::PERSON_UID_OFFSET, &[BOSS_ID.to_le_bytes(); 2].concat());
    let contract = game_bytes(game, COACH_CONTRACT, 0x100);
    game.write(BOSS_CONTRACT, &contract);
    put(game, BOSS + person::CONTRACT_OFFSET, BOSS_CONTRACT);
    put(game, BOSS_CONTRACT + 8, BOSS);
    put(game, BOSS_CONTRACT + contract::CLUB_OFFSET as u64, NEW_TEAM);
    game.set(BOSS_CONTRACT + person::JOB_OFFSET, 16);
    let list = BOSS_CONTRACT + 0x120;
    put(game, list, BOSS - person::STAFF_PART);
    put(game, club_of(NEW_TEAM) + 0x78, list);
    put(game, club_of(NEW_TEAM) + 0x80, list + 8);
    put(game, NEW_TEAM + 0x80, BOSS - person::STAFF_PART);
}

fn game_bytes(game: &FakeGame, address: u64, len: u64) -> Vec<u8> {
    let mut bytes = vec![0; len as usize];
    assert!(game.read(address, &mut bytes));
    bytes
}

fn boss() -> PersonRef {
    PersonRef { address: format!("{BOSS:x}"), uid: BOSS_ID, player: false }
}

fn mover() -> PersonRef {
    PersonRef { address: format!("{MOVER:x}"), uid: uid(MOVER), player: true }
}

fn coach() -> PersonRef {
    PersonRef { address: format!("{COACH:x}"), uid: COACH_ID, player: false }
}

fn edit_of(person: PersonRef, fields: &[(&str, i64, i64)]) -> PersonEdit {
    let fields = fields
        .iter()
        .map(|&(key, before, after)| (key.to_string(), Step { before, after }))
        .collect::<BTreeMap<_, _>>();
    let (key, name) = ("someone".into(), "Someone".into());
    PersonEdit { person, key, name, fields, moves: None, skills: vec![], relations: vec![], added: vec![] }
}

fn view(world: &mut World, person: &PersonRef) -> PersonView {
    person_with(&mut world.client, &world.session, person, &[]).unwrap()
}

fn apply(world: &mut World, edit: &PersonEdit) -> Result<(), LiveError> {
    edit_with(&mut world.client, &world.session, edit)
}

fn memory(world: &World) -> Vec<u8> {
    world.game.bytes.lock().unwrap().clone()
}

fn liked(target: u64, level: u8) -> Entry {
    Relation { feeling: Feeling::LikedPerson, target, reason: 6, level }.entry().unwrap()
}

#[test]
fn shows_a_player_as_a_person() {
    let mut world = World::new(game_with_people());
    let found = view(&mut world, &mover());
    assert_eq!((found.fields["height"], found.fields["birth"]), (191, 1_994_019));
    assert_eq!((found.fields["ambition"], found.fields["loanWage"]), (12, 900));
    // No fee to buy, no staff attributes, and the contract has its own form.
    for key in ["loanBuyFee", "tactical", "wage"] {
        assert!(!found.fields.contains_key(key), "{key}");
    }
    assert_eq!(found.moves, Some(vec![3]));
    assert_eq!(found.skills[0].level, 6);
    let names: Vec<_> = found.languages.iter().map(|language| language.name.as_str()).collect();
    assert_eq!(names, ["Deutsch", "English"]);
}

#[test]
fn changes_a_person_and_puts_everything_back() {
    let mut world = World::new(game_with_people());
    let before = memory(&world);
    let mut edit =
        edit_of(mover(), &[("height", 191, 180), ("birth", 1_994_019, 2_000_366), ("loanWage", 900, 100)]);
    edit.moves = Some(Step { before: vec![3], after: vec![0, 63] });
    let skill = view(&mut world, &mover()).skills[0].clone();
    let after = Skill { language: format!("{:x}", language(1)), level: 9, ..skill.clone() };
    edit.skills.push(Step { before: skill, after });
    apply(&mut world, &edit).unwrap();

    let found = view(&mut world, &mover());
    assert_eq!((found.fields["height"], found.fields["birth"]), (180, 2_000_366));
    assert_eq!(world.game.value(LOAN + person::LOAN_WAGE_COPY), 100);
    assert_eq!(read_u64_at(&world.game, MOVER_PERSON + person::MOVES_OFFSET), 1 << 48 | 1 << 63 | 1);
    assert_eq!((found.skills[0].level, world.changes()), (9, 1));

    assert_eq!(world.restore(Some(MOVER)), (1, 0));
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn keeps_what_the_game_changed_since() {
    let mut world = World::new(game_with_people());
    world.game.set(field_at("caps", MOVER_PERSON), 52);
    let fields = [("ambition", 12, 20), ("caps", 52, 99), ("loanWage", 900, 100)];
    apply(&mut world, &edit_of(mover(), &fields)).unwrap();
    world.game.set(field_at("ambition", MOVER_PERSON), 15);
    world.game.set(field_at("caps", MOVER_PERSON), 101);
    // A new deal, which is not the editor's to undo.
    world.game.set(field_at("loanWage", LOAN), 77);
    assert_eq!(world.restore(None), (1, 0));
    let found = view(&mut world, &mover());
    let after = ["ambition", "caps", "loanWage"].map(|key| found.fields[key]);
    assert_eq!(after, [12, 54, 77]);
}

#[test]
fn refuses_edits_that_do_not_fit() {
    let mut world = World::new(game_with_people());
    let before = memory(&world);
    let stranger = PersonRef { uid: 1, ..mover() };
    let refused = [
        edit_of(mover(), &[("height", 190, 180)]),
        edit_of(mover(), &[("height", 191, 500)]),
        edit_of(mover(), &[("tactical", 55, 60)]),
        edit_of(mover(), &[("nothing", 1, 2)]),
        edit_of(stranger, &[("height", 191, 180)]),
        edit_of(PersonRef { player: true, ..coach() }, &[("ambition", 0, 1)]),
        edit_of(PersonRef { uid: 5, ..coach() }, &[("tactical", 55, 60)]),
    ];
    for edit in &refused {
        assert_eq!(apply(&mut world, edit), Err(LiveError::Changed), "{edit:?}");
    }
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn changes_relations_even_when_the_list_is_full() {
    let mut world = World::new(game_with_people());
    // The mover's list is full: only the third team's player has room.
    let old = liked(TEAMMATE + transfer::PLAYER_PERSON_OFFSET, 40);
    set_statuses(&world.game, MOVER, 0, &[other_entry(0), old], 2);
    let mut edit = edit_of(mover(), &[]);
    edit.relations.push(RelationStep { entry: old, level: Some(90) });
    let rival = PersonRef { address: format!("{RIVAL:x}"), uid: uid(RIVAL), player: true };
    let like = |reason, level| NewRelation {
        feeling: Feeling::LikedPerson,
        team: None,
        person: Some(rival.clone()),
        reason,
        level,
    };
    edit.added.push(like(6, 70));
    apply(&mut world, &edit).unwrap();
    let rival_person = RIVAL + transfer::PLAYER_PERSON_OFFSET;
    let raised = liked(TEAMMATE + transfer::PLAYER_PERSON_OFFSET, 90);
    assert_eq!(statuses(&mut world.client, MOVER), [other_entry(0), raised, liked(rival_person, 70)]);
    assert_eq!(statuses(&mut world.client, THIRD), [other_entry(3)]);

    // Taken out, and then everything goes back.
    let mut edit = edit_of(mover(), &[]);
    edit.relations.push(RelationStep { entry: raised, level: None });
    apply(&mut world, &edit).unwrap();
    assert_eq!(statuses(&mut world.client, MOVER), [other_entry(0), liked(rival_person, 70)]);
    assert_eq!(world.restore(None), (1, 0));
    let mut back = statuses(&mut world.client, MOVER);
    back.sort_by_key(|entry| entry.0);
    let mut wanted = [other_entry(0), old];
    wanted.sort_by_key(|entry| entry.0);
    assert_eq!(back, wanted);
    assert_eq!(statuses(&mut world.client, THIRD), [other_entry(3)]);

    // The same person twice, or a reason that does not exist.
    let mut twice = edit_of(mover(), &[]);
    twice.added.extend([like(6, 70), like(6, 50)]);
    assert_eq!(apply(&mut world, &twice), Err(LiveError::AlreadyRelated));
    let mut odd = edit_of(mover(), &[]);
    odd.added.push(like(1, 70));
    assert_eq!(apply(&mut world, &odd), Err(LiveError::Changed));
    assert_eq!(world.changes(), 0);
}

#[test]
fn makes_a_club_a_favourite() {
    let mut world = World::new(game_with_people());
    let mut edit = edit_of(mover(), &[]);
    let feeling = Feeling::LikedClub;
    edit.added.push(NewRelation { feeling, team: Some(NEW_ID), person: None, reason: 1, level: 80 });
    apply(&mut world, &edit).unwrap();
    let found = view(&mut world, &mover());
    let relation = found.relations.iter().find(|relation| relation.feeling == feeling).unwrap();
    assert_eq!(relation.entry.0[..8], club_of(NEW_TEAM).to_le_bytes());
    assert_eq!((relation.reason, relation.level), (1, 80));
}

#[test]
fn edits_staff_and_puts_them_back() {
    let mut world = World::new(game_with_people());
    let before = memory(&world);
    let found = staff_with(&mut world.client, &world.session, TEAM_ID, &[]).unwrap();
    let found: Vec<_> = found.iter().map(|member| (member.uid, member.name.as_deref(), member.job)).collect();
    assert_eq!(found, [(COACH_ID, Some("Coach"), Some(20))]);
    let shown = view(&mut world, &coach());
    assert_eq!((shown.fields["tactical"], shown.fields["wage"], shown.moves), (55, 5000, None));

    apply(&mut world, &edit_of(coach(), &[("tactical", 55, 99), ("wage", 5000, 1)])).unwrap();
    assert_eq!(view(&mut world, &coach()).fields["tactical"], 99);
    apply(&mut world, &edit_of(coach(), &[("tactical", 99, 70)])).unwrap();
    assert_eq!(world.changes(), 1);
    assert_eq!(world.restore(Some(COACH)), (0, 0));
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn forgets_staff_from_a_career_that_was_closed() {
    let mut world = World::new(game_with_people());
    apply(&mut world, &edit_of(coach(), &[("tactical", 55, 99)])).unwrap();
    world.game.set(COACH + transfer::PERSON_UID_OFFSET, 1);
    assert_eq!(world.changes(), 0);
    assert_eq!(world.restore(None), (0, 0));
    assert_eq!(world.game.value(field_at("tactical", COACH)), 99);
}

#[test]
fn leaves_no_record_when_the_game_cannot_stop() {
    let mut world = World::new(game_with_people());
    world.game.broken.store(field_at("tactical", COACH), Ordering::Relaxed);
    assert!(apply(&mut world, &edit_of(coach(), &[("tactical", 55, 99)])).is_err());
    assert_eq!(world.changes(), 0);
}

#[test]
fn trades_two_staff_members_and_puts_them_back() {
    let game = game_with_people();
    add_boss(&game);
    let mut world = World::new(game);
    let before = memory(&world);
    let request = || SwapRequest {
        name: "Coach".into(),
        person: coach(),
        other_name: "Boss".into(),
        other: boss(),
    };
    let jobs = |world: &mut World, team| {
        let found = staff_with(&mut world.client, &world.session, team, &[]).unwrap();
        found.iter().map(|member| (member.uid, member.job)).collect::<Vec<_>>()
    };
    // Both have a raise from before, and one after.
    apply(&mut world, &edit_of(coach(), &[("wage", 5000, 6000)])).unwrap();
    swap_with(&mut world.client, &world.session, &request()).unwrap();
    assert_eq!(jobs(&mut world, TEAM_ID), [(BOSS_ID, Some(20))]);
    assert_eq!(jobs(&mut world, NEW_ID), [(COACH_ID, Some(16))]);
    assert_eq!(read_u64_at(&world.game, NEW_TEAM + 0x80), COACH_START);
    apply(&mut world, &edit_of(boss(), &[("wage", 6000, 7000), ("tactical", 55, 60)])).unwrap();
    assert_eq!(world.restore(None), (0, 0));
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));

    // The same trade twice is no change either.
    swap_with(&mut world.client, &world.session, &request()).unwrap();
    assert_eq!(world.changes(), 2);
    swap_with(&mut world.client, &world.session, &request()).unwrap();
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn does_not_trade_back_staff_the_game_moved() {
    let game = game_with_people();
    add_boss(&game);
    let mut world = World::new(game);
    let request =
        SwapRequest { name: "a".into(), person: coach(), other_name: "b".into(), other: boss() };
    let same = SwapRequest { other: coach(), ..request };
    assert_eq!(swap_with(&mut world.client, &world.session, &same), Err(LiveError::SameClub));
    let request = SwapRequest { other: boss(), ..same };
    swap_with(&mut world.client, &world.session, &request).unwrap();
    put(&world.game, COACH + person::CONTRACT_OFFSET, 0);
    let before = memory(&world);
    assert_eq!(world.restore(None), (0, 1));
    assert!(memory(&world) == before);
}
