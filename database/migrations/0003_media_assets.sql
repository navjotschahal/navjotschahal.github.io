-- One row per media file or external video. Content rows attach media through
-- the *_media join tables, which also hold the display order.
--
-- url is either a key relative to the media host (e.g. "quantum/bloch.mp4"),
-- or an absolute URL for external media such as YouTube.
CREATE TABLE media_assets (
    id         BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kind       TEXT        NOT NULL CHECK (kind IN ('image', 'video', 'youtube', 'pdf')),
    url        TEXT        NOT NULL UNIQUE,
    poster_url TEXT,
    alt_text   TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TRIGGER media_assets_set_updated_at
    BEFORE UPDATE ON media_assets
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
