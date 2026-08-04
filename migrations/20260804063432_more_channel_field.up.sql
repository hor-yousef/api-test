-- Add up migration script here
ALTER TABLE channel ADD COLUMN required_auth BOOLEAN NOT NULL DEFAULT FALSE;

ALTER TABLE channel ADD CONSTRAINT channel_uq1 UNIQUE (title);
