# Basilisco Windows installer (downloads MSI from GitHub Releases)
$ErrorActionPreference = 'Stop'

$Version = if ($env:BASILISCO_VERSION) { $env:BASILISCO_VERSION } else { 'v0.8.1' }
$Repo = 'alexandevs2309/nexo'
$Asset = "basilisco-$($Version.TrimStart('v'))-windows-x64.msi"
$Base = "https://github.com/$Repo/releases/download/$Version"
$Url = "$Base/$Asset"
$ShaUrl = "$Url.sha256"

$tmp = Join-Path $env:TEMP "basilisco-install"
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
$msi = Join-Path $tmp $Asset
$sha = Join-Path $tmp "$Asset.sha256"

Write-Host "Basilisco $Version (windows-x64)"
Write-Host "Descargando: $Url"
Invoke-WebRequest -Uri $Url -OutFile $msi
Invoke-WebRequest -Uri $ShaUrl -OutFile $sha

Write-Host "Verificando SHA256..."
$expected = (Get-Content $sha | Select-Object -First 1).Split(' ')[0].Trim().ToLower()
$actual = (Get-FileHash -Algorithm SHA256 $msi).Hash.ToLower()
if ($expected -ne $actual) {
  throw "SHA256 no coincide. Esperado: $expected Actual: $actual"
}
Write-Host "SHA256 OK"

Write-Host "Iniciando instalador MSI..."
Start-Process msiexec.exe -Wait -ArgumentList "/i `"$msi`""
Write-Host "Listo. Abre una terminal nueva y ejecuta: bsk --version"
