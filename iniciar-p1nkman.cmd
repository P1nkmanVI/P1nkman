@echo off
setlocal
rem Inicia o P1nkman. Troque o caminho abaixo pela pasta que contem game_scarlett_master.exe,
rem ou defina VICTORY_GAME_DIR antes de abrir este arquivo.
if not defined VICTORY_GAME_DIR set "VICTORY_GAME_DIR=C:\Jogos\MeuJogo"
if not exist "%VICTORY_GAME_DIR%\game_scarlett_master.exe" (
  echo Nao encontrei game_scarlett_master.exe em "%VICTORY_GAME_DIR%".
  echo Edite este arquivo e ajuste VICTORY_GAME_DIR. Veja o README.
  pause
  exit /b 1
)
set "PSH=powershell"
where pwsh >nul 2>nul && set "PSH=pwsh"
%PSH% -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-nvidia.ps1" -Exe "%VICTORY_GAME_DIR%\game_scarlett_master.exe" %*
if errorlevel 1 pause