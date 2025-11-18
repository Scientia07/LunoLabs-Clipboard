# PowerShell development script for Windows

Write-Host "🚀 Starting development environment..." -ForegroundColor Cyan

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "⚠️  Not running as Administrator. Some features may not work." -ForegroundColor Yellow
    Write-Host "   (Context menu registration requires admin rights)" -ForegroundColor Gray
}

# Start PostgreSQL if Docker is available
$dockerExists = Get-Command docker -ErrorAction SilentlyContinue
if ($dockerExists) {
    Write-Host "🐳 Starting PostgreSQL..." -ForegroundColor Yellow
    docker-compose up -d
} else {
    Write-Host "⚠️  Docker not found. PostgreSQL not started." -ForegroundColor Yellow
}

# Install dependencies if needed
if (-not (Test-Path "frontend\node_modules")) {
    Write-Host "📦 Installing frontend dependencies..." -ForegroundColor Yellow
    Set-Location frontend
    npm install
    Set-Location ..
}

if (-not (Test-Path "backend\target")) {
    Write-Host "📦 Building backend dependencies..." -ForegroundColor Yellow
    Set-Location backend
    cargo build
    Set-Location ..
}

# Start Frontend Dev Server
Write-Host "`n🌐 Starting frontend dev server..." -ForegroundColor Yellow
$frontend = Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd frontend; npm run dev" -PassThru

# Give frontend time to start
Start-Sleep -Seconds 3

# Start Tauri Dev
Write-Host "🦀 Starting Tauri in development mode..." -ForegroundColor Yellow
$tauri = Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd backend; cargo tauri dev" -PassThru

Write-Host "`n" + "="*60 -ForegroundColor Cyan
Write-Host "✅ Development environment started!" -ForegroundColor Green
Write-Host "="*60 -ForegroundColor Cyan

Write-Host "`nServices running:" -ForegroundColor Yellow
Write-Host "  • Frontend: http://localhost:5173" -ForegroundColor White
Write-Host "  • API: http://localhost:3001" -ForegroundColor White
Write-Host "  • Tauri: Development window should open automatically" -ForegroundColor White

Write-Host "`nUseful commands:" -ForegroundColor Yellow
Write-Host "  • Ctrl+C in this window to stop all services" -ForegroundColor White
Write-Host "  • Refresh Tauri window: Ctrl+R" -ForegroundColor White
Write-Host "  • Open DevTools: F12" -ForegroundColor White

Write-Host "`nPress Ctrl+C to stop all services..." -ForegroundColor Gray

# Wait for interrupt
try {
    while ($true) {
        Start-Sleep -Seconds 1
    }
} finally {
    Write-Host "`nShutting down services..." -ForegroundColor Yellow

    # Stop processes
    if ($frontend -and -not $frontend.HasExited) {
        Stop-Process -Id $frontend.Id -Force
    }
    if ($tauri -and -not $tauri.HasExited) {
        Stop-Process -Id $tauri.Id -Force
    }

    # Stop Docker if it was started
    if ($dockerExists) {
        docker-compose down
    }

    Write-Host "✅ All services stopped" -ForegroundColor Green
}