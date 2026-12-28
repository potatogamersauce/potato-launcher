//! Shared plumbing for every larp crate and tool.
//!
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.
//! * [`runinfo`]: facts about the run that the log's summaries repeat.

pub mod config;
pub mod i18n;
pub mod logging;
pub mod pad;
pub mod policy;
pub mod runinfo;
pub mod switch;

pub use config::Config;
pub use policy::{PolicyError, ensure_outside_repo};

/// Native ultrawide output selected and verified by the runner before GPU startup.
pub static NATIVE_OUTPUT: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();

/// Whether a size is one of the title's own display modes. Any other one, 16:10 or ultrawide, needs
/// its mode replaced ([`NATIVE_OUTPUT`]).
pub fn title_mode(size: (u32, u32)) -> bool {
    matches!(size, (3840, 2160) | (2560, 1440) | (1920, 1080) | (1664, 936) | (1280, 720))
}
