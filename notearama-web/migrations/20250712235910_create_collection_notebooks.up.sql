-- Add up migration script here
CREATE TABLE collection_notebooks (
  collection_id UUID NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
  notebook_id UUID NOT NULL REFERENCES notebooks(id) ON DELETE CASCADE,
  PRIMARY KEY (collection_id, notebook_id)
);
