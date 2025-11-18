-- Create custom enum types
CREATE TYPE cheatsheet_source AS ENUM ('system', 'github', 'community', 'custom', 'llm');

-- Create cheatsheets table
CREATE TABLE IF NOT EXISTS cheatsheets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    description VARCHAR(500) NOT NULL,
    category VARCHAR(50) NOT NULL,
    application VARCHAR(100),
    author VARCHAR(255) NOT NULL,
    source cheatsheet_source NOT NULL DEFAULT 'custom',
    schema_version VARCHAR(20) NOT NULL DEFAULT '1.0.0',
    icon TEXT,
    is_public BOOLEAN NOT NULL DEFAULT false,
    download_count INTEGER NOT NULL DEFAULT 0,
    fork_count INTEGER NOT NULL DEFAULT 0,
    parent_id UUID REFERENCES cheatsheets(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    CONSTRAINT cheatsheet_name_author_unique UNIQUE (name, author)
);

-- Create indexes for better query performance
CREATE INDEX idx_cheatsheets_category ON cheatsheets(category);
CREATE INDEX idx_cheatsheets_application ON cheatsheets(application) WHERE application IS NOT NULL;
CREATE INDEX idx_cheatsheets_author ON cheatsheets(author);
CREATE INDEX idx_cheatsheets_is_public ON cheatsheets(is_public);
CREATE INDEX idx_cheatsheets_created_at ON cheatsheets(created_at DESC);
CREATE INDEX idx_cheatsheets_download_count ON cheatsheets(download_count DESC);

-- Full text search index
CREATE INDEX idx_cheatsheets_search ON cheatsheets
    USING GIN (to_tsvector('english', name || ' ' || description));

-- Updated timestamp trigger
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_cheatsheets_updated_at
    BEFORE UPDATE ON cheatsheets
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();