-- Add up migration script here
-- 1. Users Table
CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    first_name TEXT NOT NULL,
    last_name TEXT,
    username TEXT NOT NULL UNIQUE,
    email TEXT,
    password TEXT NOT NULL
);

-- 2. Users Key
CREATE TABLE users_key (
    user_id BIGINT NOT NULL,
    key TEXT NOT NULL,
    PRIMARY KEY (user_id, key), -- Created a composite primary key
    CONSTRAINT fk_users_key_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- 3. Channel
CREATE TABLE channels (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    disabled BOOLEAN DEFAULT FALSE
);

-- 4. Users Channel (Many-to-Many Join Table)
CREATE TABLE users_channels (
    user_id BIGINT NOT NULL,
    channel_id BIGINT NOT NULL,
    PRIMARY KEY (user_id, channel_id),
    CONSTRAINT fk_users_channels_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    CONSTRAINT fk_users_channels_channel FOREIGN KEY (channel_id) REFERENCES channels(id) ON DELETE CASCADE
);

-- 5. Channel Log
CREATE TABLE channel_logs (
    id BIGSERIAL PRIMARY KEY,
    channel_id BIGINT NOT NULL,
    request TEXT,
    ip TEXT,
    pass_data JSONB, -- Converted from 'bjson' to 'jsonb' (PostgreSQL binary JSON format)
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP, -- Auto-set to current time
    CONSTRAINT fk_channel_logs_channel FOREIGN KEY (channel_id) REFERENCES channels(id) ON DELETE CASCADE
);