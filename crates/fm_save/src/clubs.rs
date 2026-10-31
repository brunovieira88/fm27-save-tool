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
const MAX_FLAG: u8 = 1;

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
    Some((std::str::from_utf8(db.get(start..end)?).ok()?, end))
}

/// `flags, full name, short name, 01`.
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
        if u32::from(region[current]) < MIN_NAME_LEN || region[current - 4] > MAX_FLAG {
            continue;
        }
        let Some((_, full_end)) = read_text(region, current, MAX_FULL_NAME_LEN) else {
            continue;
        };
        let Some((name, end)) = read_text(region, full_end, MAX_SHORT_NAME_LEN) else {
            continue;
        };
        if region.get(end) == Some(&1) {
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
            if !(1..=MAX_TEAMS).contains(&count) || db[pos - 1] != 0 {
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

/// Reserve and youth teams share their club's name.
pub(crate) fn club_names(db: &[u8]) -> HashMap<u32, String> {
    let records = club_records(db);
    let candidates = id_candidates(db, &records);
    let ids: Vec<u32> = candidates.iter().map(|candidate| candidate.id).collect();
    let mut names = HashMap::new();
    for item in rising_chain(&ids) {
        let candidate = &candidates[item];
        let name = &records[candidate.record].name;
        names.insert(candidate.id, name.clone());
        for &team in &candidate.teams {
            names.entry(team).or_insert_with(|| name.clone());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_rising_ids_and_drops_look_alikes() {
        let ids = [29_000, 80, 543, 900, 12, 1191];
        assert_eq!(rising_chain(&ids), [1, 2, 3, 5]);
    }
}
