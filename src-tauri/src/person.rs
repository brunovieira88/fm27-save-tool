//! What the editor changes about a person in the running game, player or
//! staff: where each value is, what it may be, and how it is stored. Every
//! place was checked against the game's own screens.

use serde::{Deserialize, Serialize};

use crate::condition::StateChange;
use crate::contract::{Date, DATE_LEN};
use crate::squad::{Entry, ENTRY_LEN};

/// From the start of a person to what staff have before it.
pub const STAFF_PART: u64 = 256;
pub const CONTRACT_OFFSET: u64 = 168;
pub const STATUSES_OFFSET: u64 = 120;
pub const MOVES_OFFSET: u64 = 192;
/// Inline begin and end of a list of pointers to skills.
pub const LANGUAGES_OFFSET: u64 = 240;
pub const MAX_LANGUAGES: u64 = 64;
/// In a skill: the language, and how well it is spoken.
pub const SKILL_LEVEL_OFFSET: u64 = 8;
pub const LANGUAGE_NAME_OFFSET: u64 = 24;
pub const CLUB_NAME_OFFSET: u64 = 0xc8;
pub const MAX_LANGUAGE_LEVEL: u8 = 10;
/// In a staff contract.
pub const JOB_OFFSET: u64 = 38;

/// Moves the game has no name for, which stay as they are.
const UNNAMED_MOVES: u64 = 1 << 48 | 1 << 49 | 1 << 53;

const MAX_REPUTATION: i64 = 10_000;
const MAX_MONEY: i64 = 1_000_000_000;
const DATE_YEAR: i64 = 1000;
const SCORE_SCALE: f64 = 100.0;

/// What an offset is counted from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    /// The position ratings, which only players have.
    Player,
    Person,
    /// The person too, for values that only staff have.
    Staff,
    Contract,
    Loan,
    // The parts of a club, which people do not have.
    Team,
    Facilities,
    Crowd,
    Finance,
    /// Only the clubs whose finances the game follows closely.
    Budget,
    Stadium,
    // The parts of a national team.
    Nation,
    National,
    Competition,
    /// A record, by its number.
    Record(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Byte,
    Word,
    Long,
    /// Shown as the year times 1000 plus the day of the year.
    Date,
    /// Shown as 0xRRGGBB.
    Colour,
    /// One bit of a byte, by its number.
    Bit(u8),
    /// A place in a table, which the game counts from 0.
    Place,
    /// A match rating, shown times 100.
    Score,
}

