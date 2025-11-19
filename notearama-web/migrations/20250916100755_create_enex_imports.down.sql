-- Drop ENEX imports table and indexes
DROP INDEX IF EXISTS idx_enex_imports_created_at;
DROP INDEX IF EXISTS idx_enex_imports_status;
DROP INDEX IF EXISTS idx_enex_imports_user_id;
DROP TABLE IF EXISTS enex_imports;
