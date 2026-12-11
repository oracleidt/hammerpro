[文档](../README.md) > 参考 > MCP 服务器 | [English](../../en/reference/mcp-server.md) | [Français](../../fr/reference/mcp-server.md) | [Русский](../../ru/reference/mcp-server.md)

<a id="mcp-server"></a>
# MCP 服务器

Hammer Pro 内置了 MCP 服务器。MCP（Model Context Protocol，模型上下文协议）是 Claude Code、Claude Desktop、Codex 和 Gemini CLI 等 AI 应用调用工具的标准方式：借助它，AI 助手可以读取 Hammer Pro 中当前打开的地图、进行编辑、检查问题、编译地图，并对各视图截图以检查自己的工作成果。本页介绍配置方法与安全机制。有关所有工具及其参数的完整列表，请参阅 [MCP 工具参考](../../MCP.md)。

<a id="how-it-works"></a>
## 工作原理

```text
AI 应用 (Claude, Codex, Gemini)
    | 启动 "hammerpro.exe --mcp" 并通过 stdin 和 stdout 进行 MCP 通信
hammerpro --mcp                     桥接进程：无窗口
    | 127.0.0.1，随机端口，密钥令牌
开启了 MCP 的 Hammer Pro 窗口       对其当前显示的地图执行工具操作
```

- 每个 Hammer Pro 窗口都有**各自独立的服务器，默认处于关闭状态**。
- 安装完成后，AI 应用会自行启动 `hammerpro.exe --mcp`。该进程不会打开任何窗口，而是将工具调用转发给已开启 MCP 服务器的 Hammer Pro 窗口。
- 当没有任何窗口开启 MCP 时，AI 仍能看到这些工具，但每次调用都会提示你需要先打开 Hammer Pro 并开启 MCP。
- 工具调用在编辑器主线程的帧间隙运行，就像你亲自点击鼠标一样。桥接进程最多等待 150 秒以获取响应。
- 桥接进程支持 MCP 协议版本 2025-11-25、2025-06-18、2025-03-26 和 2024-11-05（基于 stdio 的 JSON-RPC 2.0）。

<a id="the-mcp-pill"></a>
## MCP 状态胶囊

在顶部栏的最右侧，状态胶囊会显示当前窗口服务器的状态：

| 状态胶囊 | 含义 |
|---|---|
| **MCP 关闭** | 当前窗口的服务器已关闭，未在监听。 |
| **MCP 开启 · 端口 · 客户端数** | 服务器已开启，显示其本地端口以及已连接的 AI 应用数量（**1 个客户端**、**2 个客户端**...）。 |

- **点击状态胶囊**可开启或关闭服务器。其悬停提示还会显示上次调用的工具名称以及总调用次数。
- 点击状态胶囊旁的**小箭头**（或右键点击状态胶囊，选择**安装到 AI 应用、设置与工具**）可打开 MCP 窗口。
- 相同的功能也可在**工具**菜单中找到：**MCP 服务器**（开启/关闭）、**在 Claude、Codex 和 Gemini 中安装 MCP** 以及 **MCP...**（打开 MCP 窗口）。

如果希望 Hammer Pro 启动时自动开启服务器，请打开设置窗口（**工具 > 选项...**，`Ctrl+,`），在 **MCP** 页面勾选 **Hammer Pro 启动时开启 MCP 服务器**。该选项默认关闭（对应设置键 `mcp.start_with_app`）。同一页面还提供**开启**/**关闭**按钮、**安装与设置...**（打开 MCP 窗口）以及**向 AI 应用公开的工具**列表。

<a id="the-mcp-window-hammer-pro-mcp"></a>
## MCP 窗口 (Hammer Pro MCP)

| 分区 | 包含内容 |
|---|---|
| **此窗口的服务器** | 当前状态（**关闭**，或**开启，本地端口 N，客户端数**）以及**开启**/**关闭**按钮。 |
| **AI 应用** | **安装到 Claude、Codex、Gemini** 按钮，下方按应用逐行显示其状态以及**安装**（或**更新**）、**验证**和**移除**按钮。 |
| **手动设置** | 一个可折叠分区，提供可直接粘贴的配置片段（已填入你实际的 `hammerpro.exe` 路径），每段均带有**复制**按钮。 |
| **MCP 文档** | 指向完整工具参考文档的链接。 |

应用行的可能状态包括：**尚未检查：点击“验证”**、**此计算机上未安装**、**已安装，未配置**、**已安装并已配置**、**已配置为另一个 Hammer Pro 副本 (...)：点击“更新”**，或 **错误：...**。

只有在你点击**安装**、**验证**或**移除**时，才会运行这些应用自身的命令行程序（例如 `claude` 命令）。仅打开 MCP 窗口只会读取它们的配置文件。

<a id="install-in-an-ai-app"></a>
## 安装到 AI 应用中

