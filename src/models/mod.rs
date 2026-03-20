use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a game in the library
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    /// Nixpkgs attribute path (e.g., "pkgs.doom")
    pub id: String,
    /// Display name
    pub name: String,
    /// Game description
    pub description: Option<String>,
    /// Nix store path (e.g., /nix/store/hash-name)
    pub nix_store_path: Option<String>,
    /// Whether the game is currently installed
    pub installed: bool,
    /// When the game was last played
    pub last_played: Option<DateTime<Utc>>,
    /// Total play time in seconds
    pub play_time_seconds: i64,
    /// Number of times the game has been launched
    pub times_launched: i64,
    /// Whether the game is marked as favorite
    pub favorite: bool,
    /// URL to cover art
    pub cover_art_url: Option<String>,
    /// Local path to cached cover art
    pub cover_art_local_path: Option<String>,
    /// Additional metadata as JSON
    pub metadata_json: Option<String>,
    /// When the game was added to the library
    pub date_added: DateTime<Utc>,
    /// When the game was installed
    pub date_installed: Option<DateTime<Utc>>,
}

/// Represents a collection of games
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Represents a play session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaySession {
    pub id: i64,
    pub game_id: String,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub duration_seconds: Option<i64>,
}

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: ThemePreference,
    pub auto_fetch_metadata: bool,
    pub steamgriddb_api_key: Option<String>,
    pub igdb_client_id: Option<String>,
    pub igdb_client_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThemePreference {
    Dark,
    Light,
    System,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::Dark,
            auto_fetch_metadata: true,
            steamgriddb_api_key: None,
            igdb_client_id: None,
            igdb_client_secret: None,
        }
    }
}
