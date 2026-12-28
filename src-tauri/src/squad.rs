//! Shirt numbers and competition registrations in the running game. A number
//! is one byte of the contract with the club. A registration is an entry in
//! the player's list of statuses, which also holds things such as favourite
//! clubs. The editor cannot ask the game for memory, so a full list trades
//! places with a longer one of another player.

use serde::{Deserialize, Serialize};

use crate::contract::Write;

/// Counted back or forward from the player's position ratings. Players who are
/// also staff have it `transfer::STAFF_LEN` further.
pub const PLAYER_STATUSES_OFFSET: u64 = 432;
/// Counted from the start of a contract.
pub const NUMBER_OFFSET: u64 = 93;
pub const MAX_NUMBER: u8 = 99;
const NO_NUMBER: u8 = 255;
/// A contract agreed for later, which has no number yet.
pub const FUTURE_CONTRACT: u8 = 5;

pub const LIST_LEN: usize = 24;
pub const ENTRY_LEN: usize = 16;
/// The game itself adds no registration to a longer list.
const MAX_ENTRIES: usize = 127;
const KIND_AT: usize = 10;
const TYPE_AT: usize = 11;
const GROUP_AT: usize = 12;
const LAST_AT: usize = 15;
const TEAM_KIND: u8 = 4;
const REGISTERED: u8 = 25;
/// Registered in a way that only some teams of the club may use.
const PARTLY_REGISTERED: u8 = 26;
/// The registration types and the mark of one that ended, which the game
/// removes together.
const REGISTRATION_TYPES: std::ops::RangeInclusive<u8> = 25..=29;
const ENDED: u8 = 56;

/// The registration group of a country's own competitions. Its limit depends
/// on the division.
pub const DOMESTIC: u8 = 8;
/// In the rules, a limit this high means that there is none.
const NO_LIMIT: u8 = 99;
/// The groups the editor can name and the players each allows. The game uses
/// others for national teams and for marks of its own.
const GROUPS: [(u8, Option<u8>); 17] = [
    (0, Some(25)),
    (2, Some(50)),
    (3, Some(35)),
    (DOMESTIC, None),
    (9, Some(35)),
    (10, Some(25)),
    (18, Some(28)),
    (23, Some(35)),
    (27, Some(30)),
    (43, Some(25)),
    (44, Some(30)),
    (45, Some(35)),
    (46, Some(35)),
    (47, Some(21)),
    (48, Some(25)),
    (49, Some(23)),
    (50, Some(30)),
];

pub fn is_known_group(group: u8) -> bool {
    GROUPS.iter().any(|(known, _)| *known == group)
}

pub fn group_limit(group: u8) -> Option<u8> {
    GROUPS.iter().find(|(known, _)| *known == group).and_then(|(_, limit)| *limit)
}

pub fn rule_limit(value: u8) -> Option<u8> {
    (1..NO_LIMIT).contains(&value).then_some(value)
}

pub fn read_number(byte: u8) -> Option<u8> {
    (1..=MAX_NUMBER).contains(&byte).then_some(byte)
}

