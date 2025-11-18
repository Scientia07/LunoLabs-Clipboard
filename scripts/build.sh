#!/bin/bash

# Build script for Cheatsheet Manager

set -e

echo "🚀 Building Cheatsheet Manager..."

# Build frontend
echo "📦 Building frontend..."
cd frontend
npm install
npm run build
cd ..

# Build backend
echo "🔨 Building backend..."
cd backend
cargo build --release
cd ..

# Build CLI
echo "⚡ Building CLI..."
cd cli
cargo build --release
cd ..

# Build Tauri app
echo "🎯 Building Tauri application..."
cd backend
cargo tauri build

echo "✅ Build complete!"
echo "Installers can be found in backend/target/release/bundle/"