impl Kind {
    pub fn len(self) -> usize {
        match self {
            Self::Byte | Self::Bit(_) | Self::Place => 1,
            Self::Word => 2,
            Self::Long | Self::Date | Self::Colour | Self::Score => DATE_LEN,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub key: &'static str,
    pub base: Base,
    pub offset: i64,
    pub kind: Kind,
    pub min: i64,
    pub max: i64,
}

pub const fn field(key: &'static str, base: Base, offset: i64, kind: Kind, min: i64, max: i64) -> Field {
    Field { key, base, offset, kind, min, max }
}

/// Staff attributes the game keeps from 1 to 100, and those from 1 to 20.
const fn fine(key: &'static str, back: i64) -> Field {
    field(key, Base::Staff, -back, Kind::Byte, 1, 100)
}

const fn coarse(key: &'static str, back: i64) -> Field {
    field(key, Base::Staff, -back, Kind::Byte, 1, 20)
}

const fn trait_of(key: &'static str, offset: i64) -> Field {
    field(key, Base::Person, offset, Kind::Byte, 1, 20)
}

const fn date(key: &'static str, base: Base, offset: i64) -> Field {
    field(key, base, offset, Kind::Date, 1900 * DATE_YEAR, 2101 * DATE_YEAR)
}

pub const FIELDS: &[Field] = &[
    field("height", Base::Player, 222, Kind::Word, 140, 220),
    field("homeReputation", Base::Player, 270, Kind::Word, 1, MAX_REPUTATION),
    field("currentReputation", Base::Player, 272, Kind::Word, 1, MAX_REPUTATION),
    field("worldReputation", Base::Player, 274, Kind::Word, 1, MAX_REPUTATION),
    date("birth", Base::Person, 136),
    trait_of("adaptability", 112),
    trait_of("ambition", 113),
    trait_of("loyalty", 114),
    trait_of("pressure", 115),
    trait_of("professionalism", 116),
    trait_of("sportsmanship", 117),
    trait_of("temperament", 118),
    trait_of("controversy", 119),
    field("caps", Base::Person, 308, Kind::Word, 0, 500),
    field("capGoals", Base::Person, 310, Kind::Word, 0, 500),
    field("youthCaps", Base::Person, 312, Kind::Byte, 0, 200),
    field("youthGoals", Base::Person, 313, Kind::Byte, 0, 200),
    field("staffAbility", Base::Staff, -0x26, Kind::Word, 1, 200),
    field("staffPotential", Base::Staff, -0x24, Kind::Word, 1, 200),
    field("staffHomeReputation", Base::Staff, -0x2c, Kind::Word, 1, MAX_REPUTATION),
    field("staffCurrentReputation", Base::Staff, -0x2a, Kind::Word, 1, MAX_REPUTATION),
    field("staffWorldReputation", Base::Staff, -0x28, Kind::Word, 1, MAX_REPUTATION),
    fine("attacking", 0xce),
    fine("defending", 0xcd),
    fine("fitness", 0xcc),
    fine("possession", 0xcb),
    fine("technical", 0xca),
    fine("tactical", 0xc9),
    fine("goalkeepers", 0xd5),
    fine("setPieces", 0xbd),
    coarse("youngsters", 0xe4),
    coarse("authority", 0xec),
    fine("determination", 0xe3),
    fine("motivating", 0xd1),
    fine("peopleManagement", 0xd2),
    fine("judgingAbility", 0xd4),
    fine("judgingPotential", 0xd3),
    fine("judgingStaff", 0xbe),
    fine("negotiating", 0xbf),
    fine("tacticalKnowledge", 0xcf),
    fine("analysingData", 0xc4),
    fine("physiotherapy", 0xd0),
    fine("sportsScience", 0xc1),
    field("wage", Base::Contract, 32, Kind::Long, 0, MAX_MONEY),
    date("contractEnd", Base::Contract, 72),
    field("loanWage", Base::Loan, 0x20, Kind::Long, 0, MAX_MONEY),
    date("loanEnd", Base::Loan, 0x48),
    field("loanPlayingFee", Base::Loan, 0xcc, Kind::Long, 0, MAX_MONEY),
    field("loanIdleFee", Base::Loan, 0xd0, Kind::Long, 0, MAX_MONEY),
    // Loans with no fee to buy have -1 here, and then it is not shown.
    field("loanBuyFee", Base::Loan, 0xc0, Kind::Long, 0, MAX_MONEY),
];

/// The game keeps the borrower's share of the wage twice.
pub const LOAN_WAGE: &str = "loanWage";
pub const LOAN_WAGE_COPY: u64 = 0xd4;

pub fn field_named(key: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|field| field.key == key)
}

impl Field {
    pub fn address(&self, base: u64) -> u64 {
        base.wrapping_add_signed(self.offset)
    }

    /// None when the bytes make no sense for this field.
    pub fn read(&self, bytes: &[u8]) -> Option<i64> {
        let value = match self.kind {
            Kind::Byte => i64::from(*bytes.first()?),
            Kind::Word => i64::from(u16::from_le_bytes(bytes.try_into().ok()?)),
            Kind::Long => i64::from(i32::from_le_bytes(bytes.try_into().ok()?)),
            Kind::Date => {
                let (date, _) = Date::read(bytes, 0)?;
                i64::from(date.year) * DATE_YEAR + i64::from(date.day)
            }
            Kind::Bit(bit) => i64::from(bytes.first()? >> bit & 1),
            Kind::Place => i64::from(*bytes.first()?) + 1,
            Kind::Score => {
                let score = f32::from_le_bytes(bytes.try_into().ok()?);
                if !score.is_finite() {
                    return None;
                }
                (f64::from(score) * SCORE_SCALE).round() as i64
            }
            // The last byte is how opaque it is.
            Kind::Colour => i64::from(u32::from_le_bytes(bytes.try_into().ok()?) & 0xff_ffff),
        };
        (self.min..=self.max).contains(&value).then_some(value)
    }

