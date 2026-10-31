use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::{Index, SaveError};

pub const POSITION_COUNT: usize = 15;
pub const ATTRIBUTE_COUNT: usize = 54;
pub const PERSONALITY_COUNT: usize = 8;

const BLOCK_LEN: usize = POSITION_COUNT + ATTRIBUTE_COUNT;
const ABILITY_OFFSET: usize = 24;
const MAX_ABILITY: u16 = 200;
const MAX_POSITION_RATING: u8 = 20;
const NATURAL_RATING: u8 = 15;
const MAX_ATTRIBUTE: u8 = 100;
const MIN_HIGH_ATTRIBUTES: usize = 30;
const HIGH_ATTRIBUTE: u8 = 20;
/// The person header follows the block; star players sit about 1 KB later.
const MAX_HEADER_GAP: usize = 16 * 1024;
const NO_NAME: u32 = u32::MAX;
const MAX_NAME_LEN: usize = 80;
const NAME_TABLES: usize = 3;
const MIN_TABLE_ENTRIES: usize = 1000;
const MAX_TABLE_NAME_LEN: u32 = 64;
const MIN_PLAYERS: usize = 1000;
/// Personality follows the birth date, after nationality and similar fields.
const PERSONALITY_OFFSET: usize = 18;
/// Every person header sits this far after an unset date. Without this
/// check, runs of zeros followed by any date look like a header.
const HEADER_MARKER_OFFSET: usize = 25;
/// Day 1 of 1900, how the game stores a date that is not set.
const NULL_DATE: u32 = 0x076c_0001;
/// Id 0 in the name tables is a placeholder, never a real name.
const PLACEHOLDER_NAME: u32 = 0;
/// Marker the game stores for players it shows as not for sale.
const NOT_FOR_SALE: u32 = 300_000_000;
const EURO_RECORD: &[u8] = b"\x0d\0\0\0European Euro\x04\0\0\0Euro\0\0\0\0\x03\0\0\0\xe2\x82\xac";
const EURO_RATE_RANGE: std::ops::Range<f32> = 0.5..3.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub birth_year: u16,
    pub current_ability: u16,
    pub potential_ability: u16,
    pub positions: [u8; POSITION_COUNT],
    /// Stored on the game's internal 5 to 100 scale.
    pub attributes: [u8; ATTRIBUTE_COUNT],
    /// Stored on the 1 to 20 scale.
    pub personality: [u8; PERSONALITY_COUNT],
    pub value_euros: Option<u32>,
    pub not_for_sale: bool,
}

/// Reads the player database without changing the save.
pub fn read_players(path: &Path) -> Result<Vec<Player>, SaveError> {
    let mut reader = BufReader::new(File::open(path)?);
    let index = Index::read(&mut reader)?;
    let entry = index
        .find("game_db", ".dat")
        .ok_or(SaveError::UnknownFormat("game_db block"))?;
    let db = index.read_block(&mut reader, entry)?;
    let players = parse_players(&db);
    if players.len() < MIN_PLAYERS {
        return Err(SaveError::UnknownFormat("player records"));
    }
    Ok(players)
}

pub(crate) fn parse_players(db: &[u8]) -> Vec<Player> {
    let tables = name_tables(db);
    let blocks = find_blocks(db);
    let euro_rate = find_euro_rate(db);
    blocks
        .iter()
        .enumerate()
        .filter_map(|(i, &block)| {
            let limit = blocks.get(i + 1).copied().unwrap_or(db.len());
            read_player(db, block, limit, &tables, euro_rate)
        })
        .collect()
}

struct NameTable {
    names: Vec<(usize, usize)>,
}

impl NameTable {
    fn get<'a>(&self, db: &'a [u8], id: u32) -> Option<&'a str> {
        let &(start, len) = self.names.get(id as usize)?;
        std::str::from_utf8(&db[start..start + len]).ok()
    }

    fn contains(&self, id: u32) -> bool {
        (id as usize) < self.names.len()
    }
}

