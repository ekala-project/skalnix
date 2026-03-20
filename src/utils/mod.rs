use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::path::PathBuf;

/// Get the application's data directory
pub fn get_data_dir() -> Result<PathBuf> {
    let project_dirs = ProjectDirs::from("com", "skalnix", "skalnix")
        .context("Failed to determine project directories")?;

    let data_dir = project_dirs.data_dir().to_path_buf();

    // Ensure the directory exists
    std::fs::create_dir_all(&data_dir).context("Failed to create data directory")?;

    Ok(data_dir)
}

/// Get the application's config directory
pub fn get_config_dir() -> Result<PathBuf> {
    let project_dirs = ProjectDirs::from("com", "skalnix", "skalnix")
        .context("Failed to determine project directories")?;

    let config_dir = project_dirs.config_dir().to_path_buf();

    // Ensure the directory exists
    std::fs::create_dir_all(&config_dir).context("Failed to create config directory")?;

    Ok(config_dir)
}

/// Get the application's cache directory
pub fn get_cache_dir() -> Result<PathBuf> {
    let project_dirs = ProjectDirs::from("com", "skalnix", "skalnix")
        .context("Failed to determine project directories")?;

    let cache_dir = project_dirs.cache_dir().to_path_buf();

    // Ensure the directory exists
    std::fs::create_dir_all(&cache_dir).context("Failed to create cache directory")?;

    Ok(cache_dir)
}

/// Get the database path
pub fn get_database_path() -> Result<PathBuf> {
    let data_dir = get_data_dir()?;
    Ok(data_dir.join("skalnix.db"))
}

/// Get the cover art cache directory
pub fn get_cover_art_dir() -> Result<PathBuf> {
    let cache_dir = get_cache_dir()?;
    let cover_dir = cache_dir.join("covers");

    std::fs::create_dir_all(&cover_dir).context("Failed to create cover art directory")?;

    Ok(cover_dir)
}

/// Format seconds into a human-readable duration string
pub fn format_duration(seconds: i64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;

    if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_directories() {
        let data_dir = get_data_dir();
        assert!(data_dir.is_ok(), "Should be able to get data directory");

        let config_dir = get_config_dir();
        assert!(config_dir.is_ok(), "Should be able to get config directory");

        let cache_dir = get_cache_dir();
        assert!(cache_dir.is_ok(), "Should be able to get cache directory");

        let db_path = get_database_path();
        assert!(db_path.is_ok(), "Should be able to get database path");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(0), "0m");
        assert_eq!(format_duration(59), "0m");
        assert_eq!(format_duration(60), "1m");
        assert_eq!(format_duration(3599), "59m");
        assert_eq!(format_duration(3600), "1h 0m");
        assert_eq!(format_duration(3661), "1h 1m");
        assert_eq!(format_duration(7384), "2h 3m");
    }
}
