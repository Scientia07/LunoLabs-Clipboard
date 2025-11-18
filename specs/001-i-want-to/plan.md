
# Implementation Plan: Windows Context Menu Cheatsheet Manager

**Branch**: `001-i-want-to` | **Date**: 2025-09-17 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-i-want-to/spec.md`

## Execution Flow (/plan command scope)
```
1. Load feature spec from Input path
   → If not found: ERROR "No feature spec at {path}"
2. Fill Technical Context (scan for NEEDS CLARIFICATION)
   → Detect Project Type from context (web=frontend+backend, mobile=app+api)
   → Set Structure Decision based on project type
3. Fill the Constitution Check section based on the content of the constitution document.
4. Evaluate Constitution Check section below
   → If violations exist: Document in Complexity Tracking
   → If no justification possible: ERROR "Simplify approach first"
   → Update Progress Tracking: Initial Constitution Check
5. Execute Phase 0 → research.md
   → If NEEDS CLARIFICATION remain: ERROR "Resolve unknowns"
6. Execute Phase 1 → contracts, data-model.md, quickstart.md, agent-specific template file (e.g., `CLAUDE.md` for Claude Code, `.github/copilot-instructions.md` for GitHub Copilot, or `GEMINI.md` for Gemini CLI).
7. Re-evaluate Constitution Check section
   → If new violations: Refactor design, return to Phase 1
   → Update Progress Tracking: Post-Design Constitution Check