fn read_u32(db: &[u8], pos: usize) -> Option<u32> {
    Some(u32::from_le_bytes(db.get(pos..pos + 4)?.try_into().ok()?))
}

fn read_u16(db: &[u8], pos: usize) -> Option<u16> {
    Some(u16::from_le_bytes(db.get(pos..pos + 2)?.try_into().ok()?))
}

/// Tables are chains of `u32 id, u32 len, utf8`, with ids counting up from 0.
fn walk_table(db: &[u8], start: usize) -> NameTable {
    let mut names = Vec::new();
    let mut pos = start;
    while let (Some(id), Some(len)) = (read_u32(db, pos), read_u32(db, pos + 4)) {
        if id as usize != names.len() || len == 0 || len > MAX_TABLE_NAME_LEN {
            break;
        }
        let text = pos + 8;
        let end = text + len as usize;
        match db.get(text..end) {
            Some(bytes) if std::str::from_utf8(bytes).is_ok() => names.push((text, len as usize)),
            _ => break,
        }
        pos = end;
    }
    NameTable { names }
}

fn name_tables(db: &[u8]) -> Vec<NameTable> {
    let mut tables = Vec::new();
    let mut pos = 0;
    while pos + 8 < db.len() && tables.len() < NAME_TABLES {
        if db[pos] == 0 && read_u32(db, pos) == Some(0) {
            let table = walk_table(db, pos);
            if table.names.len() >= MIN_TABLE_ENTRIES {
                let &(start, len) = table.names.last().unwrap_or(&(pos, 0));
                pos = start + len;
                tables.push(table);
                continue;
            }
        }
        pos += 1;
    }
    tables
}

fn in_block_range(byte: u8) -> bool {
    (1..=MAX_ATTRIBUTE).contains(&byte)
}

fn find_blocks(db: &[u8]) -> Vec<usize> {
    let mut blocks = Vec::new();
    let mut pos = ABILITY_OFFSET;
    while pos < db.len() {
        if !in_block_range(db[pos]) {
            pos += 1;
            continue;
        }
        let start = pos;
        while pos < db.len() && in_block_range(db[pos]) {
            pos += 1;
        }
        let mut candidate = start;
        while candidate + BLOCK_LEN <= pos {
            if is_block(db, candidate) {
                blocks.push(candidate);
                candidate += BLOCK_LEN;
            } else {
                candidate += 1;
            }
        }
    }
    blocks
}

fn abilities(db: &[u8], block: usize) -> Option<(u16, u16)> {
    let pos = block.checked_sub(ABILITY_OFFSET)?;
    Some((read_u16(db, pos)?, read_u16(db, pos + 2)?))
}

fn is_block(db: &[u8], block: usize) -> bool {
    let positions = &db[block..block + POSITION_COUNT];
    let attributes = &db[block + POSITION_COUNT..block + BLOCK_LEN];
    let valid_positions = positions.iter().all(|r| (1..=MAX_POSITION_RATING).contains(r))
        && positions.iter().any(|&r| r >= NATURAL_RATING);
    let high = attributes.iter().filter(|&&a| a > HIGH_ATTRIBUTE).count();
    let valid_abilities = abilities(db, block)
        .is_some_and(|(ca, pa)| ca >= 1 && ca <= pa && pa <= MAX_ABILITY);
    valid_positions && high >= MIN_HIGH_ATTRIBUTES && valid_abilities
}

struct Header {
    first: u32,
    last: u32,
    common: u32,
    full_name: Option<String>,
    birth_year: u16,
    personality: [u8; PERSONALITY_COUNT],
}

