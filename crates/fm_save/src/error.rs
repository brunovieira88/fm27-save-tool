use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("not a Football Manager save")]
    NotASave,
    #[error("unknown save format: {0}")]
    UnknownFormat(&'static str),
    #[error("corrupted save: {0}")]
    Corrupted(String),
    #[error("attributes are already visible")]
    AlreadyVisible,
    #[error("the save changed while it was being processed")]
    SourceChanged,
    #[error("verification failed: {0}")]
    VerificationFailed(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl SaveError {
    /// Stable identifier the interface uses to pick a translated message.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotASave => "not_a_save",
            Self::UnknownFormat(_) => "unknown_format",
            Self::Corrupted(_) => "corrupted",
            Self::AlreadyVisible => "already_visible",
            Self::SourceChanged => "source_changed",
            Self::VerificationFailed(_) => "verification_failed",
            Self::Io(_) => "io",
        }
    }
}
