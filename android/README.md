# 邻语 Android

手机和电脑连接同一可信局域网，分别打开邻语。点通讯录里的在线联系人就能聊天，点「＋」发起群聊。支持 Android 7.0 及以上，提供 `arm64-v8a` 与 `x86_64` 两种架构。

<img src="../docs/screenshots/android-home.png" alt="Android 客户端中与桌面测试端的会话" width="280">

## 在 Windows 上构建测试 APK

准备 JDK 21、Android SDK Platform 35、Build Tools 35.0.0、NDK 27 和 Rust 稳定版。将 `ANDROID_HOME` 指向 Android SDK，`JAVA_HOME` 指向 JDK。打包脚本也可使用 Android Studio 随附的 JDK。

在仓库根目录运行：

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
./android/build.ps1
```

脚本编译两个架构的 Rust 共享库，打包 Java 界面，并用当前用户的 Android 调试密钥签名。若首次开发 Android、还没有调试密钥，先执行以下命令（**仅当该文件不存在时**），再运行构建脚本：

```powershell
$key = "$env:USERPROFILE/.android/debug.keystore"
if (!(Test-Path $key)) {
    New-Item -ItemType Directory -Force (Split-Path $key) | Out-Null
    & "$env:JAVA_HOME/bin/keytool.exe" -genkeypair -keystore $key -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname 'CN=Android Debug,O=Android,C=US'
}
```

产物是 `android/build/out/Linyu-0.4.0-android.apk`，用于侧载测试。调试密钥只存放在本机，不要用于商店发行。已开启 USB 调试并连接测试设备时，可用 `adb install -r android/build/out/Linyu-0.4.0-android.apk` 安装同一密钥签名的版本。

## 手机上怎么用

- 首次打开后会启动局域网收信服务。允许通知后，点提醒可直达会话；群菜单可开启免打扰。若系统强行停止了应用，需重新打开。省电策略、Wi-Fi 休眠和访客网络隔离可能影响收信。
- 会话右上角可查找记录；群聊还可邀请在线联系人、改名或退群。与 Windows 端互聊时，使用本仓库的两端版本，桌面口令留空。
- 点附件卡片开始下载，传输时保持发送方在线；已保存图片可点缩略图看大图，其他文件可交给系统应用打开。
- 设置可更改聊天数据库所在的应用存储，或授权接收文件目录。备份与恢复会合并聊天记录，不包含附件原文件或待发送队列；卸载前请单独保留重要文件。

## 测试入口

仓库根目录的 `cargo test --release --locked` 覆盖共享协议、存储和桌面交互。`tests/LanProbe.java` 和 `tests/MediaProbe.java` 是供隔离模拟器使用的测试对端，分别用于消息回执和群聊附件场景。
