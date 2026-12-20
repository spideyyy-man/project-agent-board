@echo off
rem Agent Board desktop widget launcher.
rem Starts backend API (3001) and web app (3000) hidden if down, then launches (or focuses) the floating widget.
setlocal
set "WIDGET_DIR=%~dp0"

powershell -NoProfile -ExecutionPolicy Bypass -File "%WIDGET_DIR%start-services.ps1"

if exist "%WIDGET_DIR%target\release\command-center-widget.exe" (
  start "" "%WIDGET_DIR%target\release\command-center-widget.exe"
) else (
  start "" "%WIDGET_DIR%target\debug\command-center-widget.exe"
)
endlocal
