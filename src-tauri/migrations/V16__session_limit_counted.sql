-- Seconds of play counted against the limit of the session in progress when it last changed, and the seconds the
-- session had lasted then: the play time counted against a limit in play time stops while it is reached. A session
-- saved before has counted all its play time.
ALTER TABLE current_session ADD COLUMN limit_counted INTEGER NOT NULL DEFAULT 0;
ALTER TABLE current_session ADD COLUMN limit_counted_at INTEGER NOT NULL DEFAULT 0;
