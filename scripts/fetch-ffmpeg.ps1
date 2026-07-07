<#
.SYNOPSIS
    Downloads the static FFmpeg build (with NVENC/AMF/QSV hardware encoder
    support) and installs it as the Tauri sidecar binary used for recording.

.DESCRIPTION
    Tauri sidecar binaries are not committed to version control because of
    their size (~140MB). Run this script once after cloning the repo, and
    again whenever you want to bump the bundled FFmpeg version.
#>

$ErrorActionPreference = "Stop"

$FfmpegVersion = "n8.1-latest"
$DownloadUrl = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-$FfmpegVersion-win64-gpl-8.1.zip"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$BinariesDir = Join-Path $RepoRoot "src-tauri\binaries"
$SidecarPath = Join-Path $BinariesDir "ffmpeg-x86_64-pc-windows-msvc.exe"

if (Test-Path $SidecarPath) {
    Write-Host "FFmpeg sidecar already present at $SidecarPath"
    Write-Host "Delete it first if you want to re-download."
    exit 0
}

New-Item -ItemType Directory -Force -Path $BinariesDir | Out-Null

$tempZip = Join-Path $env:TEMP "ffmpeg-recordertool.zip"
$tempExtract = Join-Path $env:TEMP "ffmpeg-recordertool-extract"

Write-Host "Downloading FFmpeg from $DownloadUrl ..."
Invoke-WebRequest -Uri $DownloadUrl -OutFile $tempZip

Write-Host "Extracting ..."
Expand-Archive -Path $tempZip -DestinationPath $tempExtract -Force

$extractedExe = Get-ChildItem -Path $tempExtract -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
if (-not $extractedExe) {
    throw "Could not find ffmpeg.exe in the downloaded archive."
}

Copy-Item $extractedExe.FullName $SidecarPath -Force
Remove-Item $tempZip -Force
Remove-Item $tempExtract -Recurse -Force

Write-Host "FFmpeg sidecar installed at $SidecarPath"
