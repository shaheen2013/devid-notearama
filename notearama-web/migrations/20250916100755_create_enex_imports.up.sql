-- Create ENEX imports table
CREATE TABLE enex_imports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    filename VARCHAR(255) NOT NULL,
    file_size BIGINT NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'uploaded',
    error_message TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Add indexes for performance
CREATE INDEX idx_enex_imports_user_id ON enex_imports(user_id);
CREATE INDEX idx_enex_imports_status ON enex_imports(status);
CREATE INDEX idx_enex_imports_created_at ON enex_imports(created_at);
