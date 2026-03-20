use anyhow::{Context, Result};
use sqlx::sqlite::SqlitePool;
use std::path::PathBuf;

pub mod games;

/// Database connection pool
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Initialize database with schema
    pub async fn new(db_path: PathBuf) -> Result<Self> {
        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .context("Failed to create database directory")?;
        }

        let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
        tracing::info!("Opening database at: {}", db_url);

        let pool = SqlitePool::connect(&db_url)
            .await
            .context("Failed to connect to database")?;

        let db = Database { pool };

        // Initialize schema
        db.init_schema().await?;

        Ok(db)
    }

    /// Initialize database schema
    async fn init_schema(&self) -> Result<()> {
        tracing::info!("Initializing database schema");

        let mut conn = self.pool.acquire().await?;

        // Games table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS games (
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
        .execute(&mut *conn)
        .await?;

        // Collections table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS collections (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                description TEXT,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&mut *conn)
        .await?;

        // Game-Collection junction table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS game_collections (
                game_id TEXT,
                collection_id INTEGER,
                PRIMARY KEY (game_id, collection_id),
                FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE,
                FOREIGN KEY (collection_id) REFERENCES collections(id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(&mut *conn)
        .await?;

        // Settings table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            )
            "#,
        )
        .execute(&mut *conn)
        .await?;

        // Play sessions table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS play_sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                game_id TEXT NOT NULL,
                start_time TIMESTAMP NOT NULL,
                end_time TIMESTAMP,
                duration_seconds INTEGER,
                FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
            )
            "#,
        )
        .execute(&mut *conn)
        .await?;

        // Create indexes for common queries
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_games_installed ON games(installed)")
            .execute(&mut *conn)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_games_favorite ON games(favorite)")
            .execute(&mut *conn)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_games_last_played ON games(last_played DESC)")
            .execute(&mut *conn)
            .await?;

        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_play_sessions_game_id ON play_sessions(game_id)",
        )
        .execute(&mut *conn)
        .await?;

        tracing::info!("Database schema initialized successfully");

        Ok(())
    }

    /// Get a reference to the connection pool
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Close the database connection
    pub async fn close(self) {
        self.pool.close().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_database_initialization() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");

        let db = Database::new(db_path).await.unwrap();

        // Verify tables exist by querying sqlite_master
        let table_count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('games', 'collections', 'game_collections', 'settings', 'play_sessions')"
        )
        .fetch_one(db.pool())
        .await
        .unwrap();

        assert_eq!(table_count.0, 5, "All tables should be created");

        db.close().await;
    }
}
