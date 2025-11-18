#!/bin/bash

echo "Building CLI only (without Tauri)..."

# Build the CLI tool
cd cli
cargo build --release

if [ $? -eq 0 ]; then
    echo "✅ CLI built successfully!"
    echo "Binary location: ./target/release/cheat"

    # Create a symlink for easy access
    if [ ! -L "../cheat" ]; then
        ln -s cli/target/release/cheat ../cheat
    fi

    echo ""
    echo "You can now use the CLI with:"
    echo "  ./cheat --help"
else
    echo "❌ Build failed. Please install required dependencies:"
    echo "  sudo apt-get install pkg-config libssl-dev"
fi