pub fn number_byte(number: Option<u8>) -> u8 {
    number.unwrap_or(NO_NUMBER)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry(pub [u8; ENTRY_LEN]);

impl Entry {
    fn registered(team: u64, group: u8) -> Self {
        let mut bytes = [0; ENTRY_LEN];
        bytes[..8].copy_from_slice(&team.to_le_bytes());
        bytes[KIND_AT] = TEAM_KIND;
        bytes[TYPE_AT] = REGISTERED;
        bytes[GROUP_AT] = group;
        bytes[LAST_AT] = 0xff;
        Self(bytes)
    }

    fn is_about(&self, team: u64) -> bool {
        self.0[KIND_AT] == TEAM_KIND && self.0[..8] == team.to_le_bytes()
    }

    /// Anything about a player's registration by this team in this group.
    fn is_registration(&self, team: u64, group: u8) -> bool {
        let kind = self.0[TYPE_AT];
        self.is_about(team)
            && self.0[GROUP_AT] == group
            && (REGISTRATION_TYPES.contains(&kind) || kind == ENDED)
    }

    fn allows_playing(&self) -> bool {
        [REGISTERED, PARTLY_REGISTERED].contains(&self.0[TYPE_AT])
    }
}

/// The entries about one registration.
pub fn registration(entries: &[Entry], team: u64, group: u8) -> Vec<Entry> {
    entries.iter().filter(|entry| entry.is_registration(team, group)).copied().collect()
}

/// The groups a team has registered the player in.
pub fn groups_of(entries: &[Entry], team: u64) -> Vec<u8> {
    let mut groups: Vec<u8> = entries
        .iter()
        .filter(|entry| entry.is_about(team) && entry.allows_playing())
        .map(|entry| entry.0[GROUP_AT])
        .filter(|&group| is_known_group(group))
        .collect();
    groups.sort_unstable();
    groups.dedup();
    groups
}

/// The entries of a registration after it is made or ended.
pub fn wanted(before: &[Entry], team: u64, group: u8, registered: bool) -> Vec<Entry> {
    match (registered, before.iter().any(Entry::allows_playing)) {
        (true, true) => before.to_vec(),
        (true, false) => vec![Entry::registered(team, group)],
        (false, _) => Vec::new(),
    }
}

/// A player's list of statuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusList {
    pub address: u64,
    pub begin: u64,
    end: u64,
    capacity: u64,
    /// The whole list, including the room after its last entry.
    pub buffer: Vec<u8>,
}

impl StatusList {
    /// Refuses anything that does not look like a list. The buffer is read next.
    pub fn read(address: u64, header: &[u8]) -> Option<Self> {
        let field = |at: usize| Some(u64::from_le_bytes(header.get(at..at + 8)?.try_into().ok()?));
        let list =
            Self { address, begin: field(0)?, end: field(8)?, capacity: field(16)?, buffer: Vec::new() };
        let ordered = list.begin <= list.end && list.end <= list.capacity;
        let aligned =
            [list.begin, list.end, list.capacity].iter().all(|at| at.is_multiple_of(ENTRY_LEN as u64));
        let exists = list.begin != 0 || list.capacity == 0;
        (ordered && aligned && exists && list.room() <= MAX_ENTRIES).then_some(list)
    }

    pub fn count(&self) -> usize {
        (self.end - self.begin) as usize / ENTRY_LEN
    }

    pub fn room(&self) -> usize {
        (self.capacity - self.begin) as usize / ENTRY_LEN
    }

    /// Nothing when an entry does not end the way every entry does.
    pub fn entries(&self) -> Option<Vec<Entry>> {
        let used = self.buffer.get(..self.count() * ENTRY_LEN)?;
        let entries: Vec<Entry> =
            used.chunks_exact(ENTRY_LEN).filter_map(|bytes| Some(Entry(bytes.try_into().ok()?))).collect();
        entries.iter().all(|entry| entry.0[LAST_AT] == 0xff).then_some(entries)
    }

    /// The writes that give this player `entries`, stored where `buffer` is now.
    fn store(&self, entries: &[Entry], buffer: &StatusList) -> Vec<Write> {
        let new: Vec<u8> = entries.iter().flat_map(|entry| entry.0).collect();
        let pointers = |begin: u64, end: u64, capacity: u64| -> Vec<u8> {
            [begin, end, capacity].iter().flat_map(|pointer| pointer.to_le_bytes()).collect()
        };
        let owner = Write {
            address: self.address,
            expected: pointers(self.begin, self.end, self.capacity),
            new: pointers(buffer.begin, buffer.begin + new.len() as u64, buffer.capacity),
        };
        let list =
            Write { address: buffer.begin, expected: buffer.buffer[..new.len()].to_vec(), new };
        [list, owner].into_iter().filter(|write| write.expected != write.new).collect()
    }
}

