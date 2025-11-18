#!/bin/bash

echo "📦 Preparing project for Windows transfer..."

# Clean up unnecessary files
echo "🧹 Cleaning build artifacts..."
rm -rf frontend/node_modules
rm -rf frontend/dist
rm -rf backend/target
rm -rf cli/target
rm -rf target

# Create archive
echo "📦 Creating archive..."
cd ..
tar -czf Luno-Clipboard-Windows.tar.gz \
    --exclude='node_modules' \
    --exclude='target' \
    --exclude='dist' \
    --exclude='.git' \
    Luno-Clipboard/

# Copy to Windows Desktop (adjust username as needed)
WINDOWS_USER=$(cmd.exe /c "echo %USERNAME%" 2>/dev/null | tr -d '\r')
if [ ! -z "$WINDOWS_USER" ]; then
    DEST="/mnt/c/Users/$WINDOWS_USER/Desktop/"
    if [ -d "$DEST" ]; then
        echo "📋 Copying to Windows Desktop..."
        cp Luno-Clipboard-Windows.tar.gz "$DEST"
        echo "✅ Archive copied to Windows Desktop!"
        echo "📍 Location: C:\\Users\\$WINDOWS_USER\\Desktop\\Luno-Clipboard-Windows.tar.gz"
    else
        echo "⚠️  Could not find Windows Desktop. Archive saved in current directory."
    fi
else
    echo "⚠️  Could not detect Windows username. Archive saved in current directory."
fi

echo ""
echo "📝 Next steps on Windows:"
echo "1. Extract the archive to C:\\Projects\\ (or your preferred location)"
echo "2. Open PowerShell as Administrator"
echo "3. Navigate to the project: cd C:\\Projects\\Luno-Clipboard"
echo "4. Run the build script: .\\scripts\\build.ps1"
echo ""
echo "Or for development:"
echo "   .\\scripts\\dev.ps1"