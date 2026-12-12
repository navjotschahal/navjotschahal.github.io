-- Dates are stored as the first day of the month; the API exposes "YYYY-MM".
-- end_date NULL means the role is current ("Present").
CREATE TABLE experience (
    id              BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    role            TEXT        NOT NULL CHECK (length(role) BETWEEN 1 AND 300),
    organization    TEXT        NOT NULL,
    location        TEXT,
    employment_type TEXT        NOT NULL,
    start_date      DATE        NOT NULL,
    end_date        DATE        CHECK (end_date IS NULL OR end_date >= start_date),
    description     TEXT        NOT NULL,
    highlights      TEXT[]      NOT NULL DEFAULT '{}',
    technologies    TEXT[]      NOT NULL DEFAULT '{}',
    badge           TEXT,
    sort_order      INTEGER     NOT NULL DEFAULT 0,
    is_published    BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX experience_listing_idx ON experience (is_published, sort_order);

CREATE TRIGGER experience_set_updated_at
    BEFORE UPDATE ON experience
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE experience_media (
    experience_id BIGINT  NOT NULL REFERENCES experience (id) ON DELETE CASCADE,
    media_id      BIGINT  NOT NULL REFERENCES media_assets (id) ON DELETE CASCADE,
    position      INTEGER NOT NULL CHECK (position >= 0),
    PRIMARY KEY (experience_id, media_id),
    UNIQUE (experience_id, position)
);

CREATE INDEX experience_media_media_idx ON experience_media (media_id);
