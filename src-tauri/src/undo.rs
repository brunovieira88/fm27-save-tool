use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::club::ClubChange;
use crate::condition::{self, StateChange};
use crate::contract;
use crate::person::PersonChange;
use crate::squad::Entry;
use crate::transfer::Placement;

/// Bytes that may differ from what was recorded, for values the game changed
/// since. More than this means the memory no longer holds the same player.
const RESTORE_TOLERANCE: usize = 24;

/// The values of a player in the running game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub block: Vec<u8>,
    pub current: u16,
    pub potential: u16,
    pub peak: u8,
}

/// A contract the editor changed. The vtable confirms the object is still a
/// contract when it is put back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractChange {
    pub address: u64,
    pub vtable: Vec<u8>,
    pub original: contract::Values,
    pub applied: contract::Values,
}

/// A contract that an amateur gave to a free agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signing {
    pub contract: u64,
    pub original: Vec<u8>,
    pub amateur: u64,
    /// Where the amateur was.
    pub placement: Placement,
}

/// Money that went from one club's balance to another's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    /// Addresses of the balances.
    pub buyer: u64,
    pub seller: u64,
    pub fee: u32,
}

/// A player the editor moved to another club.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferChange {
    pub original: Placement,
    pub applied: Placement,
    pub signing: Option<Signing>,
    /// Places where a team named the player captain or vice-captain.
    pub captain_of: Vec<u64>,
    pub payments: Vec<Payment>,
    /// Every team in the two placements, with its id.
    #[serde(default)]
    pub teams: Vec<(u64, u32)>,
}

/// A shirt number, as the byte in the contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberChange {
    pub contract: u64,
    pub original: u8,
    pub applied: u8,
}

/// What a player's statuses said about one registration, before and after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistrationChange {
    pub team: u64,
    pub team_id: u32,
    pub group: u8,
    pub original: Vec<Entry>,
    pub applied: Vec<Entry>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SquadChange {
    pub number: Option<NumberChange>,
    pub registrations: Vec<RegistrationChange>,
    /// Fitness, morale, injuries, bans and complaints.
    #[serde(default)]
    pub states: Vec<StateChange>,
}

impl SquadChange {
    fn is_empty(&self) -> bool {
        self.number.is_none() && self.registrations.is_empty() && self.states.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub key: String,
    pub name: String,
    pub address: u64,
    /// The person's unique id. Another player can take over the address when
    /// a career is loaded without closing the game.
    #[serde(default)]
    pub uid: Option<u32>,
    pub original: Snapshot,
    pub applied: Snapshot,
    /// Logs from before contracts could be edited have none.
    #[serde(default)]
    pub contract: Option<ContractChange>,
    #[serde(default)]
    pub transfer: Option<TransferChange>,
    #[serde(default)]
    pub squad: SquadChange,
    #[serde(default)]
    pub person: PersonChange,
}

/// Someone who only works as staff, at the address of the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaffChange {
    pub name: String,
    pub address: u64,
    pub uid: u32,
    pub change: PersonChange,
}

impl Change {
    fn changes_something(&self) -> bool {
        self.original != self.applied
            || self.contract.is_some()
            || self.transfer.is_some()
            || !self.squad.is_empty()
            || !self.person.is_empty()
    }
}

/// Keeps the first original of a contract and adds what later edits applied.
fn record_contract(known: &mut Option<ContractChange>, change: Option<ContractChange>) {
    let Some(change) = change else {
        return;
    };
    match known {
        Some(known) if known.address == change.address => {
            known.applied = contract::merge(&known.applied, &change.original, &change.applied);
        }
        _ => *known = Some(change),
    }
    if known.as_ref().is_some_and(|known| known.original == known.applied) {
        *known = None;
    }
}

/// Keeps where the player was before the first transfer.
fn record_transfer(known: &mut Option<TransferChange>, change: Option<TransferChange>) {
    let Some(change) = change else {
        return;
    };
    let change = match known.take() {
        Some(mut first) => {
            first.applied = change.applied;
            first.payments.extend(change.payments);
            first.teams.extend(change.teams);
            first.teams.sort_unstable();
            first.teams.dedup();
            first
        }
        None => change,
    };
    let (original, applied) = (&change.original, &change.applied);
    let moved = original.team != applied.team
        || original.squads != applied.squads
        || original.contract_team != applied.contract_team;
    *known = (moved || !change.payments.is_empty()).then_some(change);
}

