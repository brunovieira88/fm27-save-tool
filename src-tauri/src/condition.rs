//! A player's fitness, morale, injuries, bans and complaints in the running
//! game. Everything here is changed as the game's own editing actions do it,
//! by writing over what is there: nothing needs memory from the game.

use serde::{Deserialize, Serialize};

use crate::contract::{Date, Write};

/// Counted from the player's position ratings: match sharpness, fatigue and
/// condition, two bytes each.
pub const FITNESS_OFFSET: u64 = 264;
pub const FITNESS_LEN: usize = 6;
pub const MORALE_OFFSET: u64 = 284;
/// Counted back from the position ratings: the injuries and bans, or 0.
pub const RECORD_BACK_OFFSET: u64 = 88;
/// The begin and end of the injuries, and later those of the bans.
pub const INJURIES_OFFSET: u64 = 0;
pub const BANS_OFFSET: u64 = 24;
pub const MAX_RECORDS: u64 = 64;
/// Marks of the person, further along for players who are also staff.
pub const MARKS_OFFSET: u64 = 618;
/// Lets the morale take any value, whatever the personality.
const FREE_MORALE: u8 = 0x40;

/// Counted from a contract: the reasons to be unhappy, and how content the
/// player is with the club.
pub const REASONS_OFFSET: usize = 0x30;
pub const CONTENT_OFFSET: u64 = 0x5a;
/// The reasons are a ring of pointers, with the count and the first one.
pub const REASONS_LEN: usize = 0x60;
const MAX_REASONS: usize = 10;
const FIRST_REASON_AT: usize = 0x58;
/// In a reason: when it started and when it ended.
pub const REASON_DATES_LEN: usize = 8;
/// The game's empty date, day 1 of 1900.
const NO_DAY: u16 = 1;
const NO_YEAR: u16 = 1900;
const DAY_BITS: u16 = 0x1ff;

/// Condition and sharpness go up to this.
const FULL: i16 = 10_000;
const RESTED: i16 = -500;
pub const MAX_MORALE: u8 = 20;
/// Percentages the editor accepts. The game keeps nobody much below them.
const CONDITION: std::ops::RangeInclusive<u8> = 10..=100;
const SHARPNESS: std::ops::RangeInclusive<u8> = 35..=100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fitness {
    pub sharpness: i16,
    pub fatigue: i16,
    pub condition: i16,
}

impl Fitness {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let at = |i: usize| Some(i16::from_le_bytes([*bytes.get(i)?, *bytes.get(i + 1)?]));
        let fitness = Self { sharpness: at(0)?, fatigue: at(2)?, condition: at(4)? };
        let known = |value: i16| (0..=FULL).contains(&value);
        (known(fitness.sharpness) && known(fitness.condition)).then_some(fitness)
    }

    pub fn bytes(self) -> [u8; FITNESS_LEN] {
        let [a, b, c] = [self.sharpness, self.fatigue, self.condition].map(i16::to_le_bytes);
        [a[0], a[1], b[0], b[1], c[0], c[1]]
    }

    /// What the game gives someone whose injuries it takes away.
    pub fn healed() -> Self {
        Self { sharpness: FULL, fatigue: RESTED, condition: FULL }
    }
}

pub fn percent(value: i16) -> u8 {
    u8::try_from((i32::from(value) + 50) / 100).unwrap_or(0)
}

/// What the editor shows of a player's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shown {
    pub condition: u8,
    pub sharpness: u8,
    pub morale: u8,
    pub injured: bool,
    pub banned: bool,
    pub unhappy: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StateEdit {
    /// What the editor showed, so that nothing else is written over.
    pub before: Shown,
    pub after: Shown,
}

impl StateEdit {
    /// Injuries, bans and complaints can only be taken away.
    pub fn is_valid(&self) -> bool {
        let (before, after) = (&self.before, &self.after);
        (before.condition == after.condition || CONDITION.contains(&after.condition))
            && (before.sharpness == after.sharpness || SHARPNESS.contains(&after.sharpness))
            && (before.morale == after.morale || (1..=MAX_MORALE).contains(&after.morale))
            && (before.injured || !after.injured)
            && (before.banned || !after.banned)
            && (before.unhappy || !after.unhappy)
    }

