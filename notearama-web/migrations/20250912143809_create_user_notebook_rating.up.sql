-- Add up migration script here
CREATE TABLE user_notebook_rating (
  user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  notebook_id UUID NOT NULL REFERENCES notebooks(id) ON DELETE CASCADE,
  rating DOUBLE PRECISION NOT NULL CHECK (rating >= 0.0 AND rating <= 5.0),
  created_at TIMESTAMP DEFAULT NOW() NOT NULL,
  updated_at TIMESTAMP DEFAULT NOW() NOT NULL,
  
  PRIMARY KEY (user_id, notebook_id)
);

-- Create indexes for better query performance
CREATE INDEX idx_user_notebook_rating_user_id ON user_notebook_rating (user_id);
CREATE INDEX idx_user_notebook_rating_notebook_id ON user_notebook_rating (notebook_id);
CREATE INDEX idx_user_notebook_rating_rating ON user_notebook_rating (rating);

-- Create trigger to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_user_notebook_rating_updated_at()
RETURNS TRIGGER AS $$
BEGIN
  NEW.updated_at = NOW();
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trigger_update_user_notebook_rating_updated_at
  BEFORE UPDATE ON user_notebook_rating
  FOR EACH ROW
  EXECUTE FUNCTION update_user_notebook_rating_updated_at();
