-- Add up migration script here
-- 1. User Table
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    first_name TEXT NOT NULL,
    last_name TEXT,
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL
);

-- 2. User Key
CREATE TABLE user_key (
    user_id BIGINT NOT NULL,
    key TEXT NOT NULL,
    PRIMARY KEY (user_id, key), -- Created a composite primary key
    CONSTRAINT fk_user_key_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- 3. Channel
CREATE TABLE channel (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL UNIQUE,
    disabled BOOLEAN DEFAULT FALSE,
    user_id BIGINT NOT NULL,
    required_auth BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT fk_user_channels_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);


-- 5. Channel Log
CREATE TABLE channel_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    channel_id BIGINT NOT NULL,
    request TEXT,
    ip TEXT,
    pass_data JSONB, -- Converted from 'bjson' to 'jsonb' (PostgreSQL binary JSON format)
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP, -- Auto-set to current time
    CONSTRAINT fk_channel_logs_channel FOREIGN KEY (channel_id) REFERENCES channel(id) ON DELETE CASCADE
);
