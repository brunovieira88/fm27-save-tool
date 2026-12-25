use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::clubs::read_clubs;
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
/// Every person header sits this far after a date, unset for nearly everyone.
/// Without this check, runs of zeros followed by any date look like a header.
const HEADER_MARKER_OFFSET: usize = 25;
/// Day 1 of 1900, how the game stores a date that is not set.
const NULL_DATE: u32 = 0x076c_0001;
/// Id 0 in the name tables is a placeholder, never a real name.
const PLACEHOLDER_NAME: u32 = 0;
/// Marker the game stores for players it shows as not for sale.
const NOT_FOR_SALE: u32 = 300_000_000;
const EURO_RECORD: &[u8] = b"\x0d\0\0\0European Euro\x04\0\0\0Euro\0\0\0\0\x03\0\0\0\xe2\x82\xac";
const EURO_RATE_RANGE: std::ops::Range<f32> = 0.5..3.0;
/// Fields counted from the end of the attributes.
const JOINED_OFFSET: usize = 5;
const HEIGHT_OFFSET: usize = 28;
const HEIGHT_RANGE: std::ops::RangeInclusive<u16> = 140..=220;
/// The club id sits just before the player's ability block.
const CLUB_OFFSET: usize = 8;
/// Nationality follows the birth date.
const NATION_OFFSET: usize = 10;
/// A contract starts after eight 0xff bytes: end date, then these offsets.
const CONTRACT_MARKER: &[u8] = &[0xff; 8];
const CONTRACT_CLUB_OFFSET: usize = 47;
const CONTRACT_WAGE_OFFSET: usize = 55;
const MAX_WAGE: u32 = 20_000_000;
/// Every person's record ends with `u32 flags, u32, u32 id, u32 uid, u32 uid`,
/// and the next person's record starts right after. Ids count up by one, so
/// the id before a block tells which one closes the player's own record.
const PREVIOUS_ID_OFFSET: usize = 43;
/// Counted back from the id.
const GENDER_FLAG_OFFSET: usize = 7;
const FEMALE_FLAG: u8 = 0x10;
const DAYS_IN_YEAR: u16 = 366;
const DAY_BITS: u16 = 0x1ff;
const FIRST_YEAR: u16 = 1900;
const LAST_YEAR: u16 = 2100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GameDate {
    pub year: u16,
    /// Day of the year, starting at 1.
    pub day: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub name: String,
    pub birth_year: u16,
    pub birth_date: GameDate,
    pub age: u16,
    /// Missing for the few records whose end could not be found.
    pub gender: Option<Gender>,
    /// The person's unique id, which the running game uses too. Missing for
    /// the same records as the gender.
    pub uid: Option<u32>,
    pub height_cm: u16,
    pub nation_id: u16,
    pub club_id: u32,
    pub club: Option<String>,
    pub joined: Option<GameDate>,
    pub contract_end: Option<GameDate>,
    pub wage_euros: Option<u32>,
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

#[derive(Debug, Clone, PartialEq)]
pub struct Database {
    pub players: Vec<Player>,
    /// Euros per pound. The game keeps money in pounds.
    pub euro_rate: Option<f32>,
    /// Every club's own id and name, without its reserve and youth teams.
    pub clubs: Vec<(u32, String)>,
    /// The newest club arrival, which stands in for the game's date.
    pub today: Option<GameDate>,
}

/// Reads the player database without changing the save.
pub fn read_database(path: &Path) -> Result<Database, SaveError> {
    let mut reader = BufReader::new(File::open(path)?);
    let index = Index::read(&mut reader)?;
    let entry = index
        .find("game_db", ".dat")
        .ok_or(SaveError::UnknownFormat("game_db block"))?;
    let db = index.read_block(&mut reader, entry)?;
    let database = parse_database(&db);
    if database.players.len() < MIN_PLAYERS {
        return Err(SaveError::UnknownFormat("player records"));
    }
    Ok(database)
}

pub fn read_players(path: &Path) -> Result<Vec<Player>, SaveError> {
    read_database(path).map(|database| database.players)
}

#[cfg(test)]
pub(crate) fn parse_players(db: &[u8]) -> Vec<Player> {
    parse_database(db).players
}

pub(crate) fn parse_database(db: &[u8]) -> Database {
    let tables = name_tables(db);
    let blocks = find_blocks(db);
    let euro_rate = find_euro_rate(db);
    let found = read_clubs(db);
    let clubs = found.main.iter().map(|id| (*id, found.names[id].clone())).collect();
    let reference = Reference { tables, euro_rate, clubs: found.names };
    let mut players: Vec<Player> = blocks
        .iter()
        .enumerate()
        .filter_map(|(i, &block)| {
            let limit = blocks.get(i + 1).copied().unwrap_or(db.len());
            read_player(db, block, limit, &reference)
        })
        .collect();
    let today = players.iter().filter_map(|player| player.joined).max();
    set_ages(&mut players, today);
    Database { players, euro_rate, clubs, today }
}

struct Reference {
    tables: Vec<NameTable>,
    euro_rate: Option<f32>,
    clubs: HashMap<u32, String>,
}

fn read_date(db: &[u8], pos: usize) -> Option<GameDate> {
    let date = GameDate { day: read_u16(db, pos)?, year: read_u16(db, pos + 2)? };
    let unset = date.year <= FIRST_YEAR;
    let valid = (1..=DAYS_IN_YEAR).contains(&date.day) && date.year <= LAST_YEAR;
    (valid && !unset).then_some(date)
}

/// An arrival date. The game keeps something else, probably the time, above
/// the 9 bits of the day, mostly in the arrivals it created itself.
fn read_joined(db: &[u8], pos: usize) -> Option<GameDate> {
    let raw = read_u16(db, pos)?;
    let mut bytes = [0; 4];
    bytes[..2].copy_from_slice(&(raw & DAY_BITS).to_le_bytes());
    bytes[2..].copy_from_slice(db.get(pos + 2..pos + 4)?);
    read_date(&bytes, 0)
}

fn age_on(birth: GameDate, today: GameDate) -> u16 {
    let years = today.year.saturating_sub(birth.year);
    years - u16::from(today.day < birth.day && years > 0)
}

/// The save has no easy date to read, so the newest club arrival stands in for
/// today: during a season someone has almost always joined a club recently.
fn set_ages(players: &mut [Player], today: Option<GameDate>) {
    let Some(today) = today else {
        return;
    };
    for player in players {
        player.age = age_on(player.birth_date, today);
    }
}

struct Contract {
    end: GameDate,
    wage_euros: Option<u32>,
}

fn read_contract(db: &[u8], pos: usize, club: u32, rate: Option<f32>) -> Option<Contract> {
    if read_u32(db, pos + CONTRACT_CLUB_OFFSET)? != club {
        return None;
    }
    let end = read_date(db, pos)?;
    let wage = read_u32(db, pos + CONTRACT_WAGE_OFFSET)?;
    let wage_euros = (wage < MAX_WAGE).then(|| value_in_euros(wage, rate)).flatten();
    Some(Contract { end, wage_euros })
}

fn find_contract(db: &[u8], range: std::ops::Range<usize>, club: u32, rate: Option<f32>) -> Option<Contract> {
    db.get(range.clone())?
        .windows(CONTRACT_MARKER.len())
        .enumerate()
        .filter(|(_, window)| *window == CONTRACT_MARKER)
        .find_map(|(offset, _)| {
            read_contract(db, range.start + offset + CONTRACT_MARKER.len(), club, rate)
        })
}

struct NameTable {
    names: Vec<(usize, usize)>,
}

impl NameTable {
    /// Names removed during a career leave empty entries behind.
    fn get<'a>(&self, db: &'a [u8], id: u32) -> Option<&'a str> {
        let &(start, len) = self.names.get(id as usize)?;
        std::str::from_utf8(&db[start..start + len]).ok().filter(|name| !name.is_empty())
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
/// Names the game creates during a career are added at the end, after gaps
/// with an empty name, so an empty entry does not end the table.
fn walk_table(db: &[u8], start: usize) -> NameTable {
    let mut names = Vec::new();
    let mut pos = start;
    while let (Some(id), Some(len)) = (read_u32(db, pos), read_u32(db, pos + 4)) {
        if id as usize != names.len() || len > MAX_TABLE_NAME_LEN {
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

/// Weak players have few high attributes, so for them the end of the previous
/// person's record, right before the block, is what tells a block from noise.
fn follows_a_person(db: &[u8], block: usize) -> bool {
    block.checked_sub(PREVIOUS_ID_OFFSET).is_some_and(|previous| has_person_id(db, previous))
}

fn is_block(db: &[u8], block: usize) -> bool {
    let positions = &db[block..block + POSITION_COUNT];
    let attributes = &db[block + POSITION_COUNT..block + BLOCK_LEN];
    let valid_positions = positions.iter().all(|r| (1..=MAX_POSITION_RATING).contains(r))
        && positions.iter().any(|&r| r >= NATURAL_RATING);
    let high = attributes.iter().filter(|&&a| a > HIGH_ATTRIBUTE).count();
    let valid_abilities = abilities(db, block)
        .is_some_and(|(ca, pa)| ca >= 1 && ca <= pa && pa <= MAX_ABILITY);
    valid_positions && valid_abilities && (high >= MIN_HIGH_ATTRIBUTES || follows_a_person(db, block))
}

struct Header {
    first: u32,
    last: u32,
    common: u32,
    full_name: Option<String>,
    birth_date: GameDate,
    nation_id: u16,
    personality: [u8; PERSONALITY_COUNT],
    position: usize,
}

/// How much a header has to prove. `Known` is only for a search that cannot
/// leave the player's own record.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Record {
    Unknown,
    Known,
}

fn is_header_marker(db: &[u8], pos: usize, record: Record) -> bool {
    match record {
        Record::Unknown => read_u32(db, pos) == Some(NULL_DATE),
        Record::Known => read_joined(db, pos).is_some() || read_u32(db, pos) == Some(NULL_DATE),
    }
}

/// `u32 first, 0, u32 last, 0, u32 common, 0, u32 len, name, u16 day, u16 year`.
fn read_header(db: &[u8], pos: usize, tables: &[NameTable], record: Record) -> Option<Header> {
    if !is_header_marker(db, pos.checked_sub(HEADER_MARKER_OFFSET)?, record) {
        return None;
    }
    if db.get(pos + 4) != Some(&0) || db.get(pos + 9) != Some(&0) || db.get(pos + 14) != Some(&0) {
        return None;
    }
    let (first, last, common) = (read_u32(db, pos)?, read_u32(db, pos + 5)?, read_u32(db, pos + 10)?);
    if first == PLACEHOLDER_NAME || last == PLACEHOLDER_NAME || common == PLACEHOLDER_NAME {
        return None;
    }
    let has_common = tables[2].contains(common);
    let known = match record {
        Record::Unknown => {
            tables[0].contains(first)
                && tables[1].contains(last)
                && (common == NO_NAME || common == first || has_common)
        }
        // With a common name, the first or the last one can be missing.
        Record::Known => {
            let fits = |table: &NameTable, id| table.contains(id) || (id == NO_NAME && has_common);
            fits(&tables[0], first) && fits(&tables[1], last)
        }
    };
    if !known {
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
    let date_end = name_end + 4;
    let nation_id = read_u16(db, date_end + NATION_OFFSET)?;
    let personality_start = date_end + PERSONALITY_OFFSET;
    let personality = db
        .get(personality_start..personality_start + PERSONALITY_COUNT)?
        .try_into()
        .ok()?;
    let birth_date = GameDate { year: birth_year, day };
    Some(Header { first, last, common, full_name, birth_date, nation_id, personality, position: pos })
}

/// Players created during a career, such as youth intake, can be known by
/// their first name: the common name then repeats the first name's id, which
/// lies past the end of the common name table.
fn known_by_first_name(header: &Header, tables: &[NameTable]) -> bool {
    header.common == header.first && !tables[2].contains(header.common)
}

fn display_name(db: &[u8], header: &Header, tables: &[NameTable]) -> Option<String> {
    if known_by_first_name(header, tables) {
        return tables[0].get(db, header.first).map(str::to_string);
    }
    if tables[2].contains(header.common) {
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

/// The same unique id is stored twice after a person's id.
fn has_person_id(db: &[u8], pos: usize) -> bool {
    matches!((read_u32(db, pos + 4), read_u32(db, pos + 8)), (Some(a), Some(b)) if a == b && a != 0)
}

/// Where the id that closes the player's own record is.
fn find_record_end(db: &[u8], block: usize, end: usize) -> Option<usize> {
    let previous = block.checked_sub(PREVIOUS_ID_OFFSET)?;
    if !has_person_id(db, previous) {
        return None;
    }
    let id = read_u32(db, previous)?.checked_add(1)?.to_le_bytes();
    let start = block + BLOCK_LEN;
    db.get(start..end)?
        .windows(id.len())
        .enumerate()
        .filter(|(_, window)| *window == id)
        .map(|(offset, _)| start + offset)
        .find(|&pos| has_person_id(db, pos))
}

fn read_gender(db: &[u8], record_end: usize) -> Gender {
    let female = db[record_end - GENDER_FLAG_OFFSET] & FEMALE_FLAG != 0;
    if female { Gender::Female } else { Gender::Male }
}

/// Some players have a real date where nearly everyone has an unset one, and
/// some lack a first or last name. Those are only accepted inside the
/// player's own record, or the name could be the next person's.
fn find_header(
    db: &[u8],
    start: usize,
    end: usize,
    record_end: Option<usize>,
    tables: &[NameTable],
) -> Option<Header> {
    let search = |end, record| (start..end).find_map(|pos| read_header(db, pos, tables, record));
    match record_end {
        Some(end) => search(end, Record::Unknown).or_else(|| search(end, Record::Known)),
        None => search(end, Record::Unknown),
    }
}

fn read_player(db: &[u8], block: usize, limit: usize, reference: &Reference) -> Option<Player> {
    let tables = &reference.tables;
    if tables.len() < NAME_TABLES {
        return None;
    }
    let (current_ability, potential_ability) = abilities(db, block)?;
    let scan_start = block + BLOCK_LEN;
    let scan_end = limit.min(scan_start + MAX_HEADER_GAP);
    let record_end = find_record_end(db, block, scan_end);
    let header = find_header(db, scan_start, scan_end, record_end, tables)?;
    let raw_value = read_u32(db, block + BLOCK_LEN)?;
    let club_id = read_u32(db, block.checked_sub(CLUB_OFFSET)?)?;
    let contract = find_contract(db, scan_start..header.position, club_id, reference.euro_rate);
    let height_cm = read_u16(db, block + BLOCK_LEN + HEIGHT_OFFSET)?;
    Some(Player {
        name: display_name(db, &header, tables)?,
        birth_year: header.birth_date.year,
        birth_date: header.birth_date,
        age: 0,
        gender: record_end.map(|end| read_gender(db, end)),
        uid: record_end.and_then(|end| read_u32(db, end + 4)),
        height_cm: if HEIGHT_RANGE.contains(&height_cm) { height_cm } else { 0 },
        nation_id: header.nation_id,
        club_id,
        club: reference.clubs.get(&club_id).cloned(),
        joined: read_joined(db, block + BLOCK_LEN + JOINED_OFFSET),
        contract_end: contract.as_ref().map(|contract| contract.end),
        wage_euros: contract.and_then(|contract| contract.wage_euros),
        current_ability,
        potential_ability,
        positions: db[block..block + POSITION_COUNT].try_into().ok()?,
        attributes: db[block + POSITION_COUNT..block + BLOCK_LEN].try_into().ok()?,
        personality: header.personality,
        value_euros: value_in_euros(raw_value, reference.euro_rate),
        not_for_sale: raw_value == NOT_FOR_SALE,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_arrival_with_a_time_in_it() {
        let day = 316u16 | 21 << 9;
        let bytes = [day.to_le_bytes(), 2028u16.to_le_bytes()].concat();
        assert_eq!(read_date(&bytes, 0), None);
        assert_eq!(read_joined(&bytes, 0), Some(GameDate { day: 316, year: 2028 }));
        assert_eq!(read_joined(&bytes[..3], 0), None);
    }

    fn table(names: &[&str]) -> Vec<u8> {
        table_with_tail(names, &[])
    }

    /// `tail` follows the first `MIN_TABLE_ENTRIES` names, like names added
    /// during a career.
    fn table_with_tail(names: &[&str], tail: &[&str]) -> Vec<u8> {
        let mut out = Vec::new();
        let filler = (0..MIN_TABLE_ENTRIES).map(|i| names.get(i).copied().unwrap_or("Filler"));
        for (i, name) in filler.chain(tail.iter().copied()).enumerate() {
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
        named_record(ca, pa, 1, common, raw_value)
    }

    fn named_record(ca: u16, pa: u16, first: u32, common: u32, raw_value: u32) -> Vec<u8> {
        let mut out = vec![0xee; 8];
        out.extend(ca.to_le_bytes());
        out.extend(pa.to_le_bytes());
        out.extend([0xee; 12]);
        out.extend(1191u32.to_le_bytes());
        out.extend([0xee; 4]);
        out.extend([20, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]);
        out.extend(std::iter::repeat_n(50u8, ATTRIBUTE_COUNT));
        out.extend(raw_value.to_le_bytes());
        out.extend([0xee; JOINED_OFFSET - 4]);
        out.extend(222u16.to_le_bytes());
        out.extend(2023u16.to_le_bytes());
        out.extend([0xee; HEIGHT_OFFSET - JOINED_OFFSET - 4]);
        out.extend(199u16.to_le_bytes());
        out.extend([0xee; 6]);
        out.extend(CONTRACT_MARKER);
        out.extend(182u16.to_le_bytes());
        out.extend(2028u16.to_le_bytes());
        out.extend([0xee; CONTRACT_CLUB_OFFSET - 4]);
        out.extend(1191u32.to_le_bytes());
        out.extend([0xee; CONTRACT_WAGE_OFFSET - CONTRACT_CLUB_OFFSET - 4]);
        out.extend(54_000u32.to_le_bytes());
        out.extend([0xee; 4]);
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
        out.extend(first.to_le_bytes());
        out.push(0);
        out.extend(2u32.to_le_bytes());
        out.push(0);
        out.extend(common.to_le_bytes());
        out.push(0);
        out.extend(0u32.to_le_bytes());
        out.extend(213u16.to_le_bytes());
        out.extend(2001u16.to_le_bytes());
        out.extend([0xee; NATION_OFFSET]);
        out.extend(174u16.to_le_bytes());
        out.extend([0xee; PERSONALITY_OFFSET - NATION_OFFSET - 2]);
        out.extend([8, 13, 17, 8, 15, 15, 8, 9]);
        out
    }

    fn database(records: &[Vec<u8>]) -> Vec<u8> {
        let mut db = vec![0xee; 16];
        db.extend(table_with_tail(&["Filler", "Anatolii"], &["", "Carlos Eduardo"]));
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
    fn reads_names_added_after_an_empty_entry() {
        let first = MIN_TABLE_ENTRIES as u32 + 1;
        let players = parse_players(&database(&[named_record(128, 174, first, NO_NAME, 1)]));
        assert_eq!(players[0].name, "Carlos Eduardo Trubin");
    }

    #[test]
    fn reads_players_known_by_their_first_name() {
        let first = MIN_TABLE_ENTRIES as u32 + 1;
        let players = parse_players(&database(&[named_record(128, 174, first, first, 1)]));
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].name, "Carlos Eduardo");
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
    fn reads_personal_data_and_contract() {
        let players = parse_players(&database(&[player_record(146, 155, NO_NAME)]));
        let player = &players[0];
        assert_eq!(player.height_cm, 199);
        assert_eq!(player.nation_id, 174);
        assert_eq!(player.joined, Some(GameDate { day: 222, year: 2023 }));
        assert_eq!(player.contract_end, Some(GameDate { day: 182, year: 2028 }));
        assert_eq!(player.wage_euros, Some(81_000));
    }

    /// `flags, u32, id, uid, uid`, which closes a person's record.
    fn record_end(flags: u32, id: u32, uid: u32) -> Vec<u8> {
        [flags, 4, id, uid, uid].iter().flat_map(|value| value.to_le_bytes()).collect()
    }

    /// Two players in a row, with the first record closed by the given flags.
    fn gender_of(flags: u32, id: u32) -> Option<Gender> {
        let mut record = record_end(0, 500, 0xee00_1234);
        // The last byte of the unique id is the first of the player's record.
        assert_eq!(record.pop(), Some(0xee));
        record.extend(player_record(146, 155, NO_NAME));
        record.extend(record_end(flags, id, 0x7737_2b68));
        parse_players(&database(&[record]))[0].gender
    }

    #[test]
    fn reads_the_gender_at_the_end_of_the_record() {
        assert_eq!(gender_of(0x1040_1000, 501), Some(Gender::Female));
        assert_eq!(gender_of(0x1040_0200, 501), Some(Gender::Male));
    }

    #[test]
    fn leaves_the_gender_out_when_the_record_end_is_not_the_players() {
        assert_eq!(gender_of(0x1040_1000, 502), None);
        assert_eq!(parse_players(&database(&[player_record(146, 155, NO_NAME)]))[0].gender, None);
    }

    /// The record of one player, between the end of the previous person's
    /// record and its own.
    fn closed_record(record: Vec<u8>) -> Vec<u8> {
        let mut closed = record_end(0, 500, 0xee00_1234);
        closed.extend(&record[1..]);
        closed.extend(record_end(0, 501, 0xee00_1235));
        closed
    }

    fn replace(record: &mut [u8], old: &[u8], new: &[u8]) {
        let at = record.windows(old.len()).position(|window| window == old).unwrap();
        record[at..at + new.len()].copy_from_slice(new);
    }

    #[test]
    fn reads_weak_players_only_after_another_person() {
        let mut weak = player_record(40, 45, NO_NAME);
        replace(&mut weak, &[50; ATTRIBUTE_COUNT], &[15; ATTRIBUTE_COUNT]);
        assert!(parse_players(&database(std::slice::from_ref(&weak))).is_empty());
        let players = parse_players(&database(&[closed_record(weak)]));
        assert_eq!(players.len(), 1);
        assert_eq!((players[0].name.as_str(), players[0].current_ability), ("Anatolii Trubin", 40));
        assert_eq!(players[0].uid, Some(0xee00_1235));
    }

    #[test]
    fn reads_the_name_after_a_real_date() {
        let mut dated = player_record(146, 155, NO_NAME);
        let date = [(245u16 | 9 << 9).to_le_bytes(), 2028u16.to_le_bytes()].concat();
        replace(&mut dated, &NULL_DATE.to_le_bytes(), &date);
        assert!(parse_players(&database(std::slice::from_ref(&dated))).is_empty());
        let players = parse_players(&database(&[closed_record(dated)]));
        assert_eq!(players[0].name, "Anatolii Trubin");
    }

    #[test]
    fn reads_players_with_only_a_common_name() {
        let record = closed_record(named_record(146, 155, NO_NAME, 1, 1));
        assert_eq!(parse_players(&database(&[record]))[0].name, "Otamendi");
        let record = closed_record(named_record(146, 155, NO_NAME, NO_NAME, 1));
        assert!(parse_players(&database(&[record])).is_empty());
    }

    #[test]
    fn never_takes_the_name_of_the_next_person() {
        let mut nameless = player_record(146, 155, NO_NAME);
        let header = [1u32.to_le_bytes().as_slice(), &[0], &2u32.to_le_bytes()].concat();
        replace(&mut nameless, &header, &[0; 4]);
        let next = player_record(146, 155, NO_NAME)[8 + 24 + BLOCK_LEN..].to_vec();
        assert!(parse_players(&database(&[closed_record(nameless), next])).is_empty());
    }

    #[test]
    fn counts_age_from_the_birthday() {
        let birth = GameDate { day: 213, year: 2001 };
        assert_eq!(age_on(birth, GameDate { day: 226, year: 2026 }), 25);
        assert_eq!(age_on(birth, GameDate { day: 200, year: 2026 }), 24);
    }

    #[test]
    fn reports_the_euro_rate() {
        let database = parse_database(&database(&[player_record(146, 155, NO_NAME)]));
        assert_eq!(database.euro_rate, Some(1.5));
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
