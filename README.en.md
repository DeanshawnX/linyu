# Linyu · 邻语

[简体中文](README.md) · **English**

**An 8.98 MiB Windows executable for messaging and file sharing between PCs and Android phones on the same LAN.** Open Linyu on both devices and pick a contact. No account, server setup or browser runtime is required.

**[Download for Windows x64 · v0.3.0](https://github.com/DeanshawnX/linyu/releases/download/v0.3.0/linyu.exe)** · [Build for Android](#build-and-development) · [All releases](https://github.com/DeanshawnX/linyu/releases)

![Windows desktop client with the contact list on the left and a direct conversation on the right](docs/screenshots/chat.png)

## What keeps it small?

- **A native Windows application, not a web page in a desktop shell.** Rust compiles to machine code. CPUI draws the chat UI on the CPU and uses system interfaces for windows, input methods, the clipboard and file dialogs. No Electron, Chromium, WebView2 or Rust installation is needed to run it.
- **Native Android controls, too.** A Java Activity builds the UI with Android widgets. JNI connects it to the same Rust messaging, attachment and storage code used on Windows. One APK contains both ARM64 and x86_64 native libraries.
- **Read a page, not the entire conversation.** The desktop client shows ten SQLite messages per page. File transfers use 512 KiB chunks rather than buffering the whole attachment in memory.

## Measured footprint

| Artifact | Measured file size |
| --- | ---: |
| Windows x64 v0.3.0 · standalone EXE from Releases | **8.98 MiB** (9,420,288 bytes) |
| Android v0.4.0 · locally built, debug-signed APK with both ABIs | **2.78 MiB** (2,913,767 bytes) |

These measurements cover **one detached chat window process** from the Windows v0.3.0 release. Both runs used the default 660 × 580 window with no file transfers. The second database held 10,000 short Chinese/English messages; the window displayed the most recent page.

| Conversation | Working set (resident RAM) | Private bytes (committed) |
| --- | ---: | ---: |
| One test contact, no messages | **25.9 MiB** | 6.9 MiB |
| Same contact, 10,000 stored messages | **28.4 MiB** | 9.4 MiB |

Measured on December 2, 2026, on Windows 11 Pro x64 (build 26300), Intel Core Ultra 5 245. Each scenario started a fresh process. After the window appeared, we waited five seconds and took 15 samples one second apart; the table reports the median. The two counters are not additive. These figures exclude the separate main-window process and do not measure peak memory during transfers.

To [reproduce the memory test](tools/measure-chat-memory.py), install `psutil` in a Python 3 environment on Windows and run `python tools/measure-chat-memory.py PATH_TO_EXE` from the repository root. The script creates its own temporary chat database.

## On your LAN

| Task | How it works |
| --- | --- |
| Find another device | Open Linyu on both devices on the same trusted Wi-Fi or wired LAN. Peers announce themselves about every six seconds; refresh manually if needed. |
| Chat directly or in a group | Select a contact for a direct message. On Windows, **Enter** sends and **Shift + Enter** inserts a line break. Select **＋** and at least two contacts to start a group. Rename it, invite others or leave. A check mark means the receiving client saved the message, not that someone read it. |
| Send a file between phone and PC | Select a file; the recipient clicks to download. The limit is **1 GiB per file**. There is no cloud relay: keep the sender online and the source file unchanged until the download finishes. |
| Find an earlier conversation | Search local history. On Windows you can move the chat database and choose a separate download folder. Clearing a chat does not delete downloaded files. |

**Can't see the other device?** Make sure both devices are on the same broadcast segment and guest Wi-Fi client isolation is off. On Windows, allow Linyu on trusted private networks: **UDP 42781** for discovery and messages, **TCP 42781** for attachments.

**Use a trusted LAN.** Traffic is plaintext by default and device identities are not verified. The optional desktop passphrase is not audited end-to-end encryption; leave it empty when chatting with Android. Do not forward these ports to the internet.

## Tested behavior

**All 20 automated tests passed** in the Windows release profile. Here is what the suite checks in practice:

| Scenario | What the tests verify |
| --- | --- |
| Messages and receipts | Select a contact, type Chinese text and send it through the UI. A simulated peer receives the original text. Missing receipts are not marked as delivery; duplicate messages are not stored twice. |
| Groups | Create a group through the UI; check fan-out, receipts, reinviting a member and rejecting stale group state. |
| Attachments | Send a 2 MiB fixture over loopback and compare the received bytes. Separate tests cover filename collisions and revoked downloads. |
| History and storage | Search across chats, restore a backup, clear one conversation and reopen a migrated database. |

## Build and development

**Windows:** Install stable Rust (x64 MSVC), Visual Studio Build Tools with **Desktop development with C++**, and the Windows SDK. Then run:

```powershell
git clone https://github.com/DeanshawnX/linyu.git
cd linyu
cargo run --release --locked      # Build and launch the desktop client
cargo test --release --locked     # Run the regression suite
```

To build without launching, use `cargo build --release --locked`. The executable is `target/release/linyu.exe`. Quit the old version before upgrading; launching a second instance brings the existing window forward. By default, Windows stores its database under `%LOCALAPPDATA%\Linyu` and downloads under `接收文件` inside it. See the [Windows usage guide (Chinese)](docs/windows.md).

**Android:** Requires Android 7.0 or later. On a Windows build host, configure JDK 21, SDK Platform 35, Build Tools 35.0.0 and NDK 27. Run `rustup target add aarch64-linux-android x86_64-linux-android`, then `./android/build.ps1`. With an Android SDK debug keystore in place, this produces `android/build/out/Linyu-0.4.0-android.apk` for sideloading. See the [Android build and signing guide (Chinese)](android/README.md).

| Area | Source |
| --- | --- |
| Shared protocol, transfers and storage | `src/net.rs`, `src/net/`, `src/files.rs`, `src/storage.rs` |
| Windows UI and system integration | `src/main.rs`, `src/glass.rs`, `src/platform.rs`, `src/tray.rs`, `src/instance.rs`, `src/ipc.rs` |
| Android UI and JNI bridge | `android/java/`, `android/core/` |
| Native rendering and assets | `vendor/cpui/` is included; no submodule setup is required. Desktop assets, generators and test tools live in `assets/` and `tools/`. |

Linyu's own code is [MIT-licensed](LICENSE). See [third-party notices](docs/third-party.md) for the CPUI modifications and bundled font licenses.
