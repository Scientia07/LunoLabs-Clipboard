-- Create custom enum types for preferences
CREATE TYPE theme AS ENUM ('light', 'dark', 'system');
CREATE TYPE sidebar_position AS ENUM ('left', 'right', 'floating');

-- Create user_preferences table
CREATE TABLE IF NOT EXISTS user_preferences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id VARCHAR(255) NOT NULL UNIQUE, -- Can be machine ID or authenticated user ID
    theme theme NOT NULL DEFAULT 'system',
    sidebar_position sidebar_position NOT NULL DEFAULT 'right',
    sidebar_width INTEGER NOT NULL DEFAULT 300 CHECK (sidebar_width >= 200 AND sidebar_width <= 600),
    keyboard_shortcuts JSONB NOT NULL DEFAULT '{
        "openSidebar": "Ctrl+Shift+C",
        "globalSearch": "Ctrl+Space",
        "quickCopyLast": "Ctrl+Shift+V",
        "toggleFavorites": "Ctrl+F"
    }'::jsonb,
    favorite_cheatsheets JSONB NOT NULL DEFAULT '[]'::jsonb,
    recent_cheatsheets JSONB NOT NULL DEFAULT '[]'::jsonb,
    search_history JSONB NOT NULL DEFAULT '[]'::jsonb,
    auto_detect_app BOOLEAN NOT NULL DEFAULT true,
    show_tooltips BOOLEAN NOT NULL DEFAULT true,
    copy_notification BOOLEAN NOT NULL DEFAULT true,
    startup_with_windows BOOLEAN NOT NULL DEFAULT false,
    llm_provider VARCHAR(50),
    llm_api_key TEXT, -- Should be encrypted in production
    language VARCHAR(10) NOT NULL DEFAULT 'en',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_user_preferences_user_id ON user_preferences(user_id);

-- Trigger to update updated_at
CREATE TRIGGER update_user_preferences_updated_at
    BEFORE UPDATE ON user_preferences
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();