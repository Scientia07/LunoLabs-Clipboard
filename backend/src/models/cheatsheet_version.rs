use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use super::command::Command;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CheatsheetVersion {
    pub id: Uuid,
    pub cheatsheet_id: Uuid,
    pub version: String,
    pub changelog: String,
    #[sqlx(json)]
    pub content: CheatsheetContent,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheatsheetContent {
    pub commands: Vec<Command>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCheatsheetVersion {
    pub version: String,
    pub changelog: String,
    pub content: CheatsheetContent,
}

impl CheatsheetVersion {
    pub fn new(
        cheatsheet_id: Uuid,
        create: CreateCheatsheetVersion,
        created_by: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            cheatsheet_id,
            version: create.version,
            changelog: create.changelog,
            content: create.content,
            created_by,
            created_at: Utc::now(),
        }
    }

    pub fn from_current_state(
        cheatsheet_id: Uuid,
        version: String,
        changelog: String,
        commands: Vec<Command>,
        metadata: serde_json::Value,
        created_by: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            cheatsheet_id,
            version,
            changelog,
            content: CheatsheetContent { commands, metadata },
            created_by,
            created_at: Utc::now(),
        }
    }

    pub fn is_major_version(&self) -> bool {
        let parts: Vec<&str> = self.version.split('.').collect();
        if let Some(major) = parts.first() {
            major.parse::<u32>().unwrap_or(0) > 0
        } else {
            false
        }
    }

    pub fn increment_version(&self, version_type: VersionType) -> String {
        let parts: Vec<&str> = self.version.split('.').collect();
        let mut major = parts.get(0).and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
        let mut minor = parts.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        let mut patch = parts.get(2).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);

        match version_type {
            VersionType::Major => {
                major += 1;
                minor = 0;
                patch = 0;
            }
            VersionType::Minor => {
                minor += 1;
                patch = 0;
            }
            VersionType::Patch => {
                patch += 1;
            }
        }

        format!("{}.{}.{}", major, minor, patch)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum VersionType {
    Major,
    Minor,
    Patch,
}

// Version comparison
impl CheatsheetVersion {
    pub fn compare_versions(v1: &str, v2: &str) -> std::cmp::Ordering {
        let v1_parts: Vec<u32> = v1
            .split('.')
            .filter_map(|s| s.parse().ok())
            .collect();
        let v2_parts: Vec<u32> = v2
            .split('.')
            .filter_map(|s| s.parse().ok())
            .collect();

        for i in 0..3 {
            let v1_part = v1_parts.get(i).unwrap_or(&0);
            let v2_part = v2_parts.get(i).unwrap_or(&0);

            match v1_part.cmp(v2_part) {
                std::cmp::Ordering::Equal => continue,
                other => return other,
            }
        }

        std::cmp::Ordering::Equal
    }
}

// Version validation
impl CreateCheatsheetVersion {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if !is_valid_semver(&self.version) {
            return Err(ValidationError::InvalidVersion(format!(
                "Invalid semantic version: {}",
                self.version
            )));
        }
        if self.changelog.trim().is_empty() {
            return Err(ValidationError::EmptyChangelog);
        }
        if self.content.commands.is_empty() {
            return Err(ValidationError::NoCommands);
        }
        Ok(())
    }
}

fn is_valid_semver(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    parts.iter().all(|part| part.parse::<u32>().is_ok())
}

#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("Invalid semantic version: {0}")]
    InvalidVersion(String),
    #[error("Changelog cannot be empty")]
    EmptyChangelog,
    #[error("Version must contain at least one command")]
    NoCommands,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_increment() {
        let version = CheatsheetVersion::new(
            Uuid::new_v4(),
            CreateCheatsheetVersion {
                version: "1.2.3".to_string(),
                changelog: "Test".to_string(),
                content: CheatsheetContent {
                    commands: vec![],
                    metadata: serde_json::json!({}),
                },
            },
            "test".to_string(),
        );

        assert_eq!(version.increment_version(VersionType::Major), "2.0.0");
        assert_eq!(version.increment_version(VersionType::Minor), "1.3.0");
        assert_eq!(version.increment_version(VersionType::Patch), "1.2.4");
    }

    #[test]
    fn test_version_comparison() {
        assert_eq!(
            CheatsheetVersion::compare_versions("1.0.0", "1.0.0"),
            std::cmp::Ordering::Equal
        );
        assert_eq!(
            CheatsheetVersion::compare_versions("1.0.1", "1.0.0"),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            CheatsheetVersion::compare_versions("1.0.0", "2.0.0"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            CheatsheetVersion::compare_versions("1.10.0", "1.9.0"),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn test_semver_validation() {
        assert!(is_valid_semver("1.0.0"));
        assert!(is_valid_semver("10.20.30"));
        assert!(!is_valid_semver("1.0"));
        assert!(!is_valid_semver("1.0.0.0"));
        assert!(!is_valid_semver("v1.0.0"));
        assert!(!is_valid_semver("1.a.0"));
    }
}