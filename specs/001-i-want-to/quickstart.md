# Cheatsheet Manager Quickstart Guide

**Version**: 1.0.0
**Last Updated**: 2025-09-17

## Installation

### Prerequisites

- Windows 10 (version 2004+) or Windows 11
- Administrator rights (for context menu integration)
- Internet connection (for community features)

### Quick Install

1. **Download the installer** from GitHub Releases:
   ```powershell
   # PowerShell
   Invoke-WebRequest -Uri "https://github.com/cheatsheet-manager/releases/latest/CheatsheetManager-Setup.exe" -OutFile "CheatsheetManager-Setup.exe"
   ```

2. **Run the installer** with administrator privileges:
   - Right-click `CheatsheetManager-Setup.exe`
   - Select "Run as administrator"
   - Follow the installation wizard

3. **Verify installation**:
   - Right-click on desktop
   - Look for "Cheatsheet Manager" in context menu

## First-Time Setup

### 1. Initial Configuration

After installation, the settings window will open automatically:

```yaml
# Default settings created at: %APPDATA%/CheatsheetManager/config.json
{
  "theme": "system",
  "sidebarPosition": "right",
  "keyboardShortcuts": {
    "openSidebar": "Ctrl+Shift+C",
    "globalSearch": "Ctrl+Space"
  },
  "autoDetectApp": true
}
```

### 2. Configure Keyboard Shortcuts

1. Open Settings: Right-click system tray icon → Settings
2. Navigate to "Shortcuts" tab
3. Set your preferred shortcuts:
   - **Open Sidebar**: `Ctrl+Shift+C` (default)
   - **Global Search**: `Ctrl+Space` (default)
   - **Quick Copy Last**: `Ctrl+Shift+V`

### 3. Download Initial Cheatsheets

```bash
# Via UI
1. Click "Browse Hub" in sidebar
2. Search for popular cheatsheets
3. Click "Install" on desired cheatsheets

# Via Command Line
cheatsheet-manager install git
cheatsheet-manager install vscode
cheatsheet-manager install windows-terminal
```

## Basic Usage

### Using Context Menu

1. **Right-click** anywhere on desktop or in File Explorer
2. Select **"Cheatsheet Manager"** from context menu
3. Browse available cheatsheets
4. **Click any command** to copy to clipboard

### Using Sidebar

1. Press `Ctrl+Shift+C` to open sidebar
2. View your favorite and recent cheatsheets
3. Use search bar to find specific commands
4. Click command to copy

### Smart Context Detection

The app automatically detects your active application:

```javascript
// Example: When VS Code is active
- Git commands appear first
- VS Code shortcuts prioritized
- Recent VS Code commands shown
```

## Creating Custom Cheatsheets

### Method 1: Visual Editor

1. Open sidebar (`Ctrl+Shift+C`)
2. Click "Create New" button
3. Fill in cheatsheet details:
   ```json
   {
     "name": "My Custom Commands",
     "category": "personal",
     "commands": [
       {
         "name": "Build Project",
         "command": "npm run build",
         "description": "Build the production bundle"
       }
     ]
   }
   ```
4. Save cheatsheet

### Method 2: Import JSON File

Create a file `my-cheatsheet.json`:

```json
{
  "version": "1.0.0",
  "metadata": {
    "name": "Docker Commands",
    "category": "development",
    "tags": ["docker", "containers"]
  },
  "commands": [
    {
      "name": "List Containers",
      "command": "docker ps -a",
      "description": "Show all containers"
    },
    {
      "name": "Remove Container",
      "command": "docker rm {container_id}",
      "description": "Remove a specific container"
    }
  ]
}
```

Import via UI or CLI:
```bash
cheatsheet-manager import my-cheatsheet.json
```

## LLM-Generated Cheatsheets

### Setup API Key

1. Open Settings → AI Configuration
2. Select provider (OpenAI, Anthropic, Local)
3. Enter API key
4. Test connection

