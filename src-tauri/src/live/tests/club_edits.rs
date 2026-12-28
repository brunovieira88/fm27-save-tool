//! Clubs on the same small world.

use std::collections::BTreeMap;

use super::roster_edits::{game_with_roster, World, TEAM_ID};
use super::*;
use crate::club::{self, Subject};
use crate::live::club::{club_with, edit_with, ClubEdit, ClubView};
use crate::live::people::Step;

const FACILITIES: u64 = FINANCES + 0x900;
const CROWD: u64 = FINANCES + 0xb00;
const FINANCE: u64 = FINANCES;
const STADIUM: u64 = FINANCES + 0xc00;

fn at(key: &str) -> u64 {
    use crate::person::Base;
    let field = Subject::Club.field_named(key).unwrap();
    field.address(match field.base {
        Base::Team => OLD_TEAM,
        Base::Facilities => FACILITIES,
        Base::Crowd => CROWD,
        Base::Stadium => STADIUM,
        _ => FINANCE,
    })
}

fn long(game: &FakeGame, key: &str, value: i32) {
    game.write(at(key), &value.to_le_bytes());
}

fn game_with_club() -> Arc<FakeGame> {
    let game = game_with_roster();
    set_finance(&game, OLD_TEAM, DETAILED);
    put(&game, club_of(OLD_TEAM) + club::FACILITIES_OFFSET, FACILITIES);
    put(&game, club_of(OLD_TEAM) + club::CROWD_OFFSET, CROWD);
    game.write(at("reputation"), &7000u16.to_le_bytes());
    for (key, value) in [("balance", -500), ("transferBudget", 40), ("wageBudget", 90)] {
        long(&game, key, value);
    }
    for (key, value) in club::CROWD.into_iter().zip([10, 20, 30]) {
        long(&game, key, value);
    }
    put(&game, OLD_TEAM + club::STADIUM_OFFSET, STADIUM);
    for (key, value) in [("capacity", 300), ("seated", 200), ("expansion", 400)] {
        long(&game, key, value);
    }
    game.set(at("covered"), 0x88);
    game.write(at("background"), &[0x2b, 0, 0xe4, 0xff]);
    game.set(at("training"), 12);
    game.set(at("youthFacilities"), 0xff);
    put(&game, OLD_TEAM + transfer::TEAM_CAPTAINS_OFFSET, person(TEAMMATE));
    game
}

fn person(player: u64) -> u64 {
    player + transfer::PLAYER_PERSON_OFFSET
}

fn view(world: &mut World) -> ClubView {
    club_with(&mut world.client, &world.session, Subject::Club, TEAM_ID, &[]).unwrap()
}

fn edit_of(fields: &[(&str, i64, i64)]) -> ClubEdit {
    let step = |&(key, before, after): &(&str, i64, i64)| (key.to_string(), Step { before, after });
    let fields: BTreeMap<_, _> = fields.iter().map(step).collect();
    ClubEdit { subject: Subject::Club, team: TEAM_ID, name: "Club".into(), fields, captains: None }
}

fn apply(world: &mut World, edit: &ClubEdit) -> Result<(), LiveError> {
    edit_with(&mut world.client, &world.session, edit)
}

fn memory(world: &World) -> Vec<u8> {
    world.game.bytes.lock().unwrap().clone()
}

#[test]
fn shows_a_club() {
    let mut world = World::new(game_with_club());
    let found = view(&mut world);
    assert_eq!((found.fields["balance"], found.fields["background"]), (-500, 0xe4_002b));
    assert_eq!((found.fields["training"], found.limits["training"]), (12, (1, 20)));
    assert!(!found.fields.contains_key("youthFacilities"));
    assert_eq!(found.captains, [Some(format!("{:x}", person(TEAMMATE))), None]);
    assert_eq!(found.players.len(), 2);
}

#[test]
fn leaves_out_the_budgets_the_game_does_not_keep() {
    let game = game_with_club();
    set_finance(&game, OLD_TEAM, IMAGE);
    let mut world = World::new(game);
    let found = view(&mut world);
    assert!(found.fields.contains_key("balance") && !found.fields.contains_key("wageBudget"));
    assert_eq!(apply(&mut world, &edit_of(&[("wageBudget", 90, 100)])), Err(LiveError::Changed));
}

