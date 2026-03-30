-- Создайте таблицу posts с полями: id (BIGSERIAL PRIMARY KEY),
-- title (VARCHAR), content (TEXT),
-- author_id (BIGINT, FOREIGN KEY на users.id), created_at,
-- updated_at (TIMESTAMP WITH TIME ZONE).

-- Добавьте внешний ключ на users(id) с ON DELETE CASCADE.

-- Добавьте индексы на created_at и author_id.
--

CREATE TABLE IF NOT EXISTS posts (
    id BIGSERIAL PRIMARY KEY,
    title VARCHAR NOT NULL,
    content TEXT NOT NULL,
    author_id BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT fk_posts_author
        FOREIGN KEY (author_id)
        REFERENCES users(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_posts_created_at ON posts(created_at);
CREATE INDEX IF NOT EXISTS idx_posts_author_id ON posts(author_id);