/// Keeps the first number and registrations, and what the last edits applied.
fn record_squad(known: &mut SquadChange, change: SquadChange) {
    if let Some(change) = change.number {
        known.number = match known.number.take() {
            Some(first) if first.contract == change.contract => {
                Some(NumberChange { applied: change.applied, ..first })
            }
            _ => Some(change),
        };
    }
    for change in change.registrations {
        let same = |known: &&mut RegistrationChange| (known.team, known.group) == (change.team, change.group);
        match known.registrations.iter_mut().find(same) {
            Some(first) => first.applied = change.applied,
            None => known.registrations.push(change),
        }
    }
    condition::record(&mut known.states, change.states);
    known.number.take_if(|number| number.original == number.applied);
    known.registrations.retain(|registration| registration.original != registration.applied);
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Swapped {
    /// The address of the person.
    pub person: u64,
    pub uid: u32,
    /// The contract from before the trade.
    pub contract: u64,
}

/// Two staff members who traded clubs, jobs and contracts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaffSwap {
    pub name: String,
    pub people: [Swapped; 2],
}

impl StaffSwap {
    pub fn involves(&self, person: u64) -> bool {
        self.people.iter().any(|one| one.person == person)
    }
}

/// What was changed in one run of the game. Addresses mean nothing in another
/// run, so the log names the process and its marker, which changes every launch.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct UndoLog {
    pub pid: String,
    pub marker: Vec<u8>,
    pub changes: Vec<Change>,
    #[serde(default)]
    pub staff: Vec<StaffChange>,
    /// In the order they were made, because they are undone backwards.
    #[serde(default)]
    pub swaps: Vec<StaffSwap>,
    #[serde(default)]
    pub clubs: Vec<ClubChange>,
}

fn merged<T: Copy + PartialEq>(applied: T, before: T, after: T) -> T {
    if after == before { applied } else { after }
}

impl UndoLog {
    pub fn for_game(pid: String, marker: Vec<u8>) -> Self {
        Self { pid, marker, ..Self::default() }
    }

    /// A missing or damaged log has nothing that can be restored.
    pub fn load(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec(self)?)?;
        fs::rename(temporary, path)
    }

    /// Keeps the first original of a player. Later edits only add to what was
    /// applied, so values the game changed in between stay out of the record.
    pub fn record(&mut self, change: Change) {
        match self.changes.iter_mut().find(|known| known.address == change.address) {
            Some(known) => {
                let (before, after) = (&change.original, &change.applied);
                for (i, applied) in known.applied.block.iter_mut().enumerate() {
                    *applied = merged(*applied, before.block[i], after.block[i]);
                }
                let applied = &mut known.applied;
                applied.current = merged(applied.current, before.current, after.current);
                applied.potential = merged(applied.potential, before.potential, after.potential);
                applied.peak = merged(applied.peak, before.peak, after.peak);
                record_contract(&mut known.contract, change.contract);
                record_transfer(&mut known.transfer, change.transfer);
                record_squad(&mut known.squad, change.squad);
                known.person.record(change.person);
            }
            None => {
                let mut change = change;
                let contract = change.contract.take();
                record_contract(&mut change.contract, contract);
                self.changes.push(change);
            }
        }
        self.changes.retain(Change::changes_something);
    }

    pub fn record_staff(&mut self, change: StaffChange) {
        match self.staff.iter_mut().find(|known| known.address == change.address) {
            Some(known) => known.change.record(change.change),
            None => self.staff.push(change),
        }
        self.staff.retain(|known| !known.change.is_empty());
    }

    pub fn record_club(&mut self, change: ClubChange) {
        match self.clubs.iter_mut().find(|known| known.team == change.team) {
            Some(known) => condition::record(&mut known.states, change.states),
            None => self.clubs.push(change),
        }
        self.clubs.retain(|known| !known.states.is_empty());
    }

    /// Trading the same two back right after leaves nothing to undo.
    pub fn record_swap(&mut self, swap: StaffSwap) {
        let undoes = self.swaps.last().is_some_and(|last| {
            let ([a, b], [c, d]) = (&last.people, &swap.people);
            let (first, second) = if a.person == c.person { (c, d) } else { (d, c) };
            (a.person, b.person) == (first.person, second.person)
                && (a.contract, b.contract) == (second.contract, first.contract)
        });
        if undoes {
            self.swaps.pop();
        } else {
            self.swaps.push(swap);
        }
    }

    pub fn forget_swap(&mut self, swap: &StaffSwap) {
        if let Some(at) = self.swaps.iter().rposition(|known| known == swap) {
            self.swaps.remove(at);
        }
    }

    pub fn forget(&mut self, address: u64) {
        self.changes.retain(|known| known.address != address);
        self.staff.retain(|known| known.address != address);
        self.clubs.retain(|known| known.team != address);
    }
}

