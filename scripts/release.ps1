# Windows reliz fayllari. Bitta buyruq (PowerShell 7, MSVC Rust, Qt 6.5+ msvc, Qt bin PATH'da):
#
#   pwsh scripts/release.ps1                # versiya apps/onec-mod/Cargo.toml dan
#   pwsh scripts/release.ps1 -Version 0.2.0 # aniq versiya (Cargo.toml bilan mos bo'lishi shart)
#   pwsh scripts/release.ps1 -SkipBuild     # cargo build'siz, tayyor target\release dan
#   pwsh scripts/release.ps1 -NoSource      # manba arxivisiz (CI'da u Linux job'ida yig'iladi)
#
# Natija releases\<versiya>\ ichida:
#   1C_mod-<v>-windows-x86_64.zip       oyna: 1C_mod.exe, qml\, icons\, Qt DLL'lari (windeployqt), README, litsenziyalar
#   1C_mod_cli-<v>-windows-x86_64.exe   CLI, bitta fayl, Qt kerak emas (list, run, convert, mcp)
#   1C_mod-<v>-source.zip               shu commit'dagi manba kod (git archive)
#   SHA256SUMS                          fayllarning sha256 yig'indisi
param(
    [string]$Version = "",
    [switch]$SkipBuild,
    [switch]$NoSource
)
$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $true

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$cargoVersion = (Select-String -Path apps/onec-mod/Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value
$Version = $Version.TrimStart("v")
if (-not $Version) { $Version = $cargoVersion }
elseif ($Version -ne $cargoVersion) {
    throw "versiya $Version, lekin apps/onec-mod/Cargo.toml da $cargoVersion. Avval Cargo.toml ni yangilang."
}

$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
$Out = if ($env:RELEASES_DIR) { $env:RELEASES_DIR } else { "releases/$Version" }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

if (-not $NoSource) {
    $name = "1C_mod-$Version-source"
    $prefix = (git rev-parse --show-prefix).Trim()
    $top = (git rev-parse --show-toplevel).Trim()
    if (git status --porcelain -- .) {
        Write-Warning "commit qilinmagan o'zgarishlar bor, ular manba arxiviga kirmaydi"
    }
    Remove-Item -ErrorAction Ignore "$Out/$name.zip"
    git -C $top archive --format=zip --prefix="$name/" -o "$Out/$name.zip" "HEAD:$prefix"
    Write-Host "manba:   $Out/$name.zip"
}

if (-not $SkipBuild) {
    cargo build --release --locked -p onec-mod -p onec-mod-cli
}
$rel = "$TargetDir/release"

$name = "1C_mod-$Version-windows-x86_64"
$stage = Join-Path $Out $name
Remove-Item -Recurse -ErrorAction Ignore $stage, "$Out/$name.zip"
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item "$rel/onec-mod.exe" "$stage/1C_mod.exe"
Copy-Item -Recurse ui/qml, ui/icons $stage
Copy-Item README.md, README.ru.md, LICENSE-MIT, LICENSE-APACHE $stage
windeployqt --release --qmldir ui/qml "$stage/1C_mod.exe"
Compress-Archive -Path $stage -DestinationPath "$Out/$name.zip"
Remove-Item -Recurse $stage
Write-Host "windows: $Out/$name.zip"

$cli = "$Out/1C_mod_cli-$Version-windows-x86_64.exe"
Copy-Item "$rel/onec-mod-cli.exe" $cli
Write-Host "windows: $cli"

$sums = Get-ChildItem $Out -File | Where-Object { $_.Name -ne "SHA256SUMS" } | Sort-Object Name |
    ForEach-Object { "{0}  {1}" -f (Get-FileHash -Algorithm SHA256 $_.FullName).Hash.ToLower(), $_.Name }
Set-Content -Path "$Out/SHA256SUMS" -Value $sums -Encoding ascii
Write-Host "sha256:  $Out/SHA256SUMS"
