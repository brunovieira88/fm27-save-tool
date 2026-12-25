//! Reads Football Manager 27 `.fm` saves and creates copies with attribute
//! masking removed. The original save is never modified.

mod ability;
mod clubs;
mod container;
mod error;
mod filter;
mod fog;
mod players;
mod safe_write;
mod verify;

pub use ability::AbilityModel;
pub use container::{Entry, Index};
pub use error::SaveError;
pub use filter::{
    plays_any, stat_value, Condition, STAT_AGE, STAT_CURRENT_ABILITY, STAT_HEIGHT,
    STAT_PERSONALITY, STAT_POTENTIAL_ABILITY, STAT_VALUE, STAT_WAGE,
};
pub use fog::{analyze, make_visible, Analysis, MaskState};
pub use players::{
    read_database, read_players, Database, GameDate, Gender, Player, ATTRIBUTE_COUNT, PERSONALITY_COUNT,
    POSITION_COUNT,
};
pub use safe_write::{create_visible_copy, create_visible_copy_with_hook};
pub use verify::verify_patch;

/// Game builds this tool has been tested against in the real game.
pub const TESTED_VERSIONS: &[&str] = &["27.0.0+2486695"];
