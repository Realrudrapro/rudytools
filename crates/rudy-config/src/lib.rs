//! Serializable desktop preferences and explicit configuration parsing.

use serde::{Deserialize, Serialize};
use std::{fmt, fs, io::Write, path::Path};
use tempfile::NamedTempFile;

/// User-selected application appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreference {
    /// Follow the platform's preferred appearance.
    #[default]
    System,
    /// Use light surfaces.
    Light,
    /// Use dark surfaces.
    Dark,
}

impl ThemePreference {
    /// Human-readable name for settings controls.
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

/// Built-in font family used throughout the desktop interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontPreference {
    /// egui's proportional sans-serif family.
    #[default]
    Proportional,
    /// egui's built-in monospace family.
    Monospace,
}

impl FontPreference {
    /// Human-readable name for appearance settings.
    pub fn label(self) -> &'static str {
        match self {
            Self::Proportional => "Proportional",
            Self::Monospace => "Monospace",
        }
    }
}

/// Density of gaps between interface controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiDensity {
    /// More breathing room between controls and panels.
    #[default]
    Comfortable,
    /// Tighter spacing to fit more content.
    Compact,
}

impl UiDensity {
    /// Human-readable name for appearance settings.
    pub fn label(self) -> &'static str {
        match self {
            Self::Comfortable => "Comfortable",
            Self::Compact => "Compact",
        }
    }
}

/// Persistent preferences owned by the desktop shell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPreferences {
    /// Preferred application appearance.
    pub theme: ThemePreference,
    /// Product IDs pinned by the user.
    pub favorites: Vec<String>,
    /// Most recently opened product IDs, newest first.
    pub recently_used: Vec<String>,
    /// Optional user-configured accent color in `#RRGGBB` notation.
    pub accent_color: Option<String>,
    /// Built-in font family used by the desktop.
    pub font: FontPreference,
    /// Base text size in points, constrained to 12-24 in the UI.
    pub font_size: u8,
    /// Spacing density for panels and controls.
    pub density: UiDensity,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            favorites: Vec::new(),
            recently_used: Vec::new(),
            accent_color: None,
            font: FontPreference::Proportional,
            font_size: 16,
            density: UiDensity::Comfortable,
        }
    }
}

impl UserPreferences {
    /// Parses TOML preferences and reports malformed input.
    pub fn from_toml(input: &str) -> Result<Self, ConfigError> {
        toml::from_str(input).map_err(ConfigError::Parse)
    }

    /// Reads and parses preferences from an explicit path.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let input = std::fs::read_to_string(path).map_err(ConfigError::Io)?;
        Self::from_toml(&input)
    }

    /// Serializes preferences as TOML.
    pub fn to_toml(&self) -> Result<String, ConfigError> {
        toml::to_string_pretty(self).map_err(ConfigError::Serialize)
    }

    /// Atomically writes preferences to an explicit path.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).map_err(ConfigError::Io)?;
        let mut temporary = NamedTempFile::new_in(parent).map_err(ConfigError::Io)?;
        temporary
            .write_all(self.to_toml()?.as_bytes())
            .map_err(ConfigError::Io)?;
        temporary.as_file().sync_all().map_err(ConfigError::Io)?;
        temporary
            .persist(path)
            .map_err(|error| ConfigError::Io(error.error))?;
        Ok(())
    }
}

/// Configuration input/output failure.
#[derive(Debug)]
pub enum ConfigError {
    /// File access failed.
    Io(std::io::Error),
    /// TOML input was invalid.
    Parse(toml::de::Error),
    /// TOML serialization failed.
    Serialize(toml::ser::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "could not read preferences: {error}"),
            Self::Parse(error) => write!(formatter, "could not parse preferences: {error}"),
            Self::Serialize(error) => write!(formatter, "could not serialize preferences: {error}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Parse(error) => Some(error),
            Self::Serialize(error) => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_round_trip_preserves_user_values() {
        let preferences = UserPreferences {
            theme: ThemePreference::Dark,
            favorites: vec!["rutex".to_owned()],
            recently_used: vec!["tempo".to_owned()],
            accent_color: Some("#A17B45".to_owned()),
            font: FontPreference::Monospace,
            font_size: 19,
            density: UiDensity::Compact,
        };

        let serialized = preferences.to_toml().unwrap();
        assert_eq!(
            UserPreferences::from_toml(&serialized).unwrap(),
            preferences
        );
    }

    #[test]
    fn missing_fields_use_documented_defaults() {
        let preferences = UserPreferences::from_toml("").unwrap();
        assert_eq!(preferences, UserPreferences::default());
    }

    #[test]
    fn saves_preferences_atomically_and_loads_them_back() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings").join("preferences.toml");
        let preferences = UserPreferences {
            theme: ThemePreference::Light,
            ..UserPreferences::default()
        };
        preferences.save(&path).unwrap();
        assert_eq!(UserPreferences::load(&path).unwrap(), preferences);
    }
}
