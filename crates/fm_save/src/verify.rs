use std::io::Cursor;

use crate::container::{decompress, Index};
use crate::fog::visible_fog;
use crate::SaveError;

const FOG_NAME: &str = "fog_of_war";

fn fail(reason: impl Into<String>) -> SaveError {
    SaveError::VerificationFailed(reason.into())
}

/// Proves the new save differs from the original only in the fog block and in
/// the two index fields that record its size.
pub fn verify_patch(original: &[u8], patched: &[u8]) -> Result<(), SaveError> {
    let before = Index::read(&mut Cursor::new(original))?;
    let after = Index::read(&mut Cursor::new(patched))?;
    if before.start != after.start || before.entries.len() != after.entries.len() {
        return Err(fail("layout changed"));
    }
    if before.raw.len() != after.raw.len() {
        return Err(fail("index size changed"));
    }
    after.check_all_blocks(patched)?;

    let mut fog_blocks = 0;
    let mut index_expected = before.raw.clone();
    for (old, new) in before.entries.iter().zip(&after.entries) {
        if (&old.name, &old.ext, old.offset) != (&new.name, &new.ext, new.offset) {
            return Err(fail(format!("entry {} changed", old.name)));
        }
        if old.name == FOG_NAME && old.ext == ".dat" {
            fog_blocks += 1;
            let raw = decompress(&original[old.range()], old)?;
            if decompress(&patched[new.range()], new)? != visible_fog(&raw) {
                return Err(fail("unexpected fog block"));
            }
            let sizes = old.index_pos + 8;
            index_expected[sizes..sizes + 16].copy_from_slice(&after.raw[sizes..sizes + 16]);
        } else if original[old.range()] != patched[new.range()] {
            return Err(fail(format!("block {} changed", old.name)));
        }
    }
    if fog_blocks != 1 {
        return Err(fail("fog block count"));
    }
    if index_expected != after.raw {
        return Err(fail("index contents changed"));
    }

    let fog = before.find(FOG_NAME, ".dat").ok_or_else(|| fail("fog block missing"))?;
    let (prefix, suffix) = (fog.start() as usize, fog.start() + fog.compressed);
    let end = before.start as usize;
    if original[..prefix] != patched[..prefix] || original[suffix as usize..end] != patched[suffix as usize..end] {
        return Err(fail("bytes outside the fog block changed"));
    }
    Ok(())
}
