param(
  [Parameter(Mandatory=$true)][string]$Version,
  [Parameter(Mandatory=$true)][string]$SourceDir,
  [Parameter(Mandatory=$true)][string]$OutDir
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

if (-not (Get-Command wix -ErrorAction SilentlyContinue)) {
  dotnet tool install --global wix --version 5.0.2
  $env:PATH = "$env:USERPROFILE\.dotnet\tools;$env:PATH"
}

$wxs = Join-Path $PSScriptRoot "windows/basilisco.wxs"
$msi = Join-Path $OutDir "basilisco-$Version-windows-x86_64.msi"

wix build $wxs -d Version=$Version -d SourceDir=$SourceDir -o $msi

$hash = (Get-FileHash -Algorithm SHA256 $msi).Hash.ToLower()
"$hash  $([System.IO.Path]::GetFileName($msi))" | Out-File -Encoding ascii "$msi.sha256"
Write-Host "OK: $msi"
