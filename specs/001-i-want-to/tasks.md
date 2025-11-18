# Tasks: Windows Context Menu Cheatsheet Manager

**Input**: Design documents from `/specs/001-i-want-to/`
**Prerequisites**: plan.md (required), research.md, data-model.md, contracts/

## Execution Flow (main)
```
1. Load plan.md from feature directory
   → If not found: ERROR "No implementation plan found"
   → Extract: tech stack, libraries, structure
2. Load optional design documents:
   → data-model.md: Extract entities → model tasks
   → contracts/: Each file → contract test task
   → research.md: Extract decisions → setup tasks
3. Generate tasks by category:
   → Setup: project init, dependencies, linting
   → Tests: contract tests, integration tests
   → Core: models, services, CLI commands
   → Integration: DB, middleware, logging
   → Polish: unit tests, performance, docs
4. Apply task rules:
   → Different files = mark [P] for parallel
   → Same file = sequential (no [P])
   → Tests before implementation (TDD)
5. Number tasks sequentially (T001, T002...)
6. Generate dependency graph
7. Create parallel execution examples
8. Validate task completeness:
   → All contracts have tests?
   → All entities have models?
   → All endpoints implemented?
9. Return: SUCCESS (tasks ready for execution)
```

## Format: `[ID] [P?] Description`
- **[P]**: Can run in parallel (different files, no dependencies)
- Include exact file paths in descriptions

## Path Conventions
- **Backend (Rust)**: `backend/src/`, `backend/tests/`
- **Frontend (React)**: `frontend/src/`, `frontend/tests/`
- **Shared Types**: `shared/types/`
- **CLI Tool**: `cli/src/`

## Phase 3.1: Setup & Infrastructure
- [ ] T001 Create Tauri project structure with React frontend and Rust backend
- [ ] T002 Initialize Rust workspace with backend, cli, and shared crates
- [ ] T003 Set up React 18 with TypeScript 5.0 and Vite build system
- [ ] T004 [P] Configure ESLint, Prettier for frontend in frontend/.eslintrc.json
- [ ] T005 [P] Configure Clippy and rustfmt for backend in backend/.rustfmt.toml
- [ ] T006 Install Tauri 2.0 dependencies and configure tauri.conf.json
- [ ] T007 [P] Set up SQLite with diesel migrations in backend/migrations/
- [ ] T008 [P] Set up PostgreSQL Docker container for community hub development

## Phase 3.2: Tests First (TDD) ⚠️ MUST COMPLETE BEFORE 3.3
**CRITICAL: These tests MUST be written and MUST FAIL before ANY implementation**

### Contract Tests for API Endpoints
- [ ] T009 [P] Contract test GET /api/v1/cheatsheets in backend/tests/contract/test_cheatsheets_list.rs
- [ ] T010 [P] Contract test POST /api/v1/cheatsheets in backend/tests/contract/test_cheatsheets_create.rs
- [ ] T011 [P] Contract test GET /api/v1/cheatsheets/{id} in backend/tests/contract/test_cheatsheets_get.rs
- [ ] T012 [P] Contract test PUT /api/v1/cheatsheets/{id} in backend/tests/contract/test_cheatsheets_update.rs
- [ ] T013 [P] Contract test DELETE /api/v1/cheatsheets/{id} in backend/tests/contract/test_cheatsheets_delete.rs
- [ ] T014 [P] Contract test GET /api/v1/cheatsheets/{id}/commands in backend/tests/contract/test_commands_list.rs
- [ ] T015 [P] Contract test POST /api/v1/cheatsheets/{id}/commands in backend/tests/contract/test_commands_create.rs
- [ ] T016 [P] Contract test POST /api/v1/commands/{id}/copy in backend/tests/contract/test_commands_copy.rs
- [ ] T017 [P] Contract test POST /api/v1/search in backend/tests/contract/test_search.rs
- [ ] T018 [P] Contract test GET /api/v1/preferences in backend/tests/contract/test_preferences_get.rs
- [ ] T019 [P] Contract test PUT /api/v1/preferences in backend/tests/contract/test_preferences_update.rs
- [ ] T020 [P] Contract test POST /api/v1/usage in backend/tests/contract/test_usage_track.rs
- [ ] T021 [P] Contract test POST /api/v1/github/import in backend/tests/contract/test_github_import.rs
- [ ] T022 [P] Contract test POST /api/v1/generate in backend/tests/contract/test_llm_generate.rs

### Integration Tests from Quickstart Scenarios
- [ ] T023 [P] Integration test context menu registration in backend/tests/integration/test_context_menu.rs
- [ ] T024 [P] Integration test clipboard copy operation in backend/tests/integration/test_clipboard.rs
- [ ] T025 [P] Integration test search functionality in backend/tests/integration/test_search_flow.rs
- [ ] T026 [P] Integration test active app detection in backend/tests/integration/test_app_detection.rs
- [ ] T027 [P] Integration test keyboard shortcuts in backend/tests/integration/test_shortcuts.rs

