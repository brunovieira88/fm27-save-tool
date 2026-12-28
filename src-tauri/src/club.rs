//! What the editor changes about a club in the running game: where each value
//! is and what it may be. Every place was checked against the game's own
//! editing code and screens.

use serde::{Deserialize, Serialize};

use crate::condition::StateChange;
use crate::person::{field, Base, Field, Kind};

/// Counted from the club: the parts that hold its values.
pub const CROWD_OFFSET: u64 = 0xb0;
pub const FACILITIES_OFFSET: u64 = 0x100;
/// Counted from the main team: the stadium, which clubs can share.
pub const STADIUM_OFFSET: u64 = 0x78;
/// In a stadium: where its name is.
pub const STADIUM_NAME_OFFSET: u64 = 0x40;

const MAX_CROWD: i64 = 200_000;
const MAX_MONEY: i64 = 1_000_000_000;
const MAX_WAGES: i64 = 5_000_000;
const MAX_REPUTATION: i64 = 10_000;
const MAX_COLOUR: i64 = 0xff_ffff;
const PITCH_CONDITION: i64 = 200;

const fn rating(key: &'static str, base: Base, offset: i64, min: i64) -> Field {
    field(key, base, offset, Kind::Byte, min, 20)
}

const fn seats(key: &'static str, offset: i64) -> Field {
    field(key, Base::Stadium, offset, Kind::Long, 0, MAX_CROWD)
}

/// A side of the pitch, in tenths of a metre.
const fn side(key: &'static str, offset: i64) -> Field {
    field(key, Base::Stadium, offset, Kind::Word, 450, 1200)
}

const fn switch(key: &'static str, bit: u8) -> Field {
    field(key, Base::Stadium, 0xba, Kind::Bit(bit), 0, 1)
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
    seats("capacity", 0x7c),
    seats("seated", 0x80),
    // 0 when nothing keeps the club from using every place.
    seats("usedCapacity", 0x84),
    seats("allSeater", 0x88),
    seats("expansion", 0x8c),
    field("seatColour", Base::Stadium, 0x78, Kind::Colour, 0, MAX_COLOUR),
    side("pitchLength", 0x98),
    side("pitchWidth", 0x9a),
    side("minPitchLength", 0xa0),
    side("minPitchWidth", 0xa2),
    side("maxPitchLength", 0xa4),
    side("maxPitchWidth", 0xa6),
    field("pitchCondition", Base::Stadium, 0xa8, Kind::Word, 0, PITCH_CONDITION),
    rating("decay", Base::Stadium, 0xaa, 0),
    field("surface", Base::Stadium, 0xad, Kind::Byte, 0, 8),
    field("stadiumState", Base::Stadium, 0xaf, Kind::Byte, 1, 5),
    field("environment", Base::Stadium, 0xb0, Kind::Byte, 0, 4),
    switch("covered", 0),
    switch("undersoilHeating", 1),
    switch("retractableRoof", 6),
];

/// The attendances, from the lowest to the highest.
pub const CROWD: [&str; 3] = ["crowdMin", "crowdAverage", "crowdMax"];
/// Values that cannot be above the one after them.
const ORDERS: [&[&str]; 6] = [
    &CROWD,
    &["seated", "capacity", "expansion"],
    &["usedCapacity", "capacity"],
    &["allSeater", "capacity"],
    &["minPitchLength", "pitchLength", "maxPitchLength"],
    &["minPitchWidth", "pitchWidth", "maxPitchWidth"],
];

pub fn field_named(key: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|field| field.key == key)
}

/// Whether the edited values agree with the others. Some clubs come with two
/// that do not, which only matters when one of them is edited.
pub fn in_order(edited: impl Fn(&str) -> bool, value: impl Fn(&str) -> Option<i64>) -> bool {
    ORDERS.iter().flat_map(|order| order.windows(2)).all(|pair| {
        match (value(pair[0]), value(pair[1])) {
            (Some(low), Some(high)) => low <= high || !pair.iter().any(|key| edited(key)),
            _ => true,
        }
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
    fn switches_one_bit() {
        let heating = field_named("undersoilHeating").unwrap();
        assert_eq!((heating.read(&[0x82]), heating.read(&[0x80])), (Some(1), Some(0)));
        assert_eq!(heating.bytes(0, &[0x8a]), Some(vec![0x88]));
        assert_eq!((heating.bytes(1, &[0x88]), heating.bytes(2, &[0x88])), (Some(vec![0x8a]), None));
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
            in_order(|_| true, |key| CROWD.iter().position(|known| *known == key).map(|at| values[at]))
        };
        assert!(check([1, 1, 2]) && !check([2, 1, 3]) && !check([1, 3, 2]));
        assert!(in_order(|_| true, |_| None));
        let full = |key: &str| Some(if key == "expansion" { 5 } else { 9 });
        assert!(in_order(|key| key == "seated", full) && !in_order(|key| key == "capacity", full));
    }
}
