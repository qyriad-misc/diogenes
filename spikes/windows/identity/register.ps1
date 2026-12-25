# Spike W5: packs identity/AppxManifest.xml into an identity package, signs it
# with a certificate made here and trusted on this machine only, and registers
# it with the directory holding w5-identity.exe as its external location.
#
# Needs an elevated session (it adds a certificate to LocalMachine\TrustedPeople)
# and the Windows SDK (makeappx.exe, signtool.exe). Hosted runners have both.
param(
    [Parameter(Mandatory)] [string] $ExternalLocation,
    [Parameter(Mandatory)] [string] $WorkDir
)
$ErrorActionPreference = 'Stop'
$ExternalLocation = (Resolve-Path $ExternalLocation).Path
New-Item -ItemType Directory -Force $WorkDir | Out-Null
$WorkDir = (Resolve-Path $WorkDir).Path

$kit = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64\makeappx.exe' | Sort-Object FullName | Select-Object -Last 1
if (-not $kit) { throw 'makeappx.exe not found under the Windows 10/11 SDK; install the Windows SDK.' }
$bin = $kit.DirectoryName
"SDK tools: $bin"

# The package's own content: the manifest and the logos it names.
$content = Join-Path $WorkDir 'content'
Remove-Item -Recurse -Force $content -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force (Join-Path $content 'Assets') | Out-Null
Copy-Item (Join-Path $PSScriptRoot 'AppxManifest.xml') $content
Add-Type -AssemblyName System.Drawing
foreach ($logo in @(@('StoreLogo.png', 50), @('Square150x150Logo.png', 150), @('Square44x44Logo.png', 44))) {
    $bitmap = New-Object System.Drawing.Bitmap $logo[1], $logo[1]
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.Clear([System.Drawing.Color]::FromArgb(255, 0, 99, 177))
    $graphics.Dispose()
    $bitmap.Save((Join-Path $content "Assets\$($logo[0])"), [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
}

$msix = Join-Path $WorkDir 'Diogenes.msix'
& "$bin\makeappx.exe" pack /o /d $content /nv /p $msix
if ($LASTEXITCODE -ne 0) { throw "makeappx pack failed ($LASTEXITCODE)" }

# The subject must equal the manifest's Publisher.
$certificate = New-SelfSignedCertificate -Type Custom -Subject 'CN=Diogenes Spike' -KeyUsage DigitalSignature `
    -FriendlyName 'Diogenes spike W5 (throwaway)' -CertStoreLocation 'Cert:\CurrentUser\My' `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
"certificate: $($certificate.Thumbprint)"
$cer = Join-Path $WorkDir 'diogenes-spike.cer'
Export-Certificate -Cert $certificate -FilePath $cer | Out-Null
Import-Certificate -FilePath $cer -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null

& "$bin\signtool.exe" sign /fd SHA256 /sha1 $certificate.Thumbprint $msix
if ($LASTEXITCODE -ne 0) { throw "signtool sign failed ($LASTEXITCODE)" }

"registering $msix with external location $ExternalLocation"
Add-AppxPackage -Path $msix -ExternalLocation $ExternalLocation
Get-AppxPackage -Name 'Diogenes.Spike' | Format-List Name, PackageFullName, InstallLocation, SignatureKind, Status
