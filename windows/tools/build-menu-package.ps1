# SPDX-License-Identifier: GPL-3.0-only
#
# build-menu-package.ps1 - builds the sparse package of the Windows 11 menu
# entry (shell-menu/packaging/) into a folder about to be installed, as
# DIST\planche-contact-menu.msix: its manifest and logos only, signed.
#
# Windows refuses an unsigned package that declares a menu handler
# (0x80073D2B, "an unsigned package cannot contain executable
# activations"), so the package is signed with a self-signed certificate
# made for this build. Its private key is thrown away once the package is
# signed: trusting the certificate (DIST\planche-contact-menu.cer) lets in
# this package and nothing else.
#
# installer\menu-package.ps1 (copied to DIST too) trusts the certificate
# and registers the package at installation. Needs makeappx.exe and
# signtool.exe of the Windows SDK.
#
# Usage:
#   powershell -File tools\build-menu-package.ps1 -Dist dist\planche-contact

param(
    [Parameter(Mandatory = $true)] [string] $Dist
)

$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$version = (Get-Content (Join-Path $root 'VERSION') -Raw).Trim()
# The subject of the certificate, which must be the publisher of the
# manifest. Fixed, so that the package keeps its identity from one build to
# the next although each build has its own certificate.
$publisher = 'CN=Planche-Contact'
# installer\menu-package.ps1 recognises the certificates of earlier builds
# by this name, to take them out of the trusted store.
$friendlyName = 'Planche-Contact menu package'

function Find-SdkTool([string] $name) {
    $found = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\$name" -ErrorAction SilentlyContinue |
        Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
    if ($null -eq $found) { throw "$name not found: install the Windows SDK" }
    return $found.FullName
}
$makeappx = Find-SdkTool 'makeappx.exe'
$signtool = Find-SdkTool 'signtool.exe'

if (-not (Test-Path (Join-Path $Dist 'planche_contact_menu.dll'))) {
    throw "$Dist does not hold planche_contact_menu.dll"
}

# The package content: the manifest, with its values, and the logos.
$stage = Join-Path ([IO.Path]::GetTempPath()) "planche-contact-menu-$PID"
Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory $stage | Out-Null
Copy-Item -Recurse (Join-Path $root 'shell-menu\packaging\Assets') $stage
$manifest = Get-Content (Join-Path $root 'shell-menu\packaging\AppxManifest.template.xml') -Raw -Encoding UTF8
$manifest = $manifest.Replace('@VERSION@', "$version.0").Replace('@PUBLISHER@', $publisher)
[IO.File]::WriteAllText((Join-Path $stage 'AppxManifest.xml'), $manifest, (New-Object Text.UTF8Encoding $false))

$package = Join-Path $Dist 'planche-contact-menu.msix'
& $makeappx pack /o /nv /d $stage /p $package
if ($LASTEXITCODE -ne 0) { throw "makeappx failed ($LASTEXITCODE)" }

Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue

# The signature. The certificate is made in the current user's store only
# long enough to export it, then removed with its private key.
Import-Module Microsoft.PowerShell.Security, PKI
$cert = New-SelfSignedCertificate -Type Custom -Subject $publisher -FriendlyName $friendlyName `
    -KeyUsage DigitalSignature -KeyAlgorithm RSA -KeyLength 3072 -HashAlgorithm SHA256 `
    -NotAfter (Get-Date).AddYears(30) -CertStoreLocation 'Cert:\CurrentUser\My' `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
$pfx = Join-Path ([IO.Path]::GetTempPath()) "planche-contact-menu-$PID.pfx"
$password = [Convert]::ToBase64String((1..32 | ForEach-Object { Get-Random -Maximum 256 }))
try {
    $secure = ConvertTo-SecureString $password -AsPlainText -Force
    Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $secure | Out-Null
    Export-Certificate -Cert $cert -FilePath (Join-Path $Dist 'planche-contact-menu.cer') | Out-Null
    & $signtool sign /fd SHA256 /f $pfx /p $password $package
    if ($LASTEXITCODE -ne 0) { throw "signtool failed ($LASTEXITCODE)" }
} finally {
    Remove-Item -Force $pfx -ErrorAction SilentlyContinue
    Remove-Item -Force "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey -ErrorAction SilentlyContinue
}

Copy-Item (Join-Path $root 'installer\menu-package.ps1') $Dist
Write-Host "Built $package (version $version.0, signed by $($cert.Thumbprint))"
