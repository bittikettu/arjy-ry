# Renders everything into out\: each video in videos\ to out\<name>.mp4 and each printed
# page in prints\ to out\<name>.png (300 dpi). With names, only those.
#   .\render.ps1                  everything
#   .\render.ps1 esittely, esite  the ones named
#   .\render.ps1 esittely -Draft  videos at half resolution, fast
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

if (-not $Videos) { $Videos = Get-ChildItem videos, prints -Directory | ForEach-Object Name }

cargo build --release --workspace
if ($LASTEXITCODE) { exit $LASTEXITCODE }

foreach ($video in $Videos) {
    if (Test-Path "prints\$video") {
        # A page is the first and only frame, written full size.
        Write-Host "== $video -> out\$video.png"
        & ".\target\release\$video.exe" frame 0 -o "out\$video"
        if ($LASTEXITCODE) { exit $LASTEXITCODE }
        Move-Item -Force "out\$video\0.png" "out\$video.png"
        Remove-Item "out\$video"
        continue
    }
    $output = "out\$video.mp4"
    $flags = @('render', '-o', $output)
    if ($Draft) { $flags += '--draft' }
    Write-Host "== $video -> $output"
    & ".\target\release\$video.exe" @flags
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
