#!/bin/bash

# Development script for Cheatsheet Manager

set -e

echo "🚀 Starting development environment..."

# Start PostgreSQL if using Docker
if command -v docker &> /dev/null; then
    echo "🐳 Starting PostgreSQL..."
    docker-compose up -d
fi

# Install dependencies
echo "📦 Installing dependencies..."
cd frontend && npm install && cd ..
cd backend && cargo build && cd ..

# Start frontend dev server in background
echo "🌐 Starting frontend dev server..."
cd frontend
npm run dev &
FRONTEND_PID=$!
cd ..

# Start backend with Tauri
echo "🦀 Starting Tauri backend..."
cd backend
cargo tauri dev &
BACKEND_PID=$!
cd ..

echo "✅ Development environment started!"
echo "Frontend: http://localhost:5173"
echo "API: http://localhost:3001"
echo ""
echo "Press Ctrl+C to stop all services"

# Wait for interrupt
trap "kill $FRONTEND_PID $BACKEND_PID; docker-compose down; exit" INT
wait