1. 点击开启状态胶囊（**MCP 关闭**变为**MCP 开启**）。
2. 打开 MCP 窗口（点击状态胶囊旁的箭头，或选择**工具 > 集成 > MCP...**）。
3. 点击**安装到 Claude、Codex、Gemini**。Hammer Pro 会按以下顺序自动将其添加到此计算机上检测到的每一个应用中：Claude Code、Claude Desktop、Codex、Gemini CLI，随后逐一进行验证。你也可以点击单个应用旁的**安装**按钮进行单独安装。
4. 重启相应的 AI 应用（或开启新会话），使其识别新添加的服务器。

每次安装会修改以下位置：

| 应用 | 修改内容 |
|---|---|
| Claude Code | 运行 `claude mcp add --scope user hammer-pro -- "<hammerpro.exe>" --mcp`，并通过 `claude mcp get hammer-pro` 进行验证。绝不会直接编辑 `~/.claude.json`。 |
| Claude Desktop | `%APPDATA%\Claude\claude_desktop_config.json`（或 Microsoft Store 版位于 `%LOCALAPPDATA%\Packages\Claude_*` 下）中的 `mcpServers`。 |
| Codex | `~/.codex/config.toml`（或 `%CODEX_HOME%` 下）中的 `[mcp_servers.hammer-pro]`。 |
| Gemini CLI | `~/.gemini/settings.json` 中的 `mcpServers`。 |

在首次修改之前，每个配置文件都会备份为 `<file>.hammerpro.bak`。写入操作通过临时文件完成，原文件中的其他内容（包括其他服务器配置以及 TOML 文件中的注释）均会被保留，写入后会重新读取文件内容进行校验。如果 JSON 文件中包含注释，则不会修改该文件，请手动添加配置项。

将 Hammer Pro 移动到了其他文件夹？打开 MCP 窗口，对应应用会显示**已配置为另一个 Hammer Pro 副本**。此时只需点击**更新**（或**安装到 Claude、Codex、Gemini**）。

<a id="manual-setup"></a>
## 手动设置

如果你更倾向于手动配置，或者自动安装无法编辑某个文件，可以自行添加服务器配置（MCP 窗口中显示的片段已自动替换为你的实际路径）：

Claude Code：

```bash
claude mcp add --scope user hammer-pro -- "C:\Program Files\Hammer Pro\hammerpro.exe" --mcp
```

Claude Desktop (`claude_desktop_config.json`) 与 Gemini CLI (`~/.gemini/settings.json`)：

```json
{
  "mcpServers": {
    "hammer-pro": {
      "command": "C:\\Program Files\\Hammer Pro\\hammerpro.exe",
      "args": ["--mcp"]
    }
  }
}
```

Codex (`~/.codex/config.toml`)：

```toml
[mcp_servers.hammer-pro]
command = 'C:\Program Files\Hammer Pro\hammerpro.exe'
args = ["--mcp"]
```

其他任何 MCP 应用：添加一个 stdio 服务器，命令为 `hammerpro.exe`，参数为 `--mcp`。

<a id="security"></a>
## 安全性

