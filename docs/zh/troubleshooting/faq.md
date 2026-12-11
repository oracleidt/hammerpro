[文档](../README.md) > 故障排除 > 常见问题 | [English](../../en/troubleshooting/faq.md) | [Français](../../fr/troubleshooting/faq.md) | [Русский](../../ru/troubleshooting/faq.md)

<a id="faq"></a>
# 常见问题

最常见问题的简明解答，并附有更详细说明页面的链接。

<a id="general"></a>
## 常规

**什么是 Hammer Pro？** 一款面向 Source 引擎地图的关卡编辑器，首要针对 Garry's Mod 打造。它可以打开并保存标准的 `.vmf` 文件，使用 GPU 进行渲染，并通过自带的内置编译器编译地图。请参阅[安装](../getting-started/installation.md)。

**它是免费的吗？** 是的。Hammer Pro 是采用 MIT 许可证的免费开源软件（请参阅[LICENSE](../../../LICENSE)）。

**Hammer Pro 是由 Valve 或 Facepunch 制作的吗？** 不是。它与 Valve 或 Facepunch Studios 没有任何关联，也不包含或重新分发任何 Valve 代码或游戏内容。

**它会取代 Hammer 和 Hammer++ 吗？** 它能实现两者的所有功能并提供更多特性，但你无需二选一：同一个 `.vmf` 文件可以在这三款编辑器中打开，且 Hammer++ 的数据会完整保留。请参阅[VMF 兼容性](../getting-started/vmf-compatibility.md)。

**我可以为哪些游戏制作地图？** 首选 Garry's Mod。同时支持许多其他 Source 引擎游戏作为编译目标（《半衰期 2》及其章节、《反恐精英：起源》、《军团要塞 2》、《传送门》、《求生之路 2》、《黑山》等）。请参阅[目标游戏](../compiler/target-games.md)。

**支持哪些操作系统？** 支持 64 位 Windows 10 和 Windows 11，且需配备支持 Vulkan、DirectX 12 或 Metal 的 GPU。Linux 版本可从源码编译。

<a id="setup"></a>
## 配置与设置

**我需要 VBSP、VVIS 和 VRAD 吗？** 不需要。Hammer Pro 会自行编译地图。请参阅[编译器概述](../compiler/overview.md)。

**Hammer Pro 找不到 Garry's Mod。** 打开 **工具 > 选项... > 游戏**，然后点击**自动检测**或**浏览...**，选择包含 `garrysmod` 和 `bin` 的文件夹。请参阅[游戏设置](../getting-started/game-setup.md)。

**我是从 Hammer 转过来的：可以保留原来的快捷键吗？** 可以。在设置向导（**帮助 > 设置向导...**）或**设置 > 键盘**中选择 **Hammer** 或 **Hammer++** 即可。请参阅[快捷键](../features/keyboard-shortcuts.md)。

**如何在英语、法语、俄语和简体中文之间切换？** 随时通过**视图 > 语言**即可切换，整个界面会立即更新。在命令行中使用 `--lang en`、`--lang fr`、`--lang ru` 或 `--lang zh` 可在单次运行时强制指定语言。请参阅[主题与语言](../features/themes-languages.md)。

**我的设置保存在哪里？** 保存在 `%APPDATA%\HammerPro\settings.toml`。请参阅[文件与文件夹](../reference/files-and-folders.md)。

<a id="mapping"></a>
## 地图制作

**来自创意工坊或附加组件的纹理无法显示。** 在**设置 > 游戏**中勾选**挂载附加组件**和**挂载创意工坊下载内容**，然后点击**应用并重新加载内容**。

**我可以使用自己的 PNG 或 JPG 纹理吗？** 可以：在**设置 > 游戏 > 自定义纹理文件夹**中添加对应文件夹即可。图片会立即作为材质使用，并在编译时转换为 VTF + VMT。请参阅[自定义纹理文件夹](../features/custom-texture-folders.md)。

**可以同时打开多个地图吗？** 可以，每个地图都在各自的标签页中打开；它们之间甚至两个 Hammer Pro 窗口之间都可以复制和粘贴。请参阅[同时打开多个地图](../features/multiple-maps.md)。

**我不小心删掉了某些内容。** 按 `Ctrl+Z`。每次编辑都可撤销，默认最多支持 500 步。请参阅[撤销与历史记录](../features/undo-history.md)。

<a id="compiling-and-playing"></a>
## 编译与游玩测试

**如何测试我的地图？** 保存地图后按 `F9`：地图会开始编译，随后 Garry's Mod 会自动启动并加载该地图。请参阅[你的第一张地图](../getting-started/first-map.md)和[在 Garry's Mod 中编译并测试](../guides/compile-and-test-gmod.md)。

**我的地图发生了泄漏。** 沿着视图中绘制的泄漏路径查找，并用世界笔刷封堵缺口。请参阅[常见错误](common-errors.md)。

**玩家看到紫黑相间的棋盘格纹理。** 自定义内容未随地图一起打包发布。请参阅[常见错误](common-errors.md)和[构建并保存为内容包](../features/build-content-release.md)。

<a id="ai-apps"></a>
## AI 应用

**AI 助手可以编辑我的地图吗？** 可以，通过内置的 MCP 服务器实现（默认关闭，可通过每个窗口中的 **MCP** 状态胶囊按钮开启）。每次 AI 编辑都对应一个撤销步骤。请参阅[MCP 服务器](../reference/mcp-server.md)和[配合 AI 助手使用 Hammer Pro](../guides/mcp-with-ai-assistant.md)。

<a id="problems"></a>
## 常见故障

**Hammer Pro 崩溃了。** 你的修改通常已经保存：请参阅[崩溃与日志](crashes-and-logs.md)。

**编辑器运行缓慢。** 请参阅[编辑器性能](performance.md)。

**我的 Discord 状态没有显示我正在制作的地图。** 请参阅[Discord 状态未显示](discord-presence.md)。

**如何报告漏洞？** 请参阅[报告漏洞](reporting-bugs.md)。

<a id="related-pages"></a>
## 相关页面

- [常见错误](common-errors.md)
- [崩溃与日志](crashes-and-logs.md)
- [编辑器性能](performance.md)
- [报告漏洞](reporting-bugs.md)

---
[返回文档索引](../README.md)
