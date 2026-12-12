-- Standalone documents: research / teaching statements, CV versions, etc.
CREATE TABLE documents (
    id            BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kind          TEXT        NOT NULL CHECK (kind IN
                      ('research_statement', 'teaching_statement', 'diversity_statement', 'cv', 'resume', 'cover_letter', 'other')),
    title         TEXT        NOT NULL CHECK (length(title) BETWEEN 1 AND 300),
    description   TEXT,
    url           TEXT        NOT NULL,
    version_label TEXT,
    sort_order    INTEGER     NOT NULL DEFAULT 0,
    is_published  BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX documents_listing_idx ON documents (is_published, sort_order);

CREATE TRIGGER documents_set_updated_at
    BEFORE UPDATE ON documents
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
