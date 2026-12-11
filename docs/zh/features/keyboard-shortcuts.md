[文档](../README.md) > 功能 > 快捷键 | [English](../../en/features/keyboard-shortcuts.md) | [Français](../../fr/features/keyboard-shortcuts.md) | [Русский](../../ru/features/keyboard-shortcuts.md)

<a id="keyboard-shortcuts"></a>
# 快捷键

Hammer Pro 的每条命令都可以设置快捷键。默认快捷键来自所选的快捷键方案（Hammer Pro、Hammer 或 Hammer++，让你的手指保留原有的操作习惯），你也可以在**设置 > 键盘**中修改任意快捷键。按 `F1` 可查看所有快捷键。

包含所有操作及其默认快捷键和各预设差异的完整列表，请参阅[操作与快捷键](../reference/actions-shortcuts.md)。

<a id="the-shortcut-reference-f1"></a>
## 快捷键参考 (F1)

**帮助 > 快捷键**（`F1`）会打开一个窗口，按菜单（文件、编辑、地图、视图、工具、窗口、帮助）列出每项操作及其快捷键，以及预设附带的额外快捷键（显示为 *以及 ...*）。没有绑定快捷键的操作会显示 `-`。

- **搜索操作或快捷键**可按操作名称（英文或界面语言）、操作 ID 或快捷键过滤列表（`ctrl+shift+s` 可找到“另存为”；法语键名也同样适用）。
- 列表末尾会显示当前相机方案对应的**视口控制**（鼠标按键、飞行按键、滚轮、网格按键、点击和拉伸控制柄）。请参阅[相机与导航](camera-navigation.md)。
- **自定义...** 会打开**设置 > 键盘**。

<a id="settings--keyboard"></a>
## 设置 > 键盘

可通过**工具 > 选项...**（`Ctrl+,`）的**键盘**页面打开，或点击 F1 窗口中的**自定义...**打开。

| 控件 | 作用 |
| --- | --- |
| **快捷键方案** | 选择默认快捷键的来源：**Hammer Pro**、**Hammer** 或 **Hammer++**。选择后会弹出确认提示（*是否使用 X 快捷键？你已修改的快捷键将保留。*），提供**使用这些快捷键**和**取消**按钮。 |
| **搜索操作或快捷键** | 过滤操作列表，与 F1 窗口中的搜索框相同。 |
| **重置所有快捷键** | 恢复当前方案的所有默认快捷键（你所做的修改将被丢弃）。 |
| 冲突提示行 | *多个操作共用的快捷键：N*，当存在冲突时会以橙色显示。 |

下方按菜单分组列出各项操作。每一行包含：

- 操作名称（当你修改过它的快捷键时显示为粗体；预设的额外快捷键紧随其后；将鼠标悬停在上面可查看操作 ID）；
- 快捷键按钮：点击该按钮，然后按下新的组合键（**请按下组合键...**）；按 `Esc` 可取消并保留原快捷键。已被其他操作占用的快捷键会显示为红色，鼠标悬停提示会显示 *同时用于：...*；
- **移除快捷键**（叉号）：该操作不再绑定快捷键；
- **恢复默认快捷键**（箭头）：恢复为当前方案的默认快捷键。

修改会立即生效并自动保存。

<a id="recording-rules"></a>
### 录制规则

- 按住 Ctrl、Shift 或 Alt 时会显示修饰键（`Ctrl+Shift+...`）；只有按下完成组合的按键时，快捷键才会被录制。
- `Esc`、`Tab` 和 `Enter` 不能单独录制（必须配合修饰键使用）。
- 数字键按物理键位录制，因此 `Alt+4` 在 AZERTY 键盘上同样有效（即使该键在该键盘上输入的是撇号）。
- `Ctrl+C`、`Ctrl+X` 和 `Ctrl+V` 可以像其他任何快捷键一样被录制。
- 在录制时按下已经是某个操作快捷键的按键，不会运行该操作。

<a id="shortcut-sets"></a>
## 快捷键方案

| 方案 | 适用人群 | 默认设置 |
| --- | --- | --- |
| **Hammer Pro** | 默认方案。 | Hammer Pro 快捷键，外加两个不会产生冲突的额外 Hammer 按键：`Shift+Q` 也可清除选择，`Shift+R` 也可显示或隐藏网格。 |
| **Hammer** | Valve Hammer 用户（Garry's Mod 与 Source SDK 版本）。 | Hammer Pro 快捷键，但有以下差异（见下表）。 |
| **Hammer++** | Hammer++ 用户。 | Hammer 按键加上以下 Hammer++ 快捷键。 |

**Hammer** 方案与 Hammer Pro 的差异：

