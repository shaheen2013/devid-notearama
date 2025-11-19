-- Add up migration script here
CREATE TABLE sitemaps (
  user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  sitemap TEXT,
  last_updated TIMESTAMP DEFAULT NOW()
);