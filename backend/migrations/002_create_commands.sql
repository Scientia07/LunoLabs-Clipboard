-- Create commands table
CREATE TABLE IF NOT EXISTS commands (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    cheatsheet_id UUID NOT NULL REFERENCES cheatsheets(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    description VARCHAR(200) NOT NULL,
    command TEXT NOT NULL,
    keyboard_shortcut JSONB,
    context JSONB,
    category VARCHAR(50),
    tags JSONB NOT NULL DEFAULT '[]'::jsonb,
    usage_count INTEGER NOT NULL DEFAULT 0,
    "order" INTEGER NOT NULL DEFAULT 0,
    is_favorite BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT command_order_unique UNIQUE (cheatsheet_id, "order")
);

-- Create indexes for better query performance
CREATE INDEX idx_commands_cheatsheet_id ON commands(cheatsheet_id);
CREATE INDEX idx_commands_usage_count ON commands(usage_count DESC);
CREATE INDEX idx_commands_is_favorite ON commands(is_favorite);
CREATE INDEX idx_commands_order ON commands("order");

-- Full text search index for commands
CREATE INDEX idx_commands_search ON commands
    USING GIN (to_tsvector('english', name || ' ' || description || ' ' || command));

-- JSONB indexes for array searches
CREATE INDEX idx_commands_tags ON commands USING GIN (tags);
CREATE INDEX idx_commands_context ON commands USING GIN (context);

-- Trigger to update updated_at
CREATE TRIGGER update_commands_updated_at
    BEFORE UPDATE ON commands
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();