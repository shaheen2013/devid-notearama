-- Add up migration script here
CREATE TABLE categories (
  id SERIAL PRIMARY KEY,
  category VARCHAR(100)
);