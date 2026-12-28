//! A player's contract in the running game: a 200 byte object the player
//! object points to. Money is kept in pounds, as everywhere in the game.

use serde::{Deserialize, Serialize};

/// Counted from the start of the player's position ratings.
pub const POINTER_OFFSET: u64 = 480;
pub const LEN: usize = 200;
pub const VTABLE_LEN: usize = 8;
/// Pointers to the person and to the main team of the club, objects with a
/// vtable of their own. The team is stored twice.
pub const PERSON_OFFSET: usize = 8;
pub const CLUB_OFFSET: usize = 16;
pub const SECOND_CLUB_OFFSET: u64 = 24;
pub const WAGE_OFFSET: usize = 32;
/// When the contract was signed, as the game's contract screen shows it.
const START_OFFSET: usize = 68;
const END_OFFSET: usize = 72;
/// When the player joined the club.
pub const JOINED_OFFSET: usize = 76;
/// Squad status, as the squad screen shows it. The bytes after it hold other
/// statuses that often differ, and stay as they are.
const STATUS_OFFSET: usize = 84;
const MAX_STATUS: u8 = 30;
pub const TYPE_OFFSET: usize = 195;
const PROFESSIONAL: u8 = 1;
const AMATEUR: u8 = 2;
/// The last day of June, when most contracts end.
const LAST_DAY: u16 = 181;
const NEW_CONTRACT_YEARS: u16 = 2;
/// Bonuses and clauses: a list of begin, end and capacity pointers.
const CLAUSES_OFFSET: usize = 104;
pub const CLAUSE_LEN: usize = 8;
/// Guards against reading a huge list from a damaged pointer.
pub const MAX_CLAUSES: usize = 64;
pub const DATE_LEN: usize = 4;
const FIRST_YEAR: u16 = 1900;
const LAST_YEAR: u16 = 2100;
const DAYS_IN_YEAR: u16 = 366;
/// The day of the year takes the low 9 bits of a date. The game uses the
/// bits above for something else, so they are kept as they are.
const DAY_BITS: u16 = 0x1ff;
/// How the game marks a contract that runs with no end date.
const NO_END: [u8; 4] = [2, 0, 0x6c, 0x07];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Date {
    pub year: u16,
    pub day: u16,
}

impl Date {
    /// The date and the bits stored above its day.
    pub fn read(bytes: &[u8], at: usize) -> Option<(Self, u16)> {
        let raw = u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?);
        let year = u16::from_le_bytes(bytes.get(at + 2..at + 4)?.try_into().ok()?);
        let date = Self { year, day: raw & DAY_BITS };
        date.is_valid().then_some((date, raw & !DAY_BITS))
    }

    pub fn is_valid(self) -> bool {
        (1..=DAYS_IN_YEAR).contains(&self.day) && self.year > FIRST_YEAR && self.year <= LAST_YEAR
    }

    /// This date, with the bits the game keeps above the day of another one.
    pub fn over(self, raw: [u8; DATE_LEN]) -> [u8; DATE_LEN] {
        self.bytes(u16::from_le_bytes([raw[0], raw[1]]) & !DAY_BITS)
    }

    fn bytes(self, high_bits: u16) -> [u8; 4] {
        let day = (self.day | high_bits).to_le_bytes();
        let year = self.year.to_le_bytes();
        [day[0], day[1], year[0], year[1]]
    }
}

/// `u32 value, i16 parameter (-1 when unused), u8 kind, u8 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clause {
    pub kind: u8,
    pub param: i16,
    pub value: u32,
}

impl Clause {
    pub fn bytes(self) -> [u8; CLAUSE_LEN] {
        let (value, param) = (self.value.to_le_bytes(), self.param.to_le_bytes());
        [value[0], value[1], value[2], value[3], param[0], param[1], self.kind, 0]
    }

    fn read(bytes: &[u8]) -> Self {
        Self {
            value: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            param: i16::from_le_bytes([bytes[4], bytes[5]]),
            kind: bytes[6],
        }
    }
}

