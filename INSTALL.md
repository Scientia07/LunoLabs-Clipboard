# Installation Guide

## Prerequisites

### System Requirements
- **Windows**: Windows 10 or later (64-bit)
- **RAM**: Minimum 4GB
- **Disk Space**: 200MB

### Development Requirements
- Node.js 18+ and npm
- Rust 1.70+
- Git
- Visual Studio Build Tools (Windows)

## Quick Install (Windows)

1. Download the latest installer from [Releases](https://github.com/yourusername/cheatsheet-manager/releases)
2. Run `CheatsheetManager-Setup.exe`
3. Follow the installation wizard
4. Launch from Start Menu or desktop shortcut

## Build from Source

### 1. Clone the Repository
```bash
git clone https://github.com/yourusername/cheatsheet-manager.git
cd cheatsheet-manager
```

### 2. Install Dependencies

#### Windows
```bash
# Install Node.js dependencies
cd frontend && npm install && cd ..

# Install Rust dependencies
cd backend && cargo build && cd ..
cd cli && cargo build && cd ..
```

#### Linux (Ubuntu/Debian)
```bash
# Install system dependencies
sudo apt-get update
sudo apt-get install -y pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev \
    libappindicator3-dev librsvg2-dev patchelf

# Install Node.js dependencies
cd frontend && npm install && cd ..

# Install Rust dependencies
cd backend && cargo build && cd ..
```

### 3. Build the Application
```bash
# Build all components
./scripts/build.sh

# Or build individually:
cd backend && cargo tauri build
```

### 4. Install the CLI Tool
```bash
cd cli
cargo install --path .
```

## Configuration

### API Configuration
The application expects an API server at `http://localhost:3001`.
Configure in `backend/tauri.conf.json` if needed.

### Database Setup
SQLite database is created automatically at:
- Windows: `%APPDATA%\cheatsheet-manager\cheatsheets.db`
- Linux: `~/.local/share/cheatsheet-manager/cheatsheets.db`

### Context Menu Registration (Windows)
1. Open the application
2. Go to Settings
3. Click "Register Context Menu"
4. Right-click any file to see "Open with Cheatsheet Manager"

## CLI Usage

After installation, the CLI is available as `cheat`:

```bash
# List all cheatsheets
cheat list

# Search for commands
cheat search "git push"

# Quick search and copy
cheat quick "docker run"

# Create a new cheatsheet
cheat create "My Commands"

# Generate with AI
cheat generate "Docker"
```

## Troubleshooting

### Windows Defender Warning
The app is not code-signed. Click "More info" → "Run anyway" if prompted.

### Context Menu Not Appearing
1. Run the app as Administrator
2. Re-register the context menu
3. Restart Windows Explorer

### CLI Not Found
Add the CLI to your PATH:
```bash
export PATH="$PATH:~/.cargo/bin"
```

### Build Errors
Ensure all prerequisites are installed:
```bash
# Check versions
node --version  # Should be 18+
rustc --version # Should be 1.70+
cargo --version
```

## Uninstallation

### Windows
1. Use "Add or Remove Programs" in Settings
2. Or run the uninstaller from the installation directory

### Manual Cleanup
Remove these directories:
- `%APPDATA%\cheatsheet-manager` (Windows)
- `~/.local/share/cheatsheet-manager` (Linux)
- `~/.config/cheatsheet-manager` (Linux)