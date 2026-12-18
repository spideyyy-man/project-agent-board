@echo off
rem Command Center desktop widget launcher.
rem Starts the backend API (3001) and the web app (3000) if down, then the floating widget.
setlocal
set "WIDGET_DIR=%~dp0"

rem Backend API on 3001 (node dist/index.js)
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "try { $c = New-Object Net.Sockets.TcpClient; $c.Connect('127.0.0.1', 3001); $up = $true; $c.Close() } catch { $up = $false }; if (-not $up) { Start-Process -FilePath 'node.exe' -ArgumentList 'dist/index.js' -WorkingDirectory '%WIDGET_DIR%..\backend' -WindowStyle Hidden }"

rem Web app on 3000 (Vite dev server, strict port)
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "try { $c = New-Object Net.Sockets.TcpClient; $c.Connect('localhost', 3000); $up = $true; $c.Close() } catch { $up = $false }; if (-not $up) { Start-Process -FilePath 'cmd.exe' -ArgumentList '/c','npm run dev -- --port 3000 --strictPort' -WorkingDirectory '%WIDGET_DIR%..\frontend' -WindowStyle Hidden }"

rem Prefer the freshly built optimized release widget.
if exist "%WIDGET_DIR%target\release\command-center-widget.exe" (
  start "" "%WIDGET_DIR%target\release\command-center-widget.exe"
) else (
  start "" "%WIDGET_DIR%target\debug\command-center-widget.exe"
)
endlocal
