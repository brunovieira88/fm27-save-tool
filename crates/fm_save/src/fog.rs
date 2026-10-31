use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek, Write};
use std::path::Path;

use crate::container::{decompress, Entry, Index};
use crate::{SaveError, TESTED_VERSIONS};

const STREAM_MAGIC: &[u8] = b"\x03\x01tad.";
const STREAM_VERSION: [u8; 2] = [2, 0];
const STREAM_HEADER_LEN: usize = 8;
const STATE_POS: usize = STREAM_HEADER_LEN;
const COUNT_POS: usize = STATE_POS + 1;
const VISIBLE_LEN: usize = COUNT_POS + 4;
const MAX_MANAGERS: u32 = 64;
const ZSTD_LEVEL: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskState {
    Hidden,
    Visible,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analysis {
    pub state: MaskState,
    pub game_version: Option<String>,
    pub version_tested: bool,
}

/// Reads only the index and the blocks it needs, so listing saves stays fast.
pub fn analyze(path: &Path) -> Result<Analysis, SaveError> {
    let mut reader = BufReader::new(File::open(path)?);
    let index = Index::read(&mut reader)?;
    let state = analyze_index(&index, &mut reader)?;
    let game_version = index
        .find("save_game_summary", ".dat")
        .and_then(|entry| index.read_block(&mut reader, entry).ok())
        .and_then(|summary| find_version(&summary));
    let version_tested = game_version
        .as_deref()
        .is_some_and(|version| TESTED_VERSIONS.contains(&version));
    Ok(Analysis { state, game_version, version_tested })
}

fn analyze_index<R: Read + Seek>(index: &Index, reader: &mut R) -> Result<MaskState, SaveError> {
    let entry = fog_entry(index)?;
    fog_state(&index.read_block(reader, entry)?)
}

fn fog_entry(index: &Index) -> Result<&Entry, SaveError> {
    index
        .find("fog_of_war", ".dat")
        .ok_or(SaveError::UnknownFormat("fog_of_war block"))
}

/// The game hides attributes only for managers listed in this block.
fn fog_state(raw: &[u8]) -> Result<MaskState, SaveError> {
    if raw.len() < VISIBLE_LEN
        || !raw.starts_with(STREAM_MAGIC)
        || raw[STREAM_MAGIC.len()..STREAM_HEADER_LEN] != STREAM_VERSION
        || raw[STATE_POS] > 1
    {
        return Err(SaveError::UnknownFormat("fog_of_war header"));
    }
    let count = u32::from_le_bytes(raw[COUNT_POS..VISIBLE_LEN].try_into().unwrap());
    match (count, raw.len() == VISIBLE_LEN) {
        (0, true) => Ok(MaskState::Visible),
        (1..=MAX_MANAGERS, false) => Ok(MaskState::Hidden),
        _ => Err(SaveError::UnknownFormat("fog_of_war contents")),
    }
}

pub(crate) fn visible_fog(raw: &[u8]) -> Vec<u8> {
    let mut visible = raw[..STREAM_HEADER_LEN].to_vec();
    visible.resize(VISIBLE_LEN, 0);
    visible
}

/// Same frame options the game uses: checksum on, content size off.
fn compress_block(raw: &[u8]) -> Result<Vec<u8>, SaveError> {
    let mut encoder = zstd::stream::Encoder::new(Vec::new(), ZSTD_LEVEL)?;
    encoder.include_checksum(true)?;
    encoder.include_contentsize(false)?;
    encoder.write_all(raw)?;
    Ok(encoder.finish()?)
}

/// Rewrites the block the way the game saves it with masking off. Nothing else
/// moves: the block keeps its slot and only the index records its new sizes.
pub fn make_visible(bytes: &[u8]) -> Result<Vec<u8>, SaveError> {
    let index = Index::read(&mut Cursor::new(bytes))?;
    index.check_all_blocks(bytes)?;
    let entry = fog_entry(&index)?;
    let raw = decompress(&bytes[entry.range()], entry)?;
    if fog_state(&raw)? == MaskState::Visible {
        return Err(SaveError::AlreadyVisible);
    }

    let visible = visible_fog(&raw);
    let block = compress_block(&visible)?;
    if block.len() as u64 > entry.compressed {
        return Err(SaveError::UnknownFormat("fog_of_war block size"));
    }

    let mut new_index = index.raw.clone();
    let sizes = entry.index_pos + 8;
    new_index[sizes..sizes + 8].copy_from_slice(&(block.len() as u64).to_le_bytes());
    new_index[sizes + 8..sizes + 16].copy_from_slice(&(visible.len() as u64).to_le_bytes());

    let mut output = bytes[..index.start as usize].to_vec();
    let slot = &mut output[entry.range()];
    slot.fill(0);
    slot[..block.len()].copy_from_slice(&block);
    output.extend(compress_block(&new_index)?);
    Ok(output)
}

/// The version sits in the summary as a length-prefixed string.
fn find_version(summary: &[u8]) -> Option<String> {
    summary.windows(7).enumerate().find_map(|(pos, window)| {
        if &window[4..] != b"27." {
            return None;
        }
        let len = u32::from_le_bytes(window[..4].try_into().unwrap()) as usize;
        let text = summary.get(pos + 4..pos + 4 + len).filter(|_| len < 32)?;
        text.iter()
            .all(|b| b.is_ascii_digit() || b".+".contains(b))
            .then(|| String::from_utf8_lossy(text).into_owned())
    })
}