| 操作 | Hammer Pro | Hammer |
| --- | --- | --- |
| 显示网格 | `Shift+G` | `Shift+R` |
| 全选 | `Ctrl+A` | `Ctrl+Shift+A` |
| 清除选择 | `Ctrl+Shift+A` | `Shift+Q` |
| 重置视图分割 | 无 | `Ctrl+A` |
| 垂直翻转 | 无 | `Ctrl+I` |
| 反选 | `Ctrl+I` | `Ctrl+Shift+I` |
| 在实体中查找和替换... | `Ctrl+Alt+R` | `Ctrl+Shift+R` |
| 查找和替换纹理... | `Ctrl+Shift+R` | 无 |
| 编译并运行... | `Ctrl+F9` | `F9` |
| 立即编译 | `F9` | `Ctrl+F9` |

**Hammer++** 方案额外增加：

| 操作 | Hammer++ |
| --- | --- |
| 模型浏览器 | `Shift+F10` |
| 粒子浏览器 | `Shift+F11` |
| 声音浏览器 | `Shift+F12` |
| 显示工具纹理 | `Ctrl+Shift+F2` |
| 显示编辑器对象 | `Alt+O` |
| 循环切换 3D 编辑模式（操纵器、包围盒、无） | `X` |

切换方案不会触及你自己修改过的快捷键：它们会保留在任何方案之上。相机控制（鼠标与飞行按键）是单独选择的，位于**设置 > 视口**中的**相机控制**（参阅[相机与导航](camera-navigation.md)）。首次运行向导会根据你此前使用的编辑器同时设置这两项（可通过**帮助 > 设置向导...**重新打开）。

<a id="i-e-and-the-digit-keys-inset-extrude-and-the-pick-element"></a>
### I、E 与数字键：内嵌、挤出与拾取元素

