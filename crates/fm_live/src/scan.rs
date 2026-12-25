use memchr::memmem;

use crate::memory::{Memory, Region};

const CHUNK_LEN: usize = 1 << 20;
pub const MAX_WRITE_LEN: usize = 4096;
pub const MAX_RESULTS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteError {
    TooLong,
    LengthMismatch,
    NotData,
    ReadFailed,
    Unexpected,
    WriteFailed,
    CannotPause,
}

/// One change: an address, the bytes it must hold and the bytes it gets.
pub type Change = (u64, Vec<u8>, Vec<u8>);

fn differences(a: &[u8], b: &[u8], limit: usize) -> usize {
    let mut found = 0;
    for (x, y) in a.iter().zip(b) {
        if x != y {
            found += 1;
            if found > limit {
                break;
            }
        }
    }
    found
}

fn scan_chunk(chunk: &[u8], base: u64, pattern: &[u8], tolerance: usize, found: &mut Vec<u64>) {
    if tolerance == 0 {
        found.extend(memmem::find_iter(chunk, pattern).map(|offset| base + offset as u64));
        return;
    }
    for (offset, window) in chunk.windows(pattern.len()).enumerate() {
        if differences(window, pattern, tolerance) <= tolerance {
            found.push(base + offset as u64);
        }
    }
}

fn scan_region(memory: &impl Memory, region: Region, pattern: &[u8], tolerance: usize, buffer: &mut [u8], found: &mut Vec<u64>) {
    let overlap = pattern.len() as u64 - 1;
    let end = region.start + region.len;
    let mut address = region.start;
    while address < end {
        let len = (end - address).min(buffer.len() as u64) as usize;
        if len >= pattern.len() && memory.read(address, &mut buffer[..len]) {
            scan_chunk(&buffer[..len], address, pattern, tolerance, found);
        }
        if address + len as u64 >= end {
            break;
        }
        address += len as u64 - overlap;
    }
}

/// Finds a pattern in the game's data. Tolerance allows that many differing
/// bytes, for values training has changed since the last save. The scanner's
/// own buffers are left out, as they hold a copy of what it looks for.
pub fn find(memory: &impl Memory, pattern: &[u8], tolerance: usize) -> Vec<u64> {
    if pattern.is_empty() {
        return Vec::new();
    }
    let mut buffer = vec![0u8; CHUNK_LEN.max(pattern.len() * 2)];
    let own_buffer = Region { start: buffer.as_ptr() as u64, len: buffer.len() as u64 };
    let own_pattern = Region { start: pattern.as_ptr() as u64, len: pattern.len() as u64 };
    let mut found = Vec::new();
    for region in memory.data_regions() {
        scan_region(memory, region, pattern, tolerance, &mut buffer, &mut found);
    }
    found.retain(|&address| {
        !own_buffer.contains(address, 1) && !own_pattern.contains(address, 1)
    });
    found.sort_unstable();
    found.dedup();
    buffer.fill(0);
    found
}

/// Compares a pattern after every marker. Scanning markers first makes this
/// fast even when training has changed some of the pattern's values.
pub fn find_after_marker(
    memory: &impl Memory,
    marker: &[u8],
    pattern: &[u8],
    tolerance: usize,
) -> Vec<(u64, usize)> {
    let mut current = vec![0u8; pattern.len()];
    let mut found: Vec<(u64, usize)> = find(memory, marker, 0)
        .into_iter()
        .filter_map(|address| {
            let start = address + marker.len() as u64;
            if !memory.read(start, &mut current) {
                return None;
            }
            let count = differences(&current, pattern, tolerance);
            (count <= tolerance).then_some((start, count))
        })
        .collect();
    current.fill(0);
    found.sort_unstable_by_key(|&(_, count)| count);
    found
}

