[文档](../README.md) > 功能特性 > 按真实形状放置 | [English](../../en/features/real-shape-placement.md) | [Français](../../fr/features/real-shape-placement.md) | [Русский](../../ru/features/real-shape-placement.md)

<a id="placement-on-real-shapes"></a>
# 按真实形状放置

Hammer Pro 会依据道具、笔刷、置换表面和实例的真实几何体进行测量：包括 `.mdl` 网格在应用角度、`modelscale` 和模型身体组（body groups）后的三角面、笔刷平面以及置换后的表面。只要已知真实形状，就不会使用包围盒。此前，[MCP 服务器](../reference/mcp-server.md) 中的 AI 工具（`place_object`、`check_placement`、`find_floating_objects`、`get_object_shape`、`render_shape`）以及**移至地面**功能已经使用了这套测量机制；本页介绍如何手动使用这些功能。

<a id="placement-commands"></a>
## 放置命令

这些命令位于**工具 > 放置与道具**（第一组）、视图的右键菜单（**按真实形状放置**子菜单，位于**移至地面**下方）以及命令面板（`Ctrl+P`）中。

| 命令 | 快捷键 | 作用 |
| --- | --- | --- |
| **置于目标顶部** | `Alt+T` | 先选中要移动的对象，最后选中目标对象（`Ctrl+点击`）。所有待移动对象会保持原有相对布局，居中对齐到目标上方并落到其表面上。 |
| **贴墙放置** | `Alt+L` | 将每个选中的对象沿视图方向（见下文）滑动，直到与最近的表面紧贴接触，同时不改变其朝向。 |
| **背墙贴墙放置** | `Alt+Shift+L` | 与上一步相同，但会先旋转每个道具，使其正面（模型的 +X 轴）背向墙面，适用于货架或自动售货机等物体。 |
| **置于目标旁** | `Alt+X` | 将选中的对象放到目标（最后选中的对象）旁，沿它们原先所在的一侧贴靠且不发生重叠，然后将其落至地面。 |
| **落定悬空对象** | `Alt+Shift+N` | 将悬空的选中对象下落至地面，并将陷入地面的选中对象抬升至表面（最多 16 单位）。未选中任何对象时，会落定地图中所有悬空或陷入地面的道具，但 3D 天空盒中的道具和悬挂类道具除外（见下文）。堆叠的物体会联动落定：放在悬空木箱上的木箱会随之一起下落。 |
| **贴合地面（支撑点）** | `Alt+G` | 适用于桌子、椅子、车辆等：使每个对象下落并倾斜（最多 30 度），使其最低支撑点（桌腿、车轮等）全部接触凹凸不平的地面。 |
| **形状预览** | `Alt+Shift+M` | 打开形状预览窗口（见下文）。 |

**贴墙放置**的移动方向按以下顺序确定：

1. 当命令通过右键菜单触发时，使用你在 3D 视图中右键点击的表面；
2. 已选中的面（先用纹理工具选中墙面，再选中要放置的对象）；
3. 鼠标所在的视图：在 3D 视图中为相机朝向（保持水平），在前视图中朝向 -X，在侧视图中朝向 +Y；
4. 在顶视图中或无指向视图时，取四个水平方向中距离最近的一面墙。

每个命令都会记为单次撤销步骤，并在右下角显示执行结果消息，例如*已移动 3 个对象，间隙 0*。间隙指对象下方残留的距离（0 表示紧贴接触）。如果结果仍与其他对象重叠，或对象落在了非目标物体上，随后会显示警告。

<a id="real-dimensions"></a>
## 真实尺寸

**视图 > 显示选项 > 真实尺寸**（`Alt+M`，也可在实体属性面板的菜单中找到）会针对当前选中内容显示以下信息：

- 在状态栏中：显示对象的真实尺寸**宽 × 深 × 高**（占地轮廓取自顶向下观察网格时的最小外接矩形，因此旋转后的道具仍会给出其自身的长和宽），随后显示其与地面的间隙（*悬空于地面上方 12*、*陷入地面 3*、*贴合地面*）以及与其他对象的重叠深度。鼠标悬停提示会列出每个选中的对象；点击可打开形状预览；
- 在实体属性面板中：在类名下方显示同一行信息，并附带一个**形状预览**按钮；
- 在 2D 和 3D 视图中：显示对象底部的真实占地轮廓（青色）、其最小外接矩形、最低接触点（绿色十字）、对象悬空时从底部向下连接至地面的线段（橙色）或陷入地面时向上连接至地面的线段（红色），以及对象上方的标注文字。

最多同时测量 16 个对象（尺寸统计覆盖整个选区）。在选区停止移动片刻后，数值会随编辑操作自动更新。

<a id="shape-preview"></a>
## 形状预览

**工具 > 放置与道具 > 形状预览**（`Alt+Shift+M`）会从顶视图、前视图、侧视图及 3D 视角绘制当前选区的真实形状，同时标出尺寸、原点、最低点、附着点（attachment points），以及模型自带的碰撞网格（青色线框，若存在）。**选区**选项卡绘制当前选中的对象；在[模型浏览器](model-browser.md)中，点击模型的**形状预览**按钮可以在放置前预览该模型（**模型：**选项卡）。点击**刷新**可重新绘制。

<a id="check-for-problems"></a>
## 检查问题

