-- The play time counted against a limit in play time of the session in progress is paused: it stays at
-- limit_counted. A session saved before is not paused.
ALTER TABLE current_session ADD COLUMN limit_paused INTEGER NOT NULL DEFAULT 0;