/// What another player's list needs to trade places with a full one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Need {
    /// Entries that have to fit in the other list.
    pub count: usize,
    /// Entries of the other player that fit in this one.
    pub room: usize,
}

pub fn can_trade(list: &StatusList, need: Need) -> bool {
    list.room() >= need.count && list.count() <= need.room
}

/// The lists of several players, changed together. Nothing is written until
/// the end.
pub struct Lists {
    lists: Vec<StatusList>,
    entries: Vec<Vec<Entry>>,
    /// Which player's memory each list has now.
    storage: Vec<usize>,
}

impl Lists {
    pub fn new(lists: Vec<StatusList>) -> Option<Self> {
        let entries = lists.iter().map(StatusList::entries).collect::<Option<Vec<_>>>()?;
        let storage = (0..lists.len()).collect();
        Some(Self { lists, entries, storage })
    }

    fn room(&self, index: usize) -> usize {
        self.lists[self.storage[index]].room()
    }

    /// Replaces what the list says about one registration. Nothing is returned
    /// for an unknown list or one that no longer says `before`.
    pub fn replace(
        &mut self,
        list: u64,
        team: u64,
        group: u8,
        before: &[Entry],
        after: &[Entry],
    ) -> Option<()> {
        let index = self.lists.iter().position(|known| known.address == list)?;
        let entries = &mut self.entries[index];
        if registration(entries, team, group) != before {
            return None;
        }
        entries.retain(|entry| !entry.is_registration(team, group));
        entries.extend(after);
        Some(())
    }

    /// Puts `applied` in the place of `original`, or adds or takes out one of
    /// them. Nothing is returned when the list does not have it.
    pub fn change(&mut self, list: u64, original: Option<&Entry>, applied: Option<&Entry>) -> Option<()> {
        let index = self.lists.iter().position(|known| known.address == list)?;
        let entries = &mut self.entries[index];
        let at = match original {
            Some(original) => Some(entries.iter().position(|entry| entry == original)?),
            None => None,
        };
        match (at, applied) {
            (Some(at), Some(applied)) => entries[at] = *applied,
            (Some(at), None) => drop(entries.remove(at)),
            (None, Some(applied)) => entries.push(*applied),
            (None, None) => {}
        }
        Some(())
    }

    /// Trades places until every list has room for its entries. Returns what
    /// is still needed from other players. Call it after every change.
    pub fn make_room(&mut self) -> Vec<Need> {
        let mut long: Vec<usize> = (0..self.lists.len()).collect();
        long.retain(|&index| self.entries[index].len() > self.room(index));
        // The longest first, each in the shortest place that will do, so that
        // the roomiest places are left for those who need them.
        long.sort_by_key(|&index| std::cmp::Reverse(self.entries[index].len()));
        let mut needs = Vec::new();
        for index in long {
            let need = Need { count: self.entries[index].len(), room: self.room(index) };
            // An earlier trade may have made the room already.
            if need.count <= need.room {
                continue;
            }
            let other = (0..self.lists.len())
                .filter(|&other| self.room(other) >= need.count && self.entries[other].len() <= need.room)
                .min_by_key(|&other| self.room(other));
            match other {
                Some(other) => self.storage.swap(index, other),
                None => needs.push(need),
            }
        }
        needs
    }

