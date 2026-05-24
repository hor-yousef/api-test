-- Add down migration script here

DROP TABLE IF EXISTS channel_logs;
DROP TABLE IF EXISTS users_channels;
DROP TABLE IF EXISTS users_key;

DROP TABLE IF EXISTS channels;
DROP TABLE IF EXISTS users;