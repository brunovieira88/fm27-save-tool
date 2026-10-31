use std::io::{Read, Seek, SeekFrom};

use crate::SaveError;

const MAGIC: &[u8] = b"\x02\x01fmf.";
/// Fixed header; block offsets in the index are relative to its end.
pub(crate) const HEADER_LEN: u64 = 26;
/// Marker between the last block and the compressed index.
const MARKER_LEN: u64 = 9;
const COMPRESSION_ZSTD: u8 = 3;
const ZSTD_MAGIC: &[u8] = &[0x28, 0xb5, 0x2f, 0xfd];
const MAX_NAME_LEN: usize = 120;
const ENTRY_SIZES_LEN: usize = 24;
/// Guards against absurd sizes in damaged files.
const MAX_BLOCK_LEN: u64 = 1 << 30;
const MAX_INDEX_LEN: u64 = 64 << 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub ext: String,
    pub offset: u64,
    pub compressed: u64,
    pub uncompressed: u64,
    /// Where `offset` is stored inside the decompressed index.
    pub(crate) index_pos: usize,
}

impl Entry {
    pub(crate) fn start(&self) -> u64 {
        self.offset + HEADER_LEN
    }

    pub(crate) fn range(&self) -> std::ops::Range<usize> {
        self.start() as usize..(self.start() + self.compressed) as usize
    }
}

#[derive(Debug)]
pub struct Index {
    /// File position where the compressed index starts.
    pub start: u64,
    pub(crate) raw: Vec<u8>,
    pub entries: Vec<Entry>,
}

impl Index {
    pub fn read<R: Read + Seek>(reader: &mut R) -> Result<Self, SaveError> {
        let len = reader.seek(SeekFrom::End(0))?;
        let mut header = [0u8; HEADER_LEN as usize];
        reader.seek(SeekFrom::Start(0))?;
        reader
            .read_exact(&mut header)
            .map_err(|_| SaveError::NotASave)?;
        if !header.starts_with(MAGIC) {
            return Err(SaveError::NotASave);
        }
        if header[25] != COMPRESSION_ZSTD {
            return Err(SaveError::UnknownFormat("compression method"));
        }

        let marker = u64::from_le_bytes(header[9..17].try_into().unwrap()).saturating_add(9);
        let start = marker.saturating_add(MARKER_LEN);
        if start >= len {
            return Err(SaveError::Corrupted("index position".into()));
        }
        let mut found = [0u8; MAGIC.len()];
        reader.seek(SeekFrom::Start(marker))?;
        reader.read_exact(&mut found)?;
        if found != MAGIC {
            return Err(SaveError::Corrupted("index marker".into()));
        }

        reader.seek(SeekFrom::Start(start))?;
        let mut decoder = zstd::stream::Decoder::new(reader.by_ref())
            .map_err(|e| SaveError::Corrupted(e.to_string()))?;
        let mut raw = Vec::new();
        decoder
            .by_ref()
            .take(MAX_INDEX_LEN)
            .read_to_end(&mut raw)
            .map_err(|e| SaveError::Corrupted(e.to_string()))?;
        drop(decoder);

        let entries = scan_entries(&raw);
        if entries.is_empty() {
            return Err(SaveError::UnknownFormat("no index entries"));
        }
        check_layout(&entries, marker)?;
        Ok(Self { start, raw, entries })
    }

    pub fn find(&self, name: &str, ext: &str) -> Option<&Entry> {
        let mut matches = self.entries.iter().filter(|e| e.name == name && e.ext == ext);
        let entry = matches.next()?;
        matches.next().is_none().then_some(entry)
    }

    pub fn read_block<R: Read + Seek>(
        &self,
        reader: &mut R,
        entry: &Entry,
    ) -> Result<Vec<u8>, SaveError> {
        let mut compressed = vec![0u8; entry.compressed as usize];
        reader.seek(SeekFrom::Start(entry.start()))?;
        reader.read_exact(&mut compressed)?;
        decompress(&compressed, entry)
    }

    /// Decompresses every block, proving the save is complete.
    pub fn check_all_blocks(&self, bytes: &[u8]) -> Result<(), SaveError> {
        for entry in &self.entries {
            decompress(&bytes[entry.range()], entry)?;
        }
        Ok(())
    }
}

pub(crate) fn decompress(compressed: &[u8], entry: &Entry) -> Result<Vec<u8>, SaveError> {
    let corrupted = || SaveError::Corrupted(format!("block {}", entry.name));
    if !compressed.starts_with(ZSTD_MAGIC) {
        return Err(corrupted());
    }
    let raw = zstd::bulk::decompress(compressed, entry.uncompressed as usize)
        .map_err(|_| corrupted())?;
    if raw.len() as u64 != entry.uncompressed {
        return Err(corrupted());
    }
    Ok(raw)
}

fn scan_entries(raw: &[u8]) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut pos = 0;
    while pos + 4 <= raw.len() {
        match parse_entry(raw, pos) {
            Some((entry, next)) => {
                entries.push(entry);
                pos = next;
            }
            None => pos += 1,
        }
    }
    entries
}

/// An entry is `u32 len, name, u32 4, ".ext", u64 offset, u64 compressed,
/// u64 uncompressed`, followed by two timestamps this tool does not touch.
fn parse_entry(raw: &[u8], pos: usize) -> Option<(Entry, usize)> {
    let len = read_u32(raw, pos)? as usize;
    if !(1..=MAX_NAME_LEN).contains(&len) {
        return None;
    }
    let name_end = pos + 4 + len;
    let name = raw.get(pos + 4..name_end)?;
    if !name.iter().all(|b| b.is_ascii_alphanumeric() || b"_ .-".contains(b)) {
        return None;
    }
    if read_u32(raw, name_end)? != 4 {
        return None;
    }
    let ext = raw.get(name_end + 4..name_end + 8)?;
    if ext[0] != b'.' || !ext[1..].iter().all(u8::is_ascii_lowercase) {
        return None;
    }

    let index_pos = name_end + 8;
    let sizes = raw.get(index_pos..index_pos + ENTRY_SIZES_LEN)?;
    let field = |i: usize| u64::from_le_bytes(sizes[i..i + 8].try_into().unwrap());
    let entry = Entry {
        name: String::from_utf8_lossy(name).into_owned(),
        ext: String::from_utf8_lossy(ext).into_owned(),
        offset: field(0),
        compressed: field(8),
        uncompressed: field(16),
        index_pos,
    };
    Some((entry, index_pos + ENTRY_SIZES_LEN))
}

fn read_u32(raw: &[u8], pos: usize) -> Option<u32> {
    Some(u32::from_le_bytes(raw.get(pos..pos + 4)?.try_into().ok()?))
}

fn check_layout(entries: &[Entry], data_end: u64) -> Result<(), SaveError> {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_key(|e| e.offset);
    let mut end = HEADER_LEN;
    for entry in sorted {
        let block_end = entry.start().checked_add(entry.compressed);
        let valid = entry.start() >= end
            && block_end.is_some_and(|e| e <= data_end)
            && entry.uncompressed <= MAX_BLOCK_LEN;
        if !valid {
            return Err(SaveError::Corrupted(format!("block {}", entry.name)));
        }
        end = block_end.unwrap_or(end);
    }
    Ok(())
}
