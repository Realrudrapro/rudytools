//! Operating-system integration points, isolated from product logic.

use std::path::PathBuf;

/// Resolves the operating-system's per-user configuration directory for RudyTools.
///
/// Returns `None` when the platform does not provide a suitable user directory.
pub fn user_config_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "RealRudraProductions", "RudyTools")
        .map(|directories| directories.config_dir().to_path_buf())
}

/// Resolves the operating-system's per-user data directory for RudyTools.
///
/// Returns `None` when the platform does not provide a suitable user directory.
pub fn user_data_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "RealRudraProductions", "RudyTools")
        .map(|directories| directories.data_dir().to_path_buf())
}