### Generate Cheatsheet

```bash
# Generate via CLI
cheatsheet-manager generate --app "terraform" --provider openai

# Generate via UI
1. Click "Generate with AI"
2. Enter application name
3. Select options
4. Review and save generated cheatsheet
```

## Community Features

### Browse Community Hub

1. Click "Community Hub" in sidebar
2. Browse categories:
   - Featured
   - Trending
   - Most Downloaded
   - Recently Updated

### Share Your Cheatsheet

1. Select your cheatsheet
2. Click "Share to Community"
3. Add description and tags
4. Submit for community use

### Fork and Modify

1. Find cheatsheet in hub
2. Click "Fork" button
3. Modify in editor
4. Save as your version

## Troubleshooting

### Context Menu Not Appearing

```powershell
# Re-register context menu (Run as Admin)
cheatsheet-manager register-context-menu

# Verify registry entry
reg query "HKEY_CLASSES_ROOT\*\shell\CheatsheetManager"
```

### Sidebar Not Opening

1. Check if app is running (system tray)
2. Verify keyboard shortcut not conflicting
3. Restart application:
   ```bash
   cheatsheet-manager restart
   ```

### Clipboard Not Working

```powershell
# Test clipboard functionality
echo "test" | clip
Get-Clipboard  # Should output "test"

# Restart clipboard service
Restart-Service -Name "cbdhsvc"
```

## Command Line Interface

```bash
# Basic commands
cheatsheet-manager --help
cheatsheet-manager list                    # List installed cheatsheets
cheatsheet-manager search "git push"       # Search commands
cheatsheet-manager install <name>          # Install from hub
cheatsheet-manager create <name>           # Create new cheatsheet
cheatsheet-manager export <id> <file>      # Export to JSON

# Advanced usage
cheatsheet-manager config set theme dark
cheatsheet-manager config get shortcuts
cheatsheet-manager cache clear
cheatsheet-manager update --all
```

## Validation Tests

Run these tests to verify your installation:

### Test 1: Context Menu Integration
```powershell
# Expected: Menu item appears
Right-click on desktop → Look for "Cheatsheet Manager"
```

### Test 2: Clipboard Copy
```powershell
# Expected: Command copied to clipboard
1. Open any cheatsheet
2. Click a command
3. Paste (Ctrl+V) → Command should appear
```

### Test 3: Search Functionality
```powershell
# Expected: Relevant results appear
1. Press Ctrl+Space
2. Type "git"
3. Results should show git-related commands
```

### Test 4: Application Detection
```powershell
# Expected: Context-aware suggestions
1. Open Notepad
2. Open cheatsheet menu
3. Text editor commands should be prioritized
```

### Test 5: Keyboard Shortcuts
```powershell
# Expected: Sidebar opens
Press Ctrl+Shift+C → Sidebar should appear
```

## Performance Benchmarks

Expected performance metrics:

| Operation | Target | Acceptable |
|-----------|--------|------------|
| App Startup | < 500ms | < 1s |
| Context Menu Open | < 100ms | < 200ms |
| Command Copy | < 10ms | < 50ms |
| Search Results | < 50ms | < 100ms |
| Sidebar Toggle | < 100ms | < 200ms |

## Getting Help

- **Documentation**: https://docs.cheatsheet.app
- **GitHub Issues**: https://github.com/cheatsheet-manager/issues
- **Community Discord**: https://discord.gg/cheatsheet
- **Email Support**: support@cheatsheet.app

## Next Steps

1. ✅ Install application
2. ✅ Configure preferences
3. ✅ Download initial cheatsheets
4. 🔄 Create custom cheatsheets
5. 🔄 Explore community hub
6. 🔄 Set up LLM integration
7. 🔄 Share your cheatsheets

---
*This quickstart guide provides everything needed to get up and running with the Cheatsheet Manager.*