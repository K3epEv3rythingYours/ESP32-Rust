# Fix Visual Studio Build Tools Path
$env:LIB = "C:\Program Files (x86)\Windows Kits\10\Lib\10.0.22621.0\um\x64;C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\lib\x64"
$env:PATH = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\HostX64\x64;$env:PATH"
$env:INCLUDE = "C:\Program Files (x86)\Windows Kits\10\Include\10.0.22621.0\um;C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\include"

# Set Rust to use static CRT
$env:RUSTFLAGS = "-C target-feature=+crt-static"

# Navigate to project
Set-Location "C:\Users\Wael-\OneDrive\Pictures\esp-csi-tui-rs"

# Build the project
cargo build --release

if ($LASTEXITCODE -eq 0) {
    Write-Host "Build successful! Running TUI application..." -ForegroundColor Green
    cargo run --release
} else {
    Write-Host "Build failed. Trying alternative approach..." -ForegroundColor Yellow
    # Try with GNU toolchain
    rustup target add x86_64-pc-windows-gnu
    cargo build --release --target x86_64-pc-windows-gnu
    if ($LASTEXITCODE -eq 0) {
        cargo run --release --target x86_64-pc-windows-gnu
    }
}