use crate::{Player, ATTRIBUTE_COUNT, PERSONALITY_COUNT, POSITION_COUNT};

pub const STAT_PERSONALITY: usize = ATTRIBUTE_COUNT;
pub const STAT_CURRENT_ABILITY: usize = STAT_PERSONALITY + PERSONALITY_COUNT;
pub const STAT_POTENTIAL_ABILITY: usize = STAT_CURRENT_ABILITY + 1;
pub const STAT_AGE: usize = STAT_POTENTIAL_ABILITY + 1;
pub const STAT_VALUE: usize = STAT_AGE + 1;
pub const STAT_HEIGHT: usize = STAT_VALUE + 1;
pub const STAT_WAGE: usize = STAT_HEIGHT + 1;

/// Position rating from which the game treats a position as natural.
const NATURAL_RATING: u8 = 15;
const ATTRIBUTE_SCALE: i32 = 5;
const MAX_PERSONALITY: u8 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condition {
    pub stat: usize,
    pub at_least: bool,
    pub value: i32,
}

/// Value as the player sees it: attributes use the game's 1 to 20 scale.
pub fn stat_value(player: &Player, stat: usize) -> Option<i32> {
    match stat {
        STAT_CURRENT_ABILITY => Some(i32::from(player.current_ability)),
        STAT_POTENTIAL_ABILITY => Some(i32::from(player.potential_ability)),
        STAT_AGE => Some(i32::from(player.age)),
        STAT_VALUE => player.value_euros.and_then(|value| i32::try_from(value).ok()),
        STAT_HEIGHT => Some(i32::from(player.height_cm)),
        STAT_WAGE => player.wage_euros.and_then(|value| i32::try_from(value).ok()),
        _ if stat < ATTRIBUTE_COUNT => {
            let raw = i32::from(player.attributes[stat]);
            Some((raw + ATTRIBUTE_SCALE / 2) / ATTRIBUTE_SCALE)
        }
        _ if stat < STAT_CURRENT_ABILITY => {
            let value = player.personality[stat - STAT_PERSONALITY];
            (1..=MAX_PERSONALITY).contains(&value).then_some(i32::from(value))
        }
        _ => None,
    }
}

impl Condition {
    pub fn passes(&self, player: &Player) -> bool {
        stat_value(player, self.stat).is_some_and(|value| {
            if self.at_least {
                value >= self.value
            } else {
                value <= self.value
            }
        })
    }
}

/// True when the player is natural in any listed position, or none are listed.
pub fn plays_any(player: &Player, positions: &[usize]) -> bool {
    positions.is_empty()
        || positions
            .iter()
            .filter(|&&position| position < POSITION_COUNT)
            .any(|&position| player.positions[position] >= NATURAL_RATING)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player() -> Player {
        let mut player = Player {
            name: "Test".into(),
            birth_year: 2001,
            current_ability: 146,
            potential_ability: 155,
            positions: [1; POSITION_COUNT],
            attributes: [50; ATTRIBUTE_COUNT],
            personality: [10; PERSONALITY_COUNT],
            value_euros: Some(16_900_000),
            not_for_sale: false,
            age: 25,
            gender: Some(crate::Gender::Male),
            uid: None,
            birth_date: crate::GameDate { day: 213, year: 2001 },
            height_cm: 199,
            nation_id: 174,
            club_id: 1191,
            club: Some("Benfica".into()),
            joined: None,
            contract_end: None,
            wage_euros: Some(63_836),
        };
        player.positions[12] = 20;
        player.positions[10] = 14;
        player.attributes[2] = 84;
        player.personality[7] = 255;
        player
    }

    fn at_least(stat: usize, value: i32) -> Condition {
        Condition { stat, at_least: true, value }
    }

    #[test]
    fn rounds_attributes_like_the_game() {
        assert_eq!(stat_value(&player(), 2), Some(17));
    }

    #[test]
    fn compares_minimums_and_maximums() {
        assert!(at_least(2, 17).passes(&player()));
        assert!(!at_least(2, 18).passes(&player()));
        assert!(Condition { stat: 2, at_least: false, value: 17 }.passes(&player()));
        assert!(!Condition { stat: 2, at_least: false, value: 16 }.passes(&player()));
    }

    #[test]
    fn reads_abilities_and_birth_year() {
        assert_eq!(stat_value(&player(), STAT_CURRENT_ABILITY), Some(146));
        assert_eq!(stat_value(&player(), STAT_POTENTIAL_ABILITY), Some(155));
        assert_eq!(stat_value(&player(), STAT_AGE), Some(25));
        assert_eq!(stat_value(&player(), STAT_VALUE), Some(16_900_000));
        assert_eq!(stat_value(&player(), STAT_HEIGHT), Some(199));
        assert_eq!(stat_value(&player(), STAT_WAGE), Some(63_836));
    }

    #[test]
    fn players_without_a_valid_value_never_match() {
        let controversy = STAT_PERSONALITY + 7;
        assert_eq!(stat_value(&player(), controversy), None);
        assert!(!Condition { stat: controversy, at_least: false, value: 20 }.passes(&player()));
    }

    #[test]
    fn ignores_unknown_stats() {
        assert_eq!(stat_value(&player(), 9999), None);
    }

    #[test]
    fn matches_natural_positions_only() {
        assert!(plays_any(&player(), &[]));
        assert!(plays_any(&player(), &[0, 12]));
        assert!(!plays_any(&player(), &[10]));
        assert!(!plays_any(&player(), &[9999]));
    }
}
