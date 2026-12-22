param([switch]$SkipNative)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$b = "$root/build"
$sdk = $env:ANDROID_HOME
$bt = "$sdk/build-tools/35.0.0"
$jar = "$sdk/platforms/android-35/android.jar"
if (!(Test-Path $jar) -or !(Test-Path "$bt/aapt2.exe")) {
    throw 'Set ANDROID_HOME to an SDK with Platform 35 and Build Tools 35.0.0.'
}
$studio = (Get-ItemProperty 'HKLM:\SOFTWARE\Android Studio' -ErrorAction SilentlyContinue).Path
$jdk = @($env:JAVA_HOME, "$studio/jbr", "$env:ProgramFiles/Android/Android Studio/jbr") |
    Where-Object { $_ -and (Test-Path "$_/bin/jlink.exe") } | Select-Object -First 1
if (!$jdk) { throw 'Set JAVA_HOME to a JDK 21 installation.' }
$env:JAVA_HOME = $jdk
$env:PATH = "$jdk/bin;$env:PATH"
function Invoke-Tool($bin, [string[]]$arguments) {
    & $bin @arguments
    if ($LASTEXITCODE) { throw "Failed: $bin ($LASTEXITCODE)" }
}

if (!$SkipNative) { & "$root/native.ps1" }
foreach ($d in 'gen','classes','dex','out') {
    New-Item -ItemType Directory -Force "$b/$d" | Out-Null
}
Invoke-Tool "$bt/aapt2.exe" @('compile','--dir',"$root/res",'-o',"$b/res.zip")
Invoke-Tool "$bt/aapt2.exe" @('link','-I',$jar,'--manifest',"$root/AndroidManifest.xml",'--java',"$b/gen",'-o',"$b/resources.apk","$b/res.zip")
$sources = (Get-ChildItem "$root/java/dev/linyu/*.java").FullName
Invoke-Tool "$jdk/bin/javac.exe" (@('-encoding','UTF-8','--release','8','-classpath',$jar,'-d',"$b/classes","$b/gen/dev/linyu/R.java") + $sources)
Invoke-Tool "$jdk/bin/jar.exe" @('cf',"$b/classes.jar",'-C',"$b/classes",'.')
Invoke-Tool "$bt/d8.bat" @('--release','--min-api','24','--lib',$jar,'--output',"$b/dex","$b/classes.jar")
Copy-Item "$b/resources.apk" "$b/unsigned.apk" -Force
Invoke-Tool "$jdk/bin/jar.exe" @('uf',"$b/unsigned.apk",'-C',"$b/dex",'classes.dex','-C',$b,'lib')
Invoke-Tool "$bt/zipalign.exe" @('-f','-P','16','4',"$b/unsigned.apk","$b/aligned.apk")

$key = "$env:USERPROFILE/.android/debug.keystore"
if (!(Test-Path $key)) { throw 'Initialize an Android SDK debug keystore first (see android/README.md).' }
$apk = "$b/out/Linyu-0.4.0-android.apk"
Invoke-Tool "$bt/apksigner.bat" @('sign','--ks',$key,'--ks-key-alias','androiddebugkey','--ks-pass','pass:android','--out',$apk,"$b/aligned.apk")
Invoke-Tool "$bt/apksigner.bat" @('verify','--verbose',$apk)
Write-Host $apk
