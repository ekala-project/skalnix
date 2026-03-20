use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use crate::models::Game;

/// Insert a new game into the database
pub async fn insert_game(pool: &SqlitePool, game: &Game) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO games (
            id, name, description, nix_store_path, installed,
            last_played, play_time_seconds, times_launched, favorite,
            cover_art_url, cover_art_local_path, metadata_json,
            date_added, date_installed
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            description = excluded.description,
            nix_store_path = excluded.nix_store_path
        "#,
    )
    .bind(&game.id)
    .bind(&game.name)
    .bind(&game.description)
    .bind(&game.nix_store_path)
    .bind(game.installed)
    .bind(game.last_played)
    .bind(game.play_time_seconds)
    .bind(game.times_launched)
    .bind(game.favorite)
    .bind(&game.cover_art_url)
    .bind(&game.cover_art_local_path)
    .bind(&game.metadata_json)
    .bind(game.date_added)
    .bind(game.date_installed)
    .execute(pool)
    .await
    .context("Failed to insert game")?;

    Ok(())
}

/// Get all games from the database
pub async fn get_all_games(pool: &SqlitePool) -> Result<Vec<Game>> {
    let games = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, name, description, nix_store_path, installed,
            last_played, play_time_seconds, times_launched, favorite,
            cover_art_url, cover_art_local_path, metadata_json,
            date_added, date_installed
        FROM games
        ORDER BY name ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .context("Failed to fetch games")?;

    Ok(games.into_iter().map(|row| row.into()).collect())
}

/// Get a specific game by ID
pub async fn get_game_by_id(pool: &SqlitePool, id: &str) -> Result<Option<Game>> {
    let game = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, name, description, nix_store_path, installed,
            last_played, play_time_seconds, times_launched, favorite,
            cover_art_url, cover_art_local_path, metadata_json,
            date_added, date_installed
        FROM games
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .context("Failed to fetch game")?;

    Ok(game.map(|row| row.into()))
}

/// Update game installation status
pub async fn update_game_installed(
    pool: &SqlitePool,
    id: &str,
    installed: bool,
    store_path: Option<String>,
) -> Result<()> {
    let now = if installed {
        Some(Utc::now())
    } else {
        None
    };

    sqlx::query(
        r#"
        UPDATE games
        SET installed = ?, nix_store_path = ?, date_installed = ?
        WHERE id = ?
        "#,
    )
    .bind(installed)
    .bind(store_path)
    .bind(now)
    .bind(id)
    .execute(pool)
    .await
    .context("Failed to update game installation status")?;

    Ok(())
}

/// Update game play statistics
pub async fn update_game_play_stats(
    pool: &SqlitePool,
    id: &str,
    last_played: DateTime<Utc>,
    play_time_seconds: i64,
) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE games
        SET last_played = ?, play_time_seconds = play_time_seconds + ?, times_launched = times_launched + 1
        WHERE id = ?
        "#,
    )
    .bind(last_played)
    .bind(play_time_seconds)
    .bind(id)
    .execute(pool)
    .await
    .context("Failed to update game play stats")?;

    Ok(())
}

/// Toggle game favorite status
pub async fn toggle_favorite(pool: &SqlitePool, id: &str) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE games
        SET favorite = NOT favorite
        WHERE id = ?
        "#,
    )
    .bind(id)
    .execute(pool)
    .await
    .context("Failed to toggle favorite")?;

    Ok(())
}

/// Search games by name or description
pub async fn search_games(pool: &SqlitePool, query: &str) -> Result<Vec<Game>> {
    let search_pattern = format!("%{}%", query);

    let games = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, name, description, nix_store_path, installed,
            last_played, play_time_seconds, times_launched, favorite,
            cover_art_url, cover_art_local_path, metadata_json,
            date_added, date_installed
        FROM games
        WHERE name LIKE ? OR description LIKE ?
        ORDER BY name ASC
        "#,
    )
    .bind(&search_pattern)
    .bind(&search_pattern)
    .fetch_all(pool)
    .await
    .context("Failed to search games")?;

    Ok(games.into_iter().map(|row| row.into()).collect())
}

/// Get installed games
pub async fn get_installed_games(pool: &SqlitePool) -> Result<Vec<Game>> {
    let games = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, name, description, nix_store_path, installed,
            last_played, play_time_seconds, times_launched, favorite,
            cover_art_url, cover_art_local_path, metadata_json,
            date_added, date_installed
        FROM games
        WHERE installed = 1
        ORDER BY name ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .context("Failed to fetch installed games")?;

    Ok(games.into_iter().map(|row| row.into()).collect())
}