pub fn read_clauses(bytes: &[u8]) -> Vec<Clause> {
    bytes.chunks_exact(CLAUSE_LEN).map(Clause::read).collect()
}

pub fn clause_bytes(clauses: &[Clause]) -> Vec<u8> {
    clauses.iter().flat_map(|clause| clause.bytes()).collect()
}

/// What the editor shows and changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Values {
    pub wage: u32,
    pub start: Date,
    /// Missing for contracts with no end date, which stay that way.
    pub end: Option<Date>,
    pub joined: Date,
    pub status: u8,
    pub clauses: Vec<Clause>,
}

/// Where the parts of a contract are, read from its object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub vtable: Vec<u8>,
    pub person: u64,
    pub club: u64,
    pub wage: u32,
    pub start: Date,
    pub end: Option<Date>,
    pub joined: Date,
    pub status: u8,
    /// Shown, not edited: only the professional contract's code is known.
    pub kind: u8,
    start_bits: u16,
    end_bits: u16,
    joined_bits: u16,
    pub clauses_begin: u64,
    pub clauses_end: u64,
    pub clauses_capacity: u64,
}

fn read_u64(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

impl Layout {
    /// Refuses objects whose dates or list do not make sense.
    pub fn read(object: &[u8]) -> Option<Self> {
        if object.len() != LEN {
            return None;
        }
        let begin = read_u64(object, CLAUSES_OFFSET)?;
        let end = read_u64(object, CLAUSES_OFFSET + 8)?;
        let capacity = read_u64(object, CLAUSES_OFFSET + 16)?;
        let empty = begin == 0 && end == 0 && capacity == 0;
        let ordered = begin != 0 && begin <= end && end <= capacity;
        let whole = |to: u64| (to - begin) % CLAUSE_LEN as u64 == 0;
        if !empty && !(ordered && whole(end) && whole(capacity)) {
            return None;
        }
        let (start_date, start_bits) = Date::read(object, START_OFFSET)?;
        let (joined, joined_bits) = Date::read(object, JOINED_OFFSET)?;
        let (end_date, end_bits) = if object[END_OFFSET..END_OFFSET + 4] == NO_END {
            (None, 0)
        } else {
            Date::read(object, END_OFFSET).map(|(date, bits)| (Some(date), bits))?
        };
        let layout = Self {
            vtable: object[..VTABLE_LEN].to_vec(),
            person: read_u64(object, PERSON_OFFSET)?,
            club: read_u64(object, CLUB_OFFSET)?,
            wage: u32::from_le_bytes(object[WAGE_OFFSET..WAGE_OFFSET + 4].try_into().ok()?),
            start: start_date,
            end: end_date,
            joined,
            status: object[STATUS_OFFSET],
            kind: object[TYPE_OFFSET],
            start_bits,
            end_bits,
            joined_bits,
            clauses_begin: begin,
            clauses_end: end,
            clauses_capacity: capacity,
        };
        (layout.clause_count() <= MAX_CLAUSES && layout.capacity() <= MAX_CLAUSES).then_some(layout)
    }

    pub fn clause_count(&self) -> usize {
        ((self.clauses_end - self.clauses_begin) / CLAUSE_LEN as u64) as usize
    }

    pub fn capacity(&self) -> usize {
        ((self.clauses_capacity - self.clauses_begin) / CLAUSE_LEN as u64) as usize
    }

    pub fn values(&self, clauses: Vec<Clause>) -> Values {
        Values {
            wage: self.wage,
            start: self.start,
            end: self.end,
            joined: self.joined,
            status: self.status,
            clauses,
        }
    }
}

impl Layout {
    /// An amateur contract with nothing in it that belongs to its player.
    pub fn can_be_reused(&self) -> bool {
        self.kind == AMATEUR && self.wage == 0 && self.clauses_begin == 0
    }
}

/// Turns an amateur's contract into another player's, signed today. Without a
/// wage it stays an amateur contract.
pub fn signed(object: &[u8], person: u64, team: u64, wage: u32, today: Date) -> Vec<u8> {
    let mut bytes = object.to_vec();
    let mut set = |offset: usize, new: &[u8]| bytes[offset..offset + new.len()].copy_from_slice(new);
    set(PERSON_OFFSET, &person.to_le_bytes());
    set(CLUB_OFFSET, &team.to_le_bytes());
    set(SECOND_CLUB_OFFSET as usize, &team.to_le_bytes());
    set(WAGE_OFFSET, &wage.to_le_bytes());
    set(START_OFFSET, &today.bytes(0));
    set(JOINED_OFFSET, &today.bytes(0));
    let end = Date { year: today.year + NEW_CONTRACT_YEARS, day: LAST_DAY };
    set(END_OFFSET, &end.bytes(0));
    set(TYPE_OFFSET, &[if wage == 0 { AMATEUR } else { PROFESSIONAL }]);
    bytes
}

/// One write: the bytes at an address before and after.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Write {
    pub address: u64,
    pub expected: Vec<u8>,
    pub new: Vec<u8>,
}

