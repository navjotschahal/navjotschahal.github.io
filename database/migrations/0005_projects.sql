CREATE TABLE projects (
    id           BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title        TEXT        NOT NULL CHECK (length(title) BETWEEN 1 AND 300),
    description  TEXT        NOT NULL,
    tags         TEXT[]      NOT NULL DEFAULT '{}',
    status       TEXT        NOT NULL CHECK (status IN ('planned', 'in_progress', 'completed', 'archived')),
    year         INTEGER     NOT NULL CHECK (year BETWEEN 1900 AND 2200),
    github_url   TEXT,
    live_url     TEXT,
    report_url   TEXT,
    highlights   TEXT[]      NOT NULL DEFAULT '{}',
    badge        TEXT,
    sort_order   INTEGER     NOT NULL DEFAULT 0,
    is_published BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX projects_listing_idx ON projects (is_published, sort_order);

CREATE TRIGGER projects_set_updated_at
    BEFORE UPDATE ON projects
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE project_media (
    project_id BIGINT  NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    media_id   BIGINT  NOT NULL REFERENCES media_assets (id) ON DELETE CASCADE,
    position   INTEGER NOT NULL CHECK (position >= 0),
    PRIMARY KEY (project_id, media_id),
    UNIQUE (project_id, position)
);

CREATE INDEX project_media_media_idx ON project_media (media_id);