    pub fn fitness(&self, live: Fitness) -> Fitness {
        let (before, after) = (&self.before, &self.after);
        let healed = before.injured && !after.injured;
        let mut fitness = if healed { Fitness::healed() } else { live };
        if before.condition != after.condition {
            fitness.condition = i16::from(after.condition) * 100;
        }
        if before.sharpness != after.sharpness {
            fitness.sharpness = i16::from(after.sharpness) * 100;
        }
        fitness
    }
}

pub fn free_morale(marks: u8) -> u8 {
    marks | FREE_MORALE
}

/// The addresses of a contract's reasons, in order.
pub fn reasons(ring: &[u8]) -> Option<Vec<u64>> {
    let count = usize::from(*ring.first()?);
    let first = usize::from(*ring.get(FIRST_REASON_AT)?);
    if count > MAX_REASONS || first >= MAX_REASONS {
        return None;
    }
    (0..count)
        .map(|i| {
            let at = 8 + (first + i) % MAX_REASONS * 8;
            Some(u64::from_le_bytes(ring.get(at..at + 8)?.try_into().ok()?))
        })
        .collect()
}

fn date(bytes: &[u8]) -> (u16, u16) {
    let word = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
    (word(2), word(0) & DAY_BITS)
}

/// The date that ends an open reason, or none if it ended already. It never
/// ends before it started, even when the open save is older than the game.
pub fn closing_date(dates: &[u8], today: Option<Date>) -> Option<[u8; 4]> {
    if dates.len() != REASON_DATES_LEN || date(&dates[4..]) != (NO_YEAR, NO_DAY) {
        return None;
    }
    let started = date(dates);
    let (year, day) = today.map_or(started, |today| started.max((today.year, today.day)));
    let (day, year) = (day.to_le_bytes(), year.to_le_bytes());
    Some([day[0], day[1], year[0], year[1]])
}

/// How content the player is once nothing is left to complain about: the
/// game keeps the value inside a range that depends on the morale.
pub fn content_after(content: i8, morale: u8) -> i8 {
    let (low, high) = match morale {
        18.. => (80, 100),
        15..=17 => (60, 80),
        13..=14 => (40, 60),
        11..=12 => (20, 40),
        _ => (-20, 20),
    };
    content.clamp(low, high)
}

/// Bytes the editor wrote over, kept to put them back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateChange {
    pub address: u64,
    pub original: Vec<u8>,
    pub applied: Vec<u8>,
    /// Memory that must be as it was for the original to mean anything, such
    /// as the list whose end this is. The game may change a value without one
    /// at any time, and then its own value stays.
    pub needs: Vec<(u64, Vec<u8>)>,
}

impl StateChange {
    pub fn write(&self) -> Write {
        Write::new(self.address, &self.original, &self.applied)
    }

    pub fn is_firm(&self) -> bool {
        !self.needs.is_empty()
    }
}

