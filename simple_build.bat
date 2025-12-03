@echo off
echo Setting up Visual Studio environment...

:: Try to set VS environment - multiple possible paths
if exist "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" (
    call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
) else if exist "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" (
    call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
) else (
    echo Visual Studio not found, trying without it...
)

:: Set static CRT
set RUSTFLAGS=-C target-feature=+crt-static

:: Add cargo to path if needed
set PATH=C:\Users\Wael-\.cargo\bin;%PATH%

echo Building TUI application...
cd C:\Users\Wael-\OneDrive\Pictures\esp-csi-tui-rs

:: Try to build
cargo build --release

if %ERRORLEVEL% NEQ 0 (
    echo.
    echo Build failed. Trying debug mode...
    cargo build
    if %ERRORLEVEL% EQU 0 (
        echo Debug build successful! Running...
        cargo run
    )
) else (
    echo Release build successful! Running TUI...
    cargo run --release
)

pause