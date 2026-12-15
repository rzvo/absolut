# Publisher tool. The private key stays outside the repository and release.
# Absolut fork: signs with the Absolut publisher RSA key (PEM, OpenSSL) instead of
# the upstream DPAPI key; the matching public half is launcher/src-tauri/update-public.der.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Assets,
      [string]$KeyFile,
      [string]$Repo = 'rzvo/absolut',
      [string]$OpenSSL)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path $PSScriptRoot
if (-not $KeyFile) { $KeyFile = Join-Path $repoRoot '..\secrets\update-private.pem' }
if (-not $OpenSSL) {
    $cmd = Get-Command openssl -ErrorAction SilentlyContinue
    $OpenSSL = if ($cmd) { $cmd.Source } else { 'C:\Program Files\Git\usr\bin\openssl.exe' }
}
$version = (Get-Content "$repoRoot/launcher/src-tauri/tauri.conf.json" -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Expected a stable x.y.z version' }
$assetsPath = (Resolve-Path -LiteralPath $Assets).ProviderPath
$names = @('absolut-win64.zip', "absolut-port-v$version.zip") | Where-Object { Test-Path (Join-Path $assetsPath $_) }
if ($names -notcontains 'absolut-win64.zip') { throw 'absolut-win64.zip is required in the assets folder' }
$lines = foreach ($name in $names) {
    $digest = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $assetsPath $name)).Hash.ToLowerInvariant()
    "$digest  $name"
}
$manifest = "# Absolut $Repo v$version" + [char]10 + ($lines -join [char]10) + [char]10

# The key pair must match the public key embedded in the launcher.
$tmp = Join-Path $env:TEMP ("absolut-sign-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
try {
    # OpenSSL writes progress to stderr; on Windows PowerShell that must not abort the script.
    $ErrorActionPreference = 'Continue'
    $derived = Join-Path $tmp 'derived.der'
    & $OpenSSL rsa -in $KeyFile -RSAPublicKey_out -outform DER -out $derived 2>$null | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Could not read the publisher key (expected a PEM RSA private key)' }
    $hexOf = { param($path) ([BitConverter]::ToString([IO.File]::ReadAllBytes($path)) -replace '-', '').ToLowerInvariant() }
    if ((& $hexOf $derived) -cne (& $hexOf "$repoRoot/launcher/src-tauri/update-public.der")) { throw 'Incorrect publisher key' }

    $manifestPath = Join-Path $tmp 'manifest.txt'
    [IO.File]::WriteAllText($manifestPath, $manifest, [Text.UTF8Encoding]::new($false))
    $sigPath = Join-Path $tmp 'sig.bin'
    $ErrorActionPreference = 'Continue'
    & $OpenSSL dgst -sha256 -sign $KeyFile -out $sigPath $manifestPath 2>$null | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Signing failed' }
    $sigHex = [BitConverter]::ToString([IO.File]::ReadAllBytes($sigPath)) -replace '-', ''
    $text = $manifest + '# RSA-SHA256 ' + $sigHex + [char]10
    [IO.File]::WriteAllText((Join-Path $assetsPath 'SHA256SUMS.txt'), $text, [Text.UTF8Encoding]::new($false))
    Write-Host "Signed SHA256SUMS.txt for Absolut v$version ($Repo) in $assetsPath"
} finally {
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
