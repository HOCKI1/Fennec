@echo off
chcp 65001 >nul
title Fennec Compatibility Layer - 6GB VRAM Native Profile

echo ================================================================
echo   🦊 Fennec Compatibility Layer - 6GB VRAM Optimization
echo   Profile: 6GB Target ^| Upscaler: None (Native) ^| RT Aliasing: On
echo ================================================================
echo.

set SCRIPT_DIR=%~dp0

:: 1. Locate Fennec / Victory runner executable
set RUNNER=
if exist "%SCRIPT_DIR%dist\fennec.exe" set RUNNER=%SCRIPT_DIR%dist\fennec.exe
if "%RUNNER%"=="" if exist "%SCRIPT_DIR%fennec.exe" set RUNNER=%SCRIPT_DIR%fennec.exe
if "%RUNNER%"=="" if exist "%SCRIPT_DIR%dist\victory.exe" set RUNNER=%SCRIPT_DIR%dist\victory.exe
if "%RUNNER%"=="" if exist "%SCRIPT_DIR%victory.exe" set RUNNER=%SCRIPT_DIR%victory.exe

if "%RUNNER%"=="" (
    echo [ERROR] Runner executable not found!
    echo Please make sure fennec.exe or victory.exe is located in:
    echo   %SCRIPT_DIR%dist\  or  %SCRIPT_DIR%
    echo.
    pause
    exit /b 1
)

:: 2. Determine Game Executable
set GAME_EXE=%~1

if "%GAME_EXE%"=="" (
    if exist "D:\Games\GTA.6.Recomp-InsaneRamZes\Game\game_scarlett_master.exe" (
        set "GAME_EXE=D:\Games\GTA.6.Recomp-InsaneRamZes\Game\game_scarlett_master.exe"
    ) else if exist "%SCRIPT_DIR%..\Game\game_scarlett_master.exe" (
        set "GAME_EXE=%SCRIPT_DIR%..\Game\game_scarlett_master.exe"
    ) else if exist "%SCRIPT_DIR%game_scarlett_master.exe" (
        set "GAME_EXE=%SCRIPT_DIR%game_scarlett_master.exe"
    )
)

if "%GAME_EXE%"=="" (
    echo [INFO] No game executable path provided.
    echo You can drag and drop your game_scarlett_master.exe onto this .bat file.
    echo.
    set /p "GAME_EXE=Enter path to game_scarlett_master.exe: "
)

:: Remove surrounding quotes if entered manually
set GAME_EXE=%GAME_EXE:"=%

if not exist "%GAME_EXE%" (
    echo.
    echo [ERROR] Executable not found at: "%GAME_EXE%"
    echo.
    pause
    exit /b 1
)

echo [RUNNER]     %RUNNER%
echo [TARGET]     %GAME_EXE%
echo [VRAM TARGET] 4.8 GB (6GB Hardware Ceiling)
echo [UPSCALER]   Disabled (Pass-Through Native)
echo [ALIASING]   Transient RT Aliasing Active (~1 GB saved)
echo [MIP-DROP]   Active on VRAM pressure
echo.
echo Launching...
echo ----------------------------------------------------------------

"%RUNNER%" run "%GAME_EXE%" --vram-profile 6gb --upscaler pass --transient-aliasing --mip-drop --execute --console series-x

set EXIT_CODE=%ERRORLEVEL%
echo ----------------------------------------------------------------
echo Process finished with exit code: %EXIT_CODE%
echo.
pause
exit /b %EXIT_CODE%
