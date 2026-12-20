$ErrorActionPreference = 'Stop'

$widgetDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$appDir = Split-Path -Parent $widgetDir
$backendDir = Join-Path $appDir 'backend'
$frontendDir = Join-Path $appDir 'frontend'

function Resolve-NodeDir {
    $cmd = Get-Command node.exe -ErrorAction SilentlyContinue
    if ($cmd -and $cmd.Source -and (Test-Path $cmd.Source)) {
        return Split-Path -Parent $cmd.Source
    }
    $fnmDefault = Join-Path $env:APPDATA 'fnm\aliases\default'
    if (Test-Path (Join-Path $fnmDefault 'node.exe')) {
        return $fnmDefault
    }
    $fnmVersions = Join-Path $env:APPDATA 'fnm\node-versions'
    if (Test-Path $fnmVersions) {
        $latest = Get-ChildItem $fnmVersions -Directory -ErrorAction SilentlyContinue |
            Sort-Object Name -Descending |
            Select-Object -First 1
        if ($latest) {
            $inst = Join-Path $latest.FullName 'installation'
            if (Test-Path (Join-Path $inst 'node.exe')) {
                return $inst
            }
        }
    }
    foreach ($fallback in @('C:\Program Files\nodejs', 'C:\Program Files (x86)\nodejs')) {
        if (Test-Path (Join-Path $fallback 'node.exe')) {
            return $fallback
        }
    }
    return $null
}

function Test-BackendHealth {
    try {
        $response = Invoke-RestMethod -Uri 'http://127.0.0.1:3001/health' -TimeoutSec 2
        return ($response.status -eq 'ok')
    } catch {
        return $false
    }
}

function Test-FrontendHealth {
    try {
        $response = Invoke-WebRequest -Uri 'http://127.0.0.1:3000/@vite/client' -TimeoutSec 2 -UseBasicParsing
        return ($response.StatusCode -eq 200 -and $response.Content.Contains('createHotContext'))
    } catch {
        return $false
    }
}

$nodeDir = Resolve-NodeDir
if (-not $nodeDir) {
    Write-Warning 'Node.js executable not found in PATH or fnm; services were not started.'
    exit 0
}

$env:PATH = "$nodeDir;$env:PATH"
$nodeExe = Join-Path $nodeDir 'node.exe'
$npmCmd = Join-Path $nodeDir 'npm.cmd'

if (-not (Test-BackendHealth)) {
    $distEntry = Join-Path $backendDir 'dist\index.js'
    if (Test-Path $distEntry) {
        Start-Process -FilePath $nodeExe -ArgumentList 'dist/index.js' -WorkingDirectory $backendDir -WindowStyle Hidden
    } else {
        Write-Warning 'Backend build not found; skipping API startup.'
    }
}

if (-not (Test-FrontendHealth)) {
    if (Test-Path $npmCmd) {
        Start-Process -FilePath 'cmd.exe' -ArgumentList '/c', "`"$npmCmd`" run dev -- --port 3000 --strictPort" -WorkingDirectory $frontendDir -WindowStyle Hidden
    } else {
        Write-Warning 'npm.cmd not found; skipping frontend startup.'
    }
}