    pub fn writes(&self) -> Vec<Write> {
        let players = self.lists.iter().zip(&self.entries).zip(&self.storage);
        players.flat_map(|((list, entries), &at)| list.store(entries, &self.lists[at])).collect()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const TEAM: u64 = 0x7700;

    pub fn other_entry(value: u8) -> Entry {
        let mut entry = Entry::registered(0x5500 + u64::from(value) * 16, 100);
        (entry.0[KIND_AT], entry.0[TYPE_AT]) = (3, 1);
        entry
    }

    fn list(address: u64, entries: &[Entry], room: usize) -> StatusList {
        let begin = if room == 0 { 0 } else { address + 0x1000 };
        let at = |count: usize| begin + (count * ENTRY_LEN) as u64;
        let header: Vec<u8> =
            [begin, at(entries.len()), at(room)].iter().flat_map(|p| p.to_le_bytes()).collect();
        let mut list = StatusList::read(address, &header).unwrap();
        list.buffer = entries.iter().flat_map(|entry| entry.0).collect();
        list.buffer.resize(room * ENTRY_LEN, 0xcc);
        list
    }

    /// Applies the writes to a copy of the lists' memory and reads them back.
    fn after(lists: &Lists) -> Vec<Vec<Entry>> {
        let mut memory = std::collections::HashMap::new();
        for list in &lists.lists {
            let header = [list.begin, list.end, list.capacity].map(u64::to_le_bytes).concat();
            for (start, bytes) in [(list.address, &header), (list.begin, &list.buffer)] {
                memory.extend(bytes.iter().enumerate().map(|(i, byte)| (start + i as u64, *byte)));
            }
        }
        for write in lists.writes() {
            for (i, (expected, new)) in write.expected.iter().zip(&write.new).enumerate() {
                assert_eq!(memory.insert(write.address + i as u64, *new), Some(*expected));
            }
        }
        let read = |start: u64, len: usize| -> Vec<u8> {
            (0..len as u64).map(|i| memory[&(start + i)]).collect()
        };
        let mut owners = std::collections::HashSet::new();
        let mut result = Vec::new();
        for list in &lists.lists {
            let mut list = StatusList::read(list.address, &read(list.address, LIST_LEN)).unwrap();
            assert!(list.begin == 0 || owners.insert(list.begin), "two owners for one list");
            list.buffer = read(list.begin, list.room() * ENTRY_LEN);
            result.push(list.entries().unwrap());
        }
        result
    }

    fn register(lists: &mut Lists, list: u64) -> Vec<Need> {
        lists.replace(list, TEAM, 8, &[], &wanted(&[], TEAM, 8, true)).unwrap();
        lists.make_room()
    }

    #[test]
    fn writes_the_entry_the_game_writes() {
        let entry = Entry::registered(TEAM, 27);
        assert_eq!(entry.0[..8], TEAM.to_le_bytes());
        assert_eq!(entry.0[8..], [0, 0, 4, 0x19, 27, 0, 0, 0xff]);
    }

    #[test]
    fn refuses_memory_that_is_not_a_list() {
        let read = |begin: u64, end: u64, capacity: u64| {
            StatusList::read(1, &[begin, end, capacity].map(u64::to_le_bytes).concat())
        };
        assert!(read(0x1000, 0x1010, 0x1020).is_some());
        assert!(read(0, 0, 0).is_some());
        assert_eq!(read(0x1000, 0x1030, 0x1020), None);
        assert_eq!(read(0x1000, 0x1008, 0x1020), None);
        assert_eq!(read(0, 0, 0x20), None);
        assert_eq!(read(0x1000, 0x1010, 0x9000), None);
        let mut wrong = list(0x1_0000, &[other_entry(1)], 1);
        wrong.buffer[LAST_AT] = 0;
        assert_eq!(wrong.entries(), None);
    }

    #[test]
    fn registers_where_there_is_room() {
        let mut lists = Lists::new(vec![list(0x1_0000, &[other_entry(1)], 2)]).unwrap();
        assert!(register(&mut lists, 0x1_0000).is_empty());
        let entries = after(&lists).remove(0);
        assert_eq!(entries, [other_entry(1), Entry::registered(TEAM, 8)]);
        assert_eq!(groups_of(&entries, TEAM), [8]);
        assert!(groups_of(&entries, 0x7800).is_empty());
    }

    #[test]
    fn a_full_list_trades_places_with_a_longer_one() {
        let full = list(0x1_0000, &[other_entry(1), other_entry(2)], 2);
        let short = list(0x2_0000, &[other_entry(3)], 2);
        let long = list(0x3_0000, &[other_entry(4)], 3);
        let mut lists = Lists::new(vec![full.clone(), short.clone()]).unwrap();
        let need = Need { count: 3, room: 2 };
        assert_eq!(register(&mut lists, 0x1_0000), [need]);
        assert!(!can_trade(&short, need) && can_trade(&long, need));
        let mut lists = Lists::new(vec![full, short, long]).unwrap();
        assert!(register(&mut lists, 0x1_0000).is_empty());
        let [first, second, third] = after(&lists).try_into().unwrap();
        assert_eq!(first, [other_entry(1), other_entry(2), Entry::registered(TEAM, 8)]);
        assert_eq!((second, third), (vec![other_entry(3)], vec![other_entry(4)]));
    }

    #[test]
    fn many_full_lists_find_room_together() {
        let full = |address: u64, count: u8| {
            let entries: Vec<Entry> = (0..count).map(other_entry).collect();
            list(address, &entries, usize::from(count))
        };
        // The roomiest list comes first and must be left for the longest one.
        let donors = [list(0x3_0000, &[other_entry(9)], 5), list(0x4_0000, &[], 3)];
        let players = [full(0x1_0000, 2), full(0x2_0000, 4)];
        let mut lists = Lists::new([donors.to_vec(), players.to_vec()].concat()).unwrap();
        for player in [0x1_0000, 0x2_0000] {
            lists.replace(player, TEAM, 8, &[], &wanted(&[], TEAM, 8, true)).unwrap();
        }
        assert!(lists.make_room().is_empty());
        let counts: Vec<usize> = after(&lists).iter().map(Vec::len).collect();
        assert_eq!(counts, [1, 0, 3, 5]);
    }

    #[test]
    fn ends_a_registration_and_puts_it_back_as_it_was() {
        let mut partly = Entry::registered(TEAM, 8);
        partly.0[TYPE_AT] = PARTLY_REGISTERED;
        let mut ended = Entry::registered(TEAM, 8);
        ended.0[TYPE_AT] = ENDED;
        let elsewhere = Entry::registered(TEAM, 27);
        let entries = [partly, other_entry(1), ended, elsewhere];
        let before = registration(&entries, TEAM, 8);
        assert_eq!(before, [partly, ended]);
        let mut lists = Lists::new(vec![list(0x1_0000, &entries, 4)]).unwrap();
        let none = wanted(&before, TEAM, 8, false);
        assert_eq!(lists.replace(0x1_0000, TEAM, 8, &before, &none), Some(()));
        assert_eq!(after(&lists), [vec![other_entry(1), elsewhere]]);
        assert_eq!(lists.replace(0x1_0000, TEAM, 8, &before, &none), None);
        assert_eq!(lists.replace(0x1_0000, TEAM, 8, &none, &before), Some(()));
        assert_eq!(registration(&after(&lists)[0], TEAM, 8), before);
    }

    #[test]
    fn registering_again_keeps_what_the_game_has() {
        let mut ended = Entry::registered(TEAM, 8);
        ended.0[TYPE_AT] = ENDED;
        assert_eq!(wanted(&[ended], TEAM, 8, true), [Entry::registered(TEAM, 8)]);
        let mut partly = Entry::registered(TEAM, 8);
        partly.0[TYPE_AT] = PARTLY_REGISTERED;
        assert_eq!(wanted(&[partly], TEAM, 8, true), [partly]);
    }

    #[test]
    fn reads_numbers_and_limits() {
        assert_eq!((read_number(10), read_number(255), read_number(0)), (Some(10), None, None));
        assert_eq!((number_byte(Some(7)), number_byte(None)), (7, 255));
        assert_eq!((rule_limit(25), rule_limit(99), rule_limit(0)), (Some(25), None, None));
        assert_eq!((group_limit(0), group_limit(DOMESTIC)), (Some(25), None));
        // Marks of the game and national teams.
        assert!(!is_known_group(19) && !is_known_group(11) && !is_known_group(255));
    }
}