/// Writes only over the exact bytes the caller expects, inside data memory.
pub fn write_checked(memory: &impl Memory, address: u64, expected: &[u8], new: &[u8]) -> Result<(), WriteError> {
    if new.len() > MAX_WRITE_LEN {
        return Err(WriteError::TooLong);
    }
    if expected.len() != new.len() {
        return Err(WriteError::LengthMismatch);
    }
    let len = new.len() as u64;
    if !memory.data_regions().iter().any(|region| region.contains(address, len)) {
        return Err(WriteError::NotData);
    }
    let mut current = vec![0u8; new.len()];
    if !memory.read(address, &mut current) {
        return Err(WriteError::ReadFailed);
    }
    if current != expected {
        return Err(WriteError::Unexpected);
    }
    if memory.write(address, new) {
        Ok(())
    } else {
        Err(WriteError::WriteFailed)
    }
}

/// Makes every change with the process stopped, or none of them. Everything
/// is checked and allocated before the process stops: see `Memory::pause`.
pub fn apply_checked(memory: &impl Memory, changes: &[Change]) -> Result<(), WriteError> {
    let regions = memory.data_regions();
    for (address, expected, new) in changes {
        if new.len() > MAX_WRITE_LEN {
            return Err(WriteError::TooLong);
        }
        if expected.len() != new.len() {
            return Err(WriteError::LengthMismatch);
        }
        if !regions.iter().any(|region| region.contains(*address, new.len() as u64)) {
            return Err(WriteError::NotData);
        }
    }
    let mut current = [0u8; MAX_WRITE_LEN];
    let paused = memory.pause().ok_or(WriteError::CannotPause)?;
    let result = apply_paused(memory, changes, &mut current);
    drop(paused);
    result
}

