[文档](../README.md) > 指南 > 配合 AI 助手使用 Hammer Pro | [English](../../en/guides/mcp-with-ai-assistant.md) | [Français](../../fr/guides/mcp-with-ai-assistant.md) | [Русский](../../ru/guides/mcp-with-ai-assistant.md)

<a id="use-hammer-pro-with-an-ai-assistant"></a>
# 配合 AI 助手使用 Hammer Pro

Hammer Pro 内置的 MCP 服务器可让 AI 助手（Claude Code、Claude Desktop、Codex、Gemini CLI 或任何 MCP 应用）读取并编辑 Hammer Pro 窗口中打开的地图：搭建房间、放置实体、修复问题、编译，并查看视图截图以检查其成果。本指南将介绍如何配置并与之协作。配置详情与安全性说明请参阅 [MCP 服务器](../reference/mcp-server.md)。

<a id="step-1-switch-the-server-on"></a>
## 第 1 步：开启服务器

在顶部栏的最右侧，点击 **MCP 关闭**（MCP off）胶囊按钮。它会变为 **MCP 开启 · 端口 · 客户端**，表示当前窗口的服务器正在运行。该功能在每个窗口中默认关闭；若希望每次启动时自动开启，请在设置（**工具 > 选项...**）的 **MCP** 页面勾选 **启动 Hammer Pro 时启动 MCP 服务器**。

<a id="step-2-install-hammer-pro-in-your-ai-app"></a>
## 第 2 步：在 AI 应用中安装 Hammer Pro

1. 点击胶囊按钮旁的小箭头（或选择 **工具 > 集成 > MCP...**）打开 MCP 窗口。
2. 点击 **安装到 Claude、Codex、Gemini**。Hammer Pro 会自动将其添加到它找到的所有受支持应用中，然后逐一检查。配置成功后，对应应用行末尾会显示 **已安装并配置**。
3. 重启 AI 应用或开启一个新会话，使其识别到 `hammer-pro` 服务器。

每台电脑只需执行一次此操作（仅当您将 Hammer Pro 移动到其他文件夹时才需再次操作：点击 **更新** 即可）。对于不在列表中的应用，请使用 **手动配置** 部分：添加 stdio 服务器，命令设为 `hammerpro.exe`，参数设为 `--mcp`。

<a id="step-3-ask-for-something"></a>
## 第 3 步：下达指令

在 Hammer Pro 中打开您的地图，确认胶囊按钮显示 **MCP 开启**，然后用自然语言与助手对话即可。例如：

- “查看我的 Hammer Pro 地图并描述一下里面的内容。”
- “用 `dev/dev_measuregeneric01b` 添加一个 512 x 512 的地板、四面高 128 的墙，并在中间放一盏灯。”
- “在房间里放置一个 `info_player_start`，并检查地图是否有问题。”
- “将北侧建筑的楼梯改造成每级 8 单位高的台阶。”
- “找出所有使用了缺失材质的面，并将它们替换为 `concrete/concretefloor001a`。”
- “使用 Draft 预设编译，并告诉我是否存在泄漏。”

助手会先调用 `get_capabilities` 和 `get_map_info`，再使用所需的工具，并可以通过视图截图（`screenshot_view`）或整个窗口的截图（`screenshot_window`）来检查结果。

<a id="step-4-review-and-undo"></a>
## 第 4 步：审阅与撤销

- 助手所做的每一项修改都是 **单个撤销步骤**，名称以“MCP:”开头并附上所执行的操作（例如 **MCP: 应用材质**）。您可以像撤销自己的编辑一样按 `Ctrl+Z` 撤回；撤销历史记录会显示所有这些操作。
- 除非您手动保存，或您要求助手保存，否则地图不会自动保存。自动保存仍按常规方式工作。
- 助手操作时您可以直接观察视图：工具调用会在编辑器的两帧之间运行，就像您自己的点击操作一样。

<a id="what-the-assistant-may-and-may-not-do"></a>
## 助手的权限与限制

- 它只能访问胶囊按钮处于 **MCP 开启** 状态的窗口，且仅限本机访问（本地地址与密钥令牌）。
- 它不会自行运行任何程序，且仅能打开或保存 `.vmf` 地图。替换其他现有文件需要明确指定覆写。仅当您主动要求并确认后，它才能创建或修改会运行其他程序的编译器配置。
- 敏感命令（退出程序、关闭 MCP、在其他应用中安装 MCP、发布、启动游戏、文件对话框等）均需确认，且助手仅应在您明确要求执行该操作时才会通过确认。
- 它无法更改文件路径、程序、命令行、游戏内容文件夹或 MCP 设置：这些操作必须由您在设置窗口中完成。

