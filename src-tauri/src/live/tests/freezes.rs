//! Frozen attributes, on the same small world as transfers.

use super::*;
use crate::live::freeze::{forget_lost, freeze_with, frozen, keep_with, resume_with, FreezeEdit};

const UID: u32 = 77;
const PACE: u64 = MOVER + POSITION_COUNT as u64 + 3;

struct Ice {
    game: Arc<FakeGame>,
    client: Client,
    session: LiveSession,
    folder: tempfile::TempDir,
}

impl Ice {
    fn new() -> Self {
        let game = game_with_teams(2);
        name_mover(&game, UID);
        let folder = tempfile::tempdir().unwrap();
        let mut client = connect(&game);
        let session = session_in(&folder, &mut client);
        let mut ice = Self { game, client, session, folder };
        ice.freeze(true).unwrap();
        ice
    }

    fn freeze(&mut self, frozen: bool) -> Result<(), LiveError> {
        let edit = FreezeEdit { name: "Mover".into(), address: format!("{MOVER:x}"), uid: UID, frozen };
        freeze_with(&mut self.client, &self.session, &[edit])
    }

    fn train(&self, by: u8) -> u8 {
        let before = self.game.value(PACE);
        self.game.set(PACE, before + by);
        before
    }

    fn active(&self) -> Vec<bool> {
        frozen(&self.session).iter().map(|player| player.active).collect()
    }
}

fn name_mover(game: &FakeGame, uid: u32) {
    let person = MOVER + transfer::PLAYER_PERSON_OFFSET;
    game.write(person + transfer::PERSON_UID_OFFSET, &[uid.to_le_bytes(); 2].concat());
}

#[test]
fn puts_back_what_training_changed_until_the_player_is_let_go() {
    let mut ice = Ice::new();
    let before = ice.train(2);
    keep_with(&mut ice.client, &ice.session).unwrap();
    assert_eq!((ice.game.value(PACE), ice.active()), (before, vec![true]));

    ice.freeze(false).unwrap();
    ice.train(2);
    keep_with(&mut ice.client, &ice.session).unwrap();
    assert_eq!((ice.game.value(PACE), ice.active()), (before + 2, vec![]));
}

#[test]
fn never_writes_over_someone_else() {
    for other_career in [false, true] {
        let mut ice = Ice::new();
        let by = if other_career { 11 } else { 2 };
        let before = ice.train(by);
        if !other_career {
            name_mover(&ice.game, UID + 1);
        }
        keep_with(&mut ice.client, &ice.session).unwrap();
        assert_eq!((ice.game.value(PACE), ice.active()), (before + by, vec![false]));
        assert_eq!(resume_with(&mut ice.client, &ice.session), Ok(()));
        assert_eq!((ice.game.value(PACE), ice.active()), (before + by, vec![false]));
        forget_lost(&ice.session).unwrap();
        assert_eq!(ice.active(), Vec::<bool>::new());
    }
}

#[test]
fn stops_everyone_when_another_career_is_opened() {
    let mut ice = Ice::new();
    let person = TEAMMATE + transfer::PLAYER_PERSON_OFFSET;
    ice.game.write(person + transfer::PERSON_UID_OFFSET, &[5u32.to_le_bytes(); 2].concat());
    let edit = FreezeEdit { name: "Mate".into(), address: format!("{TEAMMATE:x}"), uid: 5, frozen: true };
    freeze_with(&mut ice.client, &ice.session, &[edit]).unwrap();
    ice.game.write(person + transfer::PERSON_UID_OFFSET, &[6u32.to_le_bytes(); 2].concat());
    let before = ice.train(2);
    keep_with(&mut ice.client, &ice.session).unwrap();
    assert_eq!((ice.game.value(PACE), ice.active()), (before + 2, vec![false, false]));
}

#[test]
fn a_lost_player_is_found_again_only_when_asked() {
    let mut ice = Ice::new();
    name_mover(&ice.game, UID + 1);
    keep_with(&mut ice.client, &ice.session).unwrap();
    name_mover(&ice.game, UID);
    let before = ice.train(2);
    keep_with(&mut ice.client, &ice.session).unwrap();
    assert_eq!((ice.game.value(PACE), ice.active()), (before + 2, vec![false]));
    resume_with(&mut ice.client, &ice.session).unwrap();
    assert_eq!((ice.game.value(PACE), ice.active()), (before, vec![true]));
}

#[test]
fn the_list_outlives_the_app() {
    let mut ice = Ice::new();
    let before = ice.train(3);
    let again = session_in(&ice.folder, &mut ice.client);
    keep_with(&mut ice.client, &again).unwrap();
    assert_eq!((ice.game.value(PACE), frozen(&again)[0].active), (before, true));
}

#[test]
fn an_edit_in_the_editor_becomes_the_frozen_value() {
    let mut ice = Ice::new();
    let live = read_state(&mut ice.client, MOVER).unwrap();
    let mut after = live.block.clone();
    after[POSITION_COUNT + 3] += 20;
    let edit = LiveEdit {
        key: "mover".into(),
        name: "Mover".into(),
        address: format!("{MOVER:x}"),
        before: live.block,
        after: after.clone(),
        current_before: live.current,
        potential_before: live.potential,
        current_after: live.current,
        potential_after: live.potential,
        contract: None,
        uid: Some(UID),
    };
    apply_with(&mut ice.client, &ice.session, &edit).unwrap();
    ice.train(1);
    keep_with(&mut ice.client, &ice.session).unwrap();
    assert_eq!((ice.game.value(PACE), ice.active()), (after[POSITION_COUNT + 3], vec![true]));
}
