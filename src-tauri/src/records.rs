//! The records of a club, a national team or a competition. The game keeps
//! them one after the other in a block, each with a number for what it is.

use crate::person::{field, Base, Field, Kind};

/// Counted from the crowd of a club or a national team.
pub const BLOCK_OFFSET: u64 = 0x50;
/// From a competition to its season, its numbers and its records.
pub const COMPETITION_CHAIN: [u64; 3] = [0xb0, 0x378, 0x1248];
/// The first record, counted from the block.
pub const FIRST: u64 = 8;
/// What every record starts with: its class, whether it is from before the
/// career, and its number.
pub const HEAD_LEN: usize = 16;

/// How long the record of each number is.
const fn len(code: u8) -> Option<u64> {
    Some(match code {
        27 | 28 | 45 | 46 => 0x18,
        3..=12 | 16 | 38 | 39 | 47 | 55..=60 | 62..=67 => 0x20,
        1 | 2 | 21..=26 | 33..=37 | 61 => 0x28,
        29 | 30 | 43 | 44 => 0x30,
        17..=20 => 0x38,
        13..=15 | 52..=54 => 0x40,
        31 | 32 | 40..=42 | 48..=51 => 0x48,
        _ => return None,
    })
}

/// The number and the length of the record that starts with `head`.
pub fn read_head(head: &[u8]) -> Option<(u8, u64)> {
    let (&old, &code) = (head.get(8)?, head.get(9)?);
    if old > 1 || head.get(10..HEAD_LEN)?.iter().any(|&byte| byte != 0) {
        return None;
    }
    Some((code, len(code)?))
}

const MAX_CROWD: i64 = 200_000;
const MAX_MONEY: i64 = 1_000_000_000;

// A record nobody holds yet has a value above the most it can be, or -1, and
// then it is not shown.
const fn record(key: &'static str, code: u8, offset: i64, kind: Kind, max: i64) -> Field {
    field(key, Base::Record(code), offset, kind, 0, max)
}

const fn crowd(key: &'static str, code: u8, offset: i64) -> Field {
    record(key, code, offset, Kind::Long, MAX_CROWD)
}

const fn money(key: &'static str, code: u8, offset: i64) -> Field {
    record(key, code, offset, Kind::Long, MAX_MONEY)
}

const fn goals(key: &'static str, code: u8, offset: i64) -> Field {
    record(key, code, offset, Kind::Byte, 99)
}

const fn games(key: &'static str, code: u8, offset: i64) -> Field {
    record(key, code, offset, Kind::Byte, 200)
}

const fn run(key: &'static str, code: u8) -> Field {
    record(key, code, 0x10, Kind::Long, 500)
}

const fn season(key: &'static str, code: u8, offset: i64) -> Field {
    record(key, code, offset, Kind::Word, 500)
}

pub const FIELDS: &[Field] = &[
    record("record1", 1, 0x22, Kind::Place, 100),
    record("record2", 2, 0x22, Kind::Place, 100),
    season("record3", 3, 0x18),
    season("record4", 4, 0x18),
    games("record5", 5, 0x1a),
    games("record6", 6, 0x1a),
    season("record7", 7, 0x1a),
    season("record8", 8, 0x1a),
    games("record9", 9, 0x1a),
    games("record10", 10, 0x1a),
    games("record11", 11, 0x1a),
    games("record12", 12, 0x1a),
    crowd("record13", 13, 0x38),
    money("record14", 14, 0x38),
    crowd("record15", 15, 0x38),
    crowd("record16", 16, 0x18),
    goals("record17a", 17, 0x30),
    goals("record17b", 17, 0x31),
    goals("record18a", 18, 0x30),
    goals("record18b", 18, 0x31),
    goals("record19a", 19, 0x30),
    goals("record19b", 19, 0x31),
    goals("record20a", 20, 0x30),
    goals("record20b", 20, 0x31),
    run("record21", 21),
    run("record22", 22),
    run("record23", 23),
    run("record24", 24),
    run("record25", 25),
    run("record26", 26),
    record("record27", 27, 0x12, Kind::Word, 250),
    record("record28", 28, 0x12, Kind::Word, 250),
    games("record29", 29, 0x2b),
    games("record30", 30, 0x2b),
    goals("record31", 31, 0x40),
    goals("record32", 32, 0x40),
    games("record33", 33, 0x22),
    games("record34", 34, 0x22),
    record("record35", 35, 0x20, Kind::Score, 1000),
    games("record36", 36, 0x22),
    season("record37a", 37, 0x22),
    games("record37b", 37, 0x24),
    record("record38", 38, 0x18, Kind::Long, 5000),
    record("record39", 39, 0x18, Kind::Long, 5000),
    record("record42", 42, 0x40, Kind::Word, 1000),
    money("record43", 43, 0x14),
    money("record44", 44, 0x14),
    money("record45", 45, 0x10),
    money("record46", 46, 0x10),
    record("record48", 48, 0x40, Kind::Word, 1000),
    record("record49", 49, 0x40, Kind::Long, 7200),
    money("record52", 52, 0x14),
    money("record53", 53, 0x14),
    money("record54", 54, 0x14),
    record("record55", 55, 0x18, Kind::Long, 1000),
    season("record56", 56, 0x1a),
    season("record58", 58, 0x1a),
    crowd("record59", 59, 0x18),
    crowd("record60", 60, 0x18),
    season("record61a", 61, 0x22),
    games("record61b", 61, 0x24),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_value_inside_its_record() {
        for (i, field) in FIELDS.iter().enumerate() {
            let Base::Record(code) = field.base else { panic!("{}", field.key) };
            let end = field.offset as u64 + field.kind.len() as u64;
            assert!(field.offset >= HEAD_LEN as i64 && Some(end) <= len(code), "{}", field.key);
            assert!(field.key.starts_with(&format!("record{code}")) && !field.drifts());
            assert!(FIELDS[..i].iter().all(|other| other.key != field.key));
        }
    }

    #[test]
    fn tells_a_record_from_what_follows_the_block() {
        let head = |old: u8, code: u8, rest: u8| {
            let mut head = vec![0x10; HEAD_LEN];
            head[8..].copy_from_slice(&[old, code, 0, 0, 0, 0, 0, rest]);
            head
        };
        assert_eq!(read_head(&head(1, 13, 0)), Some((13, 0x40)));
        assert_eq!(read_head(&head(0, 46, 0)), Some((46, 0x18)));
        for wrong in [head(2, 13, 0), head(0, 0, 0), head(0, 68, 0), head(0, 13, 1), Vec::new()] {
            assert_eq!(read_head(&wrong), None);
        }
    }

    #[test]
    fn stores_places_and_ratings_as_the_game_does() {
        let named = |key: &str| FIELDS.iter().find(|field| field.key == key).unwrap();
        assert_eq!((named("record1").read(&[0]), named("record1").read(&[0xff])), (Some(1), None));
        assert_eq!(named("record2").bytes(16, &[0]), Some(vec![15]));
        assert_eq!(named("record2").bytes(0, &[0]), None);
        let rating = named("record35");
        assert_eq!(rating.read(&7.43f32.to_le_bytes()), Some(743));
        assert_eq!((rating.read(&(-1f32).to_le_bytes()), rating.read(&f32::NAN.to_le_bytes())), (None, None));
        assert_eq!(rating.bytes(912, &[0; 4]), Some(9.12f32.to_le_bytes().to_vec()));
    }
}