    /// The bytes that store `value` in place of `old`.
    pub fn bytes(&self, value: i64, old: &[u8]) -> Option<Vec<u8>> {
        if !(self.min..=self.max).contains(&value) {
            return None;
        }
        Some(match self.kind {
            Kind::Byte => vec![u8::try_from(value).ok()?],
            Kind::Word => u16::try_from(value).ok()?.to_le_bytes().to_vec(),
            Kind::Long => i32::try_from(value).ok()?.to_le_bytes().to_vec(),
            Kind::Date => {
                let (year, day) = (value / DATE_YEAR, value % DATE_YEAR);
                let date = Date { year: year.try_into().ok()?, day: day.try_into().ok()? };
                if !date.is_valid() {
                    return None;
                }
                date.over(old.try_into().ok()?).to_vec()
            }
            Kind::Bit(bit) => vec![old.first()? & !(1 << bit) | u8::from(value == 1) << bit],
            Kind::Place => vec![u8::try_from(value - 1).ok()?],
            Kind::Score => ((value as f64 / SCORE_SCALE) as f32).to_le_bytes().to_vec(),
            Kind::Colour => {
                let mut bytes = u32::try_from(value).ok()?.to_le_bytes();
                bytes[3] = *old.last()?;
                bytes.to_vec()
            }
        })
    }
}

/// Values up to this are ratings. Higher ones, such as reputation and caps,
/// go up and down all the time.
const MAX_RATING: i64 = 100;

impl Field {
    /// What puts an edit back after the game changed the value again. A rating
    /// goes back to what it was. The others keep what the game added since.
    pub fn undone(&self, original: i64, applied: i64, live: i64) -> i64 {
        if self.max <= MAX_RATING {
            return original;
        }
        (original + live - applied).clamp(self.min, self.max)
    }

    /// Whether the game changes it a little by itself. Dates and agreed money
    /// only change when something new was agreed, and records when someone beats
    /// them, which then stays.
    pub fn drifts(&self) -> bool {
        !matches!(self.kind, Kind::Date | Kind::Colour | Kind::Bit(_)) && !matches!(self.base, Base::Contract | Base::Loan | Base::Record(_))
    }

    /// The change that puts this one back over what the game holds now.
    pub fn drifted_back(&self, change: &StateChange, live: &[u8]) -> Option<StateChange> {
        let value = self.undone(self.read(&change.original)?, self.read(&change.applied)?, self.read(live)?);
        let applied = self.bytes(value, live)?;
        Some(StateChange { address: change.address, original: live.to_vec(), applied, needs: Vec::new() })
    }
}

/// The numbers of the moves a player has.
pub fn moves(bits: u64) -> Vec<u8> {
    (0..64).filter(|&bit| bits & !UNNAMED_MOVES & (1 << bit) != 0).collect()
}

/// `bits` with these moves and no others, apart from those without a name.
pub fn with_moves(bits: u64, moves: &[u8]) -> Option<u64> {
    let mut new = bits & UNNAMED_MOVES;
    for &bit in moves {
        let bit = 1u64.checked_shl(bit.into()).filter(|bit| bit & UNNAMED_MOVES == 0)?;
        new |= bit;
    }
    Some(new)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Feeling {
    LikedClub,
    DislikedClub,
    LikedPerson,
    DislikedPerson,
}

const KIND_AT: usize = 10;
const TYPE_AT: usize = 11;
const REASON_AT: usize = 8;
const LEVEL_AT: usize = 12;
const LAST_AT: usize = ENTRY_LEN - 1;
const FEELINGS: [(Feeling, u8, u8); 4] = [
    (Feeling::LikedClub, 1, 3),
    (Feeling::DislikedClub, 1, 4),
    (Feeling::LikedPerson, 3, 1),
    (Feeling::DislikedPerson, 3, 2),
];
pub const MAX_LEVEL: u8 = 100;

impl Feeling {
    pub fn is_about_club(self) -> bool {
        matches!(self, Self::LikedClub | Self::DislikedClub)
    }

    /// Why someone likes a club or a person. The game shows no reason for
    /// disliking.
    fn allows(self, reason: u8) -> bool {
        match self {
            Self::LikedClub => (1..=4).contains(&reason),
            Self::LikedPerson => (5..=8).contains(&reason),
            Self::DislikedClub | Self::DislikedPerson => reason == 0,
        }
    }
}

/// A favourite or disliked club or person, among a person's statuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relation {
    pub feeling: Feeling,
    pub target: u64,
    pub reason: u8,
    pub level: u8,
}

impl Relation {
    pub fn read(entry: &Entry) -> Option<Self> {
        let bytes = &entry.0;
        let (feeling, _, _) =
            FEELINGS.iter().find(|(_, kind, of)| (bytes[KIND_AT], bytes[TYPE_AT]) == (*kind, *of))?;
        let target = u64::from_le_bytes(bytes[..8].try_into().ok()?);
        Some(Self { feeling: *feeling, target, reason: bytes[REASON_AT], level: bytes[LEVEL_AT] })
    }

