-- Add down migration script here
DROP TRIGGER IF EXISTS trigger_update_user_note_rating_updated_at ON user_note_rating;
DROP FUNCTION IF EXISTS update_user_note_rating_updated_at();
DROP TABLE IF EXISTS user_note_rating;
