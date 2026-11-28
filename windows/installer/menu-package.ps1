# SPDX-License-Identifier: GPL-3.0-only
#
# menu-package.ps1 - puts "Open in Planche-Contact" on the first level of the
# Windows 11 File Explorer menu, or takes it off. Installed next to the
# programs and run by the installer and the uninstaller, for the current
# user.
#
#   menu-package.ps1 -Register [-RestartExplorer]
#       Registers the sparse package planche-contact-menu.msix with this
#       folder as its external location. Exit code 0: registered; 2: not
#       applicable (Windows 10, or a build without the package); 1: failed,
#       or the administrator rights were refused.
#       With -RestartExplorer, File Explorer is restarted so that the entry
#       shows at once.
#   menu-package.ps1 -Unregister
#       Removes the package.
#   menu-package.ps1 -TrustCertificate
#       Run by -Register, as administrator: puts planche-contact-menu.cer
#       in the machine's trusted people, and takes out those of earlier
#       builds.
#
# Windows refuses a menu handler in an unsigned package, and accepts a
# self-signed one only once its certificate is in the trusted people of the
# machine (the current user's store is not enough): hence one request for
# administrator rights, at the first installation of each version. The
# private key of that certificate was thrown away when the package was
# built (tools\build-menu-package.ps1), so trusting it lets in nothing
# else. The certificate stays after uninstallation (removing it would ask
# for the rights again); the next installation replaces it.
#
# Failures are appended to planche-contact-verb.log in %TEMP%.

param(
    [switch] $Register,
    [switch] $Unregister,
    [switch] $RestartExplorer,
    [switch] $TrustCertificate
)

$ErrorActionPreference = 'Stop'
# shell-menu/src/lib.rs: PACKAGE_NAME.
$PackageName = 'PlancheContact.ExplorerMenu'
$dir = $PSScriptRoot
$package = Join-Path $dir 'planche-contact-menu.msix'
$certificateFile = Join-Path $dir 'planche-contact-menu.cer'
# tools\build-menu-package.ps1: $friendlyName and $publisher.
$FriendlyName = 'Planche-Contact menu package'
$Subject = 'CN=Planche-Contact'

function Log([string] $message) {
    $stamp = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
    Add-Content -Path (Join-Path $env:TEMP 'planche-contact-verb.log') -Value "[$stamp] menu-package.ps1: $message" -ErrorAction SilentlyContinue
}

# The machine's trusted people, opened read-only or read-write.
function Open-TrustedPeople([System.Security.Cryptography.X509Certificates.OpenFlags] $flags) {
    $store = New-Object System.Security.Cryptography.X509Certificates.X509Store('TrustedPeople', 'LocalMachine')
    $store.Open($flags)
    return $store
}

try {
    if ($TrustCertificate) {
        $certificate = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($certificateFile)
        $store = Open-TrustedPeople 'ReadWrite'
        try {
            foreach ($old in @($store.Certificates)) {
                if ($old.Subject -eq $Subject -and $old.FriendlyName -eq $FriendlyName -and $old.Thumbprint -ne $certificate.Thumbprint) {
                    $store.Remove($old)
                }
            }
            $certificate.FriendlyName = $FriendlyName
            $store.Add($certificate)
        } finally { $store.Close() }
        exit 0
    }
    if ($Unregister) {
        Get-AppxPackage -Name $PackageName | Remove-AppxPackage
        exit 0
    }
    if (-not $Register) { throw 'expected -Register or -Unregister' }

    if ([Environment]::OSVersion.Version.Build -lt 22000) { exit 2 }   # the new menu is Windows 11's
    if (-not (Test-Path $package) -or -not (Test-Path $certificateFile)) { exit 2 }

    # The certificate of the package, trusted once as administrator.
    $certificate = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($certificateFile)
    $store = Open-TrustedPeople 'ReadOnly'
    try { $trusted = $store.Certificates.Find('FindByThumbprint', $certificate.Thumbprint, $false).Count -gt 0 }
    finally { $store.Close() }
    if (-not $trusted) {
        $arguments = "-NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$PSCommandPath`" -TrustCertificate"
        try {
            $elevated = Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList $arguments -Verb RunAs -WindowStyle Hidden -Wait -PassThru
        } catch {
            throw "the administrator rights needed to trust the certificate of the menu package were refused ($($_.Exception.Message))"
        }
        if ($elevated.ExitCode -ne 0) { throw "trusting the certificate of the menu package failed ($($elevated.ExitCode))" }
    }

    Get-AppxPackage -Name $PackageName | Remove-AppxPackage   # an earlier version
    Add-AppxPackage -Path $package -ExternalLocation $dir
    if ($null -eq (Get-AppxPackage -Name $PackageName)) { throw 'the package is not registered after Add-AppxPackage' }

    if ($RestartExplorer) {
        # Windows starts the shell again by itself; start it if it did not.
        Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
        Start-Sleep -Seconds 3
        if ($null -eq (Get-Process -Name explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe }
    }
    exit 0
} catch {
    Log $_.Exception.Message
    exit 1
}
