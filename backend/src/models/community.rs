use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// T033: CheatsheetRating model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CheatsheetRating {
    pub id: Uuid,
    pub cheatsheet_id: Uuid,
    pub user_id: String,
    pub rating: i16, // 1-5 stars
    pub review: Option<String>,
    pub is_verified: bool,
    pub helpful_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// T034: CheatsheetComment model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CheatsheetComment {
    pub id: Uuid,
    pub cheatsheet_id: Uuid,
    pub user_id: String,
    pub parent_id: Option<Uuid>, // For nested comments
    pub content: String,
    pub is_edited: bool,
    pub is_deleted: bool, // Soft delete
    pub upvotes: i32,
    pub downvotes: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// T035: User model for community features
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub github_username: Option<String>,
    pub reputation: i32,
    pub is_verified: bool,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
    pub last_active: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    User,
    Contributor,
    Moderator,
    Admin,
}

// Create/Update DTOs
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRating {
    pub rating: i16,
    pub review: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateComment {
    pub content: String,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateComment {
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUser {
    pub username: String,
    pub email: Option<String>,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub github_username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUser {
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub email: Option<String>,
}

// Implementation
impl CheatsheetRating {
    pub fn new(cheatsheet_id: Uuid, user_id: String, create: CreateRating) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            cheatsheet_id,
            user_id,
            rating: create.rating.clamp(1, 5),
            review: create.review,
            is_verified: false, // Will be set to true after download/usage verification
            helpful_count: 0,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn mark_helpful(&mut self) {
        self.helpful_count += 1;
        self.updated_at = Utc::now();
    }

    pub fn update_review(&mut self, rating: i16, review: Option<String>) {
        self.rating = rating.clamp(1, 5);
        self.review = review;
        self.updated_at = Utc::now();
    }
}

impl CheatsheetComment {
    pub fn new(cheatsheet_id: Uuid, user_id: String, create: CreateComment) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            cheatsheet_id,
            user_id,
            parent_id: create.parent_id,
            content: create.content,
            is_edited: false,
            is_deleted: false,
            upvotes: 0,
            downvotes: 0,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn edit(&mut self, new_content: String) {
        self.content = new_content;
        self.is_edited = true;
        self.updated_at = Utc::now();
    }

    pub fn soft_delete(&mut self) {
        self.is_deleted = true;
        self.content = "[deleted]".to_string();
        self.updated_at = Utc::now();
    }

    pub fn upvote(&mut self) {
        self.upvotes += 1;
        self.updated_at = Utc::now();
    }

    pub fn downvote(&mut self) {
        self.downvotes += 1;
        self.updated_at = Utc::now();
    }

    pub fn score(&self) -> i32 {
        self.upvotes - self.downvotes
    }
}

impl User {
    pub fn new(create: CreateUser) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            username: create.username,
            email: create.email,
            display_name: create.display_name,
            avatar_url: create.avatar_url,
            bio: create.bio,
            github_username: create.github_username,
            reputation: 0,
            is_verified: false,
            role: UserRole::User,
            created_at: now,
            last_active: now,
        }
    }

    pub fn update(&mut self, update: UpdateUser) {
        if let Some(display_name) = update.display_name {
            self.display_name = display_name;
        }
        if let Some(avatar_url) = update.avatar_url {
            self.avatar_url = Some(avatar_url);
        }
        if let Some(bio) = update.bio {
            self.bio = Some(bio);
        }
        if let Some(email) = update.email {
            self.email = Some(email);
        }
        self.last_active = Utc::now();
    }

    pub fn add_reputation(&mut self, points: i32) {
        self.reputation += points;

        // Auto-promote based on reputation
        if self.reputation >= 1000 && matches!(self.role, UserRole::User) {
            self.role = UserRole::Contributor;
        }
    }

    pub fn verify(&mut self) {
        self.is_verified = true;
    }

    pub fn promote(&mut self, new_role: UserRole) {
        self.role = new_role;
    }
}

// Validation
impl CreateRating {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.rating < 1 || self.rating > 5 {
            return Err(ValidationError::InvalidRating);
        }
        if let Some(review) = &self.review {
            if review.len() > 1000 {
                return Err(ValidationError::ReviewTooLong);
            }
        }
        Ok(())
    }
}

impl CreateComment {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.content.trim().is_empty() {
            return Err(ValidationError::EmptyComment);
        }
        if self.content.len() > 500 {
            return Err(ValidationError::CommentTooLong);
        }
        Ok(())
    }
}

impl CreateUser {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.username.len() < 3 || self.username.len() > 30 {
            return Err(ValidationError::InvalidUsername);
        }
        if !self.username.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return Err(ValidationError::InvalidUsername);
        }
        if let Some(email) = &self.email {
            if !email.contains('@') || !email.contains('.') {
                return Err(ValidationError::InvalidEmail);
            }
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("Rating must be between 1 and 5")]
    InvalidRating,
    #[error("Review must be 1000 characters or less")]
    ReviewTooLong,
    #[error("Comment cannot be empty")]
    EmptyComment,
    #[error("Comment must be 500 characters or less")]
    CommentTooLong,
    #[error("Username must be 3-30 alphanumeric characters")]
    InvalidUsername,
    #[error("Invalid email address")]
    InvalidEmail,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rating_creation() {
        let create = CreateRating {
            rating: 5,
            review: Some("Great cheatsheet!".to_string()),
        };

        let rating = CheatsheetRating::new(Uuid::new_v4(), "user1".to_string(), create);
        assert_eq!(rating.rating, 5);
        assert_eq!(rating.helpful_count, 0);
        assert!(!rating.is_verified);
    }

    #[test]
    fn test_rating_clamping() {
        let create = CreateRating {
            rating: 10, // Over max
            review: None,
        };

        let rating = CheatsheetRating::new(Uuid::new_v4(), "user1".to_string(), create);
        assert_eq!(rating.rating, 5); // Should be clamped to 5
    }

    #[test]
    fn test_comment_voting() {
        let create = CreateComment {
            content: "Test comment".to_string(),
            parent_id: None,
        };

        let mut comment = CheatsheetComment::new(Uuid::new_v4(), "user1".to_string(), create);
        assert_eq!(comment.score(), 0);

        comment.upvote();
        comment.upvote();
        comment.downvote();
        assert_eq!(comment.score(), 1);
    }

    #[test]
    fn test_user_reputation() {
        let create = CreateUser {
            username: "testuser".to_string(),
            email: Some("test@example.com".to_string()),
            display_name: "Test User".to_string(),
            avatar_url: None,
            bio: None,
            github_username: None,
        };

        let mut user = User::new(create);
        assert_eq!(user.reputation, 0);
        assert!(matches!(user.role, UserRole::User));

        user.add_reputation(1500);
        assert_eq!(user.reputation, 1500);
        assert!(matches!(user.role, UserRole::Contributor)); // Auto-promoted
    }
}