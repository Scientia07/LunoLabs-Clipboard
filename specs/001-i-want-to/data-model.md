# Data Model Design

**Feature**: Windows Context Menu Cheatsheet Manager
**Date**: 2025-09-17
**Version**: 1.0.0

## Entity Relationship Diagram

```mermaid
erDiagram
    User ||--o{ UserPreferences : has
    User ||--o{ CustomCheatsheet : creates
    User ||--o{ CheatsheetRating : rates
    User ||--o{ CheatsheetComment : comments
    User ||--o{ UsageHistory : tracks

    Cheatsheet ||--o{ Command : contains
    Cheatsheet ||--o{ CheatsheetRating : receives
    Cheatsheet ||--o{ CheatsheetComment : has
    Cheatsheet ||--o{ CheatsheetVersion : versions
    Cheatsheet ||--o{ CheatsheetTag : tagged

    Command ||--o{ CommandUsage : tracks
    Category ||--o{ Cheatsheet : groups
    Application ||--o{ Cheatsheet : associated
```

## Core Entities

### 1. Cheatsheet

**Purpose**: Represents a collection of commands for a specific application or purpose.

```typescript
interface Cheatsheet {
  id: string;                    // UUID
  name: string;                   // Display name
  description: string;            // Brief description
  category: string;               // Category classification
  application?: string;           // Associated application (optional)
  author: string;                 // Creator username or "system"
  source: CheatsheetSource;       // Origin of cheatsheet
  schema_version: string;         // Schema version (e.g., "1.0.0")
  icon?: string;                  // Optional icon URL or base64
  is_public: boolean;             // Visibility flag
  download_count: number;         // Community metrics
  fork_count: number;             // Number of forks
  parent_id?: string;             // If forked, reference to parent
  created_at: Date;               // Creation timestamp
  updated_at: Date;               // Last update timestamp
  metadata: Record<string, any>;  // Flexible metadata storage
}

enum CheatsheetSource {
  SYSTEM = "system",              // Pre-installed
  GITHUB = "github",              // Downloaded from GitHub
  COMMUNITY = "community",        // From community hub
  CUSTOM = "custom",              // User-created
  LLM_GENERATED = "llm"          // AI-generated
}
```

### 2. Command

**Purpose**: Individual copyable command within a cheatsheet.

```typescript
interface Command {
  id: string;                     // UUID
  cheatsheet_id: string;          // Parent cheatsheet reference
  name: string;                   // Display name
  description: string;            // What the command does
  command: string;                // Actual text to copy
  keyboard_shortcut?: string[];   // Associated keyboard shortcuts
  context?: string[];             // Where applicable (e.g., "editor", "terminal")
  category?: string;              // Sub-category within cheatsheet
  tags: string[];                 // Search tags
  usage_count: number;            // Usage metrics
  order: number;                  // Display order
  is_favorite: boolean;           // User favorite flag
  created_at: Date;               // Creation timestamp
  updated_at: Date;               // Last update timestamp
}
```

### 3. UserPreferences

**Purpose**: Stores user-specific settings and preferences.

```typescript
interface UserPreferences {
  id: string;                     // UUID
  user_id: string;                // User reference (local or auth)
  theme: Theme;                   // UI theme preference
  sidebar_position: SidebarPosition; // Sidebar location
  sidebar_width: number;          // Sidebar width in pixels
  keyboard_shortcuts: KeyboardShortcuts; // Custom shortcuts
  favorite_cheatsheets: string[]; // Pinned cheatsheet IDs
  recent_cheatsheets: string[];   // Recently used (max 10)
  search_history: string[];       // Recent searches (max 20)
  auto_detect_app: boolean;       // Context awareness toggle
  show_tooltips: boolean;         // UI hints
  copy_notification: boolean;     // Show copy confirmation
  startup_with_windows: boolean; // Auto-start preference
  llm_provider?: string;          // Selected LLM provider
  llm_api_key?: string;          // Encrypted API key
  language: string;               // UI language
  created_at: Date;
  updated_at: Date;
}

interface KeyboardShortcuts {
  open_sidebar: string;           // e.g., "Ctrl+Shift+C"
  global_search: string;          // e.g., "Ctrl+Space"
  quick_copy_last: string;        // e.g., "Ctrl+Shift+V"
  toggle_favorites: string;       // e.g., "Ctrl+F"
}

enum Theme {
  LIGHT = "light",
  DARK = "dark",
  SYSTEM = "system"
}

enum SidebarPosition {
  LEFT = "left",
  RIGHT = "right",
  FLOATING = "floating"
}
```

### 4. UsageHistory

**Purpose**: Tracks command usage for intelligent suggestions.

```typescript
interface UsageHistory {
  id: string;                     // UUID
  user_id: string;                // User reference
  command_id: string;             // Command reference
  cheatsheet_id: string;          // Cheatsheet reference
  application_context?: string;   // Active app when used
  search_query?: string;          // Search that led to command
  timestamp: Date;                // When used
  source: UsageSource;            // How accessed
}

enum UsageSource {
  CONTEXT_MENU = "context_menu",
  SIDEBAR = "sidebar",
  SEARCH = "search",
  KEYBOARD_SHORTCUT = "keyboard",
  FAVORITE = "favorite"
}
```