<a id="several-hammer-pro-windows"></a>
## 多个 Hammer Pro 窗口

当打开多个窗口时，助手会使用您最后聚焦的、且已开启 MCP 的窗口。您可以让它“列出所有 Hammer Pro 窗口”并“使用打开了 gm_city 的那个窗口”（对应工具 `list_instances` 和 `use_instance`）。在同一个窗口内，它还可以切换不同的已打开地图标签页（`list_tabs`、`switch_tab`）。

<a id="placing-props-and-objects-precisely"></a>
## 精确放置模型道具与物体

助手无需通过包围盒去猜测尺寸。只需让它放置物体，它就会使用能够测量一切真实几何体尺寸的放置工具，包括经过角度和缩放变换后的模型网格、笔刷、置换表面、覆盖层、实例以及编组。

- “把沙发靠着客厅的北墙放在地板上。”助手会测量沙发（`get_object_shape`：真实尺寸、原点高出底部的距离），然后将其紧贴墙面并落在地板上（先用带 `against` 的 `place_object`，再执行 `drop`）。
- “把木桶放到桌子上。”它会使用带 `on` 的 `place_object`：木桶的最低点会精准落在桌面顶部，没有缝隙也不会穿模重叠。
- “把汽车停在山坡上。”汽车会稳稳落在真实的置换表面上，而不是落在底下的笔刷上。
- “找出这条街上所有悬空或陷入地下的物体并修复它们。”`find_floating_objects` 会依据真实网格检查每一个模型道具，保留贴在墙上的壁灯和标牌，并在单个撤销步骤内将其他物体放落或抬起。

`render_shape` 能为助手提供模型或区域的多角度视图并标注尺寸，而 `check_placement` 则能告知每个物体是平稳放置、悬空、陷入地下还是与其他物体相交。完整指南请参阅 [docs/MCP.md](../../MCP.md#place-things-precisely)。

<a id="optimizing-what-the-assistant-built"></a>
## 优化助手搭建的内容

可以让助手在最后运行 `optimize_map`：它会在后台编译可见性，列出尚未优化的部分（可视叶、`func_detail`、提示笔刷、区域门、灯光），并在使用 `apply: "safe"` 时以单个撤销步骤修复安全可改的部分，同时报告优化前后的可视叶和 PVS 数量。请参阅 [优化地图](optimizing-a-map.md)。

<a id="tips"></a>
## 使用技巧

- 尽量给出具体信息：以单位计的尺寸、材质名称、实体类名。助手也可以自行搜索这些内容（`search_materials`、`search_models`、`list_entity_classes`）。
- 让它自查结果：“截一张 3D 视图的图”、“运行检查问题”。
- 进行大范围改动前先保存，或分步让它执行，这样每一步都便于撤销。
- 对于没有专用工具的功能，助手同样可以调用所有菜单命令和设置（`run_action`、`set_setting`），甚至直接操作界面本身（`describe_ui`、`ui_click` 等）。

<a id="faq"></a>
## 常见问题

**助手提示没有开启 MCP 的 Hammer Pro 窗口。** 请在您想要使用的 Hammer Pro 窗口中点击 MCP 胶囊按钮将其开启。

**AI 应用中没有列出 hammer-pro 工具。** 安装完成后请重启应用或开启一个新会话。也可以在 MCP 窗口中，点击对应应用行上的 **验证** 按钮。

**它能编译并启动游戏吗？** 当您要求编译时，它会使用为当前游戏选定的编译器（默认使用 Hammer Pro 自带编译器），也可按您的要求选择或配置其他编译器（Valve 工具或您自己的编译器）。它仅在您明确要求时才会启动游戏，绝不会在自动化流程中自行启动。

<a id="related-pages"></a>
## 相关页面

- [MCP 服务器](../reference/mcp-server.md)
- [MCP 工具参考](../../MCP.md)
- [撤销与历史记录](../features/undo-history.md)
- [检查问题](../features/check-problems.md)
- [在 Garry's Mod 中编译并测试](compile-and-test-gmod.md)

---
[返回文档索引](../README.md)
