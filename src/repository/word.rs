use crate::models::Word;

pub trait WordRepository {
    async fn get_by_lemma(&self, lemma: &str) -> anyhow::Result<Option<Word>>;

    async fn create(&self, word: &Word) -> anyhow::Result<()>;

    async fn increment_count(&self, id: i64) -> anyhow::Result<()>;

    async fn delete(&self, id: i64) -> anyhow::Result<()>;
}
