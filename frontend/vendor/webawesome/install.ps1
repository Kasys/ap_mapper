$ErrorActionPreference = "Stop"

$Version = "3.15.0"
$VendorDirectory = $PSScriptRoot
$TemporaryDirectory = Join-Path ([System.IO.Path]::GetTempPath()) ("ap-mapper-webawesome-" + [guid]::NewGuid())

try {
    New-Item -ItemType Directory -Path $TemporaryDirectory | Out-Null

    Write-Host "Downloading @awesome.me/webawesome@$Version..."
    & npm.cmd pack "@awesome.me/webawesome@$Version" --pack-destination $TemporaryDirectory
    if ($LASTEXITCODE -ne 0) {
        throw "npm pack failed. Make sure Node.js and npm are installed and available on PATH."
    }

    $Archive = Get-ChildItem -Path $TemporaryDirectory -Filter "*.tgz" | Select-Object -First 1
    if (-not $Archive) {
        throw "npm pack did not produce a package archive."
    }

    & tar.exe -xzf $Archive.FullName -C $TemporaryDirectory
    if ($LASTEXITCODE -ne 0) {
        throw "Could not extract the Web Awesome package."
    }

    $PackageDirectory = Join-Path $TemporaryDirectory "package"
    $PackageMetadata = Get-Content (Join-Path $PackageDirectory "package.json") -Raw | ConvertFrom-Json
    if ($PackageMetadata.version -ne $Version) {
        throw "Expected Web Awesome $Version but downloaded $($PackageMetadata.version)."
    }

    $RequiredPaths = @(
        "dist-cdn/webawesome.loader.js",
        "dist/styles/themes/default.css",
        "dist/styles/utilities.css",
        "dist/styles/native.css",
        "dist/skills/webawesome/SKILL.md",
        "dist/skills/webawesome-design/SKILL.md",
        "dist/llms.txt",
        "LICENSE.md"
    )

    foreach ($RelativePath in $RequiredPaths) {
        if (-not (Test-Path (Join-Path $PackageDirectory $RelativePath))) {
            throw "The package is missing required path: $RelativePath"
        }
    }

    foreach ($Directory in @("dist-cdn", "dist")) {
        $Destination = Join-Path $VendorDirectory $Directory
        if (Test-Path $Destination) {
            Remove-Item -Path $Destination -Recurse -Force
        }
    }

    Copy-Item (Join-Path $PackageDirectory "dist-cdn") $VendorDirectory -Recurse
    New-Item -ItemType Directory -Path (Join-Path $VendorDirectory "dist") | Out-Null
    Copy-Item (Join-Path $PackageDirectory "dist/styles") (Join-Path $VendorDirectory "dist") -Recurse
    Copy-Item (Join-Path $PackageDirectory "dist/skills") (Join-Path $VendorDirectory "dist") -Recurse
    Copy-Item (Join-Path $PackageDirectory "dist/llms.txt") (Join-Path $VendorDirectory "dist") -Force
    Copy-Item (Join-Path $PackageDirectory "package.json") $VendorDirectory -Force

    $LicensePath = Join-Path $PackageDirectory "LICENSE.md"
    Copy-Item $LicensePath (Join-Path $VendorDirectory "LICENSE.md") -Force

    Set-Content -Path (Join-Path $VendorDirectory "VERSION") -Value $Version -NoNewline
    Write-Host "Web Awesome $Version is ready in $VendorDirectory."
}
finally {
    if (Test-Path $TemporaryDirectory) {
        Remove-Item -Path $TemporaryDirectory -Recurse -Force
    }
}