/// Get favorite games
pub async fn get_favorite_games(pool: &SqlitePool) -> Result<Vec<Game>> {
    let games = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, name, description, nix_store_path, installed,
            last_played, play_time_seconds, times_launched, favorite,
            cover_art_url, cover_art_local_path, metadata_json,
            date_added, date_installed
        FROM games
        WHERE favorite = 1
        ORDER BY name ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .context("Failed to fetch favorite games")?;

    Ok(games.into_iter().map(|row| row.into()).collect())
}

/// Get recently played games
pub async fn get_recent_games(pool: &SqlitePool, limit: i64) -> Result<Vec<Game>> {
    let games = sqlx::query_as::<_, GameRow>(
        r#"
        SELECT
            id, name, description, nix_store_path, installed,
            last_played, play_time_seconds, times_launched, favorite,
            cover_art_url, cover_art_local_path, metadata_json,
            date_added, date_installed
        FROM games
        WHERE last_played IS NOT NULL
        ORDER BY last_played DESC
        LIMIT ?
        "#,
    )
    .bind(limit)
    .fetch_all(pool)
    .await
    .context("Failed to fetch recent games")?;

    Ok(games.into_iter().map(|row| row.into()).collect())
}

/// Database row representation for sqlx
#[derive(sqlx::FromRow)]
struct GameRow {
    id: String,
    name: String,
    description: Option<String>,
    nix_store_path: Option<String>,
    installed: bool,
    last_played: Option<DateTime<Utc>>,
    play_time_seconds: i64,
    times_launched: i64,
    favorite: bool,
    cover_art_url: Option<String>,
    cover_art_local_path: Option<String>,
    metadata_json: Option<String>,
    date_added: DateTime<Utc>,
    date_installed: Option<DateTime<Utc>>,
}

impl From<GameRow> for Game {
    fn from(row: GameRow) -> Self {
        Game {
            id: row.id,
            name: row.name,
            description: row.description,
            nix_store_path: row.nix_store_path,
            installed: row.installed,
            last_played: row.last_played,
            play_time_seconds: row.play_time_seconds,
            times_launched: row.times_launched,
            favorite: row.favorite,
            cover_art_url: row.cover_art_url,
            cover_art_local_path: row.cover_art_local_path,
            metadata_json: row.metadata_json,
            date_added: row.date_added,
            date_installed: row.date_installed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    async fn setup_test_db() -> (SqlitePool, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let db_url = format!("sqlite://{}?mode=rwc", db_path.display());

        let pool = SqlitePool::connect(&db_url).await.unwrap();

        // Initialize schema
        sqlx::query(
            r#"
            CREATE TABLE games (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                nix_store_path TEXT,
                installed BOOLEAN DEFAULT 0,
                last_played TIMESTAMP,
                play_time_seconds INTEGER DEFAULT 0,
                times_launched INTEGER DEFAULT 0,
                favorite BOOLEAN DEFAULT 0,
                cover_art_url TEXT,
                cover_art_local_path TEXT,
                metadata_json TEXT,
                date_added TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                date_installed TIMESTAMP
            )
            "#,
        )
        .execute(&pool)
        .await
        .unwrap();

        (pool, dir)
    }

    #[tokio::test]
    async fn test_insert_and_get_game() {
        let (pool, _dir) = setup_test_db().await;

        let game = Game {
            id: "nixpkgs#legacyPackages.x86_64-linux.games.doom".to_string(),
            name: "Doom".to_string(),
            description: Some("Classic FPS game".to_string()),
            nix_store_path: None,
            installed: false,
            last_played: None,
            play_time_seconds: 0,
            times_launched: 0,
            favorite: false,
            cover_art_url: None,
            cover_art_local_path: None,
            metadata_json: None,
            date_added: Utc::now(),
            date_installed: None,
        };

        insert_game(&pool, &game).await.unwrap();

        let retrieved = get_game_by_id(&pool, &game.id).await.unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "Doom");
    }

    #[tokio::test]
    async fn test_search_games() {
        let (pool, _dir) = setup_test_db().await;

        let game1 = Game {
            id: "game1".to_string(),
            name: "Super Mario".to_string(),
            description: Some("Platform game".to_string()),
            nix_store_path: None,
            installed: false,
            last_played: None,
            play_time_seconds: 0,
            times_launched: 0,
            favorite: false,
            cover_art_url: None,
            cover_art_local_path: None,
            metadata_json: None,
            date_added: Utc::now(),
            date_installed: None,
        };

        let game2 = Game {
            id: "game2".to_string(),
            name: "Doom".to_string(),
            description: Some("FPS game".to_string()),
            nix_store_path: None,
            installed: false,
            last_played: None,
            play_time_seconds: 0,
            times_launched: 0,
            favorite: false,
            cover_art_url: None,
            cover_art_local_path: None,
            metadata_json: None,
            date_added: Utc::now(),
            date_installed: None,
        };

        insert_game(&pool, &game1).await.unwrap();
        insert_game(&pool, &game2).await.unwrap();

        let results = search_games(&pool, "mario").await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Super Mario");
    }
}
