-- Add up migration script here
CREATE TABLE admins (
  id SERIAL PRIMARY KEY,
  email VARCHAR(320) NOT NULL UNIQUE,
  role_id INTEGER REFERENCES admin_roles(id) NOT NULL,
  first_name VARCHAR(64) NOT NULL,
  last_name VARCHAR(64) NOT NULL,
  city VARCHAR(96) NOT NULL,
  state VARCHAR(96) NOT NULL,
  country VARCHAR(96) NOT NULL,
  phone VARCHAR(32),
  mobile VARCHAR(32) NOT NULL,
  created_at TIMESTAMP DEFAULT NOW() NOT NULL,
  updated_at TIMESTAMP DEFAULT NOW() NOT NULL
);