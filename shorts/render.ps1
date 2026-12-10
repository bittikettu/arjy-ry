# Renders the shorts into out\<video>.mp4: all folders in videos\, or the ones named.
#   .\render.ps1                 every video
#   .\render.ps1 esittely        one video
#   .\render.ps1 esittely -Draft half resolution, fast
param(
    [string[]]$Videos,
    [switch]$Draft
)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

# fframes links a shared FFmpeg 9.0 build on Windows and needs LLVM for bindgen (README).
if (-not $env:FFMPEG_DIR) {
    $env:FFMPEG_DIR = "$env:LOCALAPPDATA\fframes\ffmpeg-n9.0.2-39-g7adfbe40dc-win64-gpl-shared-9.0"
}
if (-not $env:LIBCLANG_PATH) { $env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin' }
$env:PATH = "$env:FFMPEG_DIR\bin;$env:PATH"

if (-not $Videos) { $Videos = Get-ChildItem videos -Directory | ForEach-Object Name }

cargo build --release --workspace
if ($LASTEXITCODE) { exit $LASTEXITCODE }

foreach ($video in $Videos) {
    $output = "out\$video.mp4"
    $flags = @('render', '-o', $output)
    if ($Draft) { $flags += '--draft' }
    Write-Host "== $video -> $output"
    & ".\target\release\$video.exe" @flags
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