/// Puts back only what was edited, keeping what the game changed by itself.
/// Returns nothing when the memory no longer looks like this player.
pub fn restored(change: &Change, live: &Snapshot) -> Option<Snapshot> {
    let (original, applied) = (&change.original, &change.applied);
    if live.block.len() != original.block.len() {
        return None;
    }
    let values = || live.block.iter().zip(&original.block).zip(&applied.block);
    let unknown = values().filter(|((live, original), applied)| live != original && live != applied);
    // Without an edit of its own the block is not written, and training may
    // have changed any of it.
    if original.block != applied.block && unknown.count() > RESTORE_TOLERANCE {
        return None;
    }
    let block = values()
        .map(|((live, original), applied)| if applied == original { *live } else { *original })
        .collect();
    let current = if applied.current == original.current { live.current } else { original.current };
    let potential =
        if applied.potential == original.potential { live.potential } else { original.potential };
    let peak = if live.peak == applied.peak { original.peak } else { live.peak };
    Some(Snapshot { block, current, potential, peak })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(fill: u8, current: u16) -> Snapshot {
        Snapshot { block: vec![fill; 69], current, potential: 160, peak: 150 }
    }

    fn change(address: u64, original: Snapshot, applied: Snapshot) -> Change {
        Change {
            key: "Otamendi".into(),
            name: "Otamendi".into(),
            address, uid: Some(1),
            original,
            applied,
            contract: None,
            transfer: None,
            squad: SquadChange::default(),
            person: PersonChange::default(),
        }
    }

    fn contract_values(wage: u32) -> contract::Values {
        let date = contract::Date { year: 2030, day: 182 };
        contract::Values { wage, start: date, end: Some(date), joined: date, status: 2, clauses: Vec::new() }
    }

    fn contract_change(original: u32, applied: u32) -> Option<ContractChange> {
        Some(ContractChange {
            address: 0x5000,
            vtable: vec![2; 8],
            original: contract_values(original),
            applied: contract_values(applied),
        })
    }

    #[test]
    fn reads_a_log_from_before_contracts() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("originals.json");
        let old = r#"{"pid":"1","marker":[1],"changes":[{"key":"k","name":"n","address":4096,
            "original":{"block":[1],"current":1,"potential":2,"peak":1},
            "applied":{"block":[2],"current":1,"potential":2,"peak":1}}]}"#;
        fs::write(&path, old).unwrap();
        let log = UndoLog::load(&path);
        assert_eq!(log.changes.len(), 1);
        assert_eq!(log.changes[0].contract, None);
        assert_eq!(log.changes[0].transfer, None);
        assert_eq!(log.changes[0].squad, SquadChange::default());
        assert!(log.changes[0].person.is_empty() && log.staff.is_empty());
    }

    fn squad_change(number: (u8, u8), registration: (Vec<Entry>, Vec<Entry>)) -> Change {
        let mut change = change(0x1000, snapshot(60, 150), snapshot(60, 150));
        let (original, applied) = number;
        change.squad.number = Some(NumberChange { contract: 0x5000, original, applied });
        let (original, applied) = registration;
        let registration = RegistrationChange { team: 0x7000, team_id: 1, group: 8, original, applied };
        change.squad.registrations.push(registration);
        change
    }

    #[test]
    fn keeps_the_first_number_and_registration_across_edits() {
        let entry = vec![Entry([1; 16])];
        let mut log = UndoLog::for_game("1".into(), vec![1; 8]);
        log.record(squad_change((10, 7), (entry.clone(), Vec::new())));
        log.record(squad_change((7, 9), (Vec::new(), entry.clone())));
        let squad = &log.changes[0].squad;
        assert_eq!(squad.number, Some(NumberChange { contract: 0x5000, original: 10, applied: 9 }));
        assert!(squad.registrations.is_empty());
        log.record(squad_change((9, 10), (entry.clone(), entry)));
        assert!(log.changes.is_empty());
    }

    fn moved(from: u64, to: u64) -> Change {
        let placement = |team| Placement {
            team,
            squads: vec![team],
            contract: 0x9000,
            contract_team: team,
            contract_second: team,
            contract_joined: [1; 4],
            player_joined: [1; 4],
            agreements: 0,
        };
        let mut change = change(0x1000, snapshot(60, 150), snapshot(60, 150));
        change.transfer = Some(TransferChange {
            original: placement(from),
            applied: placement(to),
            signing: None,
            captain_of: Vec::new(),
            payments: Vec::new(),
            teams: Vec::new(),
        });
        change
    }

    #[test]
    fn keeps_the_first_club_across_transfers() {
        let mut log = UndoLog::for_game("1".into(), vec![1; 8]);
        log.record(moved(1, 2));
        log.record(moved(2, 3));
        let transfer = log.changes[0].transfer.as_ref().unwrap();
        assert_eq!((transfer.original.team, transfer.applied.team), (1, 3));
        log.record(change(0x1000, snapshot(60, 150), edited(2, 80)));
        assert!(log.changes[0].transfer.is_some());
        log.record(change(0x1000, edited(2, 80), snapshot(60, 150)));
        log.record(moved(3, 1));
        assert!(log.changes.is_empty());
    }

    #[test]
    fn records_a_contract_edit_alone() {
        let mut log = UndoLog::for_game("1".into(), vec![1; 8]);
        let mut only_contract = change(0x1000, snapshot(60, 150), snapshot(60, 150));
        only_contract.contract = contract_change(100, 200);
        log.record(only_contract);
        assert_eq!(log.changes.len(), 1);
        let mut back = change(0x1000, snapshot(60, 150), snapshot(60, 150));
        back.contract = contract_change(200, 100);
        log.record(back);
        assert!(log.changes.is_empty());
    }

    #[test]
    fn keeps_the_first_contract_original_across_edits() {
        let mut log = UndoLog::for_game("1".into(), vec![1; 8]);
        let mut first = change(0x1000, snapshot(60, 150), edited(2, 80));
        first.contract = contract_change(100, 200);
        log.record(first);
        let mut second = change(0x1000, edited(2, 80), edited(2, 80));
        second.contract = contract_change(200, 300);
        log.record(second);
        let contract = log.changes[0].contract.as_ref().unwrap();
        assert_eq!((contract.original.wage, contract.applied.wage), (100, 300));
    }

    fn edited(index: usize, value: u8) -> Snapshot {
        let mut applied = snapshot(60, 150);
        applied.block[index] = value;
        applied
    }

    #[test]
    fn saves_and_reads_the_log() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("data/originals.json");
        let mut log = UndoLog::for_game("7324".into(), vec![1; 8]);
        log.record(change(0x1000, snapshot(60, 150), edited(2, 80)));
        log.save(&path).unwrap();
        let read = UndoLog::load(&path);
        assert_eq!(read.pid, "7324");
        assert_eq!(read.marker, vec![1; 8]);
        assert_eq!(read.changes[0].applied.block[2], 80);
    }

    #[test]
    fn treats_a_damaged_log_as_empty() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("originals.json");
        fs::write(&path, "{").unwrap();
        assert!(UndoLog::load(&path).changes.is_empty());
        assert!(UndoLog::load(&folder.path().join("missing.json")).changes.is_empty());
    }

    #[test]
    fn keeps_the_first_original_across_edits() {
        let mut log = UndoLog::for_game("1".into(), vec![1; 8]);
        log.record(change(0x1000, snapshot(60, 150), edited(2, 80)));
        log.record(change(0x1000, edited(2, 80), {
            let mut next = edited(2, 80);
            next.block[3] = 90;
            next
        }));
        assert_eq!(log.changes.len(), 1);
        assert_eq!(log.changes[0].original, snapshot(60, 150));
        assert_eq!(log.changes[0].applied.block[2], 80);
        assert_eq!(log.changes[0].applied.block[3], 90);
    }

    #[test]
    fn drops_a_player_edited_back_to_the_original() {
        let mut log = UndoLog::for_game("1".into(), vec![1; 8]);
        log.record(change(0x1000, snapshot(60, 150), edited(2, 80)));
        log.record(change(0x1000, edited(2, 80), snapshot(60, 150)));
        assert!(log.changes.is_empty());
    }

    #[test]
    fn does_not_record_an_edit_that_changed_nothing() {
        let mut log = UndoLog::for_game("1".into(), vec![1; 8]);
        log.record(change(0x1000, snapshot(60, 150), snapshot(60, 150)));
        assert!(log.changes.is_empty());
    }

    #[test]
    fn restores_edits_and_keeps_training() {
        let record = change(0x1000, snapshot(60, 150), edited(2, 80));
        let mut live = edited(2, 80);
        live.block[10] = 61;
        live.current = 151;
        let target = restored(&record, &live).unwrap();
        assert_eq!(target.block[2], 60);
        assert_eq!(target.block[10], 61);
        assert_eq!(target.current, 151);
    }

    #[test]
    fn restores_abilities_and_the_peak_they_raised() {
        let mut applied = snapshot(60, 170);
        applied.potential = 180;
        applied.peak = 170;
        let record = change(0x1000, snapshot(60, 150), applied.clone());
        let target = restored(&record, &applied).unwrap();
        assert_eq!((target.current, target.potential, target.peak), (150, 160, 150));
    }

    #[test]
    fn keeps_a_peak_the_game_raised_later() {
        let mut applied = snapshot(60, 170);
        applied.peak = 170;
        let record = change(0x1000, snapshot(60, 150), applied.clone());
        applied.peak = 172;
        assert_eq!(restored(&record, &applied).unwrap().peak, 172);
    }

    #[test]
    fn refuses_memory_that_is_no_longer_the_player() {
        let record = change(0x1000, snapshot(60, 150), edited(2, 80));
        let live = snapshot(7, 150);
        assert_eq!(restored(&record, &live), None);
    }
}
