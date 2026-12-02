# 邻语 · Linyu

两台设备连上同一个 Wi-Fi，打开邻语，就能在通讯录里找到对方，发消息或传文件。不需要账号，也不用架服务器。Windows 电脑和 Android 手机可以互聊。

**[下载 Windows x64 版（linyu.exe）](https://github.com/DeanshawnX/linyu/releases/download/v0.3.0/linyu.exe)** · [查看发行版本](https://github.com/DeanshawnX/linyu/releases)

![Windows 客户端与测试联系人的对话](docs/screenshots/chat.png)

## 第一次聊天

1. 在同一可信局域网内的两台设备上启动邻语。Windows 可直接运行上方的 EXE；Android 构建方法见下方。
2. 在通讯录中选择在线联系人，输入消息。电脑上按 **Enter** 发送，**Shift + Enter** 换行。要建群，点「＋」并选至少两位在线联系人。消息旁的勾表示对方客户端已保存，不代表已读。
3. 发附件时选择文件，接收方点击附件卡片下载。单个文件最大 **1 GiB**；下载完成前，发送方应保持在线且不要修改原文件。没有离线文件中转。

**找不到对方？** 邻语约每 6 秒通过 IPv4 广播发现设备，也可以点刷新。先确认双方在同一广播网段，Wi-Fi 没有开启客户端隔离。Windows 防火墙只需在可信的专用网络放行邻语：**UDP 42781** 用于发现和聊天，**TCP 42781** 用于附件传输。

**隐私边界：** 默认通信为明文，设备身份未经验证。桌面端的可选口令没有提供经过审计的端到端加密；与 Android 互通时请保持口令为空。不要把端口映射到公网。

## 从源码运行

### Windows

安装 Rust 稳定版（x64 MSVC 工具链），以及 Visual Studio Build Tools 的「使用 C++ 的桌面开发」工作负载和 Windows SDK。在 PowerShell 中运行：

```powershell
git clone https://github.com/DeanshawnX/linyu.git
cd linyu
cargo run --release --locked
```

只构建用 `cargo build --release --locked`，默认产物是 `target/release/linyu.exe`。切换版本前先退出已运行的邻语，否则再次启动只会唤回旧窗口。

### Android

支持 Android 7.0 起的 `arm64-v8a` 和 `x86_64` 设备。在 Windows 上配置 SDK、NDK 和 JDK 后运行 `./android/build.ps1`。详见 [Android 构建和使用指南](android/README.md)。

## 代码从哪里看

| 位置 | 内容 |
| --- | --- |
| `src/net.rs`、`src/net/` | 两端共用的在线发现、消息回执、群聊和历史记录 |
| `src/files.rs`、`src/storage.rs` | 附件传输、本机配置与存储迁移 |
| `src/main.rs`、`src/glass.rs` | Windows 入口、聊天界面与界面回归测试 |
| `src/platform.rs`、`src/instance.rs`、`src/ipc.rs`、`src/tray.rs` | Windows 系统集成、单实例、窗口通信和托盘 |
| `android/` | 原生 Java 界面、JNI 入口、Android 资源与打包脚本。`android/core` 直接引用共享 Rust 源码 |
| `assets/`、`tools/` | 桌面图标、背景、提示音，以及资源生成和模拟联系人脚本 |
| `vendor/cpui/` | 随库提供的 CPUI 源码及本地改动；普通克隆即可构建，无需初始化子模块 |

要验证桌面交互和共享逻辑，在仓库根目录运行 `cargo test --release --locked`。测试使用临时数据库和模拟联系人，不需要两台设备。更改共享模块时，也应按 Android 指南构建 APK，检查移动端调用是否兼容。

## 本机数据

Windows 默认将身份和聊天数据库保存在 `%LOCALAPPDATA%\Linyu`，下载文件位于其下的 `接收文件`。在设置中修改聊天目录会迁移数据库，不覆盖目标目录已有的数据库；修改下载目录只影响后续下载。群聊退出和清空记录都不会删除已下载文件。详见 [Windows 使用说明](docs/windows.md)。

## 许可

邻语自身代码以 [MIT 许可证](LICENSE) 发布。[第三方说明](docs/third-party.md) 列出了 CPUI 的上游版本、本地修改和随附字体的许可证。
