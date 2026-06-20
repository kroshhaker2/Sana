use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct Word {
    pub id: i64,
    pub lemma: String,
    pub translation: String,
    pub count: u32,
}
