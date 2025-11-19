-- Create ENEX processing progress table
CREATE TABLE enex_processing_progress (
    import_id UUID PRIMARY KEY REFERENCES enex_imports(id) ON DELETE CASCADE,
    status VARCHAR(50) NOT NULL DEFAULT 'parsing',
    notebooks_processed INTEGER NOT NULL DEFAULT 0,
    notes_processed INTEGER NOT NULL DEFAULT 0,
    total_notebooks INTEGER,
    total_notes INTEGER,
    current_notebook VARCHAR(255),
    error_message TEXT,
    started_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Add indexes for performance
CREATE INDEX idx_enex_processing_progress_status ON enex_processing_progress(status);
CREATE INDEX idx_enex_processing_progress_started_at ON enex_processing_progress(started_at);