## Phase 3.3: Core Implementation - Data Layer
**Entity Models (from data-model.md)**
- [ ] T028 [P] Cheatsheet model in backend/src/models/cheatsheet.rs
- [ ] T029 [P] Command model in backend/src/models/command.rs
- [ ] T030 [P] UserPreferences model in backend/src/models/user_preferences.rs
- [ ] T031 [P] UsageHistory model in backend/src/models/usage_history.rs
- [ ] T032 [P] CheatsheetVersion model in backend/src/models/cheatsheet_version.rs
- [ ] T033 [P] CheatsheetRating model in backend/src/models/cheatsheet_rating.rs
- [ ] T034 [P] CheatsheetComment model in backend/src/models/cheatsheet_comment.rs
- [ ] T035 [P] User model for community in backend/src/models/user.rs

**Database Migrations**
- [ ] T036 Create cheatsheets table migration in backend/migrations/001_create_cheatsheets.sql
- [ ] T037 Create commands table migration in backend/migrations/002_create_commands.sql
- [ ] T038 Create user_preferences table in backend/migrations/003_create_preferences.sql
- [ ] T039 Create usage_history table in backend/migrations/004_create_usage.sql
- [ ] T040 Create community tables in backend/migrations/005_create_community.sql

## Phase 3.4: Core Implementation - Service Layer
- [ ] T041 CheatsheetService CRUD operations in backend/src/services/cheatsheet_service.rs
- [ ] T042 CommandService with copy logic in backend/src/services/command_service.rs
- [ ] T043 SearchService with BM25 algorithm in backend/src/services/search_service.rs
- [ ] T044 ClipboardService for Windows API in backend/src/services/clipboard_service.rs
- [ ] T045 ApplicationDetectionService using GetForegroundWindow in backend/src/services/app_detection_service.rs
- [ ] T046 PreferencesService for user settings in backend/src/services/preferences_service.rs
- [ ] T047 UsageTrackingService for analytics in backend/src/services/usage_service.rs
- [ ] T048 GitHubService for repository integration in backend/src/services/github_service.rs
- [ ] T049 LLMService for cheatsheet generation in backend/src/services/llm_service.rs
- [ ] T050 ContextMenuService for Windows shell extension in backend/src/services/context_menu_service.rs

## Phase 3.5: Core Implementation - API Layer
- [ ] T051 GET /api/v1/cheatsheets endpoint in backend/src/api/cheatsheets/list.rs
- [ ] T052 POST /api/v1/cheatsheets endpoint in backend/src/api/cheatsheets/create.rs
- [ ] T053 GET /api/v1/cheatsheets/{id} endpoint in backend/src/api/cheatsheets/get.rs
- [ ] T054 PUT /api/v1/cheatsheets/{id} endpoint in backend/src/api/cheatsheets/update.rs
- [ ] T055 DELETE /api/v1/cheatsheets/{id} endpoint in backend/src/api/cheatsheets/delete.rs
- [ ] T056 Commands endpoints in backend/src/api/commands/mod.rs
- [ ] T057 Search endpoint implementation in backend/src/api/search.rs
- [ ] T058 Preferences endpoints in backend/src/api/preferences.rs
- [ ] T059 Usage tracking endpoint in backend/src/api/usage.rs
- [ ] T060 GitHub import endpoint in backend/src/api/github.rs
- [ ] T061 LLM generation endpoint in backend/src/api/generate.rs

## Phase 3.6: Frontend Components
- [ ] T062 [P] Sidebar component with favorites in frontend/src/components/Sidebar/Sidebar.tsx
- [ ] T063 [P] SearchBar component with fuzzy search in frontend/src/components/Search/SearchBar.tsx
- [ ] T064 [P] CheatsheetList component in frontend/src/components/Cheatsheet/CheatsheetList.tsx
- [ ] T065 [P] CommandItem component with copy button in frontend/src/components/Command/CommandItem.tsx
- [ ] T066 [P] SettingsPanel component in frontend/src/components/Settings/SettingsPanel.tsx
- [ ] T067 [P] ContextMenu UI component in frontend/src/components/ContextMenu/ContextMenu.tsx
- [ ] T068 [P] CheatsheetEditor for custom creation in frontend/src/components/Editor/CheatsheetEditor.tsx
- [ ] T069 [P] CommunityHub browser in frontend/src/components/Community/CommunityHub.tsx
- [ ] T070 [P] RatingStars component in frontend/src/components/Community/RatingStars.tsx
- [ ] T071 [P] NotificationToast for copy feedback in frontend/src/components/UI/NotificationToast.tsx

## Phase 3.7: CLI Implementation
- [ ] T072 CLI argument parser in cli/src/main.rs
- [ ] T073 [P] `cheatsheet-manager list` command in cli/src/commands/list.rs
- [ ] T074 [P] `cheatsheet-manager search` command in cli/src/commands/search.rs
- [ ] T075 [P] `cheatsheet-manager install` command in cli/src/commands/install.rs
- [ ] T076 [P] `cheatsheet-manager create` command in cli/src/commands/create.rs
- [ ] T077 [P] `cheatsheet-manager generate` command in cli/src/commands/generate.rs
- [ ] T078 [P] `cheatsheet-manager config` command in cli/src/commands/config.rs
- [ ] T079 [P] `cheatsheet-manager register-context-menu` in cli/src/commands/register.rs