当鼠标指针位于 3D 视图中时，按 `I` 会对选中的面（或未选中任何面时对鼠标指针下的面）启动交互式内嵌，按 `E` 会启动交互式挤出（请参阅[挤出工具](extrude-tool.md#interactive-inset-i)）。`E` 对应的操作是 `extrude_interactive`；`Alt+Shift+E`（`extrude_along_normal`）会沿各个面的法线方向启动挤出，运行期间按 `Tab` 可更改方向（各自法线、平均法线、坐标轴），按 `X`、`Y`、`Z` 可选择坐标轴，按 `G` 可在新建笔刷与扩展原笔刷之间切换；选择工具保留 `E` 用于缩放选中对象，除非当前选中了面。使用选择工具时，数字键 `1`、`2`、`3` 和 `4` 分别用于拾取顶点、边、面或对象（[拾取](selection-tool.md#selecting-faces-edges-or-vertices-pick)）。在内嵌或挤出运行期间：`Ctrl` 强制对齐网格，`Alt` 释放内嵌网格限制或将挤出切换到备用网格，`Enter` 或点击左键应用，`Escape` 或右键点击取消。

<a id="ctrlb-snap-to-grid-and-bevel"></a>
### Ctrl+B：对齐网格与倒角

`Ctrl+B` 在所有方案中都是**将选择对齐到网格**，在选择工具和顶点工具中也同样如此。在[倒角工具](bevel-tool.md)中，它会从光标下的边开始倒角。若要在选择工具或顶点工具中执行倒角，只需在 3D 视图中将光标指向目标边，然后按下 `Shift+J`（倒角工具）：倒角会立即从该边开始。

<a id="where-shortcuts-are-stored"></a>
## 快捷键的存储位置

在 settings.toml 中：

```toml
[workflow]
keymap_preset = "Hammer"        # "HammerPro", "Hammer" or "HammerPlusPlus"

[keybindings]
save_map = "Ctrl+S"             # action id = shortcut
show_console = ""               # empty: no shortcut
```

只有你修改过的快捷键才会写入 `[keybindings]`。各操作 ID 列于[操作与快捷键](../reference/actions-shortcuts.md)。

<a id="when-shortcuts-do-not-fire"></a>
## 快捷键何时不会触发

当你在文本输入框中输入时，当菜单、弹出窗口或模态对话框打开时，当使用键盘控制 3D 相机飞行时，或者正在录制快捷键时，地图快捷键都不会运行。在你用 `Tab` 将焦点移动到按钮或列表后，普通按键（字母、数字、Delete、方向键、Enter、空格）归界面所有，因此在离开属性输入框后按 `Delete` 或 `H` 绝不会删除或隐藏你正在编辑的对象。带有 Ctrl 或 Alt 的快捷键以及功能键仍然有效。

在 2D 或 3D 视图中点击或拖动总是会将键盘交还给地图。不再可见的文本输入框（滚出其所在窗口或面板，或者其窗口被移出屏幕）会在两帧后自动释放键盘，这样遗留在隐藏输入框中的光标就再也不会吞掉 `Delete`、方向键或 `Ctrl+G`。当你在 3D 视图中按住鼠标按键期间 Hammer Pro 失去焦点（例如按 Alt+Tab 切换到语音聊天或弹出通知）时，飞行模式会立即结束：因为编辑器看不到按键释放事件，过去视图会一直占用键盘直到下次右键点击。团队制图 (Team Mapping) 聊天窗口会在 Enter 发送消息后立即将键盘交还给地图。

如果某个按键仍然没有任何反应，`describe_ui` 会在 `keyboard` 中报告是什么占用了键盘（`blocked_by`、`focus`、按住的修饰键），以及最后一个进入界面的按键及其原因；日志（将 `get_app_log` 的 `contains` 设为 `keyboard:`）会按原因保留一行记录，例如 `keyboard: Delete went to the interface, not to the shortcuts: typing in a text field ...`。

浮动窗口（变换、选择性粘贴，以及纹理、实体和实验室窗口）从打开或你在其中点击的那一刻起就拥有 `Tab` 键，直到你点击视图或关闭它：`Tab` 和 `Shift+Tab` 会在其输入框和按钮之间循环切换焦点，而不是轮换 2D 视图或传递给当前激活的工具。代码编辑器（VMT 文本、BSP 实体文本）和属性名自动补全会自行保留 `Tab` 键。

<a id="mouse-in-the-views"></a>
## 视图中的鼠标操作

视图的鼠标控制取决于**设置 > 视口 > 相机控制**，而不是快捷键方案。`F1` 参考窗口会在**视口控制**下列出所选方案的鼠标控制，这些列表是根据视图实际使用的绑定生成的。简而言之：使用 **Hammer Pro** 和 **Hammer** 时，按住右键拖动可环顾四周并配合 `W` `A` `S` `D` 飞行；使用 **Hammer++（中键）** 时，由中键拖动执行该操作，而右键则留给工具使用（面编辑工具通过右键点击应用纹理，并通过右键拖动来绘制纹理）。请参阅[相机与导航](camera-navigation.md#control-schemes)。

<a id="trackpad-gestures"></a>
## 触控板手势

开启触控板手势后（**设置 > 输入**，参阅[触控板](trackpad.md)）：

| 手势 | 效果 |
|---|---|
| 双指滑动 | 平移 2D 视图；环绕或移动 3D 相机 |
| 捏合，或 `Ctrl` + 滚轮 | 在光标处缩放 2D 视图；前后移动 3D 相机 |
| `Alt` + 滚轮 | 鼠标滚轮（工具选项如方块数量，否则用于缩放） |
| `Shift` + 滚轮 | `Shift` + 鼠标滚轮 |
| `空格` + 拖动 | 平移 2D 视图；在 3D 视图中环顾四周 |
| `空格` + `Shift` + 拖动 | 平移 3D 相机 |
| 轻点 / 双指轻点 | 左键点击 / 右键点击（上下文菜单） |

快捷键参考（`F1`）会在视口控制下列出这些手势。

<a id="mcp"></a>
## MCP

`list_keybindings` 和 `set_keybinding` 可从 AI 应用中读取和修改快捷键。请参阅 [MCP 工具参考](../../MCP.md)。

<a id="tips"></a>
## 使用技巧

- 按按键搜索：在搜索框中输入 `alt+` 可查看所有 Alt 快捷键。
- 没有快捷键的命令可以通过命令面板（`Ctrl+P`）运行；在这里为常用命令分配一个按键。
- 切换方案会保留你自己的快捷键，因此你可以试用 **Hammer++** 并随时切回。

<a id="faq"></a>
## 常见问题

**两个操作共用了同一个快捷键。哪一个会运行？** 请解决冲突：该行会显示为红色，其工具提示会标出另一个操作。移除或更改其中之一即可。

**如何找回 Hammer 的 F9？** 选择 **Hammer** 或 **Hammer++** 方案：`F9` 会打开编译窗口，`Ctrl+F9` 会执行编译。

**我可以分享自己的快捷键吗？** 将你 settings.toml 中的 `[workflow] keymap_preset` 行和 `[keybindings]` 表复制到另一台电脑即可。

<a id="related-pages"></a>
## 相关页面

- [操作与快捷键](../reference/actions-shortcuts.md)
- [命令面板](command-palette.md)
- [相机与导航](camera-navigation.md)
- [设置窗口](settings-dialog.md)

---
[返回文档首页](../README.md)
