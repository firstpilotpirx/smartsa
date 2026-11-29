use std::path::Path;
use std::time::Duration;

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};

use super::cache_open_error::CacheOpenError;
use crate::core::application::verdict_cache::VerdictCache;
use crate::core::domain::answer::Answer;
use crate::core::domain::cache_key::CacheKey;

/// The name of the cache file inside the cache folder.
pub const FILE_NAME: &str = "verdicts.sqlite";

static MIGRATOR: Migrator = sqlx::migrate!();

/// One `verdict` row as it is read back.
type Row = (bool, Option<i64>, Option<String>, Option<String>);

/// The result cache at `<dir>/verdicts.sqlite`. A failed query keeps quiet:
/// the pair is then asked as if it were missing.
#[derive(Debug, Clone)]
pub struct SqliteVerdictCache {
    pool: SqlitePool,
    model: String,
}

impl SqliteVerdictCache {
    /// Opens the cache in `dir`, creating the folder and the file when
    /// missing and bringing the schema up to date.
    ///
    /// # Errors
    /// [`CacheOpenError::Newer`] when the file holds a migration this smartsa
    /// does not know; [`CacheOpenError::Broken`] when the folder or the file
    /// cannot be used.
    pub async fn open(dir: &Path, model: &str) -> Result<Self, CacheOpenError> {
        std::fs::create_dir_all(dir).map_err(|error| CacheOpenError::Broken {
            reason: error.to_string(),
        })?;
        let options = SqliteConnectOptions::new()
            .filename(dir.join(FILE_NAME))
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(options)
            .await
            .map_err(|error| broken(&error))?;
        match MIGRATOR.run(&pool).await {
            Ok(()) => {}
            Err(MigrateError::VersionMissing(_)) => return Err(CacheOpenError::Newer),
            Err(MigrateError::Execute(error)) => return Err(broken(&error)),
            Err(error) => {
                return Err(CacheOpenError::Broken {
                    reason: error.to_string(),
                });
            }
        }
        sqlx::query("SELECT count(*) FROM verdict")
            .execute(&pool)
            .await
            .map_err(|error| broken(&error))?;
        Ok(Self {
            pool,
            model: model.to_owned(),
        })
    }

    async fn read(&self, key: &CacheKey) -> Result<Option<Row>, sqlx::Error> {
        sqlx::query_as("SELECT violation, line, quote, reason FROM verdict WHERE key = ?")
            .bind(key.as_str())
            .fetch_optional(&self.pool)
            .await
    }
}

/// The reason of a failed open, the database's own message when it gave one.
fn broken(error: &sqlx::Error) -> CacheOpenError {
    let reason = match error {
        sqlx::Error::Database(database) => database.message().to_owned(),
        other => other.to_string(),
    };
    CacheOpenError::Broken { reason }
}

/// Unix seconds as SQLite keeps them.
fn seconds(now: u64) -> i64 {
    i64::try_from(now).unwrap_or(i64::MAX)
}

impl VerdictCache for SqliteVerdictCache {
    async fn get(&self, key: &CacheKey, now: u64) -> Option<Answer> {
        let (violation, line, quote, reason) = self.read(key).await.ok()??;
        sqlx::query("UPDATE verdict SET used_at = ? WHERE key = ?")
            .bind(seconds(now))
            .bind(key.as_str())
            .execute(&self.pool)
            .await
            .ok()?;
        Some(Answer {
            violation,
            line: line.and_then(|line| u32::try_from(line).ok()),
            quote,
            reason,
            piece: None,
        })
    }

    async fn put(&self, key: &CacheKey, rule_id: &str, answer: &Answer, now: u64) {
        let result = sqlx::query(
            "INSERT INTO verdict \
             (key, rule_id, model, violation, line, quote, reason, created_at, used_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (key) DO UPDATE SET \
             rule_id = excluded.rule_id, model = excluded.model, \
             violation = excluded.violation, line = excluded.line, \
             quote = excluded.quote, reason = excluded.reason, used_at = excluded.used_at",
        )
        .bind(key.as_str())
        .bind(rule_id)
        .bind(&self.model)
        .bind(answer.violation)
        .bind(answer.line.map(i64::from))
        .bind(answer.quote.as_deref())
        .bind(answer.reason.as_deref())
        .bind(seconds(now))
        .bind(seconds(now))
        .execute(&self.pool)
        .await;
        drop(result);
    }

    async fn prune(&self, older_than: u64) {
        let result = sqlx::query("DELETE FROM verdict WHERE used_at < ?")
            .bind(seconds(older_than))
            .execute(&self.pool)
            .await;
        drop(result);
    }
}
