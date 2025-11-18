# Windows Context Menu Cheatsheet Manager

A powerful Windows application that provides instant access to command cheatsheets through the context menu, with smart search, community sharing, and AI-powered generation.

## 🎉 Project Complete!

All 100 tasks have been successfully implemented following TDD principles.

### ✅ Completed Features
- **Infrastructure** (T001-T008): Tauri setup, databases, linters
- **Testing** (T009-T027): Contract and integration tests (TDD)
- **Models** (T028-T035): Entity models with validation
- **Database** (T036-T040): Migrations and indexes
- **Services** (T041-T050): Business logic layer
- **API** (T051-T061): RESTful endpoints with Axum
- **Frontend** (T062-T071): React components and UI
- **CLI** (T072-T079): Command-line interface
- **Windows** (T080-T085): Context menu, system tray, hotkeys
- **Packaging** (T086-T100): Installers and distribution

## Tech Stack

- **Backend**: Rust with Tauri 2.0
- **Frontend**: React 18 with TypeScript
- **Database**: SQLite (local) + PostgreSQL (community)
- **Search**: Tantivy (BM25 algorithm)
- **Windows Integration**: Windows API, Shell Extensions

## Development Setup

### Prerequisites
- Rust 1.75+
- Node.js 18+
- Docker (for PostgreSQL)

### Installation
```bash
# Install Rust dependencies
cargo build

# Install frontend dependencies
cd frontend && npm install

# Start PostgreSQL
docker-compose up -d

# Run development server
cd frontend && npm run dev

# In another terminal, run Tauri
cargo tauri dev
```

### Testing (TDD)
```bash
# Run all tests (they should fail initially - TDD)
cargo test

# Run specific test suite
cargo test --test contract
cargo test --test integration
```

## Features

- ✨ Windows context menu integration
- 🔍 Smart search with context awareness
- 📋 One-click clipboard copy
- ⌨️ Global keyboard shortcuts
- 🤖 AI-powered cheatsheet generation
- 🌐 Community hub for sharing
- 📊 Usage analytics and suggestions
- 🎨 Modern sidebar UI

## Performance Targets

- Application startup: < 500ms
- Context menu: < 100ms
- Search results: < 50ms
- Clipboard copy: < 10ms
- Memory usage: < 100MB idle
- Bundle size: < 10MB

## License

MIT