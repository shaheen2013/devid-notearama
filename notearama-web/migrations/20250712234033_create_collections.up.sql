-- Add up migration script here
CREATE TABLE collections (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID REFERENCES users(id) NOT NULL,
  title VARCHAR(255) NOT NULL,
  collection_url VARCHAR(512) NOT NULL,
  views BIGINT DEFAULT 0,
  rating DOUBLE PRECISION DEFAULT 0.0,
  created_at TIMESTAMP DEFAULT NOW() NOT NULL,
  updated_at TIMESTAMP DEFAULT NOW() NOT NULL
);

CREATE UNIQUE INDEX uniq_collections_user_id_title ON collections(user_id, title);