#[test]
fn changes_a_club_and_puts_everything_back() {
    let mut world = World::new(game_with_club());
    let before = memory(&world);
    let mut edit = edit_of(&[
        ("reputation", 7000, 9000),
        ("balance", -500, 1_000_000_000),
        ("background", 0xe4_002b, 0xff),
        ("crowdMin", 10, 40),
        ("crowdAverage", 20, 50),
        ("crowdMax", 30, 60),
        ("training", 12, 20),
    ]);
    let before_captains = view(&mut world).captains;
    let after = [Some(format!("{:x}", person(MOVER))), before_captains[0].clone()];
    edit.captains = Some(Step { before: before_captains, after: after.clone() });
    apply(&mut world, &edit).unwrap();
    let found = view(&mut world);
    assert_eq!((found.fields["balance"], found.fields["crowdMax"]), (1_000_000_000, 60));
    assert_eq!(found.captains, after);
    apply(&mut world, &edit_of(&[("training", 20, 15)])).unwrap();
    assert_eq!(world.changes(), 1);
    assert_eq!(world.restore(Some(OLD_TEAM)), (0, 0));
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn changes_a_stadium_two_clubs_share() {
    let game = game_with_club();
    put(&game, NEW_TEAM + club::STADIUM_OFFSET, STADIUM);
    let text = STADIUM + 0x100;
    game.write(text, &5u32.to_le_bytes());
    game.write(text + 4, b"Rival");
    put(&game, club_of(NEW_TEAM) + crate::person::CLUB_NAME_OFFSET, text);
    let mut world = World::new(game);
    let before = memory(&world);
    assert_eq!(view(&mut world).sharing, ["Rival"]);

    let edit = edit_of(&[("covered", 0, 1), ("undersoilHeating", 0, 1), ("capacity", 300, 350)]);
    apply(&mut world, &edit).unwrap();
    assert_eq!(world.game.value(at("covered")), 0x8b);
    apply(&mut world, &edit_of(&[("covered", 1, 0)])).unwrap();
    assert_eq!(world.game.value(at("covered")), 0x8a);
    let above = edit_of(&[("capacity", 350, 401)]);
    assert_eq!(apply(&mut world, &above), Err(LiveError::BadOrder));
    assert_eq!(world.restore(None), (0, 0));
    assert!(memory(&world) == before);
}

#[test]
fn keeps_what_the_game_did_since() {
    let mut world = World::new(game_with_club());
    apply(&mut world, &edit_of(&[("balance", -500, 1000), ("foreground", 0, 5)])).unwrap();
    long(&world.game, "balance", 1200);
    world.game.write(at("foreground"), &[9, 0, 0, 0]);
    assert_eq!(world.restore(None), (0, 0));
    let found = view(&mut world);
    assert_eq!((found.fields["balance"], found.fields["foreground"]), (-300, 9));
}

#[test]
fn refuses_values_that_make_no_sense() {
    let mut world = World::new(game_with_club());
    let before = memory(&world);
    assert_eq!(apply(&mut world, &edit_of(&[("crowdMin", 10, 25)])), Err(LiveError::BadOrder));
    for wrong in [("training", 12, 21), ("training", 11, 13), ("youthFacilities", 1, 5), ("nothing", 0, 1)] {
        assert_eq!(apply(&mut world, &edit_of(&[wrong])), Err(LiveError::Changed), "{}", wrong.0);
    }
    let captains = view(&mut world).captains;
    for person in [person(RIVAL), person(TEAMMATE)] {
        let mut edit = edit_of(&[]);
        let after = [captains[0].clone(), Some(format!("{person:x}"))];
        edit.captains = Some(Step { before: captains.clone(), after });
        assert_eq!(apply(&mut world, &edit), Err(LiveError::Changed));
    }
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}

#[test]
fn forgets_a_club_from_a_career_that_was_closed() {
    let mut world = World::new(game_with_club());
    apply(&mut world, &edit_of(&[("training", 12, 20)])).unwrap();
    put(&world.game, club_of(OLD_TEAM) + club::FACILITIES_OFFSET, FACILITIES + 8);
    assert_eq!((world.changes(), world.restore(None)), (0, (0, 0)));
    assert_eq!(world.game.value(at("training")), 20);
}

#[test]
fn undoes_a_club_edit_that_fails_halfway() {
    let mut world = World::new(game_with_club());
    let before = memory(&world);
    world.game.broken.store(at("training"), Ordering::Relaxed);
    assert!(apply(&mut world, &edit_of(&[("balance", -500, 1), ("training", 12, 20)])).is_err());
    assert_eq!((memory(&world) == before, world.changes()), (true, 0));
}