impl Write {
    pub fn new(address: u64, expected: &[u8], new: &[u8]) -> Self {
        Self { address, expected: expected.to_vec(), new: new.to_vec() }
    }
}

/// Checks that new values fit in the object the game made.
pub fn is_valid_change(layout: &Layout, values: &Values) -> bool {
    let list_fits = values.clauses.len() <= layout.capacity()
        && (values.clauses.is_empty() || layout.clauses_begin != 0);
    let dates = match (layout.end, values.end) {
        (Some(_), Some(end)) => end.is_valid() && values.start < end,
        (None, None) => true,
        _ => false,
    };
    let status = (1..=MAX_STATUS).contains(&values.status);
    values.start.is_valid() && values.joined.is_valid() && dates && status && list_fits
}

/// The writes that turn `live` into `target`, in a safe order for a list the
/// game may read meanwhile: a shorter list is cut before its entries move, and
/// a longer list gets its entries before it grows. `spare` holds the bytes
/// after the list's end, as far as the new list reaches; without enough of
/// them there are no writes.
pub fn writes(
    object: u64,
    layout: &Layout,
    live: &Values,
    target: &Values,
    spare: &[u8],
) -> Option<Vec<Write>> {
    let mut writes = Vec::new();
    let field = |offset: usize, expected: &[u8], new: &[u8]| Write {
        address: object + offset as u64,
        expected: expected.to_vec(),
        new: new.to_vec(),
    };
    if live.wage != target.wage {
        writes.push(field(WAGE_OFFSET, &live.wage.to_le_bytes(), &target.wage.to_le_bytes()));
    }
    match (live.end, target.end) {
        (Some(live_end), Some(target_end)) if live_end != target_end => {
            let bits = layout.end_bits;
            writes.push(field(END_OFFSET, &live_end.bytes(bits), &target_end.bytes(bits)));
        }
        (Some(_), Some(_)) | (None, None) => {}
        _ => return None,
    }
    if live.start != target.start {
        let bits = layout.start_bits;
        writes.push(field(START_OFFSET, &live.start.bytes(bits), &target.start.bytes(bits)));
    }
    if live.joined != target.joined {
        let bits = layout.joined_bits;
        writes.push(field(JOINED_OFFSET, &live.joined.bytes(bits), &target.joined.bytes(bits)));
    }
    if live.status != target.status {
        writes.push(field(STATUS_OFFSET, &[live.status], &[target.status]));
    }
    if live.clauses == target.clauses {
        return Some(writes);
    }
    let mut old = clause_bytes(&live.clauses);
    old.extend_from_slice(spare);
    let new = clause_bytes(&target.clauses);
    let entries = Write {
        address: layout.clauses_begin,
        expected: old.get(..new.len())?.to_vec(),
        new: new.clone(),
    };
    let new_end = layout.clauses_begin + new.len() as u64;
    let end = field(CLAUSES_OFFSET + 8, &layout.clauses_end.to_le_bytes(), &new_end.to_le_bytes());
    let growing = target.clauses.len() > live.clauses.len();
    let resized = target.clauses.len() != live.clauses.len();
    if resized && !growing {
        writes.push(end.clone());
    }
    if entries.expected != entries.new {
        writes.push(entries);
    }
    if growing {
        writes.push(end);
    }
    Some(writes)
}

