[文档](../README.md) > 开发 > 扩展 Hammer Pro | [English](../../en/development/extending.md) | [Français](../../fr/development/extending.md) | [Русский](../../ru/development/extending.md)

<a id="extending-hammer-pro"></a>
# 扩展 Hammer Pro

Hammer Pro 由多个功能包构建而成，这些功能包通过接入共享注册表来协同工作，而不是直接修改彼此的文件。本页简要列出了这些扩展点。包含每个钩子（Hook）完整代码的详细开发者指南请参阅 [docs/EXTENDING.md](../../EXTENDING.md)（英文版，面向贡献者编写）。

<a id="the-rule"></a>
## 规则

在属于你自己的文件中进行开发。当宿主文件属于另一个功能包时，应通过钩子接入。每个功能包都有一个用于文件名的键名：shell、selection (1)、brush (2)、workflow (3)、instances (4)、visibility (5)、helpers (6)、mesh (7)、entities (8)、render (9)、lighting (10)、placement (11)、compile (12)、startup (13)、launch (14)、content (15)、health (16)、lab (17) 和 mcp。

<a id="extension-points"></a>
## 扩展点

| 扩展点 | 用途 | 位置 |
| --- | --- | --- |
| 操作 | 所有命令（菜单、工具栏、快捷键、命令面板、`F1` 参考、键盘设置、脚本、MCP）。每个功能包在单个文件中使用 `action_list!` 声明一个枚举：包含 id、菜单、菜单组、默认快捷键和状态。 | `crates/hp-app/src/actions/<package>.rs` |
| 菜单 | 操作在菜单或子菜单（`MenuGroup`）中的位置，按分区与顺序排列。 | `crates/hp-app/src/actions/groups.rs` |
| 分发 | 执行操作的代码。 | `crates/hammerpro/src/dispatch/<package>.rs` |
| 设置 | 每个功能包对应一个结构体，作为独立的 TOML 表存储，且每个字段均带有默认值。 | `crates/hp-app/src/settings/<package>.rs` |
| 设置页面 | 设置窗口中的各个页面。 | `crates/hp-ui-shell/src/settings_dialog/<package>.rs` |
| 状态栏 | 状态栏的各个分段。 | `crates/hp-ui-shell/src/status/` |
| 附属数据（Sidecar） | 存储在 VMF 外部的单张地图专属数据。 | `crates/hp-app/src/sidecar.rs` |
| 叠加层 | 视口在场景上方绘制的几何图形。 | `crates/hp-ui-viewports/src/layers/` |
| 场景生成器 | 添加到渲染场景中的对象。 | 见 EXTENDING.md |
| 工具钩子与拾取 | 工具对输入的响应以及在视口中的拾取逻辑。 | 见 EXTENDING.md |
| 编辑器扩展 | 额外的 VMF 数据块（Hammer++ 的 `*_plus` 数据块即通过此方式保留）。 | `crates/hp-editor` |
| 编译与启动 | 编译管线的各个步骤以及启动参数。 | `crates/hp-compile`, `crates/hp-ui-mapping/src/compile/` |
| 翻译 | 所有 UI 文本，作为 `TR` 表中的 `(key, English, French)` 行。 | 各个 crate |
| 存储条目 | Hammer Pro 写入的每个缓存、输出或临时文件夹，由“设置 > 存储”和 MCP 列出并清理。 | `crates/hp-app/src/storage/locations.rs` (`TABLE`) |
| MCP 工具 | MCP 服务器的语义工具。所有操作和设置均已可通过 `run_action` 和 `set_setting` 访问。 | `crates/hammerpro/src/dispatch/mcp/tools_<area>.rs` |

<a id="translations"></a>
## 翻译

所有面向用户的文本均需经过 i18n 层，并提供英文和法文文本。键名以功能区域作为前缀（如 `shell.`、`tex.`、`disp.` 等），且必须在所有 crate 中保持唯一。翻译表检查（lint）会拒绝空文本、重复键名以及长破折号（em dash）或短破折号（en dash）字符。法文在 `:`、`?` 和 `!` 之前需保留一个空格。添加新语言需要在 `hp_app::i18n::Lang` 中添加一个新的变体，并在翻译表中增加对应的一列。

<a id="look-and-colors"></a>
## 外观与色彩

界面采用黑白配色：所有 UI 颜色均来自 `hp_app::theme` 令牌。彩色仅保留给内容区域（视口、缩略图、实体颜色）。用于表达数据含义的颜色（着色器节点分类与引脚类型、色彩分级中的 R、G、B 通道、地形网格）存放在 `crates/hp-app/src/data_colors.rs` 中，这是主题测试唯一允许包含彩色定义的文件。

<a id="adding-an-mcp-tool"></a>
## 添加 MCP 工具

1. 在对应区域文件 `crates/hammerpro/src/dispatch/mcp/tools_<area>.rs` 的 `SPECS` 中描述该工具。
2. 在该文件的 `run` 中实现该工具，所有修改必须封装在名为 "MCP: <tool>" 的单个撤销步骤中。
3. 将撤销标签 `shell.undo.mcp_<tool>` 添加到 `crates/hp-app/src/actions/mcp.rs`。
4. 运行 `HP_UPDATE_MCP_DOCS=1 cargo test -p hammerpro docs_list_every_tool` 以重新生成 `docs/MCP.md` 中的工具列表。

<a id="note"></a>
## 说明

[docs/EXTENDING.md](../../EXTENDING.md) 是在各个功能包开发期间编写的：其中的表格仍将部分操作标注为“Planned（计划中）”。在 1.0.2 版本中，该文档列出的所有操作均已正式发布（参见[操作与快捷键](../reference/actions-shortcuts.md)）。

<a id="related-pages"></a>
## 相关页面

- [架构](architecture.md)
- [从源码构建](building.md)
- [参与贡献](contributing.md)
- [MCP 工具参考](../../MCP.md)

---
[返回文档目录](../README.md)
