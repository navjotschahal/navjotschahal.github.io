-- The site owner's profile: exactly one row, enforced by the CHECK on id.
CREATE TABLE profile (
    id                       SMALLINT    PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    full_name                TEXT        NOT NULL CHECK (length(full_name) BETWEEN 1 AND 200),
    headline                 TEXT        NOT NULL,
    tagline                  TEXT        NOT NULL,
    bio                      TEXT        NOT NULL,
    avatar_url               TEXT,
    email                    TEXT,
    phone                    TEXT,
    location                 TEXT,
    resume_url               TEXT,
    comprehensive_resume_url TEXT,
    background_image_url     TEXT,
    created_at               TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at               TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TRIGGER profile_set_updated_at
    BEFORE UPDATE ON profile
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- External profiles: GitHub, LinkedIn, Google Scholar, ORCID, ...
CREATE TABLE profile_links (
    id           BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    platform     TEXT        NOT NULL CHECK (length(platform) BETWEEN 1 AND 100),
    url          TEXT        NOT NULL,
    icon         TEXT,
    sort_order   INTEGER     NOT NULL DEFAULT 0,
    is_published BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX profile_links_listing_idx ON profile_links (is_published, sort_order);

CREATE TRIGGER profile_links_set_updated_at
    BEFORE UPDATE ON profile_links
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