/// `u32 first, 0, u32 last, 0, u32 common, 0, u32 len, name, u16 day, u16 year`.
fn read_header(db: &[u8], pos: usize, tables: &[NameTable]) -> Option<Header> {
    if read_u32(db, pos.checked_sub(HEADER_MARKER_OFFSET)?) != Some(NULL_DATE) {
        return None;
    }
    if db.get(pos + 4) != Some(&0) || db.get(pos + 9) != Some(&0) || db.get(pos + 14) != Some(&0) {
        return None;
    }
    let (first, last, common) = (read_u32(db, pos)?, read_u32(db, pos + 5)?, read_u32(db, pos + 10)?);
    if first == PLACEHOLDER_NAME || last == PLACEHOLDER_NAME || common == PLACEHOLDER_NAME {
        return None;
    }
    if !tables[0].contains(first)
        || !tables[1].contains(last)
        || (common != NO_NAME && !tables[2].contains(common))
    {
        return None;
    }
    let len = read_u32(db, pos + 15)? as usize;
    if len > MAX_NAME_LEN {
        return None;
    }
    let name_end = pos + 19 + len;
    let full_name = std::str::from_utf8(db.get(pos + 19..name_end)?).ok()?;
    let (day, birth_year) = (read_u16(db, name_end)?, read_u16(db, name_end + 2)?);
    if !(1..=366).contains(&day) || !(1900..=2030).contains(&birth_year) {
        return None;
    }
    let full_name = (!full_name.is_empty()).then(|| full_name.to_string());
    let personality_start = name_end + 4 + PERSONALITY_OFFSET;
    let personality = db
        .get(personality_start..personality_start + PERSONALITY_COUNT)?
        .try_into()
        .ok()?;
    Some(Header { first, last, common, full_name, birth_year, personality })
}

fn display_name(db: &[u8], header: &Header, tables: &[NameTable]) -> Option<String> {
    if header.common != NO_NAME {
        return tables[2].get(db, header.common).map(str::to_string);
    }
    let first = tables[0].get(db, header.first);
    let last = tables[1].get(db, header.last);
    match (first, last) {
        (Some(first), Some(last)) => Some(format!("{first} {last}")),
        _ => header.full_name.clone(),
    }
}

/// The currency table stores each rate as a float after the currency symbol.
fn find_euro_rate(db: &[u8]) -> Option<f32> {
    let start = db.windows(EURO_RECORD.len()).position(|w| w == EURO_RECORD)?;
    let rate = db.get(start + EURO_RECORD.len()..start + EURO_RECORD.len() + 4)?;
    let rate = f32::from_le_bytes(rate.try_into().ok()?);
    EURO_RATE_RANGE.contains(&rate).then_some(rate)
}

fn value_in_euros(raw_value: u32, euro_rate: Option<f32>) -> Option<u32> {
    if raw_value == 0 || raw_value >= NOT_FOR_SALE {
        return None;
    }
    euro_rate.map(|rate| (f64::from(raw_value) * f64::from(rate)).round() as u32)
}

