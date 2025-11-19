-- Add up migration script here
CREATE TABLE notes (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  notebook_id UUID NOT NULL REFERENCES notebooks(id) ON DELETE CASCADE,
  views BIGINT DEFAULT 0 NOT NULL,
  rating DOUBLE PRECISION DEFAULT 0.0 NOT NULL,
  title VARCHAR(255) NOT NULL,
  content TEXT NOT NULL,
  snippet TEXT,
  css_file_url TEXT,
  css_file_hash TEXT,
  note_url TEXT NOT NULL,
  platform_created_at TIMESTAMP NOT NULL,
  platform_updated_at TIMESTAMP NOT NULL,
  created_at TIMESTAMP DEFAULT NOW() NOT NULL,
  updated_at TIMESTAMP DEFAULT NOW() NOT NULL
);