    pub fn entry(self) -> Option<Entry> {
        if !self.feeling.allows(self.reason) || !(1..=MAX_LEVEL).contains(&self.level) {
            return None;
        }
        let (_, kind, of) = FEELINGS.iter().find(|(feeling, _, _)| *feeling == self.feeling)?;
        let mut bytes = [0; ENTRY_LEN];
        bytes[..8].copy_from_slice(&self.target.to_le_bytes());
        (bytes[REASON_AT], bytes[KIND_AT], bytes[TYPE_AT]) = (self.reason, *kind, *of);
        (bytes[LEVEL_AT], bytes[LAST_AT]) = (self.level, 0xff);
        Some(Entry(bytes))
    }
}

pub fn with_level(entry: &Entry, level: u8) -> Option<Entry> {
    let mut entry = *entry;
    entry.0[LEVEL_AT] = level;
    (1..=MAX_LEVEL).contains(&level).then_some(entry)
}

/// Whether two entries say the same thing about the same club or person,
/// apart from how strongly.
pub fn same_relation(a: &Entry, b: &Entry) -> bool {
    a.0[..8] == b.0[..8] && a.0[KIND_AT..=TYPE_AT] == b.0[KIND_AT..=TYPE_AT]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelationChange {
    /// Of the club or person it is about.
    pub target_id: u32,
    pub original: Option<Entry>,
    pub applied: Option<Entry>,
}

impl RelationChange {
    pub fn entry(&self) -> Option<&Entry> {
        self.applied.as_ref().or(self.original.as_ref())
    }

    /// The entries to take out and to add to put the first one back, given
    /// what the list has now. A strength the game changed since stays.
    pub fn undone(&self, live: &[Entry]) -> (Option<Entry>, Option<Entry>) {
        let now = self.entry().and_then(|entry| live.iter().find(|known| same_relation(known, entry)));
        match (self.original, self.applied) {
            (Some(original), None) if now.is_none() => (None, Some(original)),
            (None, Some(_)) => (now.copied(), None),
            (Some(original), Some(applied)) if now == Some(&applied) => (Some(applied), Some(original)),
            _ => (None, None),
        }
    }
}

/// What was changed about a person, besides ratings, contract and club.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonChange {
    pub states: Vec<StateChange>,
    pub relations: Vec<RelationChange>,
}

impl PersonChange {
    pub fn is_empty(&self) -> bool {
        self.states.is_empty() && self.relations.is_empty()
    }

