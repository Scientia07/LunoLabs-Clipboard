# Building on Windows - Complete Guide

## Prerequisites for Windows

### 1. Install Required Software

#### Node.js (v18 or later)
Download from: https://nodejs.org/
- Choose the LTS version
- Verify: `node --version` and `npm --version`

#### Rust
Download from: https://rustup.rs/
1. Download `rustup-init.exe`
2. Run and follow the installer
3. Verify: `rustc --version` and `cargo --version`

#### Visual Studio Build Tools 2022
Download from: https://visualstudio.microsoft.com/downloads/
- Select "Desktop development with C++"
- Required for compiling native Windows code

#### Git (optional but recommended)
Download from: https://git-scm.com/download/win

## Transferring from WSL to Windows

### Option 1: Via Git
```bash
# In WSL
cd /home/joel/Luno/Luno-Projects/Luno-Clipboard
git add .
git commit -m "Ready for Windows build"
git push origin main

# On Windows
git clone <your-repo-url>
cd Luno-Clipboard
```

### Option 2: Direct Copy via Windows Explorer
1. In Windows Explorer, navigate to: `\\wsl$\Ubuntu\home\joel\Luno\Luno-Projects\`
2. Copy the entire `Luno-Clipboard` folder
3. Paste to your Windows location (e.g., `C:\Projects\`)

### Option 3: Create Archive
```bash
# In WSL
cd /home/joel/Luno/Luno-Projects
tar -czf Luno-Clipboard.tar.gz Luno-Clipboard/
# Copy to Windows accessible location
cp Luno-Clipboard.tar.gz /mnt/c/Users/<YourWindowsUser>/Desktop/
```

## Building on Windows

### Step 1: Open PowerShell or Command Prompt as Administrator
Required for context menu registration features.

### Step 2: Navigate to Project
```cmd
cd C:\Projects\Luno-Clipboard
```

### Step 3: Install Dependencies

#### Frontend Dependencies
```cmd
cd frontend
npm install
cd ..
```

#### Backend Dependencies
```cmd
cd backend
cargo build
cd ..
```

### Step 4: Build Frontend
```cmd
cd frontend
npm run build
cd ..
```

### Step 5: Build Tauri Application
```cmd
cd backend
cargo tauri build
```

This will take 5-10 minutes on first build.

### Step 6: Build CLI (Optional)
```cmd
cd cli
cargo build --release
cd ..
```

## Build Outputs

After successful build, you'll find:

### Main Application
- **Executable**: `backend\target\release\cheatsheet_backend.exe`
- **MSI Installer**: `backend\target\release\bundle\msi\*.msi`
- **NSIS Installer**: `backend\target\release\bundle\nsis\*.exe`

### CLI Tool
- **Executable**: `cli\target\release\cheat.exe`

## Installation

### For Development Testing
1. Run the executable directly: `backend\target\release\cheatsheet_backend.exe`

### For Production
1. Use the MSI installer for enterprise deployment
2. Use the NSIS installer for consumer distribution

## Testing Windows Features

### 1. Context Menu Registration
1. Run the application
2. Go to Settings
3. Click "Register Context Menu"
4. Right-click any file in Explorer
5. You should see "Open with Cheatsheet Manager"

### 2. System Tray
1. Application should appear in system tray
2. Right-click for menu options
3. Left-click to show/hide window

### 3. Global Hotkeys
1. Press `Ctrl+Shift+C` anywhere to open quick search
2. Press `Ctrl+Shift+V` to show/hide window

### 4. Auto-start
1. Enable in Settings
2. Restart Windows
3. App should start automatically

## Troubleshooting

### Error: "cargo tauri" not found
```cmd
cargo install tauri-cli
```

### Error: Missing WebView2
- Windows 10/11 should have it by default
- If missing, download from: https://developer.microsoft.com/en-us/microsoft-edge/webview2/

### Build fails with "cannot find -lwindows"
- Ensure Visual Studio Build Tools are installed
- Restart terminal after installation

### Context menu doesn't appear
1. Run as Administrator
2. Check Windows Defender hasn't blocked registry access
3. Restart Windows Explorer:
   ```cmd
   taskkill /f /im explorer.exe
   start explorer.exe
   ```

## Creating a Release

### 1. Update Version
Edit `backend/tauri.conf.json`:
```json
"version": "1.0.1"
```

### 2. Build Release
```cmd
cd backend
cargo tauri build --release
```

### 3. Sign the Executable (Optional)
For distribution without Windows Defender warnings:
```cmd
signtool sign /a /t http://timestamp.digicert.com /fd SHA256 "backend\target\release\bundle\nsis\*.exe"
```

### 4. Test Installer
1. Run the NSIS installer
2. Verify all features work
3. Test uninstaller

## Development Workflow

### For Quick Development
```cmd
# Terminal 1: Frontend
cd frontend
npm run dev

# Terminal 2: Tauri Dev Mode
cd backend
cargo tauri dev
```

### For Production Build
```cmd
# Use the build script
powershell .\scripts\build.ps1
```

## CLI Installation

After building the CLI:

### Add to PATH
1. Copy `cli\target\release\cheat.exe` to `C:\Program Files\CheatsheetManager\`
2. Add to PATH:
   - Win + X → System → Advanced system settings
   - Environment Variables → Path → New
   - Add: `C:\Program Files\CheatsheetManager\`

### Verify
```cmd
cheat --version
cheat list
```

## Final Notes

- First build takes 10-15 minutes (downloading dependencies)
- Subsequent builds are much faster (2-3 minutes)
- Keep Windows Defender exclusion for the project folder during development
- Use Administrator mode for testing Windows integration features