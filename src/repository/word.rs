use crate::models::Word;

pub trait WordRepository {
    fn get_by_lemma(&self, lemma: &str) -> anyhow::Result<Option<Word>>;

    fn create(&self, word: &Word) -> anyhow::Result<()>;

    fn increment_count(&self, id: i64) -> anyhow::Result<()>;
}