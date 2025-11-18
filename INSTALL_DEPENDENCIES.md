# System Dependencies Installation Guide

## Required System Packages

Before building this application, you need to install the following system dependencies:

### Ubuntu/Debian
```bash
sudo apt-get update
sudo apt-get install -y \
    pkg-config \
    libssl-dev \
    libsoup-3.0-dev \
    libwebkit2gtk-4.1-dev \
    libgtk-3-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    libjavascriptcoregtk-4.1-dev
```

### Windows (using MSYS2)
```bash
pacman -S mingw-w64-x86_64-pkg-config \
    mingw-w64-x86_64-openssl \
    mingw-w64-x86_64-gtk3 \
    mingw-w64-x86_64-webkitgtk
```

### macOS
```bash
brew install pkg-config openssl@3
```

## Build Instructions

After installing dependencies:

1. Build the backend:
```bash
cd backend
cargo build --release
```

2. Build the frontend:
```bash
cd frontend
npm install
npm run build
```

3. Run in development mode:
```bash
cargo tauri dev
```

4. Build for production:
```bash
cargo tauri build
```