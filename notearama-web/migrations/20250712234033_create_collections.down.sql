-- Add down migration script here
DROP INDEX uniq_collections_user_id_title;
DROP TABLE IF EXISTS collections;