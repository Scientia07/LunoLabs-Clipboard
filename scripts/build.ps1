# PowerShell build script for Windows

Write-Host "🚀 Building Cheatsheet Manager for Windows..." -ForegroundColor Cyan

# Check prerequisites
Write-Host "Checking prerequisites..." -ForegroundColor Yellow

$nodeVersion = node --version 2>$null
if (-not $nodeVersion) {
    Write-Host "❌ Node.js not found. Please install Node.js 18+" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Node.js found: $nodeVersion" -ForegroundColor Green

$rustVersion = rustc --version 2>$null
if (-not $rustVersion) {
    Write-Host "❌ Rust not found. Please install Rust" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Rust found: $rustVersion" -ForegroundColor Green

# Build Frontend
Write-Host "`n📦 Building frontend..." -ForegroundColor Yellow
Set-Location frontend
npm install
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Frontend dependency installation failed" -ForegroundColor Red
    exit 1
}

npm run build
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Frontend build failed" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Frontend built successfully" -ForegroundColor Green
Set-Location ..

# Build Backend
Write-Host "`n🔨 Building backend..." -ForegroundColor Yellow
Set-Location backend
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Backend build failed" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Backend built successfully" -ForegroundColor Green

# Build Tauri Application
Write-Host "`n🎯 Building Tauri application..." -ForegroundColor Yellow
cargo tauri build
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Tauri build failed" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Tauri built successfully" -ForegroundColor Green
Set-Location ..

# Build CLI (Optional)
Write-Host "`n⚡ Building CLI tool..." -ForegroundColor Yellow
Set-Location cli
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "⚠️  CLI build failed (non-critical)" -ForegroundColor Yellow
}
else {
    Write-Host "✓ CLI built successfully" -ForegroundColor Green
}
Set-Location ..

# Summary
Write-Host "`n" + "="*60 -ForegroundColor Cyan
Write-Host "✅ BUILD COMPLETE!" -ForegroundColor Green
Write-Host "="*60 -ForegroundColor Cyan

Write-Host "`nBuild outputs:" -ForegroundColor Yellow
Write-Host "  • Executable: backend\target\release\cheatsheet_backend.exe" -ForegroundColor White
Write-Host "  • MSI Installer: backend\target\release\bundle\msi\" -ForegroundColor White
Write-Host "  • NSIS Installer: backend\target\release\bundle\nsis\" -ForegroundColor White
Write-Host "  • CLI Tool: cli\target\release\cheat.exe" -ForegroundColor White

Write-Host "`nNext steps:" -ForegroundColor Yellow
Write-Host "  1. Test the executable" -ForegroundColor White
Write-Host "  2. Run the installer" -ForegroundColor White
Write-Host "  3. Register context menu (run as admin)" -ForegroundColor White