## Phase 3.8: Windows Integration
- [ ] T080 Windows context menu shell extension in backend/src/windows/shell_extension.rs
- [ ] T081 Registry manipulation for context menu in backend/src/windows/registry.rs
- [ ] T082 System tray implementation in backend/src/windows/system_tray.rs
- [ ] T083 Global keyboard shortcuts registration in backend/src/windows/hotkeys.rs
- [ ] T084 UWP app detection handling in backend/src/windows/uwp_detection.rs
- [ ] T085 Windows clipboard lock handling in backend/src/windows/clipboard_lock.rs

## Phase 3.9: Polish & Performance
- [ ] T086 [P] Unit tests for validation in backend/tests/unit/test_validation.rs
- [ ] T087 [P] Unit tests for search ranking in backend/tests/unit/test_search_ranking.rs
- [ ] T088 [P] Frontend component tests in frontend/tests/components/
- [ ] T089 Performance test: startup < 500ms in backend/tests/performance/test_startup.rs
- [ ] T090 Performance test: search < 50ms in backend/tests/performance/test_search_speed.rs
- [ ] T091 Performance test: context menu < 100ms in backend/tests/performance/test_context_menu.rs
- [ ] T092 [P] API documentation generation in docs/api.md
- [ ] T093 [P] User documentation in docs/user-guide.md
- [ ] T094 Memory profiling and optimization
- [ ] T095 Bundle size optimization for < 10MB installer

## Phase 3.10: Packaging & Distribution
- [ ] T096 Create Windows installer with WiX in installer/windows/
- [ ] T097 Code signing certificate setup and signing process
- [ ] T098 Auto-updater implementation with delta updates
- [ ] T099 GitHub Actions CI/CD pipeline in .github/workflows/
- [ ] T100 Microsoft Store submission package preparation

## Dependencies
- **Setup (T001-T008)** blocks all other tasks
- **Tests (T009-T027)** must complete before implementation (T028-T085)
- **Models (T028-T035)** block Services (T041-T050)
- **Services (T041-T050)** block API endpoints (T051-T061)
- **Backend API** blocks Frontend components that consume them
- **All implementation** blocks Polish (T086-T095)
- **Polish** blocks Packaging (T096-T100)

## Parallel Execution Examples

### Example 1: Launch all contract tests together (T009-T022)
```bash
# These can all run in parallel as they're in different files:
Task: "Contract test GET /api/v1/cheatsheets"
Task: "Contract test POST /api/v1/cheatsheets"
Task: "Contract test GET /api/v1/cheatsheets/{id}"
Task: "Contract test PUT /api/v1/cheatsheets/{id}"
Task: "Contract test DELETE /api/v1/cheatsheets/{id}"
# ... continue for all contract tests
```

### Example 2: Create all models in parallel (T028-T035)
```bash
# Models are independent files:
Task: "Cheatsheet model in backend/src/models/cheatsheet.rs"
Task: "Command model in backend/src/models/command.rs"
Task: "UserPreferences model in backend/src/models/user_preferences.rs"
Task: "UsageHistory model in backend/src/models/usage_history.rs"
# ... continue for all models
```

### Example 3: Build frontend components simultaneously (T062-T071)
```bash
# Each component is a separate file:
Task: "Sidebar component with favorites"
Task: "SearchBar component with fuzzy search"
Task: "CheatsheetList component"
Task: "CommandItem component with copy button"
# ... continue for all components
```

### Example 4: CLI commands in parallel (T073-T079)
```bash
# Each command is independent:
Task: "cheatsheet-manager list command"
Task: "cheatsheet-manager search command"
Task: "cheatsheet-manager install command"
# ... continue for all CLI commands
```

## Notes
- **[P] tasks** = different files, no shared dependencies
- **TDD Enforcement**: Tests MUST be written first and MUST fail
- **Commit Strategy**: Commit after each task or logical group
- **Windows APIs**: Ensure proper error handling for permission issues
- **Performance**: Monitor memory usage and response times continuously
- **Security**: Never log API keys or sensitive data

## Validation Checklist
*GATE: Checked by main() before returning*

- [x] All API endpoints from contracts have corresponding tests (T009-T022)
- [x] All entities from data-model.md have model tasks (T028-T035)
- [x] All tests come before implementation (Phase 3.2 before 3.3-3.8)
- [x] Parallel tasks are truly independent (different files)
- [x] Each task specifies exact file path
- [x] No [P] task modifies same file as another [P] task
- [x] Windows-specific integration covered (T080-T085)
- [x] Performance requirements have tests (T089-T091)

## Total Task Count: 100 Tasks

**Breakdown by Phase:**
- Setup: 8 tasks
- Tests: 19 tasks
- Data Layer: 13 tasks
- Service Layer: 10 tasks
- API Layer: 11 tasks
- Frontend: 10 tasks
- CLI: 8 tasks
- Windows Integration: 6 tasks
- Polish: 10 tasks
- Packaging: 5 tasks

---
*Ready for execution. Start with T001 and follow TDD principles throughout.*