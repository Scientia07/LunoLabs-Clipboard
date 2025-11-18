-- Create user role enum
CREATE TYPE user_role AS ENUM ('user', 'contributor', 'moderator', 'admin');

-- Create users table for community features
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(30) NOT NULL UNIQUE,
    email VARCHAR(255) UNIQUE,
    display_name VARCHAR(100) NOT NULL,
    avatar_url TEXT,
    bio TEXT,
    github_username VARCHAR(100),
    reputation INTEGER NOT NULL DEFAULT 0,
    is_verified BOOLEAN NOT NULL DEFAULT false,
    role user_role NOT NULL DEFAULT 'user',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_active TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create cheatsheet_versions table
CREATE TABLE IF NOT EXISTS cheatsheet_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    cheatsheet_id UUID NOT NULL REFERENCES cheatsheets(id) ON DELETE CASCADE,
    version VARCHAR(20) NOT NULL,
    changelog TEXT NOT NULL,
    content JSONB NOT NULL,
    created_by VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT version_unique UNIQUE (cheatsheet_id, version)
);

-- Create cheatsheet_ratings table
CREATE TABLE IF NOT EXISTS cheatsheet_ratings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    cheatsheet_id UUID NOT NULL REFERENCES cheatsheets(id) ON DELETE CASCADE,
    user_id VARCHAR(255) NOT NULL,
    rating SMALLINT NOT NULL CHECK (rating >= 1 AND rating <= 5),
    review TEXT,
    is_verified BOOLEAN NOT NULL DEFAULT false,
    helpful_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT rating_unique UNIQUE (cheatsheet_id, user_id)
);

-- Create cheatsheet_comments table
CREATE TABLE IF NOT EXISTS cheatsheet_comments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    cheatsheet_id UUID NOT NULL REFERENCES cheatsheets(id) ON DELETE CASCADE,
    user_id VARCHAR(255) NOT NULL,
    parent_id UUID REFERENCES cheatsheet_comments(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    is_edited BOOLEAN NOT NULL DEFAULT false,
    is_deleted BOOLEAN NOT NULL DEFAULT false,
    upvotes INTEGER NOT NULL DEFAULT 0,
    downvotes INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create indexes for users
CREATE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_email ON users(email) WHERE email IS NOT NULL;
CREATE INDEX idx_users_reputation ON users(reputation DESC);
CREATE INDEX idx_users_role ON users(role);
CREATE INDEX idx_users_created_at ON users(created_at DESC);

-- Create indexes for versions
CREATE INDEX idx_cheatsheet_versions_cheatsheet_id ON cheatsheet_versions(cheatsheet_id);
CREATE INDEX idx_cheatsheet_versions_created_at ON cheatsheet_versions(created_at DESC);

-- Create indexes for ratings
CREATE INDEX idx_cheatsheet_ratings_cheatsheet_id ON cheatsheet_ratings(cheatsheet_id);
CREATE INDEX idx_cheatsheet_ratings_user_id ON cheatsheet_ratings(user_id);
CREATE INDEX idx_cheatsheet_ratings_rating ON cheatsheet_ratings(rating);
CREATE INDEX idx_cheatsheet_ratings_helpful ON cheatsheet_ratings(helpful_count DESC);

-- Create indexes for comments
CREATE INDEX idx_cheatsheet_comments_cheatsheet_id ON cheatsheet_comments(cheatsheet_id);
CREATE INDEX idx_cheatsheet_comments_user_id ON cheatsheet_comments(user_id);
CREATE INDEX idx_cheatsheet_comments_parent_id ON cheatsheet_comments(parent_id)
    WHERE parent_id IS NOT NULL;
CREATE INDEX idx_cheatsheet_comments_created_at ON cheatsheet_comments(created_at DESC);

-- Triggers for updated_at columns
CREATE TRIGGER update_cheatsheet_ratings_updated_at
    BEFORE UPDATE ON cheatsheet_ratings
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_cheatsheet_comments_updated_at
    BEFORE UPDATE ON cheatsheet_comments
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Create view for average ratings
CREATE OR REPLACE VIEW cheatsheet_rating_summary AS
SELECT
    cheatsheet_id,
    COUNT(*) as total_ratings,
    AVG(rating)::DECIMAL(2,1) as average_rating,
    COUNT(CASE WHEN rating = 5 THEN 1 END) as five_stars,
    COUNT(CASE WHEN rating = 4 THEN 1 END) as four_stars,
    COUNT(CASE WHEN rating = 3 THEN 1 END) as three_stars,
    COUNT(CASE WHEN rating = 2 THEN 1 END) as two_stars,
    COUNT(CASE WHEN rating = 1 THEN 1 END) as one_star
FROM cheatsheet_ratings
GROUP BY cheatsheet_id;