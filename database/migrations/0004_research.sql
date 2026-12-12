CREATE TABLE research (
    id           BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title        TEXT        NOT NULL CHECK (length(title) BETWEEN 1 AND 300),
    description  TEXT        NOT NULL,
    abstract     TEXT        NOT NULL,
    tags         TEXT[]      NOT NULL DEFAULT '{}',
    year         INTEGER     NOT NULL CHECK (year BETWEEN 1900 AND 2200),
    venue        TEXT,
    paper_url    TEXT,
    code_url     TEXT,
    authors      TEXT[]      NOT NULL DEFAULT '{}',
    badge        TEXT,
    sort_order   INTEGER     NOT NULL DEFAULT 0,
    is_published BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX research_listing_idx ON research (is_published, sort_order);

CREATE TRIGGER research_set_updated_at
    BEFORE UPDATE ON research
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE research_media (
    research_id BIGINT  NOT NULL REFERENCES research (id) ON DELETE CASCADE,
    media_id    BIGINT  NOT NULL REFERENCES media_assets (id) ON DELETE CASCADE,
    position    INTEGER NOT NULL CHECK (position >= 0),
    PRIMARY KEY (research_id, media_id),
    UNIQUE (research_id, position)
);

CREATE INDEX research_media_media_idx ON research_media (media_id);
