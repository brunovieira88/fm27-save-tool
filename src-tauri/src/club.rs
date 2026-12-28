//! What the editor changes about a club in the running game: where each value
//! is and what it may be. Every place was checked against the game's own
//! editing code and screens.

use serde::{Deserialize, Serialize};

use crate::condition::StateChange;
use crate::person::{field, Base, Field, Kind};

/// Counted from the club: the parts that hold its values.
pub const CROWD_OFFSET: u64 = 0xb0;
pub const FACILITIES_OFFSET: u64 = 0x100;

const MAX_CROWD: i64 = 200_000;
const MAX_MONEY: i64 = 1_000_000_000;
const MAX_WAGES: i64 = 5_000_000;
const MAX_REPUTATION: i64 = 10_000;
const MAX_COLOUR: i64 = 0xff_ffff;

const fn rating(key: &'static str, base: Base, offset: i64, min: i64) -> Field {
    field(key, base, offset, Kind::Byte, min, 20)
}

pub const FIELDS: &[Field] = &[
    field("reputation", Base::Team, 0xa8, Kind::Word, 1, MAX_REPUTATION),
    rating("clubMorale", Base::Facilities, 0x121, 0),
    field("foreground", Base::Crowd, 0xa0, Kind::Colour, 0, MAX_COLOUR),
    field("background", Base::Crowd, 0xa8, Kind::Colour, 0, MAX_COLOUR),
    field("balance", Base::Finance, 0x0c, Kind::Long, -MAX_MONEY, MAX_MONEY),
    field("transferBudget", Base::Budget, 0x7c4, Kind::Long, -MAX_MONEY, MAX_MONEY),
    // For a week.
    field("wageBudget", Base::Budget, 0x808, Kind::Long, 0, MAX_WAGES),
    field("benefactor", Base::Finance, 0x34, Kind::Byte, 0, 4),
    field(CROWD[0], Base::Crowd, 0x6c, Kind::Long, 0, MAX_CROWD),
    field(CROWD[1], Base::Crowd, 0x68, Kind::Long, 0, MAX_CROWD),
    field(CROWD[2], Base::Crowd, 0x70, Kind::Long, 0, MAX_CROWD),
    // Clubs without a youth team have -1 in these, and then it is not shown.
    rating("training", Base::Facilities, 0x120, 1),
    rating("youthFacilities", Base::Facilities, 0x12b, 1),
    rating("youthCoaching", Base::Facilities, 0x12c, 1),
    rating("youthRecruitment", Base::Facilities, 0x12d, 1),
    rating("corporate", Base::Budget, 0x8ad, 1),
];

/// The attendances, from the lowest to the highest.
pub const CROWD: [&str; 3] = ["crowdMin", "crowdAverage", "crowdMax"];

pub fn field_named(key: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|field| field.key == key)
}

/// Whether the values agree with each other.
pub fn in_order(value: impl Fn(&str) -> Option<i64>) -> bool {
    CROWD.windows(2).all(|pair| match (value(pair[0]), value(pair[1])) {
        (Some(low), Some(high)) => low <= high,
        _ => true,
    })
}

/// A club the editor changed, by the address of its main team.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubChange {
    pub name: String,
    pub team: u64,
    pub id: u32,
    /// The objects of the club. Loading a career makes new ones.
    pub parts: Vec<u64>,
    pub states: Vec<StateChange>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_each_field_once() {
        for (i, field) in FIELDS.iter().enumerate() {
            assert!(FIELDS[..i].iter().all(|other| other.key != field.key), "{}", field.key);
        }
    }

    #[test]
    fn stores_colours_as_the_game_does() {
        let red = field_named("background").unwrap();
        assert_eq!(red.read(&[0x2b, 0, 0xe4, 0xff]), Some(0xe4_002b));
        assert_eq!(red.bytes(0x01_0203, &[0, 0, 0, 0xff]), Some(vec![3, 2, 1, 0xff]));
        assert_eq!(red.bytes(0x100_0000, &[0; 4]), None);
        assert!(!red.drifts());
    }

    #[test]
    fn keeps_what_a_club_earned_since() {
        let balance = field_named("balance").unwrap();
        assert_eq!(balance.read(&(-500i32).to_le_bytes()), Some(-500));
        assert_eq!(balance.undone(100, 900, 950), 150);
        assert_eq!(field_named("training").unwrap().undone(8, 20, 19), 8);
    }

    #[test]
    fn keeps_attendances_in_order() {
        let check = |values: [i64; 3]| {
            in_order(|key| CROWD.iter().position(|known| *known == key).map(|at| values[at]))
        };
        assert!(check([1, 1, 2]) && !check([2, 1, 3]) && !check([1, 3, 2]));
        assert!(in_order(|_| None));
    }
}