8. Plan Phase 2 → Describe task generation approach (DO NOT create tasks.md)
9. STOP - Ready for /tasks command
```

**IMPORTANT**: The /plan command STOPS at step 7. Phases 2-4 are executed by other commands:
- Phase 2: /tasks command creates tasks.md
- Phase 3-4: Implementation execution (manual or via tools)

## Summary
Implementing a Windows context menu cheatsheet manager that provides instant access to copyable commands through right-click integration, smart sidebar, and community hub. Using Tauri framework for optimal performance, the app will detect active applications to suggest relevant commands, support JSON-based custom cheatsheets, integrate with GitHub for sharing, and provide LLM-powered generation capabilities.

## Technical Context
**Language/Version**: Rust 1.75 (backend) + TypeScript 5.0 (frontend)
**Primary Dependencies**: Tauri 2.0, React 18, SQLite, Windows API
**Storage**: SQLite (local), PostgreSQL (community hub)
**Testing**: Rust built-in tests, Vitest (frontend), Playwright (E2E)
**Target Platform**: Windows 10/11 (primary), cross-platform capable
**Project Type**: web (Tauri app with separate frontend/backend)
**Performance Goals**: <500ms startup, <100ms context menu, <50ms search
**Constraints**: <100MB memory idle, <10MB installer, offline-capable
**Scale/Scope**: 100k+ users, community hub, 20+ screens

## Constitution Check
*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- [x] **Library-First**: Core functionality isolated in reusable libraries
- [x] **CLI Interface**: Command-line interface provided via `cheatsheet-manager` CLI
- [x] **Test-First**: TDD approach with contract tests defined before implementation
- [x] **Integration Testing**: Tests for Windows API, clipboard, and search
- [x] **Observability**: Structured logging and performance metrics
- [x] **Simplicity**: Starting with MVP features, avoiding over-engineering

## Project Structure

### Documentation (this feature)
```
specs/[###-feature]/
├── plan.md              # This file (/plan command output)
├── research.md          # Phase 0 output (/plan command)
├── data-model.md        # Phase 1 output (/plan command)
├── quickstart.md        # Phase 1 output (/plan command)
├── contracts/           # Phase 1 output (/plan command)
└── tasks.md             # Phase 2 output (/tasks command - NOT created by /plan)
```

### Source Code (repository root)
```
# Option 1: Single project (DEFAULT)
src/
├── models/
├── services/
├── cli/
└── lib/

tests/
├── contract/
├── integration/
└── unit/

# Option 2: Web application (when "frontend" + "backend" detected)
backend/
├── src/
│   ├── models/
│   ├── services/
│   └── api/
└── tests/

frontend/
├── src/
│   ├── components/
│   ├── pages/
│   └── services/
└── tests/

# Option 3: Mobile + API (when "iOS/Android" detected)
api/
└── [same as backend above]

ios/ or android/
└── [platform-specific structure]
```

**Structure Decision**: Option 2 (Web application) - Tauri requires separate frontend/backend structure

## Phase 0: Outline & Research
1. **Extract unknowns from Technical Context** above:
   - For each NEEDS CLARIFICATION → research task
   - For each dependency → best practices task
   - For each integration → patterns task

2. **Generate and dispatch research agents**:
   ```
   For each unknown in Technical Context:
     Task: "Research {unknown} for {feature context}"
   For each technology choice:
     Task: "Find best practices for {tech} in {domain}"
   ```

3. **Consolidate findings** in `research.md` using format:
   - Decision: [what was chosen]
   - Rationale: [why chosen]
   - Alternatives considered: [what else evaluated]

**Output**: research.md with all NEEDS CLARIFICATION resolved

## Phase 1: Design & Contracts
*Prerequisites: research.md complete*

1. **Extract entities from feature spec** → `data-model.md`:
   - Entity name, fields, relationships
   - Validation rules from requirements
   - State transitions if applicable

2. **Generate API contracts** from functional requirements:
   - For each user action → endpoint
   - Use standard REST/GraphQL patterns
   - Output OpenAPI/GraphQL schema to `/contracts/`

3. **Generate contract tests** from contracts:
   - One test file per endpoint
   - Assert request/response schemas
   - Tests must fail (no implementation yet)

4. **Extract test scenarios** from user stories:
   - Each story → integration test scenario
   - Quickstart test = story validation steps

5. **Update agent file incrementally** (O(1) operation):
   - Run `.specify/scripts/bash/update-agent-context.sh claude` for your AI assistant
   - If exists: Add only NEW tech from current plan
   - Preserve manual additions between markers
   - Update recent changes (keep last 3)
   - Keep under 150 lines for token efficiency
   - Output to repository root

**Output**: data-model.md, /contracts/*, failing tests, quickstart.md, agent-specific file

## Phase 2: Task Planning Approach
*This section describes what the /tasks command will do - DO NOT execute during /plan*

**Task Generation Strategy**:
- Load `.specify/templates/tasks-template.md` as base
- Generate tasks from Phase 1 design docs (contracts, data model, quickstart)
- Each API endpoint → contract test task [P]
- Each entity (Cheatsheet, Command, UserPreferences, etc.) → model creation task [P]
- Each user story → integration test task
- Windows-specific tasks: context menu registration, clipboard operations, app detection
- Implementation tasks to make tests pass

**Ordering Strategy**:
- TDD order: Tests before implementation
- Infrastructure first: Database setup, Windows API integration
- Core functionality: Models → Services → API endpoints
- UI components: Sidebar → Search → Settings
- Community features last (can be deployed separately)
- Mark [P] for parallel execution (independent files)

**Task Categories**:
1. **Setup & Infrastructure** (Tasks 1-5)
   - Tauri project setup
   - Database initialization
   - Windows API integration setup

2. **Data Layer** (Tasks 6-15) [P]
   - Entity models
   - Database migrations
   - Validation schemas

3. **Core Services** (Tasks 16-25)
   - Cheatsheet service
   - Command service
   - Search service
   - Clipboard service
   - Application detection service

4. **API Layer** (Tasks 26-35) [P]
   - REST endpoints
   - Contract tests
   - Error handling

5. **Frontend Components** (Tasks 36-45) [P]
   - Sidebar component
   - Search component
   - Settings component
   - Context menu UI

6. **Integration** (Tasks 46-50)
   - Windows context menu registration
   - System tray integration
   - Keyboard shortcuts
   - Auto-updater

**Estimated Output**: 50-55 numbered, ordered tasks in tasks.md

**IMPORTANT**: This phase is executed by the /tasks command, NOT by /plan

## Phase 3+: Future Implementation
*These phases are beyond the scope of the /plan command*

**Phase 3**: Task execution (/tasks command creates tasks.md)  
**Phase 4**: Implementation (execute tasks.md following constitutional principles)  
**Phase 5**: Validation (run tests, execute quickstart.md, performance validation)

## Complexity Tracking
*Fill ONLY if Constitution Check has violations that must be justified*

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |


## Progress Tracking
*This checklist is updated during execution flow*

**Phase Status**:
- [x] Phase 0: Research complete (/plan command)
- [x] Phase 1: Design complete (/plan command)
- [x] Phase 2: Task planning complete (/plan command - describe approach only)
- [ ] Phase 3: Tasks generated (/tasks command)
- [ ] Phase 4: Implementation complete
- [ ] Phase 5: Validation passed

**Gate Status**:
- [x] Initial Constitution Check: PASS
- [x] Post-Design Constitution Check: PASS
- [x] All NEEDS CLARIFICATION resolved
- [x] Complexity deviations documented

---
*Based on Constitution v2.1.1 - See `/memory/constitution.md`*
