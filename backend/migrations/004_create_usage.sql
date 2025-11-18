-- Create custom enum type for usage source
CREATE TYPE usage_source AS ENUM ('context_menu', 'sidebar', 'search', 'keyboard', 'favorite');

-- Create usage_history table
CREATE TABLE IF NOT EXISTS usage_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id VARCHAR(255) NOT NULL,
    command_id UUID NOT NULL REFERENCES commands(id) ON DELETE CASCADE,
    cheatsheet_id UUID NOT NULL REFERENCES cheatsheets(id) ON DELETE CASCADE,
    application_context VARCHAR(255),
    search_query TEXT,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    source usage_source NOT NULL
);

-- Create indexes for analytics queries
CREATE INDEX idx_usage_history_user_id ON usage_history(user_id);
CREATE INDEX idx_usage_history_command_id ON usage_history(command_id);
CREATE INDEX idx_usage_history_cheatsheet_id ON usage_history(cheatsheet_id);
CREATE INDEX idx_usage_history_timestamp ON usage_history(timestamp DESC);
CREATE INDEX idx_usage_history_source ON usage_history(source);
CREATE INDEX idx_usage_history_app_context ON usage_history(application_context)
    WHERE application_context IS NOT NULL;

-- Composite index for user history queries
CREATE INDEX idx_usage_history_user_timestamp ON usage_history(user_id, timestamp DESC);

-- Partitioning for performance (optional, for large-scale deployment)
-- Partition by month to manage data growth
-- This is commented out by default but can be enabled for production
-- CREATE TABLE usage_history_y2024m01 PARTITION OF usage_history
--     FOR VALUES FROM ('2024-01-01') TO ('2024-02-01');