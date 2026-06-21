CREATE TABLE IF NOT EXISTS words (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    lemma TEXT NOT NULL UNIQUE,
    translation TEXT NOT NULL,
    lookup_count INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_words_lemma
    ON words(lemma);
