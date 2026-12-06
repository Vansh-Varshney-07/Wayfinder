@echo off
if not exist "%~dp0build\desktop-pages\Wayfinder.exe" (
  echo The local Wayfinder checkpoint executable is missing.
  exit /b 1
)
start "" "%~dp0build\desktop-pages\Wayfinder.exe"