fn apply_paused(memory: &impl Memory, changes: &[Change], current: &mut [u8]) -> Result<(), WriteError> {
    for (address, expected, _) in changes {
        let current = &mut current[..expected.len()];
        if !memory.read(*address, current) {
            return Err(WriteError::ReadFailed);
        }
        if current != expected.as_slice() {
            return Err(WriteError::Unexpected);
        }
    }
    for (done, (address, _, new)) in changes.iter().enumerate() {
        if !memory.write(*address, new) {
            for (address, expected, _) in changes[..done].iter().rev() {
                memory.write(*address, expected);
            }
            return Err(WriteError::WriteFailed);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeMemory {
        start: u64,
        bytes: RefCell<Vec<u8>>,
    }

    impl FakeMemory {
        fn new(bytes: Vec<u8>) -> Self {
            Self { start: 0x1000, bytes: RefCell::new(bytes) }
        }
    }

    impl Memory for FakeMemory {
        fn data_regions(&self) -> Vec<Region> {
            vec![Region { start: self.start, len: self.bytes.borrow().len() as u64 }]
        }

        fn read(&self, address: u64, buffer: &mut [u8]) -> bool {
            let start = (address - self.start) as usize;
            match self.bytes.borrow().get(start..start + buffer.len()) {
                Some(source) => {
                    buffer.copy_from_slice(source);
                    true
                }
                None => false,
            }
        }

        fn write(&self, address: u64, bytes: &[u8]) -> bool {
            let start = (address - self.start) as usize;
            self.bytes.borrow_mut()[start..start + bytes.len()].copy_from_slice(bytes);
            true
        }

        fn pause(&self) -> Option<Box<dyn std::any::Any>> {
            Some(Box::new(()))
        }
    }

    const PATTERN: &[u8] = b"attribute-block";

    fn memory_with_pattern_at(offset: usize, total: usize) -> FakeMemory {
        let mut bytes = vec![0u8; total];
        bytes[offset..offset + PATTERN.len()].copy_from_slice(PATTERN);
        FakeMemory::new(bytes)
    }

    #[test]
    fn finds_an_exact_match() {
        let memory = memory_with_pattern_at(100, 500);
        assert_eq!(find(&memory, PATTERN, 0), [0x1000 + 100]);
    }

    #[test]
    fn finds_a_match_across_chunks() {
        let offset = CHUNK_LEN - 4;
        let memory = memory_with_pattern_at(offset, CHUNK_LEN * 2);
        assert_eq!(find(&memory, PATTERN, 0), [0x1000 + offset as u64]);
    }

    #[test]
    fn finds_every_copy() {
        let memory = memory_with_pattern_at(100, 500);
        memory.write(0x1000 + 300, PATTERN);
        assert_eq!(find(&memory, PATTERN, 0).len(), 2);
    }

    #[test]
    fn tolerates_changed_values_only_up_to_the_limit() {
        let memory = memory_with_pattern_at(100, 500);
        memory.write(0x1000 + 103, b"XY");
        assert!(find(&memory, PATTERN, 1).is_empty());
        assert_eq!(find(&memory, PATTERN, 2), [0x1000 + 100]);
    }

    #[test]
    fn reports_nothing_when_absent() {
        assert!(find(&FakeMemory::new(vec![0; 500]), PATTERN, 0).is_empty());
    }

    #[test]
    fn compares_after_each_marker() {
        let memory = FakeMemory::new(vec![0; 500]);
        memory.write(0x1000 + 100, b"MARKattribute-block");
        memory.write(0x1000 + 300, b"MARKattribXYe-block");
        memory.write(0x1000 + 400, b"MARKzzzzzzzzzzzzzzz");
        assert_eq!(
            find_after_marker(&memory, b"MARK", PATTERN, 3),
            [(0x1000 + 104, 0), (0x1000 + 304, 2)]
        );
    }

    #[test]
    fn writes_over_the_expected_bytes() {
        let memory = memory_with_pattern_at(100, 500);
        assert_eq!(write_checked(&memory, 0x1000 + 100, b"attr", b"ATTR"), Ok(()));
        assert_eq!(&memory.bytes.borrow()[100..104], b"ATTR");
    }

    #[test]
    fn refuses_a_write_when_the_bytes_changed() {
        let memory = memory_with_pattern_at(100, 500);
        assert_eq!(write_checked(&memory, 0x1000 + 100, b"nope", b"ATTR"), Err(WriteError::Unexpected));
        assert_eq!(&memory.bytes.borrow()[100..104], b"attr");
    }

    #[test]
    fn refuses_a_write_outside_data_memory() {
        let memory = memory_with_pattern_at(100, 500);
        assert_eq!(write_checked(&memory, 0x10, b"attr", b"ATTR"), Err(WriteError::NotData));
        assert_eq!(write_checked(&memory, 0x1000 + 498, b"attr", b"ATTR"), Err(WriteError::NotData));
    }

    #[test]
    fn makes_every_change_or_none() {
        let memory = memory_with_pattern_at(100, 500);
        let change = |at: u64, old: &[u8], new: &[u8]| (0x1000 + at, old.to_vec(), new.to_vec());
        let good = [change(100, b"attr", b"ATTR"), change(200, &[0, 0], &[1, 2])];
        assert_eq!(apply_checked(&memory, &good), Ok(()));
        assert_eq!(&memory.bytes.borrow()[100..104], b"ATTR");
        assert_eq!(&memory.bytes.borrow()[200..202], [1, 2]);
        let bad = [change(100, b"ATTR", b"attr"), change(200, &[0, 0], &[3, 3])];
        assert_eq!(apply_checked(&memory, &bad), Err(WriteError::Unexpected));
        assert_eq!(&memory.bytes.borrow()[100..104], b"ATTR");
        let outside = [change(100, b"ATTR", b"attr"), change(499, &[0, 0], &[3, 3])];
        assert_eq!(apply_checked(&memory, &outside), Err(WriteError::NotData));
    }

    #[test]
    fn refuses_mismatched_or_oversized_writes() {
        let memory = memory_with_pattern_at(100, 500);
        assert_eq!(write_checked(&memory, 0x1000, b"ab", b"abc"), Err(WriteError::LengthMismatch));
        let long = vec![0; MAX_WRITE_LEN + 1];
        assert_eq!(write_checked(&memory, 0x1000, &long, &long), Err(WriteError::TooLong));
    }
}