fn merged<T: Clone + PartialEq>(applied: &T, before: &T, after: &T) -> T {
    if after == before { applied.clone() } else { after.clone() }
}

/// Keeps what was applied first and adds what a later edit changed.
pub fn merge(applied: &Values, before: &Values, after: &Values) -> Values {
    Values {
        wage: merged(&applied.wage, &before.wage, &after.wage),
        start: merged(&applied.start, &before.start, &after.start),
        end: merged(&applied.end, &before.end, &after.end),
        joined: merged(&applied.joined, &before.joined, &after.joined),
        status: merged(&applied.status, &before.status, &after.status),
        clauses: merged(&applied.clauses, &before.clauses, &after.clauses),
    }
}

fn restored_field<T: Clone + PartialEq>(original: &T, applied: &T, live: &T) -> T {
    if live == applied && applied != original { original.clone() } else { live.clone() }
}

/// Puts back what was edited. A value the game changed after the edit, such
/// as a yearly wage rise, stays as the game left it.
pub fn restored(original: &Values, applied: &Values, live: &Values) -> Values {
    Values {
        wage: restored_field(&original.wage, &applied.wage, &live.wage),
        start: restored_field(&original.start, &applied.start, &live.start),
        end: restored_field(&original.end, &applied.end, &live.end),
        joined: restored_field(&original.joined, &applied.joined, &live.joined),
        status: restored_field(&original.status, &applied.status, &live.status),
        clauses: restored_field(&original.clauses, &applied.clauses, &live.clauses),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const VTABLE: u64 = 0x1_5604_4b08;

    pub fn clause(kind: u8, value: u32) -> Clause {
        Clause { kind, param: -1, value }
    }

    /// A contract object with its list at `begin`, `count` entries long.
    pub fn object(club: u64, begin: u64, count: u64, capacity: u64) -> Vec<u8> {
        let mut bytes = vec![0; LEN];
        bytes[..8].copy_from_slice(&VTABLE.to_le_bytes());
        bytes[PERSON_OFFSET..PERSON_OFFSET + 8].copy_from_slice(&club.to_le_bytes());
        bytes[CLUB_OFFSET..CLUB_OFFSET + 8].copy_from_slice(&club.to_le_bytes());
        bytes[WAGE_OFFSET..WAGE_OFFSET + 4].copy_from_slice(&47_247u32.to_le_bytes());
        bytes[END_OFFSET..END_OFFSET + 4].copy_from_slice(&Date { year: 2032, day: 182 }.bytes(0));
        bytes[START_OFFSET..START_OFFSET + 4].copy_from_slice(&Date { year: 2027, day: 247 }.bytes(0));
        bytes[JOINED_OFFSET..JOINED_OFFSET + 4].copy_from_slice(&Date { year: 2026, day: 182 }.bytes(0));
        bytes[STATUS_OFFSET] = 2;
        bytes[TYPE_OFFSET] = 1;
        let list = [begin, begin + count * 8, begin + capacity * 8];
        for (i, pointer) in list.into_iter().enumerate() {
            let at = CLAUSES_OFFSET + i * 8;
            bytes[at..at + 8].copy_from_slice(&pointer.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn signs_a_free_agent_with_an_amateurs_contract() {
        let mut amateur = object(0x77, 0, 0, 0);
        amateur[TYPE_OFFSET] = AMATEUR;
        assert!(!Layout::read(&amateur).unwrap().can_be_reused());
        amateur[WAGE_OFFSET..WAGE_OFFSET + 4].fill(0);
        assert!(Layout::read(&amateur).unwrap().can_be_reused());
        let today = Date { year: 2028, day: 300 };
        let layout = Layout::read(&signed(&amateur, 0x55, 0x88, 1500, today)).unwrap();
        assert_eq!((layout.person, layout.club, layout.wage), (0x55, 0x88, 1500));
        assert_eq!((layout.start, layout.joined), (today, today));
        assert_eq!(layout.end, Some(Date { year: 2030, day: 181 }));
        assert_eq!(layout.kind, PROFESSIONAL);
        let unpaid = Layout::read(&signed(&amateur, 0x55, 0x88, 0, today)).unwrap();
        assert_eq!(unpaid.kind, AMATEUR);
    }

    #[test]
    fn reads_the_fields_of_a_contract() {
        let layout = Layout::read(&object(0x9000, 0x5000, 2, 3)).unwrap();
        assert_eq!(layout.wage, 47_247);
        assert_eq!(layout.end, Some(Date { year: 2032, day: 182 }));
        assert_eq!(layout.start, Date { year: 2027, day: 247 });
        assert_eq!(layout.joined, Date { year: 2026, day: 182 });
        assert_eq!((layout.status, layout.kind), (2, 1));
        assert_eq!((layout.club, layout.clause_count(), layout.capacity()), (0x9000, 2, 3));
    }

    #[test]
    fn refuses_objects_that_are_not_contracts() {
        let mut bad_date = object(0x9000, 0x5000, 2, 3);
        bad_date[END_OFFSET] = 0;
        bad_date[END_OFFSET + 1] = 0;
        assert_eq!(Layout::read(&bad_date), None);
        assert_eq!(Layout::read(&object(0x9000, 0x5000, 3, 2)), None);
        assert_eq!(Layout::read(&object(0x9000, 0x5000, 2, 1000)), None);
        assert!(Layout::read(&object(0x9000, 0, 0, 0)).is_some());
    }

    #[test]
    fn changes_only_the_shown_status() {
        let layout = Layout::read(&object(0x9000, 0x5000, 0, 0)).unwrap();
        let live = layout.values(Vec::new());
        let mut target = live.clone();
        target.status = 1;
        let writes = writes(0x1000, &layout, &live, &target, &[]).unwrap();
        assert_eq!(writes.len(), 1);
        assert_eq!((writes[0].address, writes[0].new.as_slice()), (0x1000 + STATUS_OFFSET as u64, &[1][..]));
        target.status = 0;
        assert!(!is_valid_change(&layout, &target));
    }

    #[test]
    fn reads_contracts_with_no_end_date() {
        let mut open = object(0x9000, 0x5000, 0, 1);
        open[END_OFFSET..END_OFFSET + 4].copy_from_slice(&NO_END);
        let layout = Layout::read(&open).unwrap();
        assert_eq!(layout.end, None);
        let live = layout.values(Vec::new());
        let mut target = live.clone();
        target.wage = 10;
        assert!(is_valid_change(&layout, &target));
        target.end = Some(Date { year: 2030, day: 1 });
        assert!(!is_valid_change(&layout, &target));
    }

    #[test]
    fn keeps_the_bits_above_the_day() {
        // Rui Araki joined on 4 January 2027: 04 16 eb 07.
        let mut araki = object(0x9000, 0x5000, 0, 1);
        araki[START_OFFSET..START_OFFSET + 4].copy_from_slice(&[0x04, 0x16, 0xeb, 0x07]);
        let layout = Layout::read(&araki).unwrap();
        assert_eq!(layout.start, Date { year: 2027, day: 4 });
        let live = layout.values(Vec::new());
        let mut target = live.clone();
        target.start.day = 10;
        let writes = writes(0x1000, &layout, &live, &target, &[]).unwrap();
        assert_eq!(writes[0].expected, [0x04, 0x16, 0xeb, 0x07]);
        assert_eq!(writes[0].new, [0x0a, 0x16, 0xeb, 0x07]);
    }

    #[test]
    fn encodes_clauses_like_the_game() {
        let sudakov = [0xf0, 0x26, 0, 0, 0xff, 0xff, 0x20, 0];
        assert_eq!(Clause::read(&sudakov), clause(0x20, 9968));
        assert_eq!(clause(0x20, 9968).bytes(), sudakov);
    }

    fn values(clauses: Vec<Clause>) -> Values {
        Layout::read(&object(0x9000, 0x5000, clauses.len() as u64, 3)).unwrap().values(clauses)
    }

    #[test]
    fn writes_only_changed_fields() {
        let live = values(vec![clause(0x20, 100)]);
        let layout = Layout::read(&object(0x9000, 0x5000, 1, 3)).unwrap();
        let mut target = live.clone();
        target.wage = 50_000;
        let writes = writes(0x1000, &layout, &live, &target, &[]).unwrap();
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].address, 0x1000 + WAGE_OFFSET as u64);
        assert_eq!(writes[0].new, 50_000u32.to_le_bytes());
    }

    #[test]
    fn cuts_a_shorter_list_before_moving_its_entries() {
        let live = values(vec![clause(0x20, 100), clause(0x26, 200)]);
        let layout = Layout::read(&object(0x9000, 0x5000, 2, 3)).unwrap();
        let target = values(vec![clause(0x26, 200)]);
        let writes = writes(0x1000, &layout, &live, &target, &[]).unwrap();
        assert_eq!(writes[0].address, 0x1000 + CLAUSES_OFFSET as u64 + 8);
        assert_eq!(writes[0].new, (0x5000u64 + 8).to_le_bytes());
        assert_eq!(writes[1].address, 0x5000);
        assert_eq!(writes[1].new, clause(0x26, 200).bytes());
    }

    #[test]
    fn fills_spare_room_before_growing_the_list() {
        let live = values(vec![clause(0x20, 100)]);
        let layout = Layout::read(&object(0x9000, 0x5000, 1, 3)).unwrap();
        let target = values(vec![clause(0x20, 100), clause(0x26, 200)]);
        let writes = writes(0x1000, &layout, &live, &target, &[9; 8]).unwrap();
        assert_eq!(super::writes(0x1000, &layout, &live, &target, &[]), None);
        assert_eq!(writes[0].address, 0x5000);
        assert_eq!(writes[0].expected[8..], [9; 8]);
        assert_eq!(writes[1].new, (0x5000u64 + 16).to_le_bytes());
    }

    #[test]
    fn checks_dates_and_room_for_clauses() {
        let layout = Layout::read(&object(0x9000, 0x5000, 1, 2)).unwrap();
        let mut target = values(vec![clause(0x20, 1)]);
        assert!(is_valid_change(&layout, &target));
        target.end = Some(Date { year: 2025, day: 1 });
        assert!(!is_valid_change(&layout, &target));
        let too_many = values(vec![clause(0x20, 1); 3]);
        assert!(!is_valid_change(&layout, &too_many));
    }

    #[test]
    fn restores_edits_and_keeps_later_game_changes() {
        let original = values(vec![clause(0x20, 100)]);
        let mut applied = original.clone();
        applied.wage = 90_000;
        applied.end = Some(Date { year: 2035, day: 182 });
        let mut live = applied.clone();
        live.end = Some(Date { year: 2036, day: 182 });
        let target = restored(&original, &applied, &live);
        assert_eq!(target.wage, original.wage);
        assert_eq!(target.end.map(|end| end.year), Some(2036));
    }

    #[test]
    fn merges_later_edits_into_what_was_applied() {
        let original = values(vec![clause(0x20, 100)]);
        let mut first = original.clone();
        first.wage = 90_000;
        let mut second = first.clone();
        second.clauses.clear();
        let merged = merge(&first, &first, &second);
        assert_eq!((merged.wage, merged.clauses.len()), (90_000, 0));
    }
}
