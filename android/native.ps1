param([string[]]$Targets = @('aarch64-linux-android', 'x86_64-linux-android'))
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$tool = Get-ChildItem "$env:ANDROID_HOME/ndk/*/toolchains/llvm/prebuilt/windows-x86_64/bin" |
    Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
if (!$tool) { throw 'Install the NDK under ANDROID_HOME/ndk.' }
foreach ($t in $Targets) {
    $key = $t.Replace('-', '_')
    $cc = "$tool/${t}24-clang.cmd"
    Set-Item "Env:CC_$key" $cc
    Set-Item "Env:AR_$key" "$tool/llvm-ar.exe"
    Set-Item "Env:CARGO_TARGET_$($key.ToUpper())_LINKER" $cc
    Set-Item "Env:CARGO_TARGET_$($key.ToUpper())_RUSTFLAGS" '-C link-arg=-Wl,-z,max-page-size=16384'
    cargo build --locked --manifest-path "$root/core/Cargo.toml" --target-dir "$root/core/target" --release --target $t
    if ($LASTEXITCODE) { throw "Native build failed: $t" }
    $abi = if ($t -eq 'aarch64-linux-android') { 'arm64-v8a' } else { 'x86_64' }
    $dir = "$root/build/lib/$abi"
    New-Item -Force -ItemType Directory $dir | Out-Null
    Copy-Item "$root/core/target/$t/release/liblinyu_mobile.so" $dir -Force
}
