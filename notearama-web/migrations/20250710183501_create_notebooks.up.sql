-- Add up migration script here
CREATE TABLE notebooks (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID REFERENCES users(id) NOT NULL,
  category INTEGER REFERENCES categories(id) NOT NULL,
  featured BOOLEAN DEFAULT FALSE,
  views BIGINT DEFAULT 0 NOT NULL,
  rating DOUBLE PRECISION DEFAULT 0.0 NOT NULL,
  title VARCHAR(100) NOT NULL,
  notebook_url VARCHAR(384) NOT NULL,
  total_notes INTEGER NOT NULL,
  platform_created_at TIMESTAMP NOT NULL,
  platform_updated_at TIMESTAMP NOT NULL,
  created_at TIMESTAMP DEFAULT NOW() NOT NULL,
  updated_at TIMESTAMP DEFAULT NOW() NOT NULL,

  CONSTRAINT unique_user_title UNIQUE (user_id, title)
);

CREATE INDEX idx_notebooks_lower_title ON notebooks (LOWER(title));