### 5. CheatsheetVersion

**Purpose**: Version control for cheatsheet modifications.

```typescript
interface CheatsheetVersion {
  id: string;                     // UUID
  cheatsheet_id: string;          // Parent cheatsheet
  version: string;                // Semantic version
  changelog: string;              // What changed
  content: CheatsheetContent;     // Full cheatsheet snapshot
  created_by: string;             // Author of changes
  created_at: Date;               // Version timestamp
}

interface CheatsheetContent {
  commands: Command[];            // All commands at this version
  metadata: Record<string, any>;  // Metadata at this version
}
```

### 6. Community Entities

#### CheatsheetRating

```typescript
interface CheatsheetRating {
  id: string;
  cheatsheet_id: string;
  user_id: string;
  rating: number;                 // 1-5 stars
  review?: string;                // Optional text review
  is_verified: boolean;           // Verified purchase/download
  helpful_count: number;          // Others found helpful
  created_at: Date;
  updated_at: Date;
}
```

#### CheatsheetComment

```typescript
interface CheatsheetComment {
  id: string;
  cheatsheet_id: string;
  user_id: string;
  parent_id?: string;             // For nested comments
  content: string;                // Comment text
  is_edited: boolean;             // Edit flag
  is_deleted: boolean;            // Soft delete
  upvotes: number;
  downvotes: number;
  created_at: Date;
  updated_at: Date;
}
```

#### User (Community)

```typescript
interface User {
  id: string;
  username: string;
  email?: string;                 // Optional for privacy
  display_name: string;
  avatar_url?: string;
  bio?: string;
  github_username?: string;       // For GitHub auth
  reputation: number;             // Community standing
  is_verified: boolean;           // Verified contributor
  role: UserRole;
  created_at: Date;
  last_active: Date;
}

enum UserRole {
  USER = "user",
  CONTRIBUTOR = "contributor",
  MODERATOR = "moderator",
  ADMIN = "admin"
}
```

## State Machines

### Cheatsheet Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Draft: Create
    Draft --> Published: Publish
    Published --> Updated: Edit
    Updated --> Published: Save
    Published --> Deprecated: Deprecate
    Deprecated --> Archived: Archive
    Archived --> [*]
```

### Command Usage Flow

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Searching: User searches
    Searching --> Found: Results shown
    Found --> Selected: User selects
    Selected --> Copied: Copy to clipboard
    Copied --> Tracked: Log usage
    Tracked --> Idle
```

## Validation Rules

### Cheatsheet Validation

1. **Name**: Required, 3-100 characters
2. **Description**: Required, 10-500 characters
3. **Commands**: Minimum 1 command required
4. **Category**: Must be from predefined list
5. **Schema Version**: Must be valid semver
6. **JSON Structure**: Must validate against schema

### Command Validation

1. **Name**: Required, 2-100 characters
2. **Command**: Required, non-empty
3. **Description**: Required, 5-200 characters
4. **Tags**: Maximum 10 tags, each 2-20 characters
5. **Order**: Must be unique within cheatsheet

### User Input Validation

1. **API Keys**: Must match provider's format
2. **Keyboard Shortcuts**: Must be valid key combinations
3. **Search Queries**: Sanitized for SQL injection
4. **Reviews**: Maximum 1000 characters
5. **Comments**: Maximum 500 characters

## Indexing Strategy

### Primary Indexes

1. **Cheatsheets**:
   - `id` (primary key)
   - `name` (for search)
   - `category` (for filtering)
   - `application` (for context matching)
   - `author` (for user content)

2. **Commands**:
   - `id` (primary key)
   - `cheatsheet_id` (foreign key)
   - `name`, `command`, `tags` (full-text search)
   - `usage_count` (for popularity ranking)

3. **UsageHistory**:
   - `user_id`, `timestamp` (composite for history)
   - `application_context` (for smart suggestions)
   - `command_id` (for usage analytics)

### Search Indexes

1. **Full-Text Search**:
   - Commands: name, description, command, tags
   - Cheatsheets: name, description, category

2. **Vector Indexes** (for semantic search):
   - Command embeddings
   - Description embeddings

## Migration Strategy

### Version 1.0.0 → 1.1.0

```sql
-- Example migration for adding new field
ALTER TABLE cheatsheets
ADD COLUMN fork_count INTEGER DEFAULT 0;

ALTER TABLE commands
ADD COLUMN is_favorite BOOLEAN DEFAULT FALSE;
```

## Data Retention

1. **User Data**: Retained while account active
2. **Usage History**: Rolling 90-day window
3. **Search History**: Last 20 searches
4. **Deleted Content**: Soft delete for 30 days
5. **Versions**: Keep last 10 versions per cheatsheet

## Performance Considerations

1. **Caching**:
   - Cache frequent cheatsheets in memory
   - LRU cache for search results
   - Pre-load user favorites on startup

2. **Pagination**:
   - Limit command results to 50 per page
   - Lazy load cheatsheet content
   - Virtual scrolling for large lists

3. **Batch Operations**:
   - Bulk insert for initial cheatsheet import
   - Batch usage history writes
   - Aggregate metrics updates hourly

---
*This data model provides the foundation for implementing the cheatsheet manager with full community features.*