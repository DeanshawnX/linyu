# 第三方代码与资源

桌面端使用 [DEEIX-AI/CPUI](https://github.com/DEEIX-AI/cpui)，基于提交 `9e48a344b296f4161f37273ce8e3b17b415284a5`（清单版本 0.1.2）。仓库内的副本包含邻语使用的窗口唤醒、输入框回车提交、无边框输入和控件交互等修改，不能直接用同版本上游包替换。

- 框架与渲染器：[Apache-2.0](../vendor/cpui/LICENSE)、[版权与来源声明](../vendor/cpui/NOTICE)、[商标说明](../vendor/cpui/TRADEMARKS.md)。
- 字体：Inter、Geist Mono 和 Noto Sans 子集；各字体的许可文本随文件保存在 [assets/fonts](../vendor/cpui/assets/fonts/)。
- 其余 Cargo 依赖由两端各自的 `Cargo.lock` 固定，遵循各包自身的许可证。

邻语的桌面图标与背景可用 `tools/glass.py` 重建（Python、NumPy、Pillow）；开源版提示音可用 `tools/chime.ps1` 合成（FFmpeg）。普通构建直接使用仓库中的资源。
