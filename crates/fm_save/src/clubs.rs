use std::collections::HashMap;

/// Club records all sit near the start of the database.
const CLUB_REGION_LEN: usize = 18 << 20;
const MAX_FULL_NAME_LEN: u32 = 96;
const MAX_SHORT_NAME_LEN: u32 = 60;
const MIN_NAME_LEN: u32 = 2;
const MAX_TEAMS: u8 = 6;
const MAX_CLUB_ID: u32 = 70_000;
const TEAM_ID_RANGE: std::ops::Range<u32> = 1000..400_000;
const LAST_RECORD_SPAN: usize = 6000;
/// Bits seen in the low byte of the flags before a club's name. Arsenal,
/// Benfica and other big clubs have 0x80 set.
const FLAG_BITS: u8 = 0x81;
/// The byte after the short name: 1, 2 or 3, likely the club's status.
const STATUS_RANGE: std::ops::RangeInclusive<u8> = 1..=3;
/// The byte before the team count is 0 or 1.
const MAX_COUNT_PREFIX: u8 = 1;

struct ClubRecord {
    start: usize,
    end: usize,
    name: String,
}

fn read_u32(db: &[u8], pos: usize) -> Option<u32> {
    Some(u32::from_le_bytes(db.get(pos..pos + 4)?.try_into().ok()?))
}

fn read_text(db: &[u8], pos: usize, max_len: u32) -> Option<(&str, usize)> {
    let len = read_u32(db, pos)?;
    if len == 0 || len > max_len {
        return None;
    }
    let start = pos + 4;
    let end = start + len as usize;
    let text = std::str::from_utf8(db.get(start..end)?).ok()?;
    if text.chars().any(char::is_control) {
        return None;
    }
    Some((text, end))
}

/// `flags, full name, short name, status`.
fn club_records(db: &[u8]) -> Vec<ClubRecord> {
    let region = &db[..db.len().min(CLUB_REGION_LEN)];
    let mut records = Vec::new();
    let mut pos = 4;
    while pos + 4 < region.len() {
        let current = pos;
        pos += 1;
        if region[current + 1] != 0 || region[current + 2] != 0 || region[current + 3] != 0 {
            continue;
        }
        if u32::from(region[current]) < MIN_NAME_LEN || (region[current - 4] & !FLAG_BITS) != 0 {
            continue;
        }
        let Some((_, full_end)) = read_text(region, current, MAX_FULL_NAME_LEN) else {
            continue;
        };
        let Some((name, end)) = read_text(region, full_end, MAX_SHORT_NAME_LEN) else {
            continue;
        };
        if region.get(end).is_some_and(|status| STATUS_RANGE.contains(status)) {
            records.push(ClubRecord { start: current, end, name: name.to_string() });
            pos = end;
        }
    }
    records
}

struct Candidate {
    record: usize,
    id: u32,
    teams: Vec<u32>,
}

/// A club stores a team count, its own id, then the ids of its other teams.
fn id_candidates(db: &[u8], records: &[ClubRecord]) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    for (record_index, record) in records.iter().enumerate() {
        let limit = records
            .get(record_index + 1)
            .map_or(record.end + LAST_RECORD_SPAN, |next| next.start);
        let limit = limit.min(db.len().saturating_sub(32));
        let mut found: Vec<Candidate> = Vec::new();
        for pos in record.end..limit {
            let count = db[pos];
            if !(1..=MAX_TEAMS).contains(&count) || db[pos - 1] > MAX_COUNT_PREFIX {
                continue;
            }
            let Some(id) = read_u32(db, pos + 1).filter(|id| (1..MAX_CLUB_ID).contains(id)) else {
                continue;
            };
            let teams: Option<Vec<u32>> = (0..usize::from(count) - 1)
                .map(|team| {
                    read_u32(db, pos + 5 + team * 4).filter(|value| TEAM_ID_RANGE.contains(value))
                })
                .collect();
            if let Some(teams) = teams {
                if !found.iter().any(|candidate| candidate.id == id) {
                    found.push(Candidate { record: record_index, id, teams });
                }
            }
        }
        found.sort_unstable_by(|a, b| b.id.cmp(&a.id));
        candidates.extend(found);
    }
    candidates
}