- **默认关闭**，按窗口独立控制。在你点击开启状态胶囊之前，不会监听任何端口。
- **仅限本地**：服务器仅监听 `127.0.0.1`，绝不对外网开放，并会拒绝任何非来自本机的连接。
- **密钥令牌**：服务器每次启动时都会生成一个 32 字节的随机令牌。每个连接在建立后必须先发送该令牌，否则连接会被立即关闭。令牌仅保存在你个人配置目录下的窗口实例记录 `%LOCALAPPDATA%\HammerPro\mcp\instances\<pid>.json` 中。当服务器停止或 Hammer Pro 关闭时，该记录会被移除；异常崩溃窗口的残留记录会被自动忽略并清理。
- **资源限制**：单条消息上限为 8 MB，每个窗口最多同时允许 8 个连接，且每次工具调用均设有超时限制。
- **零空闲开销**：服务器线程在有连接到达前会处于休眠状态（无轮询），因此开启了 MCP 但未连接任何 AI 应用的窗口不会消耗 CPU。在后台运行的耗时工具调用（例如批量导入、纹理转换）仅在完成时唤醒窗口，期间不会持续触发窗口重绘。
- **文件路径限制**：任何接受文件或文件夹路径的工具都会拒绝网络路径（UNC，`\\server\share`）以及设备路径（`\\?\`、`\\.\`、`CON`、`NUL`、`COM1`...），从而防止提示词中的路径诱使 Windows 向其他计算机发送你的凭据。相对路径严格限制在所属目录内（禁止使用 `..`），向地图旁写入内容的工具（着色器图表、纹理、图像、声音、颜色查找表）仅允许写入地图所在文件夹和自定义纹理文件夹。
- **未经请求不运行外部程序，不随意读写文件**：工具本身不会自行执行任何外部命令。地图仅允许以 `.vmf` 格式打开和保存；覆盖已存在的其他文件必须显式传入 `overwrite`。仅当 AI 明确请求时才会启动游戏。编译默认使用为当前游戏选定的编译器（默认为 Hammer Pro 内置编译器）；创建或修改会运行其他外部程序的编译器（`create_compiler`、带有步骤的 `set_compiler`）需要传入 `confirm: true`。请参阅[选择编译器](../compiler/compilers.md)。
- **二次确认**：`run_action` 可执行任意菜单命令，但少数敏感操作需要传入 `confirm: true`，且 AI 仅应在你明确要求执行该操作时才会传入：退出程序、关闭 MCP、在其他应用中安装 MCP、发布地图、启动或与游戏通信、调用游戏内置编译器编译、在另一个窗口中编辑实例、打开网页浏览器，以及会弹出文件对话框的命令。
- **设置限制**：`set_setting` 绝不会修改文件路径、文件夹、外部程序、命令行、游戏内容文件夹或 MCP 设置，这些项目只能由你自己在设置窗口中修改。添加或移除额外的 FGD 文件（仅限 `.fgd`）需要传入 `confirm: true`。
- UI 自动化工具（`ui_click`、`ui_key`、`ui_type`...）的作用范围仅限于 Hammer Pro 窗口内部。
- 自动化运行模式（`--script`）无论是否确认，绝不会启动游戏。

<a id="several-windows"></a>
## 多窗口场景

当同时打开多个 Hammer Pro 窗口时，桥接进程会自动选择你最后一次聚焦且开启了 MCP 的窗口，并在后续调用中持续绑定该窗口。AI 可以使用 `list_instances` 列出所有窗口，并使用 `use_instance` 切换目标窗口。若要在某个应用的配置中固定绑定特定窗口，可将 `HAMMERPRO_INSTANCE` 环境变量设置为该窗口的进程 ID。

<a id="undo"></a>
## 撤销

AI 所做的每一项修改在**编辑**菜单和撤销历史记录中都记为**单步撤销操作**，名称以“MCP:”开头，后接具体操作（例如 **MCP: apply material**）。按下 `Ctrl+Z` 即可像撤销你自己的编辑一样将其撤回。AI 本身也可以执行撤销与重做（`undo`、`redo`、`undo_steps`、`redo_steps`，或通过 `run_action` 调用 `undo` 和 `redo`）并读取历史记录（`get_history`）。在团队制图 (Team Mapping) 会话中，这些操作与 `Ctrl+Z` 和 `Ctrl+Y` 完全一致，都会通过会话的共享历史记录同步，每次调用对应一步操作，因此其他协作者也能实时看到变更。
<a id="tool-categories"></a>
## 工具分类

| 分类 | 工具涵盖的功能 |
|---|---|
| 帮助 | `get_capabilities`：按分类列出所有工具及调用示例。AI 将从此处开始。 |
| 地图 | `get_map_info`：文件信息、未保存的更改、对象计数、边界、选择集、撤销步数、内容与编译状态。 |
| 文件 | 打开 `.vmf` 文件，保存地图。 |
| 笔刷与对象 | 列出固体，创建笔刷（方块、楔形、圆柱、尖刺、球体、拱形、圆环、楼梯、螺旋楼梯、斜坡、柱子、门洞），应用材质，移动、旋转与删除。 |
| 实体 | 列出、读取、创建实体并设置其键值。 |
| 选择 | 读取、更改与清除选择集。 |
| 历史记录 | 撤销与重做。 |
| 剪贴板 | 读取对象的 VMF 文本并粘贴 VMF 文本。 |
| 资源 | 搜索材质、模型、声音与粒子，查看材质与模型信息及预览，编辑 VMT，导入图像，管理 UV 图层与纹理对齐。 |
| 着色器编辑器 | 基于节点的图像编辑器：节点与预设列表，创建、读取、编辑、检查、渲染 `.hpshader` 节点图并将其导出为 VTF 与 VMT 文件，以及打开编辑器窗口。参见[着色器编辑器](../features/shader-editor.md)。 |
| 地图健康检查 | 检查问题并修复、引擎限制检查、地图统计信息、隐藏面检测。 |
| 优化 | `optimize_map`、`analyze_visibility`、`suggest_func_detail`、`suggest_hint_brushes`、`show_visleaves`、`check_areaportals`、`suggest_areaportals`、`audit_lights`：分析可视叶 (Visleaf)、PVS、`func_detail`、提示笔刷 (Hint)、区域门 (`func_areaportal`) 与光照一致性，并提供修复方案。参见[优化地图](../guides/optimizing-a-map.md)。 |
| `func_detail` | `make_func_detail`、`select_detail_candidates`：在执行封闭性检查的前提下将笔刷转换为 `func_detail`，并选中候选笔刷。参见[func_detail](../features/func-detail.md)。 |
| 编译 | 使用预设进行编译并跟踪编译进度。 |
| 视图 | 相机控制、视图截图、四象限布局、3D 渲染模式、玩家视角、2D 缩放与平移。 |
| 操作 | 列出并执行所有菜单命令与快捷键操作。 |
| 设置 | 读取与修改设置和快捷键绑定。 |
| 界面自动化 | 窗口截图、界面描述以及在窗口内模拟鼠标与键盘输入。 |
| 窗口 | 列出所有 Hammer Pro 窗口并选择其中之一。 |
| 编辑 | 复制、阵列、变换、调整大小、翻转、吸附、对齐、裁剪、挖切 (Carve)、面轮廓挖切或挤出、边倒角（圆角、斜切、内凹圆角、内角填充）、抽壳 (Make Hollow)、合并、顶点编辑、基本几何体、房间、楼梯、提示 (Hint) 与无绘制 (Nodraw)、绑定为实体、面纹理（对齐、适配、环绕）、材质替换。 |
| 组与可见性 | 按类、名称、材质或框选进行选择，组、可见组 (Visgroup)、隐藏与孤立显示、隔离区 (Cordon)、显示颜色。 |
| 网格 | 网格模式、自定义网格（创建、编辑、删除、附加）。 |
| 置换 | 创建、销毁、绘制、雕刻笔触、噪点、缩放、Alpha 权重、标志、标签、细分、缝合。 |
| 实例与预置件 | `func_instance`、实例参数、折叠、预置件 (Prefab)、撒布、射线检测。 |
| 实体与 I/O | 实体类、键值 (Keyvalues)、生成标志 (Spawnflags)、输出、I/O 图、查找和替换文本、实体报告、目标名称。 |
| 编译与运行 | 所有编译选项、编译日志与统计信息、历史记录、泄漏、点文件 (Pointfile)、传送门、烘焙光照预览、启动游戏。 |
| 内容与发布 | 依赖关系报告、构建并保存为内容包、发布检查清单、创意工坊发布、地图资源收集、未使用文件清理。 |
| 文档 | 已打开地图的选项卡、新建地图、最近打开的地图、导入与导出、BSP 反编译器、导航网格 (Nav Mesh)、地图属性。 |
| BSP Sniffer | 启动、取消并跟踪 [BSP Sniffer](../features/bsp-sniffer.md) 的运行（状态、日志、报告），以及读取或修改其所有设置。需要启用 `authorized` 设置（仅应由用户手动开启）。 |
| 历史记录与剪贴板 | 撤销历史记录、多步撤销或重做、复制、剪切、粘贴、选择性粘贴。 |
| 覆盖层与贴花 | 列出与创建覆盖层和贴花。 |
| 路径 | 路径实体链。 |
| 道路 | 创建、读取、列出、编辑、删除与拆分[道路](../features/road-tool.md)，并通过喇叭口 (Flare) 将一条道路的末端连接到另一条道路的侧面。 |
| 天空盒 | 天空相机、预览、天空盒切换。 |
| 实体定义 | FGD 信息，添加、移除、重新加载与校验 FGD 文件。 |
| 游戏 | 列出受支持的游戏，读取与更改地图所属游戏。 |
| 诊断 | 崩溃文件夹中的崩溃报告（列出与读取单份报告）以及 Hammer Pro 自身日志的末尾行。参见[崩溃与日志](../troubleshooting/crashes-and-logs.md)。 |
| 工具选项 | 读取与修改各编辑工具的选项。 |
| 放置 | 基于真实网格测量的任意对象或模型的精确形状 (`get_object_shape`)、带尺寸标注的图形 (`render_shape`)、在任意物体上方、贴靠或紧邻处以真实接触方式放置 (`place_object`、`drop_to_surface`)、检查对象的放置状态 (`check_placement`)，以及查找悬空或陷入地面的对象 (`find_floating_objects`)。创建或移动道具和笔刷的工具在对象最终出现悬空、下陷或重叠时，会在返回结果中添加 `placement_note` 并指出修复方式（参见[基于真实形状的放置](../features/real-shape-placement.md#for-the-ai-mcp)）。 |

所有工具的完整列表及其说明和参数请参阅 [docs/MCP.md](../../MCP.md)（英文）。

<a id="related-pages"></a>
## 相关页面

- [配合 AI 助手使用 Hammer Pro](../guides/mcp-with-ai-assistant.md)
- [MCP 工具参考](../../MCP.md)
- [命令行](command-line.md)
- [脚本命令](script-commands.md)
- [设置参考](settings.md)
- [撤销与历史记录](../features/undo-history.md)

---
[返回文档索引](../README.md)
