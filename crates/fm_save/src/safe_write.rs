use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process;

use sha2::{Digest, Sha256};

use crate::{make_visible, verify_patch, SaveError};

const MAX_NAME_ATTEMPTS: u32 = 100;

fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Creates `<name> (<suffix>).fm` next to `source` and returns its path.
pub fn create_visible_copy(source: &Path, suffix: &str) -> Result<PathBuf, SaveError> {
    create_visible_copy_with_hook(source, suffix, || {})
}

/// `before_commit` runs after the new save is written and before the final
/// checks, which is the window where the game could rewrite the original.
pub fn create_visible_copy_with_hook(
    source: &Path,
    suffix: &str,
    before_commit: impl FnOnce(),
) -> Result<PathBuf, SaveError> {
    let original = fs::read(source)?;
    let original_digest = digest(&original);
    let patched = make_visible(&original)?;
    verify_patch(&original, &patched)?;
    drop(original);

    let temp = temp_path(source);
    let result = write_and_commit(source, suffix, &temp, &patched, original_digest, before_commit);
    let _ = fs::remove_file(&temp);
    result
}

fn write_and_commit(
    source: &Path,
    suffix: &str,
    temp: &Path,
    patched: &[u8],
    original_digest: [u8; 32],
    before_commit: impl FnOnce(),
) -> Result<PathBuf, SaveError> {
    let mut file = File::create_new(temp)?;
    file.write_all(patched)?;
    file.sync_all()?;
    drop(file);

    if digest(&fs::read(temp)?) != digest(patched) {
        return Err(SaveError::VerificationFailed("written file differs".into()));
    }
    before_commit();
    if digest(&fs::read(source)?) != original_digest {
        return Err(SaveError::SourceChanged);
    }
    commit(source, suffix, temp)
}

fn temp_path(source: &Path) -> PathBuf {
    source.with_extension(format!("fm27tool-{}.tmp", process::id()))
}

fn destination(source: &Path, suffix: &str, attempt: u32) -> PathBuf {
    let stem = source.file_stem().unwrap_or_default().to_string_lossy();
    let label = match attempt {
        1 => format!("{stem} ({suffix}).fm"),
        n => format!("{stem} ({suffix} {n}).fm"),
    };
    source.with_file_name(label)
}

/// Linking fails if the name exists, so a save can never be replaced.
fn commit(source: &Path, suffix: &str, temp: &Path) -> Result<PathBuf, SaveError> {
    for attempt in 1..=MAX_NAME_ATTEMPTS {
        let target = destination(source, suffix, attempt);
        match fs::hard_link(temp, &target) {
            Ok(()) => return Ok(target),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => {
                // Some filesystems have no hard links.
                let mut file = match File::create_new(&target) {
                    Ok(file) => file,
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(error.into()),
                };
                file.write_all(&fs::read(temp)?)?;
                file.sync_all()?;
                return Ok(target);
            }
        }
    }
    Err(io::Error::new(ErrorKind::AlreadyExists, "no free file name").into())
}
