@echo off
setlocal
cd /d "%~dp0"
title Compilar Obby

echo ============================================
echo   Compilar Obby (instalador NSIS)
echo ============================================
echo.
echo Requisitos: Node.js, Rust (toolchain MSVC), Visual Studio Build Tools
echo con "Desarrollo para el escritorio con C++" y WebView2.
echo La primera compilacion necesita Internet (descarga dependencias y NSIS)
echo y tarda varios minutos. Las siguientes son mucho mas rapidas.
echo.

where node >nul 2>&1
if errorlevel 1 goto :falta_node
where npm >nul 2>&1
if errorlevel 1 goto :falta_node
where cargo >nul 2>&1
if errorlevel 1 goto :falta_rust
where rustc >nul 2>&1
if errorlevel 1 goto :falta_rust

echo [1/3] Instalando dependencias (npm install)...
call npm install
if errorlevel 1 goto :error

echo.
echo [2/3] Compilando la aplicacion y el instalador (npm run build)...
call npm run build
if errorlevel 1 goto :error

echo.
echo [3/3] Copiando el instalador a la carpeta "salida"...
if not exist "salida" mkdir "salida"
copy /Y "src-tauri\target\release\bundle\nsis\*.exe" "salida\" >nul
if errorlevel 1 goto :error

echo.
echo Listo. El instalador esta en la carpeta "salida".
start "" explorer "%~dp0salida"
pause
exit /b 0

:falta_node
echo ERROR: no se encuentra Node.js (node / npm).
echo Instalalo desde https://nodejs.org/ y vuelve a ejecutar este archivo.
pause
exit /b 1

:falta_rust
echo ERROR: no se encuentra Rust (cargo / rustc).
echo Instalalo desde https://rustup.rs/ (toolchain MSVC) y vuelve a ejecutar este archivo.
pause
exit /b 1

:error
echo.
echo ERROR: la compilacion ha fallado. Revisa los mensajes de arriba.
pause
exit /b 1
