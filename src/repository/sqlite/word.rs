use crate::repository::word::WordRepository;
use crate::models::Word;

pub struct SqliteWordRepository {
    conn: rusqlite::Connection,
}

impl WordRepository for SqliteWordRepository {
    fn get_by_lemma(&self, lemma: &str)
                    -> anyhow::Result<Option<Word>>
    {
        // SQL запрос
    }

    fn create(&self, word: &Word)
              -> anyhow::Result<()>
    {
        // INSERT
    }

    fn increment_count(&self, id: i64)
                       -> anyhow::Result<()>
    {
        // UPDATE
    }
}