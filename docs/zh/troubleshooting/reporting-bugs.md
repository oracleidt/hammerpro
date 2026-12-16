[文档](../README.md) > 故障排除 > 报告 Bug | [English](../../en/troubleshooting/reporting-bugs.md) | [Français](../../fr/troubleshooting/reporting-bugs.md) | [Русский](../../ru/troubleshooting/reporting-bugs.md)

<a id="reporting-bugs"></a>
# 报告 Bug

非常欢迎提交 Bug 报告。一份清晰的报告能让问题更快被复现：本页列出了需要包含的信息以及查找位置。

<a id="where-to-report"></a>
## 在哪里报告

**帮助 > 报告问题**会在浏览器中打开项目的 Issue 页面。请先查看是否已有相同问题的报告；如果有，请在现有报告中补充你的详细信息。

<a id="what-to-include"></a>
## 需要包含的内容

| 信息 | 查找位置 |
|---|---|
| Hammer Pro 版本 | **帮助 > 关于 Hammer Pro**（版本号和构建信息）。 |
| Windows 版本与显卡 | 日志文件中会列出显卡适配器及所使用的 API（"graphics adapter: ..."）。 |
| 你做了什么、预期结果、实际发生的情况 | 简短的编号步骤。请写明你使用的工具、菜单命令或按键。 |
| 地图文件 | 如可分享，请附上能复现该问题的 `.vmf` 文件（或专门制作的小型复现地图）。若是编译问题，请一并附上编译日志。 |
| 崩溃后的崩溃报告 | 下次启动时，**Hammer Pro 意外关闭**窗口会显示报告文件：**复制报告**会将报告文本复制到剪贴板以便粘贴到反馈消息中，**显示报告文件**会打开其所在文件夹（`%APPDATA%\HammerPro\crash\`）。 |
| 日志文件 | `%LOCALAPPDATA%\HammerPro\logs\hammerpro.log`（当前运行）和 `hammerpro.old.log`（上一次运行）。工作线程和显卡的错误信息会记录在日志以及控制台面板中。 |
| 相关设置文件 | `%APPDATA%\HammerPro\settings.toml`（其中包含你电脑上的路径；请删除不希望分享的内容）。 |

<a id="tips"></a>
## 提示

- **复制控制台内容。** 控制台面板（`` ` ``）有一个复制可见消息的按钮：请先筛选出警告和错误再复制。
- **使用默认设置复现。** 如果你修改过许多设置，请尝试在重命名 `settings.toml` 后重新测试（参见[崩溃与日志](crashes-and-logs.md)），并在报告中说明问题是否依然存在。
- **图形问题。** 请说明使用 `WGPU_BACKEND` 强制切换其他 API 后情况是否有变化，并附上一张截图。
- **编译问题。** 请说明你使用的预设（Draft、Normal、Final）和目标游戏，以及同一张地图使用 Valve 官方工具能否正常编译。
- **编辑器卡顿。** 请提供卡顿位置的帧率（**设置 > 常规 > 显示帧率**）以及 3D 视图信息（`O`）。
- **性能报告。** **帮助 > 复制性能报告**会复制一段简短的文本，包含版本号、显卡及其驱动、帧率上限、视图尺寸与渲染模式、地图大小以及最近几帧的耗时：在报告编辑器卡顿或 CPU/GPU 占用过高的问题时请将其粘贴进去（参见[编辑器性能](performance.md#measuring-first)）。
- **翻译问题。** 错误或缺失的法语文本也属于 Bug：请引用该文本并说明其出现的位置。

<a id="contributing-a-fix"></a>
## 贡献修复

如果你想亲自修复该 Bug，请参阅[参与贡献](../development/contributing.md)和[从源码构建](../development/building.md)。

<a id="related-pages"></a>
## 相关页面

- [崩溃与日志](crashes-and-logs.md)
- [常见错误](common-errors.md)
- [常见问题](faq.md)
- [参与贡献](../development/contributing.md)

---
[返回文档索引](../README.md)
