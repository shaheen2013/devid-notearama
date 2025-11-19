-- Add up migration script here
CREATE TABLE evernote_tokens (
  user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  oauth_token TEXT NOT NULL,
  oauth_token_secret TEXT NOT NULL,
  edam_shard VARCHAR(16) NOT NULL,
  edam_user_id BIGINT NOT NULL,
  edam_expires BIGINT NOT NULL,
  edam_note_store_url TEXT NULL,
  edam_web_api_url_prefix TEXT NOT NULL
);