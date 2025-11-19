-- Add down migration script here
DROP INDEX IF EXISTS uniq_collections_user_id_title;
DROP TABLE IF EXISTS collection_notebooks;