[检查问题](check-problems.md)会列出另外两种在后台与其它检查同步进行的放置问题，以及在开启选项后出现的第三种问题：

| 问题 | 严重程度 | 触发条件 | 修复方式 |
| --- | --- | --- | --- |
| **悬空对象**（floating object） | 警告 | 道具悬空于下方表面超过 0.5 单位，且侧面或上方未接触任何物体（墙上的灯具、天花板下的标识牌不算悬空） | 将其落至下方表面 |
| **陷入对象**（sunk object） | 提示 | 道具陷入其所处表面超过 0.5 单位 | 将其抬升至表面上方贴合（陷入不超过 16 单位时） |
| **重叠对象**（overlapping objects） | 提示 | 仅在开启**同时列出与其他对象重叠的道具**时检查：道具嵌入另一个道具、笔刷或笔刷实体超过 1 单位（陷入所站立的地面属于陷入情况） | 沿最短路径将其推出（最多 16 单位）；两个道具重叠时移动体积较小的那个 |

系统仅基于渲染网格检查道具（即 `model` 键值为 `.mdl`、不包含笔刷且未设置 `parentname` 的实体）。点实体的编辑器模型（如 `info_node`、`info_player_start` 等）既不会被检查，也不会被用作支撑表面。**转到**会选中该对象（若为重叠问题，还会同时选中另一个重叠对象）。**修复**会按测量出的距离移动对象，**全部修复**则会在单次撤销步骤内一并修复所有列出的放置问题及其他问题，且堆叠的道具会随之一起移动。如果某问题对应的对象在检查后已被移动过，则不会再次执行修复（下次检查时会按新距离重新列出）。

以下对象不纳入检查范围（MCP 工具 `find_floating_objects` 和 `check_placement` 仍会报告它们）：

- 3D 天空盒中的道具：即每个 `sky_camera` 周围房间内的道具，判定方式为从相机向六个方向发射检测直到命中笔刷（位于开放区域中的相机不会排除任何对象）；
- 悬空检查中的悬挂类道具：文件名包含 `lamp`、`light`、`chain`、`hanging`、`sign`、`wire` 或 `cable` 的模型、在高度顶部 15% 范围内带有附着点（挂钩）的模型，以及距离墙面或天花板在 1 单位以内的道具。

检查会在每次修改片刻后在工作线程中运行；主线程仅以每次几毫秒的时间片准备数据。可通过**设置 > 地图健康度**或**设置 > 预置件**中的**检查悬空与陷入的道具**（`placement.problem_checks`，默认开启）将其关闭。重叠检查默认关闭，因为制图者经常会有意让道具相互穿插，且该检查在大型地图上耗时较长；如需启用，可勾选其下方的**同时列出与其他对象重叠的道具**（`placement.overlap_check`）。

<a id="new-props-onto-the-surface"></a>
## 新道具自动落至表面

**将新道具落至下方表面**（**设置 > 预置件**，`placement.auto_settle_on_create`，默认关闭）：开启后，通过实体工具创建、从模型浏览器拖放，或由 AI 通过 MCP（`create_entity`、`create_entity_fgd`）创建的道具，都会依据其真实网格测量并落到下方的物体表面上。此下落动作与创建操作属于同一个撤销步骤。

<a id="for-the-ai-mcp"></a>
## 面向 AI（MCP）

- 相关命令均为动作（action）：调用 `run_action` 并传入 `place_on_top`、`place_against_wall`、`place_against_wall_away`、`place_next_to`、`settle_floating`、`fit_to_ground`、`show_shape_preview`、`toggle_real_dimensions`。
- 相关设置项为 `placement.problem_checks`、`placement.overlap_check`、`placement.auto_settle_on_create` 和 `placement.show_real_dimensions`（配合 `get_settings`、`set_setting`）。
- `check_problems`、`get_problems` 和 `fix_problems` 会列出并修复问题代码 `floating_object`、`sunk_object` 和 `overlapping_objects`。
- 负责创建或移动对象的工具（`create_entity`、`create_entity_fgd`、`move_objects`、`transform_objects`、`rotate_objects`、`resize_objects`、`flip_objects`、`align_objects`、`random_rotate_objects`、`snap_objects_to_grid`、`set_entity_keyvalues`、`set_keyvalue`、`paste_vmf_text`、`paste_clipboard`、`paste_special`、`duplicate_objects`、`array_duplicate`、`sprinkle`、`insert_prefab`、`import_models_batch`、`create_brush`、`create_primitive`）会检查其创建或移动的道具与笔刷（最多 32 个），当其中有对象悬空超过 0.5 单位、陷入地面或与其他对象重叠时，会在返回结果中添加 `placement_note`，并指明修复方式（`drop_to_surface`、`place_object`）。当 `placement.auto_settle_on_create` 开启时，`create_entity` 和 `create_entity_fgd` 还会附加 `auto_settled` 字段以说明已落至表面的道具数量。

<a id="settings"></a>
## 设置

| 设置 | 键名 | 默认值 |
| --- | --- | --- |
| 检查悬空与陷入的道具 | `placement.problem_checks` | 开启 |
| 同时列出与其他对象重叠的道具 | `placement.overlap_check` | 关闭 |
| 将新道具落至下方表面 | `placement.auto_settle_on_create` | 关闭 |
| 显示选中对象的真实尺寸 | `placement.show_real_dimensions` | 关闭 |
