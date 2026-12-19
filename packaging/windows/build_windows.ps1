param(
    [string]$ReleaseTag = "",
    [string]$MsysRoot = "C:\msys64\ucrt64",
    [string]$OutDir = "dist"
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Push-Location $RepoRoot
try {
    $BinDir = Join-Path $MsysRoot "bin"
    $MsysBash = Join-Path (Split-Path $MsysRoot -Parent) "usr\bin\bash.exe"
    if (-not (Test-Path $BinDir)) {
        throw "MSYS2 UCRT64 bin directory not found at $BinDir"
    }

    $env:PATH = "$BinDir;$env:USERPROFILE\.cargo\bin;$env:PATH"
    $env:PKG_CONFIG_PATH = "$MsysRoot\lib\pkgconfig"
    $env:GSETTINGS_SCHEMA_DIR = "$MsysRoot\share\glib-2.0\schemas"

    if (-not $ReleaseTag) {
        $CargoToml = Get-Content (Join-Path $RepoRoot "Cargo.toml") -Raw
        if ($CargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
            $BaseVer = $Matches[1]
        } else {
            throw "Could not read workspace version from Cargo.toml"
        }
    } else {
        $Clean = $ReleaseTag.TrimStart("v")
        $BaseVer = ($Clean -split "-")[0]
    }

    Write-Host "Building Verselyr $BaseVer for Windows (x86_64-pc-windows-gnu)..."
    cargo build --release --locked --workspace --target x86_64-pc-windows-gnu
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }

    $StageName = "verselyr-$BaseVer-x86_64-windows"
    $DistPath = Join-Path $RepoRoot $OutDir
    $StageDir = Join-Path $DistPath $StageName
    if (Test-Path $StageDir) {
        Remove-Item -Recurse -Force $StageDir
    }
    New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

    $TargetDir = Join-Path $RepoRoot "target\x86_64-pc-windows-gnu\release"
    Copy-Item (Join-Path $TargetDir "verselyr.exe") $StageDir
    Copy-Item (Join-Path $TargetDir "verselyr-cli.exe") $StageDir

    # Collect MSYS2 UCRT64 runtime DLL closure using ldd inside MSYS2 bash.
    $StageUnix = & $MsysBash -lc "cygpath -u '$($StageDir -replace "'", "'\\''")'"
    $StageUnix = $StageUnix.Trim()
    $AppExeUnix = "$StageUnix/verselyr.exe"
    $CliExeUnix = "$StageUnix/verselyr-cli.exe"

    $DllList = & $MsysBash -lc "export PATH=/ucrt64/bin:/usr/bin; ldd '$AppExeUnix' '$CliExeUnix' | awk '/\/ucrt64\/bin\// {print `$3}' | sort -u"
    foreach ($UnixDll in $DllList) {
        if (-not $UnixDll) { continue }
        $DllName = Split-Path $UnixDll -Leaf
        $WinDll = Join-Path $BinDir $DllName
        if (Test-Path $WinDll) {
            Copy-Item -Force $WinDll $StageDir
        }
    }

    # Include gdbus/gspawn helpers required by GLib on Windows if present.
    foreach ($Helper in @("gdbus.exe", "gspawn-win64-helper.exe", "gspawn-win64-helper-console.exe")) {
        $HelperPath = Join-Path $BinDir $Helper
        if (Test-Path $HelperPath) {
            Copy-Item -Force $HelperPath $StageDir
        }
    }

    # Copy GLib schemas, GDK-Pixbuf loaders, and Adwaita/hicolor icons.
    $ShareSrc = Join-Path $MsysRoot "share"
    $ShareDst = Join-Path $StageDir "share"
    New-Item -ItemType Directory -Force -Path $ShareDst | Out-Null

    $SchemasDst = Join-Path $ShareDst "glib-2.0\schemas"
    New-Item -ItemType Directory -Force -Path $SchemasDst | Out-Null
    Copy-Item -Recurse -Force (Join-Path $ShareSrc "glib-2.0\schemas\*") $SchemasDst
    & (Join-Path $BinDir "glib-compile-schemas.exe") $SchemasDst

    foreach ($IconTheme in @("Adwaita", "hicolor")) {
        $ThemeSrc = Join-Path $ShareSrc "icons\$IconTheme"
        if (Test-Path $ThemeSrc) {
            $ThemeDst = Join-Path $ShareDst "icons\$IconTheme"
            New-Item -ItemType Directory -Force -Path $ThemeDst | Out-Null
            Copy-Item -Recurse -Force (Join-Path $ThemeSrc "*") $ThemeDst
        }
    }

    $PixbufSrc = Join-Path $MsysRoot "lib\gdk-pixbuf-2.0"
    if (Test-Path $PixbufSrc) {
        $PixbufDst = Join-Path $StageDir "lib\gdk-pixbuf-2.0"
        New-Item -ItemType Directory -Force -Path $PixbufDst | Out-Null
        Copy-Item -Recurse -Force (Join-Path $PixbufSrc "*") $PixbufDst
        # Also copy any extra DLLs referenced by pixbuf loaders (e.g. librsvg/libjpeg/libwebp).
        $LoaderDlls = & $MsysBash -lc "export PATH=/ucrt64/bin:/usr/bin; find /ucrt64/lib/gdk-pixbuf-2.0 -name '*.dll' -exec ldd {} + | awk '/\/ucrt64\/bin\// {print `$3}' | sort -u"
        foreach ($UnixDll in $LoaderDlls) {
            if (-not $UnixDll) { continue }
            $DllName = Split-Path $UnixDll -Leaf
            $WinDll = Join-Path $BinDir $DllName
            if (Test-Path $WinDll) {
                Copy-Item -Force $WinDll $StageDir
            }
        }
    }

    $ZipName = "$StageName.zip"
    $ZipPath = Join-Path $DistPath $ZipName
    if (Test-Path $ZipPath) {
        Remove-Item -Force $ZipPath
    }
    Compress-Archive -Path $StageDir -DestinationPath $ZipPath -CompressionLevel Optimal
    Remove-Item -Recurse -Force $StageDir

    $Hash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    "$Hash  $ZipName" | Set-Content -Path (Join-Path $DistPath "$ZipName.sha256") -NoNewline
    Add-Content -Path (Join-Path $DistPath "$ZipName.sha256") -Value ""

    Write-Host "Packaged $ZipPath"
    Write-Host "SHA-256: $Hash"
}
finally {
    Pop-Location
}
