//! What the editor changes about a club, a national team or a competition in
//! the running game: where each value is and what it may be. Every place was checked against the game's own
//! editing code and screens.

use serde::{Deserialize, Serialize};

use crate::condition::StateChange;
use crate::person::{field, Base, Field, Kind};
use crate::records;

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

const CLUB_FIELDS: &[Field] = &[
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

const fn country(key: &'static str, offset: i64, min: i64, max: i64) -> Field {
    field(key, Base::Nation, offset, Kind::Byte, min, max)
}

const fn national(key: &'static str, offset: i64, max: i64) -> Field {
    field(key, Base::National, offset, Kind::Byte, 0, max)
}

const NATION_FIELDS: &[Field] = &[
    field("reputation", Base::Team, 0xa8, Kind::Word, 1, MAX_REPUTATION),
    field("foreground", Base::Crowd, 0xa0, Kind::Colour, 0, MAX_COLOUR),
    field("background", Base::Crowd, 0xa8, Kind::Colour, 0, MAX_COLOUR),
    field(CROWD[0], Base::Crowd, 0x6c, Kind::Long, 0, MAX_CROWD),
    field(CROWD[1], Base::Crowd, 0x68, Kind::Long, 0, MAX_CROWD),
    field(CROWD[2], Base::Crowd, 0x70, Kind::Long, 0, MAX_CROWD),
    country("economy", 0x1f0, 1, 20),
    country("development", 0x1ec, 0, 3),
    country("nationalityYears", 0x1ed, 0, 100),
    country("nationalityGain", 0x1eb, 1, 2),
    field("youthRating", Base::National, 0x86c, Kind::Word, 0, 200),
    field("affiliation", Base::National, 0x864, Kind::Word, 1850, 2100),
    national("fifaMember", 0x87f, 1),
    national("gameImportance", 0x87d, 4),
    national("financialPower", 0x883, 20),
    national("patience", 0x885, 20),
    national("foreignManager", 0x886, 20),
    national("attackingStyle", 0x889, 20),
    national("depth", 0x88a, 20),
    national("directness", 0x88b, 20),
    national("flamboyancy", 0x88c, 20),
    national("flexibility", 0x88d, 20),
    national("freeRoles", 0x88e, 20),
    national("marking", 0x88f, 20),
    national("offside", 0x890, 20),
    national("pressing", 0x891, 20),
    national("sittingBack", 0x892, 20),
    national("tempo", 0x893, 20),
    national("playmaker", 0x894, 20),
    national("width", 0x895, 20),
];

const COMPETITION_FIELDS: &[Field] = &[
    field("reputation", Base::Competition, 0x188, Kind::Word, 0, 200),
    field("foreground", Base::Competition, 0x130, Kind::Colour, 0, MAX_COLOUR),
    field("background", Base::Competition, 0x134, Kind::Colour, 0, MAX_COLOUR),
    field("squadNumbers", Base::Competition, 0x1a9, Kind::Bit(0), 0, 1),
    field("extraOfficials", Base::Competition, 0xfb, Kind::Byte, 0, 1),
    field("seatedOnly", Base::Competition, 0xfc, Kind::Byte, 0, 1),
    field("minPitchLength", Base::Competition, 0x164, Kind::Word, 450, 1200),
    field("minPitchWidth", Base::Competition, 0x166, Kind::Word, 450, 1200),
];

/// What the club screen edits.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Subject {
    #[default]
    Club,
    Nation,
    Competition,
}

impl Subject {
    pub fn fields(self) -> impl Iterator<Item = &'static Field> {
        let own = match self {
            Self::Club => CLUB_FIELDS,
            Self::Nation => NATION_FIELDS,
            Self::Competition => COMPETITION_FIELDS,
        };
        own.iter().chain(records::FIELDS)
    }

    pub fn field_named(self, key: &str) -> Option<&'static Field> {
        self.fields().find(|field| field.key == key)
    }

    /// How its changes are named in the list.
    pub fn name(self) -> &'static str {
        match self {
            Self::Club => "club",
            Self::Nation => "nation",
            Self::Competition => "competition",
        }
    }
}

/// Counted from a club: its nation.
pub const NATION_OFFSET: u64 = 0xd8;
/// In a nation: its men's and its women's teams.
pub const NATION_SIDES: [u64; 2] = [0x108, 0x110];
pub const NATION_NAME_OFFSET: u64 = 0x20;
/// Counted from a team: the league it plays in.
pub const TEAM_COMPETITION_OFFSET: u64 = 0x50;
pub const COMPETITION_NAME_OFFSET: u64 = 0x40;
pub const COMPETITION_NATION_OFFSET: u64 = 0x60;
pub const COMPETITION_ID_OFFSET: u64 = 0x0c;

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

/// A club, a national team or a competition the editor changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClubChange {
    #[serde(default)]
    pub subject: Subject,
    pub name: String,
    /// The address of the main team, or of the competition.
    pub team: u64,
    pub id: u32,
    /// The objects it is made of. Loading a career makes new ones.
    pub parts: Vec<u64>,
    pub states: Vec<StateChange>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_each_field_once() {
        for subject in [Subject::Club, Subject::Nation, Subject::Competition] {
            let keys: Vec<_> = subject.fields().map(|field| field.key).collect();
            let unique: std::collections::BTreeSet<_> = keys.iter().collect();
            assert_eq!(unique.len(), keys.len(), "{}", subject.name());
        }
    }

    #[test]
    fn stores_colours_as_the_game_does() {
        let red = Subject::Club.field_named("background").unwrap();
        assert_eq!(red.read(&[0x2b, 0, 0xe4, 0xff]), Some(0xe4_002b));
        assert_eq!(red.bytes(0x01_0203, &[0, 0, 0, 0xff]), Some(vec![3, 2, 1, 0xff]));
        assert_eq!(red.bytes(0x100_0000, &[0; 4]), None);
        assert!(!red.drifts());
    }

    #[test]
    fn switches_one_bit() {
        let heating = Subject::Club.field_named("undersoilHeating").unwrap();
        assert_eq!((heating.read(&[0x82]), heating.read(&[0x80])), (Some(1), Some(0)));
        assert_eq!(heating.bytes(0, &[0x8a]), Some(vec![0x88]));
        assert_eq!((heating.bytes(1, &[0x88]), heating.bytes(2, &[0x88])), (Some(vec![0x8a]), None));
    }

    #[test]
    fn keeps_what_a_club_earned_since() {
        let balance = Subject::Club.field_named("balance").unwrap();
        assert_eq!(balance.read(&(-500i32).to_le_bytes()), Some(-500));
        assert_eq!(balance.undone(100, 900, 950), 150);
        assert_eq!(Subject::Club.field_named("training").unwrap().undone(8, 20, 19), 8);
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
