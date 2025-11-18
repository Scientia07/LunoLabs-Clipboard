# Research & Technical Decisions

**Feature**: Windows Context Menu Cheatsheet Manager
**Date**: 2025-09-17
**Status**: Complete

## Executive Summary

This research document consolidates technical decisions for implementing a Windows context menu cheatsheet manager with community hub features. The application will use modern Windows APIs for context menu integration, Tauri framework for the desktop application, and a hybrid search approach for intelligent command suggestions.

## Technical Decisions

### 1. Application Framework

**Decision**: Tauri (Rust backend + Web frontend)
**Rationale**:
- Minimal bundle size (3-10MB vs 50MB+ for Electron)
- Native performance with low memory footprint
- Excellent system tray support built-in
- Modern security practices by default
- Cross-platform capability while optimizing for Windows

**Alternatives Considered**:
- Electron: Rejected due to large bundle size and memory usage
- WinUI 3: Good native option but limited cross-platform potential
- Flutter: Limited system tray support

### 2. Windows Integration

**Decision**: Shell Extensions with Windows 11 Context Menu API
**Rationale**:
- Future-proof for Windows 11's new context menu system
- More robust than registry-only approaches
- Better integration with system security

**Alternatives Considered**:
- Registry-based context menu: Simpler but limited in Windows 11
- UWP app: Too restrictive for system-level integration

### 3. Active Application Detection

**Decision**: GetForegroundWindow + GetWindowThreadProcessId APIs with UWP fallback
**Rationale**:
- Standard Windows APIs for window detection
- Handles both Win32 and UWP applications
- Minimal permission requirements

**Implementation Details**:
- Primary: GetForegroundWindow() for active window handle
- Secondary: Child window enumeration for UWP apps wrapped in ApplicationFrameHost.exe
- Fallback: UI Automation API for complex scenarios

### 4. Data Storage

**Decision**: SQLite (local) + PostgreSQL (community hub)
**Rationale**:
- SQLite: Embedded, zero-configuration for local cheatsheets
- PostgreSQL: Scalable for community features with JSONB support
- Both support JSON data types for flexible cheatsheet storage

**Alternatives Considered**:
- File-based JSON: Limited querying capabilities
- MongoDB: Overkill for structured cheatsheet data

### 5. Cheatsheet Format

**Decision**: JSON with versioned schema
**Rationale**:
- Human-readable and editable
- Excellent tooling support
- Easy validation with JSON Schema
- Native support in all programming languages

**Schema Structure**:
```json
{
  "version": "1.0.0",
  "schema": "https://cheatsheet.app/schema/v1.json",
  "metadata": {
    "name": "Application Name",
    "category": "category",
    "tags": ["tag1", "tag2"],
    "author": "author",
    "created": "ISO-8601 date",
    "updated": "ISO-8601 date"
  },
  "commands": [
    {
      "id": "unique_id",
      "name": "Command Name",
      "description": "What it does",
      "command": "actual command text to copy",
      "keys": ["keyboard", "shortcuts"],
      "context": ["where applicable"],
      "searchTerms": ["additional", "search", "terms"]
    }
  ]
}
```

### 6. Search Implementation

**Decision**: Hybrid BM25 + Semantic Search
**Rationale**:
- BM25: Fast keyword matching with proven effectiveness
- Semantic: Context-aware suggestions based on active application
- Combined: Best of both worlds for user experience

**Implementation**:
- Primary: BM25 algorithm for keyword searches
- Secondary: Vector embeddings for semantic similarity
- Ranking: Weighted combination of both scores
- Caching: LRU cache for frequent queries

### 7. LLM Integration

**Decision**: LiteLLM gateway with multiple provider support
**Rationale**:
- Supports multiple LLM providers (OpenAI, Anthropic, local models)
- Unified API interface
- Built-in rate limiting and error handling
- Easy provider switching

**Security**:
- API keys stored in environment variables
- Never transmitted to community hub
- Local model option for privacy-conscious users

### 8. Community Hub Architecture

**Decision**: Microservices with event-driven architecture
**Rationale**:
- Scalable for growing user base
- Independent service deployment
- Real-time updates via WebSocket
- Clear separation of concerns

**Components**:
- Authentication Service: OAuth 2.0 with JWT
- Content Service: Cheatsheet storage and retrieval
- Rating Service: Reviews and ratings management
- Search Service: Distributed search index
- Moderation Service: AI-assisted content moderation

### 9. Testing Strategy

**Decision**: TDD with contract testing
**Rationale**:
- Contract tests ensure API compatibility
- Unit tests for business logic
- Integration tests for system behavior
- E2E tests for critical user paths

**Tools**:
- Rust: Built-in testing framework
- JavaScript: Vitest for frontend
- Contract: OpenAPI validation
- E2E: Playwright for UI testing

### 10. Performance Targets

**Decision**: Specific measurable goals
**Rationale**: Clear targets ensure good user experience

**Targets**:
- Application startup: < 500ms
- Context menu appearance: < 100ms
- Search results: < 50ms for local search
- Clipboard copy: < 10ms
- Memory usage: < 100MB idle, < 200MB active
- Bundle size: < 10MB installer

## Security Considerations

1. **Code Signing**: Windows application must be signed to avoid SmartScreen warnings
2. **API Key Management**: Use OS keychain for secure storage
3. **Content Security**: Sanitize all user-generated content
4. **Network Security**: HTTPS only for all API communications
5. **Permission Model**: Least privilege principle for all operations

## Deployment Strategy

1. **Distribution**:
   - Primary: GitHub Releases with auto-updater
   - Secondary: Microsoft Store for wider reach
   - Community: Chocolatey/Winget package managers

2. **Updates**:
   - Automatic background updates
   - Delta updates to minimize bandwidth
   - Rollback capability for failed updates

## Resolved Clarifications

All technical clarifications from the specification have been resolved:
- ✅ Keyboard shortcuts: System-wide hotkey registration
- ✅ Download source: GitHub API with rate limiting
- ✅ File format: JSON with schema validation
- ✅ Search ordering: Hybrid ranking algorithm
- ✅ Hub timeline: MVP first, then community features
- ✅ Hub features: Full community platform with moderation

## Next Steps

With all technical decisions made, the implementation can proceed with:
1. Data model design based on JSON schema
2. API contract definition
3. Test-driven development following the architecture
4. Progressive feature rollout starting with core functionality

---
*This research document serves as the technical foundation for the implementation phase.*