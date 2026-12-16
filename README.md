# 邻语 · Linyu

**简体中文** · [English](README.en.md)

**一个 8.98 MiB 的 EXE，让同一局域网里的电脑和手机直接聊天、传文件。** 在 Windows 上下载后双击，在通讯录里选人就能开聊。不用注册账号，不用部署服务器，也不用安装浏览器运行时。

**[下载 Windows x64 · v0.3.0](https://github.com/DeanshawnX/linyu/releases/download/v0.3.0/linyu.exe)** · [Android 构建指南](android/README.md) · [所有版本](https://github.com/DeanshawnX/linyu/releases)

![Windows 私聊界面：从左侧通讯录选择联系人，在右侧收发消息](docs/screenshots/chat.png)

## 轻在哪里？

- **Windows 是原生程序，不是套壳网页。** Rust 编译成机器码，CPUI 用 CPU 绘制聊天界面；窗口、中文输入法、剪贴板和文件选择框使用系统接口。没有 Electron、Chromium 或 WebView2，也不需要用户安装 Rust。
- **Android 同样不用 WebView。** 手机界面由 Java Activity 和 Android 原生控件组成，通过 JNI 调用与桌面端共用的 Rust 消息、附件和存储代码。一个 APK 包含 ARM64 和 x86_64 两套原生库。
- **长会话按页读，大文件分块传。** 桌面聊天记录存在 SQLite，每页显示 10 条，而不是打开会话就载入全部历史；附件传输用 512 KiB 缓冲块读写，不必把整份文件放进内存。

## 实测：包有多大，聊天窗口占多少内存？

| 测量对象 | 实测结果 |
| --- | ---: |
| Windows x64 · v0.3.0，Releases 中的单个 EXE | **8.98 MiB**（9,420,288 字节） |
| Android · v0.4.0，本地构建的双架构调试签名 APK | **2.78 MiB**（2,913,767 字节） |

以下测的是 **Windows v0.3.0 单个独立聊天窗口进程**。两次均打开默认 660 × 580 窗口，不收发文件；第二次在数据库中预置一万条中英混合短消息，只显示最近一页。

| 会话场景 | 工作集（驻留在 RAM） | 私有提交量 |
| --- | ---: | ---: |
| 空会话，1 位测试联系人 | **25.9 MiB** | 6.9 MiB |
| 同一联系人，10,000 条历史消息 | **28.4 MiB** | 9.4 MiB |

2026-12-02，Windows 11 专业版 x64（Build 26300），Intel Core Ultra 5 245。每个场景启动一个新进程，窗口出现后等待 5 秒，每秒采样一次，表中为 15 次采样的中位数。两个内存指标不能相加；结果不含另一个主窗口进程，也不代表传文件时的峰值。

要[复测内存](tools/measure-chat-memory.py)，在 Windows 的 Python 3 环境中安装 `psutil`，从仓库根目录运行 `python tools/measure-chat-memory.py EXE文件路径`。脚本会创建临时数据库，不读取个人聊天记录。

## 在局域网里能做什么？

| 场景 | 用法 |
| --- | --- |
| 两台设备第一次见面 | 连接同一可信 Wi-Fi 或有线局域网，在两端打开邻语。通讯录约每 6 秒自动发现在线设备，也可手动刷新。 |
| 私聊与群聊 | 点联系人即可私聊，Windows 上按 **Enter** 发送、**Shift + Enter** 换行；点「＋」选择至少两人建群。可改群名、邀请成员或退出。消息旁的勾表示对方客户端已保存，不代表已读。 |
| 电脑和手机互传文件 | 选择附件，对方点击下载。单文件上限 **1 GiB**；没有云端中转，下载完成前发送方须保持在线，且不要修改原文件。 |
| 找回之前的对话 | 在本机搜索聊天记录。Windows 可分别迁移数据库、设置接收目录；清空会话不会删除已下载文件。 |

**找不到设备？** 确认双方在同一广播网段，访客 Wi-Fi 没有开启客户端隔离。Windows 防火墙仅在可信专用网络放行邻语：发现和消息走 **UDP 42781**，附件走 **TCP 42781**。

**只在可信内网使用。** 默认通信为明文，设备身份未经验证。桌面可选口令并非经过审计的端到端加密；与 Android 互通时请将口令留空。不要将端口映射到公网。

## 哪些行为经过了测试？

Windows 发布模式下 **20 项自动化测试全部通过**。下面是其中直接影响聊天体验的场景：

| 场景 | 测试检查了什么 |
| --- | --- |
| 发消息与回执 | 从界面选择联系人、输入和发送中文；模拟对端收到原文。未收到回执不标为送达，重复消息不重复入库。 |
| 群聊 | 从界面建群，验证成员间消息分发、回执、退出后重新邀请，以及旧群信息不会覆盖新状态。 |
| 附件 | 本机回环传输 2 MiB 测试文件，逐字节核对接收内容；另测重名文件不覆盖、撤销后无法下载。 |
| 历史与存储 | 验证跨会话搜索、备份恢复、按会话清空，以及数据库迁移后重新打开。 |

## 构建与开发

**Windows：** 安装稳定版 Rust（x64 MSVC）、Visual Studio Build Tools 的「使用 C++ 的桌面开发」及 Windows SDK，再执行：

```powershell
git clone https://github.com/DeanshawnX/linyu.git
cd linyu
cargo run --release --locked      # 构建并启动桌面端
cargo test --release --locked     # 运行回归测试
```

只构建用 `cargo build --release --locked`，产物为 `target/release/linyu.exe`。更新前先退出旧版，否则再次启动只会唤回已有窗口。默认数据目录为 `%LOCALAPPDATA%\Linyu`，下载文件在其下的 `接收文件`。详见 [Windows 使用说明](docs/windows.md)。

**Android：** 支持 Android 7.0 及以上。在 Windows 上配置 JDK 21、SDK Platform 35、Build Tools 35.0.0、NDK 27，并安装 `aarch64-linux-android` 和 `x86_64-linux-android` 两个 Rust 目标后，运行 `./android/build.ps1`。详见 [Android 构建、签名与侧载](android/README.md)。

| 从哪里读代码 | 位置 |
| --- | --- |
| 共享协议、附件与存储 | `src/net.rs`、`src/net/`、`src/files.rs`、`src/storage.rs` |
| Windows 界面与系统集成 | `src/main.rs`、`src/glass.rs`、`src/platform.rs`、`src/tray.rs`、`src/instance.rs`、`src/ipc.rs` |
| Android 界面与 JNI | `android/java/`、`android/core/` |
| 原生渲染与资源 | `vendor/cpui/` 随库提供，无需子模块；`assets/`、`tools/` 包含桌面资源、生成及测试工具 |

邻语自身代码使用 [MIT 许可证](LICENSE)。CPUI 修改及随附字体的许可见[第三方说明](docs/third-party.md)。
