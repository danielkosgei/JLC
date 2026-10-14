# Regenerates crates/libvlc-sys/src/bindings.rs from the pinned VLC headers.
#
# Needs bindgen-cli (`cargo install bindgen-cli --locked`) and LLVM, which
# provides libclang. Run from anywhere:
#
#     powershell -File scripts/regen-vlc-bindings.ps1
#
# Commit the regenerated file. Consumers never need bindgen or libclang.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$include = Join-Path $root 'vendor\vlc-3.0.24\include'
$header = Join-Path $include 'vlc\vlc.h'
$out = Join-Path $root 'crates\libvlc-sys\src\bindings.rs'

if (-not $env:LIBCLANG_PATH) {
    $env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin'
}

& bindgen $header `
    --dynamic-loading LibVlc `
    --allowlist-function 'libvlc_.*' `
    --allowlist-type 'libvlc_.*' `
    --allowlist-var 'LIBVLC_.*' `
    --no-layout-tests `
    --no-prepend-enum-name `
    --rust-target 1.85 `
    --wrap-unsafe-ops `
    -o $out `
    -- -I $include

if ($LASTEXITCODE -ne 0) { throw "bindgen failed" }
Write-Output "Wrote $out"