/// Club ids rise through the file, so the longest rising chain of candidates
/// separates the real ids from values that only look like them. Ids of one
/// record must arrive highest first, so a chain takes at most one of them.
fn rising_chain(ids: &[u32]) -> Vec<usize> {
    let mut tails: Vec<u32> = Vec::new();
    let mut tail_items: Vec<usize> = Vec::new();
    let mut previous = vec![None; ids.len()];
    for (item, &id) in ids.iter().enumerate() {
        let length = tails.partition_point(|&tail| tail < id);
        if length == tails.len() {
            tails.push(id);
            tail_items.push(item);
        } else {
            tails[length] = id;
            tail_items[length] = item;
        }
        previous[item] = length.checked_sub(1).map(|before| tail_items[before]);
    }
    let mut chain = Vec::new();
    let mut item = tail_items.last().copied();
    while let Some(current) = item {
        chain.push(current);
        item = previous[current];
    }
    chain.reverse();
    chain
}

#[derive(Debug, Default)]
pub(crate) struct Clubs {
    /// Reserve and youth teams share their club's name.
    pub names: HashMap<u32, String>,
    /// The ids that belong to a club itself, not to its other teams.
    pub main: Vec<u32>,
}

pub(crate) fn read_clubs(db: &[u8]) -> Clubs {
    let records = club_records(db);
    let candidates = id_candidates(db, &records);
    let ids: Vec<u32> = candidates.iter().map(|candidate| candidate.id).collect();
    let mut names = HashMap::new();
    let mut main = Vec::new();
    for item in rising_chain(&ids) {
        let candidate = &candidates[item];
        let name = &records[candidate.record].name;
        names.insert(candidate.id, name.clone());
        main.push(candidate.id);
        for &team in &candidate.teams {
            names.entry(team).or_insert_with(|| name.clone());
        }
    }
    Clubs { names, main }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Vec<u8> {
        let mut out = (value.len() as u32).to_le_bytes().to_vec();
        out.extend(value.as_bytes());
        out
    }

    /// `flags, full name, short name, status, ..., prefix, count, id, teams`.
    fn club(flags: u32, names: (&str, &str), status: u8, prefix: u8, id: u32, teams: &[u32]) -> Vec<u8> {
        let mut out = flags.to_le_bytes().to_vec();
        out.extend(text(names.0));
        out.extend(text(names.1));
        out.push(status);
        out.extend([0xff, 0xff, 0xff, 0xff, 0, 0, prefix, teams.len() as u8 + 1]);
        out.extend(id.to_le_bytes());
        teams.iter().for_each(|team| out.extend(team.to_le_bytes()));
        out.extend([0; 16]);
        out
    }

    #[test]
    fn names_clubs_with_any_status_and_flags() {
        let mut db = vec![0; 8];
        db.extend(club(0x1000, ("FK Partizan", "Partizan"), 1, 0, 700, &[]));
        db.extend(club(0x1080, ("Sport Lisboa e Benfica", "Benfica"), 1, 0, 1191, &[32051]));
        db.extend(club(0x1000, ("Lyngby Boldklub", "Lyngby"), 2, 1, 30753, &[57362]));
        db.extend(club(0x1000, ("Harbour View FC", "Harbour View"), 3, 0, 30800, &[]));
        db.extend([0; 64]);
        let Clubs { names, main } = read_clubs(&db);
        assert_eq!(main, [700, 1191, 30753, 30800]);
        assert_eq!(names.get(&700).map(String::as_str), Some("Partizan"));
        assert_eq!(names.get(&1191).map(String::as_str), Some("Benfica"));
        assert_eq!(names.get(&32051).map(String::as_str), Some("Benfica"));
        assert_eq!(names.get(&30753).map(String::as_str), Some("Lyngby"));
        assert_eq!(names.get(&57362).map(String::as_str), Some("Lyngby"));
        assert_eq!(names.get(&30800).map(String::as_str), Some("Harbour View"));
    }

    #[test]
    fn keeps_the_rising_ids_and_drops_look_alikes() {
        let ids = [29_000, 80, 543, 900, 12, 1191];
        assert_eq!(rising_chain(&ids), [1, 2, 3, 5]);
    }
}
