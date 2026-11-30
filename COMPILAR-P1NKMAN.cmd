@echo off
setlocal
rem Compila o P1nkman. Precisa do Rust (rustup) e do Visual Studio Build Tools com "Desenvolvimento para desktop com C++".
set "VSDEV=%ProgramFiles(x86)%\Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat"
if exist "%VSDEV%" call "%VSDEV%" -arch=x64 -host_arch=x64 >nul
where cargo >nul 2>nul || (echo Rust nao encontrado. Instale pelo https://rustup.rs e abra um terminal novo. & pause & exit /b 1)
cd /d "%~dp0"
cargo build --release --locked -p victory
if errorlevel 1 (pause & exit /b 1)
copy /y "target\release\victory.exe" "target\release\P1nkman.exe" >nul
echo P1nkman compilado em target\release\P1nkman.exe