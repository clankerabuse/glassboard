param(
    [string]$SigningDlib,
    [string]$SigningMetadata,
    [string]$Identity = 'Glassboard.Desktop.Preview',
    [string]$Publisher = 'CN=Glassboard Preview',
    [string]$PublisherName = 'Glassboard Preview'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    $sdk = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
    $pack = Get-ChildItem $sdk -Filter makeappx.exe -Recurse |
        Where-Object { $_.Directory.Name -eq 'x64' } |
        Sort-Object { [version]$_.Directory.Parent.Name } -Descending |
        Select-Object -First 1
    if (!$pack) { throw 'Install Windows SDK packaging tools.' }
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Cargo build failed.' }
    $metadata = cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    $app = $metadata.packages | Where-Object name -eq glassboard
    $version = $app.version
    $dist = Join-Path $root 'dist'
    $name = "Glassboard-$version-win-x64"
    $stage = Join-Path $root ("target\package-" + [guid]::NewGuid().ToString('N'))
    $assets = Join-Path $stage 'Assets'
    New-Item -ItemType Directory -Path $dist,$assets -Force | Out-Null
    Copy-Item 'target\release\glassboard.exe' "$stage\Glassboard.exe"
    if ($SigningDlib -or $SigningMetadata) {
        if (!$SigningDlib -or !$SigningMetadata) { throw 'Supply both signing arguments.' }
        $sign = Join-Path $pack.DirectoryName 'signtool.exe'
        & $sign sign /fd SHA256 /tr http://timestamp.acs.microsoft.com /td SHA256 /dlib $SigningDlib /dmdf $SigningMetadata "$stage\Glassboard.exe"
        if ($LASTEXITCODE) { throw 'Signing failed' }
        & $sign verify /pa /v "$stage\Glassboard.exe"
        if ($LASTEXITCODE) { throw 'Signature verification failed' }
    }
    $exe = "$dist\Glassboard.exe"
    Copy-Item "$stage\Glassboard.exe" $exe -Force
    $readme = Get-Content README.md -Raw -Encoding UTF8
    if ($readme -notmatch '(?ms)^## Quick start\r?\n(.+?)^## Build from source\r?$') {
        throw 'Could not find the user guide in README.md.'
    }
    $guide = $Matches[1].Trim()
    Set-Content "$stage\Readme.txt" "Glassboard $version - Windows x64`r`nRun Glassboard.exe.`r`n`r`n$guide" -Encoding UTF8
    foreach ($crate in $metadata.packages | Where-Object source) {
        $folder = Split-Path $crate.manifest_path -Parent
        Add-Content "$stage\Notices.txt" ("`r`n$($crate.name) $($crate.version) / $($crate.license)") -Encoding UTF8
        Get-ChildItem $folder -File -Filter 'LICENSE*' | ForEach-Object {
            Get-Content $_.FullName -Raw -Encoding UTF8 | Add-Content "$stage\Notices.txt" -Encoding UTF8
        }
    }
    Compress-Archive -Path "$stage\*" -DestinationPath "$dist\$name.zip" -Force
    foreach ($size in 44,50,150) {
        Copy-Item "branding\Logo$size.png" $assets
    }
    $id = [Security.SecurityElement]::Escape($Identity)
    $pub = [Security.SecurityElement]::Escape($Publisher)
    $display = [Security.SecurityElement]::Escape($PublisherName)
    $manifest = @"
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
 <Identity Name="$id" Publisher="$pub" Version="$version.0" ProcessorArchitecture="x64"/>
 <Properties><DisplayName>Glassboard</DisplayName><PublisherDisplayName>$display</PublisherDisplayName><Logo>Assets\Logo50.png</Logo></Properties>
 <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
 <Resources><Resource Language="en-us"/></Resources>
 <Applications><Application Id="Glassboard" Executable="Glassboard.exe" EntryPoint="Windows.FullTrustApplication">
 <uap:VisualElements DisplayName="Glassboard" Description="Draw on your desktop" BackgroundColor="transparent" Square150x150Logo="Assets\Logo150.png" Square44x44Logo="Assets\Logo44.png"/>
 </Application></Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
"@
    Set-Content "$stage\AppxManifest.xml" $manifest -Encoding UTF8
    & $pack.FullName pack /d $stage /p "$dist\$name-unsigned.msix" /o
    if ($LASTEXITCODE) { throw 'MSIX packaging failed.' }
    Copy-Item "$dist\$name-unsigned.msix" "$dist\Glassboard-Installer.msix" -Force
    Get-FileHash $exe,"$dist\$name.zip","$dist\$name-unsigned.msix" -Algorithm SHA256 |
        ForEach-Object { "$($_.Hash)  $(Split-Path $_.Path -Leaf)" } |
        Set-Content "$dist\$name-SHA256.txt" -Encoding ASCII
} finally {
    Pop-Location
}
