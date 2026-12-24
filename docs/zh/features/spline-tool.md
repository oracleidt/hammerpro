[文档](../README.md) > 功能 > 样条工具 | [English](../../en/features/spline-tool.md) | [Français](../../fr/features/spline-tool.md) | [Русский](../../ru/features/spline-tool.md)

<a id="spline-tool"></a>
# 样条工具

样条工具可绘制一条可编辑的 3D 路径，并沿该路径生成对象：包括围栏和栏杆、线缆、管道、由笔刷构成的道牙与饰边，以及模型道具队列。样条本身会保留在地图中，因此你可以随时选中它并移动控制点，生成的对象也会随之更新。在你执行生成操作之前不会生成任何对象，且每次生成操作都对应一个撤销步骤。

<a id="opening-it"></a>
## 打开方式

- **工具 > 曲线与道路 > 样条工具**，或点击工具面板中（创建分组内管道工具之后的）对应按钮。该工具默认未设置快捷键。
- **工具 > 曲线与道路 > 编辑样条**会对当前选中的样条打开此工具（选中其锚点或沿其生成的任意对象即可）。在选中样条时直接打开该工具效果相同。
- **工具 > 曲线与道路 > 将样条烘焙为普通对象**会移除样条，并将其生成的对象保留为普通对象。

<a id="drawing-the-path"></a>
## 绘制路径

1. 在 2D 视图中**单击**以添加控制点（点会对齐网格，深度与前一个点相同）。在 3D 视图中单击时，点会放置在光标下方的表面上（笔刷与置换表面），当启用网格对齐时，X 和 Y 坐标会对齐到网格。
2. 新点会添加在当前选中点之后（当选中第一个点时则添加在它之前），因此你可以向任意一端延伸路径，或在中间插入点。
3. **拖动**控制点可移动其位置（在 3D 视图中会沿表面滑动）。在曲线上 **Ctrl + 单击**可在该位置插入一个点。`Delete` 键删除选中点，`Backspace` 键删除新建样条的最后一个点，`Escape` 键先取消选择，再次按下则取消操作。
4. `Shift` + 滚轮可调整选中点的**滚转角（Roll）**（每格 5 度），`Alt` + 滚轮可调整其**宽度（Width）**（每格 0.1）。
5. 按下 `Enter`、双击或点击**生成（Generate）**即可创建样条及其对象。右键菜单包含：在此处插入点、删除点、闭合或断开循环、自动控制柄、生成、烘焙以及新建样条。
6. 生成后，该工具会保持编辑当前样条（任何修改都会重新生成对象）；点击**新建样条**可开始绘制另一条样条。

预览功能会在所有视图中显示曲线及即将生成的内容（线框笔刷、按实际尺寸显示的模型包围盒、下垂的线缆），并附带显示路径长度和数量统计的标签。

<a id="path-options"></a>
## 路径选项

| 选项 | 作用 |
|---|---|
| **Catmull-Rom** / **Bezier** | Catmull-Rom 曲线会穿过每一个控制点。Bezier 会为每个选中的控制点提供两个可拖动的控制柄；**自动控制柄（Automatic handles）**可将其恢复为平滑的默认状态。 |
| **闭合循环（Closed loop）** | 将最后一个点与第一个点相连（需要 3 个或更多点）。 |
| **贴合地形（Follow terrain）**及其高度 | 路径会在各控制点之间紧贴下方的地面（笔刷和置换表面，不包括样条自身生成的对象），并保持设定的离地高度。 |
| 控制点**滚转（Roll）** | 以角度设置路径在该点处的侧倾角：扫掠轮廓、栏杆及围栏模型都会随之倾斜，并在各点之间进行插值。 |
| 控制点**宽度（Width）** | 缩放该点处的轮廓尺寸、线缆半径以及横向偏移量，并在各点之间进行插值。 |
| **偏移（Offset）** x, z | 将生成的对象沿横向（正值表示路径右侧）和垂直方向移动。 |
| 🔄 自动重新生成 | 编辑已存在的样条时，每次修改后都会在片刻后自动重新生成其对象（每次修改对应一个撤销步骤）。关闭该选项时，请使用**应用（Apply）**。 |

<a id="modes"></a>
## 模式

**仅样条（Spline only）**仅保留路径本身（适合预先规划路径，或作为辅助参考线保留）。

**围栏与栏杆（Fence and rails）**
- *模型围栏（Model fence）*：沿路径重复放置模型。**间距（Spacing）**设为 0 时使用模型自身的长度（沿其最长的水平轴，或你选择的**轴向**）；**适应长度（Fit to length）**会微调间距使各段恰好在路径终点处对齐结束。每一段都从路径上的一个点延伸至下一点，因此能够像真实围栏一样贴合曲线走向。**立柱模型（Post model）**会在样条的**每个控制点处**和/或**段与段之间**添加立柱；**起点端帽（Start cap）**和**终点端帽（End cap）**分别放置在路径两端。**随坡度倾斜（Follow the slope）**会使各段沿地面坡度倾斜。默认实体类为 prop_static。
- *笔刷栏杆（Brush rails）*：由笔刷构成的立柱与横杆（支持设置横杆数量、立柱高度与尺寸、横杆尺寸、立柱间距），默认归入 func_detail。

