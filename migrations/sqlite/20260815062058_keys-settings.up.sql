-- Add up migration script here
CREATE TABLE IF NOT EXISTS api_key (
    id UUID PRIMARY KEY DEFAULT (
        lower(
            hex(randomblob(4)) || '-' ||
            hex(randomblob(2)) || '-' ||
            '4' || substr(hex(randomblob(2)), 2) || '-' ||
            substr('89ab', abs(random()) % 4 + 1, 1) || substr(hex(randomblob(2)), 2) || '-' ||
            hex(randomblob(6))
        )
    ),
    user_id INT NOT NULL,
    title VARCHAR(255) NOT NULL,
    expires_at TIMESTAMP NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    disabled boolean default false,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);
CREATE INDEX api_key_disabled ON api_key(disabled);

CREATE TABLE IF NOT EXISTS system_setting (
    key VARCHAR(255) PRIMARY KEY,
    title VARCHAR(255) NOT NULL,
    title_en VARCHAR(255),
    value TEXT
);
insert into system_setting(
    key,
    title,
    title_en,
    value
)
values(
    'REGISTER_STATE',
    'السماح بأنشاء حساب؟',
    'Allow user create account?',
    'Y'
);