/// Keeps the first original of each address and what the last edit applied.
/// Where the game changed something firm in between, the old one is lost.
pub fn record(known: &mut Vec<StateChange>, changes: Vec<StateChange>) {
    for change in changes {
        match known.iter_mut().find(|known| known.address == change.address) {
            Some(first) if first.is_firm() && first.applied != change.original => *first = change,
            Some(first) => first.applied = change.applied,
            None => known.push(change),
        }
    }
    known.retain(|change| change.original != change.applied);
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Date = Date { year: 2029, day: 249 };
    const SHOWN: Shown = Shown {
        condition: 71,
        sharpness: 92,
        morale: 8,
        injured: true,
        banned: false,
        unhappy: true,
    };

    fn dates(start: (u16, u16), end: (u16, u16)) -> Vec<u8> {
        [start.1, start.0, end.1, end.0].iter().flat_map(|word| word.to_le_bytes()).collect()
    }

    #[test]
    fn reads_the_fitness_of_a_player_in_the_game() {
        let bytes = [0x04, 0x24, 0x5b, 0xff, 0x04, 0x21];
        let fitness = Fitness::read(&bytes).unwrap();
        assert_eq!(fitness, Fitness { sharpness: 9220, fatigue: -165, condition: 8452 });
        assert_eq!(fitness.bytes(), bytes);
        assert_eq!((percent(fitness.sharpness), percent(fitness.condition)), (92, 85));
        assert_eq!(Fitness::read(&[0xff; FITNESS_LEN]), None);
    }

    #[test]
    fn healing_rests_the_player_and_keeps_chosen_values() {
        let live = Fitness { sharpness: 9200, fatigue: 40, condition: 7120 };
        let mut edit = StateEdit { before: SHOWN, after: SHOWN };
        assert_eq!(edit.fitness(live), live);
        edit.after.condition = 90;
        assert_eq!(edit.fitness(live), Fitness { condition: 9000, ..live });
        edit.after.injured = false;
        assert_eq!(edit.fitness(live), Fitness { condition: 9000, ..Fitness::healed() });
    }

    #[test]
    fn refuses_values_the_game_does_not_use_and_new_injuries() {
        let edit = |change: fn(&mut Shown)| {
            let mut after = SHOWN;
            change(&mut after);
            StateEdit { before: SHOWN, after }.is_valid()
        };
        assert!(edit(|_| {}));
        assert!(edit(|s| (s.morale, s.condition, s.injured) = (20, 100, false)));
        assert!(!edit(|s| s.morale = 0));
        assert!(!edit(|s| s.morale = 21));
        assert!(!edit(|s| s.condition = 101));
        assert!(!edit(|s| s.sharpness = 34));
        assert!(!edit(|s| s.banned = true));
    }

    #[test]
    fn follows_the_ring_of_reasons() {
        let mut ring = vec![0; REASONS_LEN];
        (ring[0], ring[FIRST_REASON_AT]) = (2, 9);
        ring[8..16].copy_from_slice(&7u64.to_le_bytes());
        ring[80..88].copy_from_slice(&5u64.to_le_bytes());
        assert_eq!(reasons(&ring), Some(vec![5, 7]));
        ring[0] = 11;
        assert_eq!(reasons(&ring), None);
    }

    #[test]
    fn ends_only_open_reasons_and_never_before_they_start() {
        let end = |bytes: &[u8]| closing_date(bytes, Some(TODAY)).map(|end| date(&end));
        assert_eq!(end(&dates((2029, 231), (1900, 1))), Some((2029, 249)));
        assert_eq!(end(&dates((2029, 260), (1900, 1))), Some((2029, 260)));
        assert_eq!(end(&dates((2028, 10), (2028, 34))), None);
        assert_eq!(
            closing_date(&dates((2029, 231), (1900, 1)), None).map(|end| date(&end)),
            Some((2029, 231))
        );
    }

    #[test]
    fn contentment_follows_the_morale() {
        assert_eq!(content_after(-54, 20), 80);
        assert_eq!(content_after(-54, 16), 60);
        assert_eq!(content_after(95, 13), 60);
        assert_eq!(content_after(-54, 8), -20);
    }

    #[test]
    fn records_the_first_original() {
        let change = |original: u8, applied: u8, firm: bool| StateChange {
            address: 1,
            original: vec![original],
            applied: vec![applied],
            needs: if firm { vec![(2, vec![0])] } else { Vec::new() },
        };
        let mut known = Vec::new();
        record(&mut known, vec![change(8, 20, false)]);
        record(&mut known, vec![change(18, 15, false)]);
        assert_eq!(known, [change(8, 15, false)]);
        record(&mut known, vec![change(15, 8, false)]);
        assert!(known.is_empty());
        record(&mut known, vec![change(3, 1, true)]);
        record(&mut known, vec![change(2, 1, true)]);
        assert_eq!(known, [change(2, 1, true)]);
    }
}