**线缆（Cable）**
- *绳索实体（Rope entities）*：在第一个点放置一个 move_rope，并在后续各点放置按名称相连的 keyframe_rope 实体，支持设置**松弛度（Slack）**、宽度、材质和细分数。闭合循环会将最后一段绳索连接回起点。**每隔 N 单位放置点（Point every）**会每隔 N 个单位放置一个绳索节点，而非仅在样条控制点处放置。
- *笔刷线缆（Brush cable）*：在各点之间悬挂一根圆形笔刷管道，其下垂弧度与松弛度设置一致。

**管道、道牙、饰边（Pipe, curb, trim）**：从 2D 截面轮廓沿路径扫掠生成笔刷：*圆管（Round pipe）*（边数、半径）、*道牙（Curb）*（宽度、高度、斜切顶边）、*饰边（Trim）*（L 形线条）、*栏杆管（Rail tube）*（抬升至指定高度的圆管，适用于扶手）或*自定义（Custom）*（以 `x:y` 坐标对输入的凸截面轮廓，按 宽度 / 16 进行缩放）。**分段长度（Segment）**指沿路径方向单个笔刷的长度。纹理会沿整条路径连续延伸，笔刷之间没有接缝。默认情况下所有笔刷会归入同一个 func_detail。

**道具队列（Prop line）**：每隔**间距（Spacing）**单位放置模型（0 表示按模型尺寸自动确定），可放置在路径上、路径单侧或双侧（以偏移量作为距离），支持**随机偏移**、**随机旋转**、在两个值之间随机**缩放**（写入 modelscale）以及**随机种子（Seed）**，从而确保相同参数生成完全一致的排列结果。**随路径转向（Turn with the path）**会使模型沿路径方向朝向。**落于表面（Drop onto surfaces）**会基于模型真实网格将其精准放置到下方表面上，而**避免重叠（Avoid overlaps）**会依据真实形状跳过与其他道具或对象相交的道具（控制台会输出被跳过的数量）。

<a id="how-the-spline-is-stored"></a>
## 样条的存储方式

生成的对象与一个隐藏锚点（一个 `info_null` 实体，游戏启动地图时会自动移除）会编为同一组。锚点在其编辑器数据中保存了控制点及所有选项，每个生成对象也都会标记该样条的编号，因此在保存并重新打开地图后，样条依然保持可编辑状态。移动或旋转该编组时，样条会一并移动。复制样条编组会创建一个独立的样条：编辑其中一个不会影响另一个。

编辑操作会替换此前生成的对象。**烘焙（Bake）**会在一个撤销步骤内移除锚点与样条标记：生成的对象将变为普通对象并保持编组状态。

<a id="mcp"></a>
## MCP

- `create_spline` 根据 `points`（`[x, y, z]` 或 `{position, roll, width, handle_in, handle_out}`）构建样条，支持 `mode`、`interp`、`closed`、`follow_terrain`、`terrain_offset`，并将所有模式选项放在 `options` 中，同时支持 `preview`。
- `edit_spline` 修改指定样条（可通过其锚点或任意生成对象指定，默认为当前选中项）：支持修改全部 `points`、配合 `insert_position` 使用 `insert_at`、使用 `delete_point` 删除点、修改单个 `point`（包含 `position`、`roll`、`width`、`handle_in`、`handle_out`、`auto_handles`）以及各类设置和 `options`；将 `regenerate` 设为 false 时仅保存新样条而不重新生成。
- `generate_along_spline` 使用指定的 `mode` 和 `options` 执行生成，或通过 `preview` 返回结果描述。
- `bake_spline` 将样条生成的对象转换为普通对象（`keep_group`）。
- `get_spline` 列出所有样条，或通过 `id` 获取单个样条的详细信息。
- 将 `set_tool_options` 的工具设为 `spline` 可设置工具选项：支持上述 `options` 中的全部参数，以及 `auto_regenerate`、`keep_active`、`selected_point`（从 1 开始计数）、`point_x`、`point_y`、`point_z`、`point_roll`、`point_width` 和 `point_auto_handles`。操作 `tool_spline`、`spline_edit` 和 `spline_bake` 可通过 `run_action` 执行。

选项名称包括：mode, interp, closed, follow_terrain, terrain_offset, material, tex_scale, detail, seed, align_slope, offset_x, offset_z, profile, sides, radius, width, height, segment, custom, fence, model, spacing, fit_spacing, model_axis, post_model, posts_at_points, post_every_segment, start_cap, end_cap, prop_class, rail_count, post_height, post_size, rail_size, post_spacing, cable, slack, rope_width, rope_material, subdiv, rope_every, models, side, jitter, yaw_jitter, face_path, scale_min, scale_max, drop, avoid_overlap。请参阅 [MCP 工具参考](../../MCP.md)。

<a id="tips"></a>
## 实用技巧

- 在起伏不平的地面上布置围栏时，请开启**贴合地形**与**随坡度倾斜**。
- 在急弯处请将**分段长度（Segment）**设短一些：每个笔刷本身都是直的。
- 处于*仅样条*模式的样条非常适合作为参考引导线，方便配合 `generate_along_spline` 和 `preview` 测试多种不同模式。
