use crate::models::Word;
use crate::repository::word::WordRepository;

use sqlx::SqlitePool;

#[derive(Clone)]
pub struct SqliteWordRepository {
    pool: SqlitePool,
}

impl SqliteWordRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

impl WordRepository for SqliteWordRepository {
    async fn get_by_lemma(&self, lemma: &str) -> anyhow::Result<Option<Word>> {
        let word = sqlx::query_as::<_, Word>(
            r#"
            SELECT id, lemma, translation, lookup_count AS count
            FROM words
            WHERE lemma = ?
            LIMIT 1
            "#,
        )
        .bind(lemma)
        .fetch_optional(&self.pool)
        .await?;

        Ok(word)
    }

    async fn create(&self, word: &Word) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO words (lemma, translation, lookup_count)
            VALUES (?, ?, ?)
            "#,
        )
        .bind(&word.lemma)
        .bind(&word.translation)
        .bind(word.count)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn increment_count(&self, id: i64) -> anyhow::Result<()> {
        let result = sqlx::query(
            r#"
            UPDATE words
            SET lookup_count = lookup_count + 1
            WHERE id = ?
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            anyhow::bail!("word with id {id} not found");
        }

        Ok(())
    }

    async fn delete(&self, id: i64) -> anyhow::Result<()> {
        let result = sqlx::query(
            r#"
            DELETE FROM words
            WHERE id = ?
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            anyhow::bail!("word with id {id} not found");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    #[tokio::test]
    async fn creates_reads_increments_and_deletes_word() -> anyhow::Result<()> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
        let db_path = std::env::temp_dir().join(format!(
            "sana-sqlx-test-{}-{}.db",
            std::process::id(),
            now.as_nanos()
        ));

        let pool = crate::db::sqlite::connect_file(&db_path).await?;
        let repo = SqliteWordRepository::new(pool.clone());

        repo.create(&Word {
            id: 0,
            lemma: "talo".to_owned(),
            translation: "house".to_owned(),
            count: 0,
        })
        .await?;

        let word = repo
            .get_by_lemma("talo")
            .await?
            .expect("inserted word must be returned");
        assert_eq!(word.translation, "house");
        assert_eq!(word.count, 0);

        repo.increment_count(word.id).await?;

        let word = repo
            .get_by_lemma("talo")
            .await?
            .expect("updated word must be returned");
        assert_eq!(word.count, 1);

        repo.delete(word.id).await?;
        assert!(repo.get_by_lemma("talo").await?.is_none());

        pool.close().await;
        for suffix in ["", "-shm", "-wal"] {
            let _ = std::fs::remove_file(db_path.with_file_name(format!(
                "{}{}",
                db_path.file_name().unwrap().to_string_lossy(),
                suffix
            )));
        }

        Ok(())
    }
}
