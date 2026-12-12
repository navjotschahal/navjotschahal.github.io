-- Papers, preprints, theses and posters. Identifiers (DOI, arXiv, ORCID
-- put-code) are unique when present, so ORCID / Crossref imports can upsert.
CREATE TABLE publications (
    id               BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title            TEXT        NOT NULL CHECK (length(title) BETWEEN 1 AND 500),
    authors          TEXT[]      NOT NULL DEFAULT '{}',
    venue            TEXT,
    year             INTEGER     NOT NULL CHECK (year BETWEEN 1900 AND 2200),
    publication_type TEXT        NOT NULL CHECK (publication_type IN
                         ('journal', 'conference', 'workshop', 'preprint', 'thesis', 'poster', 'book_chapter', 'other')),
    status           TEXT        NOT NULL CHECK (status IN
                         ('published', 'accepted', 'under_review', 'in_preparation')),
    abstract         TEXT,
    doi              TEXT        UNIQUE,
    arxiv_id         TEXT        UNIQUE,
    url              TEXT,
    pdf_url          TEXT,
    scholar_url      TEXT,
    orcid_put_code   BIGINT      UNIQUE,
    bibtex           TEXT,
    research_id      BIGINT      REFERENCES research (id) ON DELETE SET NULL,
    sort_order       INTEGER     NOT NULL DEFAULT 0,
    is_published     BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX publications_listing_idx ON publications (is_published, sort_order);
CREATE INDEX publications_research_idx ON publications (research_id);

CREATE TRIGGER publications_set_updated_at
    BEFORE UPDATE ON publications
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
