# Windows x64, PowerShell 7. Build both distributions from the same revision.
param([string]$Iscc = "C:\Program Files (x86)\Inno Setup 6\ISCC.exe")

$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $meta = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read Cargo metadata.' }
    $version = $meta.packages[0].version
    $exe = Join-Path $meta.target_directory 'release/epic-account-manager.exe'
    $installed = 'dist/Epic Account Manager.exe'
    $portable = 'dist/portable/Epic Account Manager.exe'
    $zip = 'dist/Portable_Epic-Account-Manager.zip'
    $installer = 'dist/Epic-Account-Manager_Setup.exe'
    $webview = 'dist/MicrosoftEdgeWebView2Setup.exe'
    [IO.Directory]::CreateDirectory((Join-Path $PWD 'dist/portable')) | Out-Null

    function Build-Manager([string]$Destination, [string]$Description, [string[]]$Features) {
        cargo build --locked --release @Features
        if ($LASTEXITCODE -ne 0) { throw "Cannot build $Description." }
        $file = Get-Item -LiteralPath $exe
        if ($file.Length -lt 256KB -or $file.VersionInfo.FileDescription -ne $Description -or
            $file.VersionInfo.ProductVersion -ne $version) { throw "Wrong build or version for $Description." }
        $bytes = [IO.File]::ReadAllBytes($file.FullName)
        $pe = [BitConverter]::ToInt32($bytes, 0x3c)
        if ([BitConverter]::ToUInt32($bytes, $pe) -ne 0x4550 -or
            [BitConverter]::ToUInt16($bytes, $pe + 4) -ne 0x8664) { throw 'Expected a Windows x64 executable.' }
        Copy-Item -LiteralPath $exe -Destination $Destination -Force
    }

    Build-Manager $portable 'Epic Account Manager Portable' @('--features', 'portable')
    Build-Manager $installed 'Epic Account Manager' @()
    # Never archive the directory: even a local test run may have created Data.
    Compress-Archive -LiteralPath $portable -DestinationPath $zip -Force

    if (!(Test-Path -LiteralPath $webview)) {
        Invoke-WebRequest -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $webview
    }
    $signature = Get-AuthenticodeSignature -FilePath $webview
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Microsoft Corporation') {
        throw 'Invalid Microsoft WebView2 bootstrapper signature.'
    }

    & $Iscc '/Qp' "/DMyAppVersion=$version" 'installer.iss'
    if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $installer)) { throw 'Inno Setup failed.' }

    $lines = foreach ($file in @($installed, $zip, $installer)) {
        "$((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant())  $(Split-Path $file -Leaf)"
    }
    @("# Epic Account Manager v$version windows-x86_64") + $lines | Set-Content -LiteralPath 'dist/SHA256SUMS.txt' -Encoding ascii
    Get-Content -LiteralPath 'dist/SHA256SUMS.txt'
} finally {
    Pop-Location
}
