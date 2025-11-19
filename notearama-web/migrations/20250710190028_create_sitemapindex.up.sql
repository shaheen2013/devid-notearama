-- Add up migration script here
CREATE TABLE sitemapindex (
  id BOOLEAN PRIMARY KEY CHECK (id = TRUE), -- must always be TRUE
  index_xml TEXT NOT NULL
);