//! The SQLite result cache against a real file in a temporary folder.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: a failed step is a panic"
)]

use std::path::Path;

use rule_checker::adapters::secondary::sqlite::cache_open_error::CacheOpenError;
use rule_checker::adapters::secondary::sqlite::sqlite_verdict_cache::SqliteVerdictCache;
use rule_checker::core::application::verdict_cache::VerdictCache;
use rule_checker::core::domain::answer::Answer;
use rule_checker::core::domain::cache_key::CacheKey;
use sqlx::{Connection, SqliteConnection};

const DAY: u64 = 24 * 60 * 60;
const NOW: u64 = 1_800_000_000;
const MODEL: &str = "test-model";

fn key(text: &str) -> CacheKey {
    CacheKey::new(text, MODEL, "0.0", 1)
}

fn violation() -> Answer {
    Answer {
        violation: true,
        line: Some(3),
        quote: Some("counter = 0".to_owned()),
        reason: Some("the check also resets the counter".to_owned()),
        piece: None,
    }
}

async fn used_at(dir: &Path, key: &CacheKey) -> Option<i64> {
    let url = format!("sqlite://{}", dir.join("verdicts.sqlite").display());
    let mut db = SqliteConnection::connect(&url).await.unwrap();
    sqlx::query_scalar("SELECT used_at FROM verdict WHERE key = ?")
        .bind(key.as_str())
        .fetch_optional(&mut db)
        .await
        .unwrap()
}

#[tokio::test]
async fn put_then_get_returns_the_answer_and_marks_it_used() {
    let dir = tempfile::tempdir().unwrap();
    let cache = SqliteVerdictCache::open(dir.path(), MODEL).await.unwrap();
    cache.put(&key("a"), "N01", &violation(), NOW - DAY).await;

    assert_eq!(cache.get(&key("a"), NOW).await, Some(violation()));
    assert_eq!(cache.get(&key("b"), NOW).await, None);
    assert_eq!(
        used_at(dir.path(), &key("a")).await,
        Some(NOW.cast_signed())
    );
}

#[tokio::test]
async fn a_second_put_replaces_the_kept_answer() {
    let dir = tempfile::tempdir().unwrap();
    let cache = SqliteVerdictCache::open(dir.path(), MODEL).await.unwrap();
    let ok = Answer::default();
    cache.put(&key("a"), "N01", &ok, NOW).await;
    cache.put(&key("a"), "N01", &violation(), NOW).await;

    assert_eq!(cache.get(&key("a"), NOW).await, Some(violation()));
}

#[tokio::test]
async fn a_missing_folder_is_created() {
    let dir = tempfile::tempdir().unwrap();
    let nested = dir.path().join(".smartsa").join("cache");
    let cache = SqliteVerdictCache::open(&nested, MODEL).await.unwrap();
    cache.put(&key("a"), "N01", &violation(), NOW).await;

    assert!(nested.join("verdicts.sqlite").is_file());
    assert_eq!(cache.get(&key("a"), NOW).await, Some(violation()));
}

#[tokio::test]
async fn old_entries_are_removed() {
    let dir = tempfile::tempdir().unwrap();
    let cache = SqliteVerdictCache::open(dir.path(), MODEL).await.unwrap();
    cache
        .put(&key("old"), "N01", &violation(), NOW - 31 * DAY)
        .await;
    cache.put(&key("new"), "N01", &violation(), NOW - DAY).await;

    cache.prune(NOW - 30 * DAY).await;

    assert_eq!(used_at(dir.path(), &key("old")).await, None);
    assert_eq!(
        used_at(dir.path(), &key("new")).await,
        Some((NOW - DAY).cast_signed())
    );
}

#[tokio::test]
async fn a_file_that_is_not_a_database_gives_an_open_error() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("verdicts.sqlite"),
        "this is no database, only some text that is long enough to fill a header",
    )
    .unwrap();

    let error = SqliteVerdictCache::open(dir.path(), MODEL)
        .await
        .unwrap_err();

    match error {
        CacheOpenError::Broken { reason } => {
            assert!(reason.contains("not a database"), "reason: {reason}");
        }
        CacheOpenError::Newer => panic!("a broken file is not a newer cache"),
    }
}

#[tokio::test]
async fn a_database_with_an_unknown_migration_gives_an_open_error() {
    let dir = tempfile::tempdir().unwrap();
    drop(SqliteVerdictCache::open(dir.path(), MODEL).await.unwrap());
    let url = format!("sqlite://{}", dir.path().join("verdicts.sqlite").display());
    let mut db = SqliteConnection::connect(&url).await.unwrap();
    sqlx::query(
        "INSERT INTO _sqlx_migrations \
         (version, description, success, checksum, execution_time) \
         VALUES (99990101000000, 'from a newer smartsa', 1, x'00', 0)",
    )
    .execute(&mut db)
    .await
    .unwrap();
    db.close().await.unwrap();

    let error = SqliteVerdictCache::open(dir.path(), MODEL)
        .await
        .unwrap_err();

    assert_eq!(error, CacheOpenError::Newer);
}
