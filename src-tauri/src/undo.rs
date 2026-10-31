use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub key: String,
    pub name: String,
    pub address: u64,
    pub original: Snapshot,
    pub applied: Snapshot,
}

/// What was changed in one run of the game. Addresses mean nothing in another
/// run, so the log names the process and its marker, which changes every launch.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct UndoLog {
    pub pid: String,
    pub marker: Vec<u8>,
    pub changes: Vec<Change>,
}

fn merged<T: Copy + PartialEq>(applied: T, before: T, after: T) -> T {
    if after == before { applied } else { after }
}

impl UndoLog {
    pub fn for_game(pid: String, marker: Vec<u8>) -> Self {
        Self { pid, marker, changes: Vec::new() }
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
            }
            None => self.changes.push(change),
        }
        self.changes.retain(|known| known.original != known.applied);
    }

    pub fn forget(&mut self, address: u64) {
        self.changes.retain(|known| known.address != address);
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
    if unknown.count() > RESTORE_TOLERANCE {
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
        Change { key: "Otamendi".into(), name: "Otamendi".into(), address, original, applied }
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