    /// Keeps the first original of everything and what the last edit applied.
    pub fn record(&mut self, change: Self) {
        crate::condition::record(&mut self.states, change.states);
        for change in change.relations {
            let Some(entry) = change.entry().copied() else {
                continue;
            };
            let known = self
                .relations
                .iter_mut()
                .find(|known| known.entry().is_some_and(|known| same_relation(known, &entry)));
            match known {
                Some(first) => first.applied = change.applied,
                None => self.relations.push(change),
            }
        }
        self.relations.retain(|relation| relation.original != relation.applied);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn liked(level: u8) -> Entry {
        let feeling = Feeling::LikedPerson;
        Relation { feeling, target: 0x5500, reason: 6, level }.entry().unwrap()
    }

    #[test]
    fn has_each_field_once() {
        for (i, field) in FIELDS.iter().enumerate() {
            assert!(FIELDS[..i].iter().all(|other| other.key != field.key), "{}", field.key);
            assert_eq!(field_named(field.key), Some(field));
        }
        assert_eq!(field_named("nothing"), None);
    }

    #[test]
    fn stores_values_as_the_game_does() {
        let caps = field_named("caps").unwrap();
        assert_eq!(caps.read(&[52, 0]), Some(52));
        assert_eq!(caps.bytes(300, &[52, 0]), Some(vec![44, 1]));
        assert_eq!((caps.bytes(501, &[52, 0]), caps.bytes(-1, &[52, 0])), (None, None));
        let fee = field_named("loanBuyFee").unwrap();
        assert_eq!(fee.read(&[0xff; 4]), None);
        let attacking = field_named("attacking").unwrap();
        assert_eq!((attacking.address(0x1000), attacking.read(&[0])), (0x0f32, None));
    }

    #[test]
    fn puts_back_values_the_game_moved() {
        let undone = |key: &str, original, applied, live| {
            field_named(key).unwrap().undone(original, applied, live)
        };
        assert_eq!(undone("caps", 52, 99, 101), 54);
        assert_eq!(undone("worldReputation", 5861, 9000, 8989), 5850);
        assert_eq!(undone("worldReputation", 10, 9000, 8000), 1);
        assert_eq!(undone("ambition", 12, 20, 15), 12);
        assert!(!field_named("birth").unwrap().drifts() && !field_named("wage").unwrap().drifts());
    }

    #[test]
    fn keeps_the_bits_above_a_date() {
        let birth = field_named("birth").unwrap();
        let old = [0x13, 0x20, 0xca, 0x07];
        assert_eq!(birth.read(&old), Some(1_994_019));
        assert_eq!(birth.bytes(2_000_366, &old), Some(vec![0x6e, 0x21, 0xd0, 0x07]));
        assert_eq!(birth.bytes(2_000_000, &old), None);
        assert_eq!(birth.bytes(2_000_367, &old), None);
    }

    #[test]
    fn keeps_moves_without_a_name() {
        let bits = 1 << 48 | 1 << 38 | 1 << 32;
        assert_eq!(moves(bits), [32, 38]);
        assert_eq!(with_moves(bits, &[0, 63]), Some(1 << 48 | 1 << 63 | 1));
        assert_eq!((with_moves(bits, &[48]), with_moves(bits, &[64])), (None, None));
    }

    #[test]
    fn writes_the_relations_the_game_writes() {
        let entry = liked(100);
        assert_eq!(entry.0[8..], [6, 0, 3, 1, 100, 0, 0, 0xff]);
        let read = Relation::read(&entry).unwrap();
        assert_eq!((read.feeling, read.target, read.level), (Feeling::LikedPerson, 0x5500, 100));
        assert_eq!(Relation { reason: 1, ..read }.entry(), None);
        assert_eq!(Relation { level: 0, ..read }.entry(), None);
        let mut other = entry;
        other.0[TYPE_AT] = 25;
        assert_eq!(Relation::read(&other), None);
        assert_eq!(with_level(&entry, 40), Some(liked(40)));
        assert_eq!(with_level(&entry, 101), None);
    }

    #[test]
    fn puts_relations_back_as_they_were() {
        let change = |original, applied| RelationChange { target_id: 1, original, applied };
        let removed = change(Some(liked(50)), None);
        assert_eq!(removed.undone(&[]), (None, Some(liked(50))));
        // The game made it again by itself.
        assert_eq!(removed.undone(&[liked(10)]), (None, None));
        let added = change(None, Some(liked(50)));
        assert_eq!(added.undone(&[liked(45)]), (Some(liked(45)), None));
        assert_eq!(added.undone(&[]), (None, None));
        let raised = change(Some(liked(50)), Some(liked(90)));
        assert_eq!(raised.undone(&[liked(90)]), (Some(liked(90)), Some(liked(50))));
        assert_eq!(raised.undone(&[liked(80)]), (None, None));
    }

    #[test]
    fn keeps_the_first_relation_across_edits() {
        let change = |original, applied| PersonChange {
            relations: vec![RelationChange { target_id: 1, original, applied }],
            ..Default::default()
        };
        let mut known = PersonChange::default();
        known.record(change(Some(liked(50)), Some(liked(90))));
        known.record(change(Some(liked(90)), None));
        assert_eq!(known, change(Some(liked(50)), None));
        known.record(change(None, Some(liked(50))));
        assert!(known.is_empty());
    }
}
