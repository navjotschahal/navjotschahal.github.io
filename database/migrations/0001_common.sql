-- Shared database objects used by every content table.

-- Keeps updated_at current on every UPDATE, so application code never has to.
CREATE FUNCTION set_updated_at() RETURNS trigger
    LANGUAGE plpgsql AS
$$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$;
