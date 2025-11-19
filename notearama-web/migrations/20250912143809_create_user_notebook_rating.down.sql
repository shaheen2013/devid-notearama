-- Add down migration script here
DROP TRIGGER IF EXISTS trigger_update_user_notebook_rating_updated_at ON user_notebook_rating;
DROP FUNCTION IF EXISTS update_user_notebook_rating_updated_at();
DROP TABLE IF EXISTS user_notebook_rating;