fn read_player(
    db: &[u8],
    block: usize,
    limit: usize,
    tables: &[NameTable],
    euro_rate: Option<f32>,
) -> Option<Player> {
    if tables.len() < NAME_TABLES {
        return None;
    }
    let (current_ability, potential_ability) = abilities(db, block)?;
    let scan_start = block + BLOCK_LEN;
    let scan_end = limit.min(scan_start + MAX_HEADER_GAP);
    let header = (scan_start..scan_end).find_map(|pos| read_header(db, pos, tables))?;
    let raw_value = read_u32(db, block + BLOCK_LEN)?;
    Some(Player {
        name: display_name(db, &header, tables)?,
        birth_year: header.birth_year,
        current_ability,
        potential_ability,
        positions: db[block..block + POSITION_COUNT].try_into().ok()?,
        attributes: db[block + POSITION_COUNT..block + BLOCK_LEN].try_into().ok()?,
        personality: header.personality,
        value_euros: value_in_euros(raw_value, euro_rate),
        not_for_sale: raw_value == NOT_FOR_SALE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(names: &[&str]) -> Vec<u8> {
        let mut out = Vec::new();
        for i in 0..MIN_TABLE_ENTRIES {
            let name = names.get(i).copied().unwrap_or("Filler");
            out.extend((i as u32).to_le_bytes());
            out.extend((name.len() as u32).to_le_bytes());
            out.extend(name.as_bytes());
        }
        out.extend([0xff; 8]);
        out
    }

    fn player_record(ca: u16, pa: u16, common: u32) -> Vec<u8> {
        valued_record(ca, pa, common, 1_000_000)
    }

    fn valued_record(ca: u16, pa: u16, common: u32, raw_value: u32) -> Vec<u8> {
        let mut out = vec![0xee; 8];
        out.extend(ca.to_le_bytes());
        out.extend(pa.to_le_bytes());
        out.extend([0xee; 20]);
        out.extend([20, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]);
        out.extend(std::iter::repeat_n(50u8, ATTRIBUTE_COUNT));
        out.extend(raw_value.to_le_bytes());
        out.extend([0xee; 36]);
        out.extend(0u32.to_le_bytes());
        out.push(0);
        out.extend(0u32.to_le_bytes());
        out.push(0);
        out.extend(0u32.to_le_bytes());
        out.push(0);
        out.extend(0u32.to_le_bytes());
        out.extend(213u16.to_le_bytes());
        out.extend(2001u16.to_le_bytes());
        out.extend([0xee; 8]);
        out.extend(NULL_DATE.to_le_bytes());
        out.extend([0xee; HEADER_MARKER_OFFSET - 4]);
        out.extend(1u32.to_le_bytes());
        out.push(0);
        out.extend(2u32.to_le_bytes());
        out.push(0);
        out.extend(common.to_le_bytes());
        out.push(0);
        out.extend(0u32.to_le_bytes());
        out.extend(213u16.to_le_bytes());
        out.extend(2001u16.to_le_bytes());
        out.extend([0xee; PERSONALITY_OFFSET]);
        out.extend([8, 13, 17, 8, 15, 15, 8, 9]);
        out
    }

    fn database(records: &[Vec<u8>]) -> Vec<u8> {
        let mut db = vec![0xee; 16];
        db.extend(table(&["Filler", "Anatolii"]));
        db.extend(table(&["Filler", "Filler", "Trubin"]));
        db.extend(table(&["Filler", "Otamendi"]));
        db.extend(EURO_RECORD);
        db.extend(1.5f32.to_le_bytes());
        records.iter().for_each(|record| db.extend(record));
        db
    }

    #[test]
    fn links_a_block_to_the_person_after_it() {
        let players = parse_players(&database(&[player_record(146, 155, NO_NAME)]));
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].name, "Anatolii Trubin");
        assert_eq!(players[0].birth_year, 2001);
        assert_eq!((players[0].current_ability, players[0].potential_ability), (146, 155));
        assert_eq!(players[0].positions[0], 20);
        assert_eq!(players[0].personality[4], 15);
    }

    #[test]
    fn prefers_the_common_name() {
        let players = parse_players(&database(&[player_record(138, 159, 1)]));
        assert_eq!(players[0].name, "Otamendi");
    }

    #[test]
    fn ignores_zeros_followed_by_a_date() {
        let mut record = vec![0xee; 8];
        record.extend(player_record(146, 155, NO_NAME));
        let players = parse_players(&database(&[record]));
        assert_eq!(players[0].name, "Anatolii Trubin");
    }

    #[test]
    fn converts_the_value_to_euros() {
        let players = parse_players(&database(&[player_record(146, 155, NO_NAME)]));
        assert_eq!(players[0].value_euros, Some(1_500_000));
        assert!(!players[0].not_for_sale);
    }

    #[test]
    fn recognises_players_not_for_sale_and_unset_values() {
        let not_for_sale = parse_players(&database(&[valued_record(138, 159, 1, NOT_FOR_SALE)]));
        assert_eq!(not_for_sale[0].value_euros, None);
        assert!(not_for_sale[0].not_for_sale);
        for unset in [0, u32::MAX] {
            let players = parse_players(&database(&[valued_record(138, 159, 1, unset)]));
            assert_eq!(players[0].value_euros, None);
        }
    }

    #[test]
    fn ignores_impossible_abilities() {
        let players = parse_players(&database(&[player_record(190, 120, NO_NAME)]));
        assert!(players.is_empty());
    }
}
