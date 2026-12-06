$ErrorActionPreference = "Stop"

$Version = "3.15.0"
$PackageUrl = "https://registry.npmjs.org/@awesome.me/webawesome/-/webawesome-$Version.tgz"
$VendorDirectory = $PSScriptRoot
$TemporaryDirectory = Join-Path ([System.IO.Path]::GetTempPath()) ("ap-mapper-webawesome-" + [guid]::NewGuid())

try {
    New-Item -ItemType Directory -Path $TemporaryDirectory | Out-Null

    $ArchivePath = Join-Path $TemporaryDirectory "webawesome.tgz"
    Write-Host "Downloading Web Awesome $Version..."
    Invoke-WebRequest -UseBasicParsing -Uri $PackageUrl -OutFile $ArchivePath

    Write-Host "Extracting package..."
    & tar.exe -xzf $ArchivePath -C $TemporaryDirectory
    if ($LASTEXITCODE -ne 0) {
        throw "Could not extract the Web Awesome package. Make sure Windows tar.exe is available."
    }

    $PackageDirectory = Join-Path $TemporaryDirectory "package"
    $PackageMetadata = Get-Content (Join-Path $PackageDirectory "package.json") -Raw | ConvertFrom-Json
    if ($PackageMetadata.version -ne $Version) {
        throw "Expected Web Awesome $Version but downloaded $($PackageMetadata.version)."
    }

    $RequiredPaths = @(
        "dist-cdn/webawesome.loader.js",
        "dist-cdn/styles/webawesome.css",
        "dist-cdn/components/card/card.js",
        "dist-cdn/components/badge/badge.js",
        "dist-cdn/components/button/button.js",
        "dist-cdn/components/copy-button/copy-button.js",
        "dist-cdn/skills/webawesome/SKILL.md",
        "dist-cdn/skills/webawesome-design/SKILL.md",
        "dist-cdn/llms.txt",
        "LICENSE.md"
    )

    foreach ($RelativePath in $RequiredPaths) {
        if (-not (Test-Path (Join-Path $PackageDirectory $RelativePath))) {
            throw "The package is missing required path: $RelativePath"
        }
    }

    # Prepare the complete browser distribution before replacing the current vendor files.
    $StagingDirectory = Join-Path $TemporaryDirectory "vendor"
    New-Item -ItemType Directory -Path $StagingDirectory | Out-Null
    Copy-Item (Join-Path $PackageDirectory "dist-cdn") $StagingDirectory -Recurse
    Copy-Item (Join-Path $PackageDirectory "package.json") $StagingDirectory -Force
    Copy-Item (Join-Path $PackageDirectory "LICENSE.md") $StagingDirectory -Force
    Set-Content -Path (Join-Path $StagingDirectory "VERSION") -Value $Version -NoNewline

    foreach ($Directory in @("dist-cdn", "dist")) {
        $Destination = Join-Path $VendorDirectory $Directory
        if (Test-Path $Destination) {
            Remove-Item -Path $Destination -Recurse -Force
        }
    }

    Copy-Item (Join-Path $StagingDirectory "dist-cdn") $VendorDirectory -Recurse
    Copy-Item (Join-Path $StagingDirectory "package.json") $VendorDirectory -Force
    Copy-Item (Join-Path $StagingDirectory "LICENSE.md") $VendorDirectory -Force
    Copy-Item (Join-Path $StagingDirectory "VERSION") $VendorDirectory -Force

    Write-Host "Web Awesome $Version is ready in $VendorDirectory."
}
finally {
    if (Test-Path $TemporaryDirectory) {
        Remove-Item -Path $TemporaryDirectory -Recurse -Force
    }
}
