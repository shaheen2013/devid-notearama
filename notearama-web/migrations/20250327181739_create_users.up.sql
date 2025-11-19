-- Add up migration script here
CREATE EXTENSION IF NOT EXISTS "pgcrypto"; -- for gen_random_uuid()

CREATE TABLE users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  email VARCHAR(320) NOT NULL UNIQUE,
  email_verified BOOLEAN NOT NULL,
  password VARCHAR(128) NOT NULL,
  username VARCHAR(72) NOT NULL UNIQUE,
  role_id INTEGER REFERENCES user_roles(id) NOT NULL,
  sitemap TEXT,
  first_name VARCHAR(64) NOT NULL,
  last_name VARCHAR(64),
  city VARCHAR(96),
  state VARCHAR(96),
  country VARCHAR(96),
  phone VARCHAR(32),
  mobile VARCHAR(32),
  created_at TIMESTAMP DEFAULT NOW() NOT NULL,
  updated_at TIMESTAMP DEFAULT NOW() NOT NULL
);