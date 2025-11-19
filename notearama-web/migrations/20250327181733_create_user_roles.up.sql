-- Add up migration script here
CREATE TABLE user_roles (
    id SERIAL PRIMARY KEY,
    name VARCHAR(32) NOT NULL,
    created_at TIMESTAMP DEFAULT NOW() NOT NULL
);