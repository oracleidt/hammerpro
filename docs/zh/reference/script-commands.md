[文档](../README.md) > 参考 > 脚本命令 | [English](../../en/reference/script-commands.md) | [Français](../../fr/reference/script-commands.md) | [Русский](../../ru/reference/script-commands.md)

<a id="script-commands"></a>
# 脚本命令

`hammerpro.exe --script file.txt` 会在编辑器中按文本文件中的命令依次执行操作：鼠标移动和点击、按键、动作、工具选项、截图与检查。该功能专用于自动化端到端测试以及逐步复现 Bug。脚本运行属于自动化运行：采用默认设置，不会向你的设置、日志或游戏写入任何内容（参见[命令行](command-line.md)）。

<a id="file-format"></a>
## 文件格式

- 每行一条命令。空行将被跳过。
- `#` 表示注释起始符：该行中 `#` 之后的所有内容都会被忽略（因此 `type` 输入的文本中不能包含 `#`）。
- 参数之间用空格分隔。接受路径或文本参数的命令（`open`、`save`、`screenshot`、`type`、`log` 等）会读取该行剩余的所有内容（包含空格）。
- 如果某一行无法解析，脚本会在启动前中止运行，输出 `script line N: cannot parse ...` 并返回退出码 2。
- 每条命令在执行时都会向 stderr 打印 `script: ...`，便于追踪执行输出。
- 脚本执行结束时不会关闭窗口：如需关闭，请在末尾使用 `exit`。最后一条命令执行完毕后，窗口将像正常会话一样运行，仅在内容变化时重绘，因此由脚本保持打开的窗口（例如用于通过 MCP 驱动）在空闲时不会占用 CPU。

<a id="positions-pos"></a>
## 位置 (POS)

| 格式 | 含义 |
|---|---|
| `X,Y` | 窗口坐标（单位为点，从窗口左上角起算）。 |
| `@vN:FX,FY` | 第 N 个视图矩形区域的比例坐标（0 到 1）。在默认布局中，`@v0` 为 3D 视图，`@v1` 为顶视图，`@v2` 为前视图，`@v3` 为侧视图。`@v1:0.5,0.5` 表示顶视图的中心。 |
| `@top:A,B` | 第一个顶视图中的世界坐标 (X, Y)。同理支持 `@front:A,B` (Y, Z) 和 `@side:A,B` (X, Z)。 |

<a id="buttons-and-modifiers"></a>
## 按键与修饰键

- 鼠标按键：`left`（默认）、`right`、`middle`。
- 修饰键 (MODS)：`ctrl`、`shift`、`alt`，使用 `+` 连接，例如 `ctrl+shift`。
- 组合键 (COMBO)：修饰键与单个按键通过 `+` 连接，例如 `Ctrl+Shift+S`、`Enter`、`Escape`、`Delete`、`F9`、`Space`、`ArrowUp`、`A`。按键名称采用 egui 的按键名称。
- 通过 `keydown` 按住的修饰键会持续作用于后续所有事件，直到执行 `keyup`。

<a id="commands"></a>
## 命令

<a id="timing"></a>
### 计时

| 命令 | 功能说明 |
|---|---|
| `wait N` | 等待 N 帧。注意这里是帧数而非时间：在高负载下帧率可能会降至每秒几帧，因此请预留充足的帧数。 |
| `idle MS` | 流逝 MS 毫秒的真实时间而不强制渲染帧（编辑器仅绘制其自身请求的帧，就像无人操作鼠标时一样），然后打印实际绘制的帧数。 |

<a id="mouse"></a>
### 鼠标

| 命令 | 功能说明 |
|---|---|
| `move POS` | 移动指针。 |
| `click POS [button] [mods]` | 按下并释放鼠标按键。 |
| `dclick POS [button] [mods]` | 双击。 |
| `drag POS POS [button] [steps] [mods] [hold]` | 在第一个位置按下，分 `steps` 步（默认 8）移动到第二个位置，在终点按住 `hold` 帧（默认 0）后释放。修饰键在整个拖动过程中保持按住状态。当你需要指定 `hold` 且无需修饰键时，请用 `-` 占位。 |
| `press POS [button] [mods]` | 仅按下鼠标按键：在后续命令（`idle`、`move` 等）期间保持按下状态。 |
| `release POS [button] [mods]` | 释放此前通过 `press` 按下的鼠标按键。 |
| `scroll POS DY [mods]` | 鼠标滚轮。正值 DY 表示放大或向前移动。`scroll @v1:0.5,0.5 1 ctrl` 可调整网格大小。 |
| `trackpad POS DX DY [mods]` | 双指触控板滚动 DX、DY 点（当启用触控板手势时可平移 2D 视图，参见[触控板](../features/trackpad.md)）。 |
| `pinch POS FACTOR` | 触控板双指捏合缩放：缩放系数大于 1 表示放大，小于 1 表示缩小。 |

<a id="keyboard"></a>
### 键盘

| 命令 | 功能说明 |
|---|---|
| `key COMBO` | 按下并释放按键，例如 `key Ctrl+Shift+S`、`key Enter`。`Ctrl+C` 和 `Ctrl+X` 还会触发文本输入框监听的复制与剪切事件。 |
| `keydown COMBO` | 按下按键及修饰键并保持按住，例如 `keydown Shift`、`keydown Space`（配合后续拖动进行平移）。 |
| `keyup COMBO` | 释放此前通过 `keydown` 按住的按键及修饰键。 |
| `hold KEY FRAMES` | 按住单个按键若干帧（默认 30 帧），例如用于在 3D 相机中飞行漫游。 |
| `type TEXT` | 向当前获得焦点的输入框中输入文本。 |

<a id="editor"></a>
### 编辑器

| 命令 | 功能说明 |
|---|---|
| `action ID` | 通过 ID 执行某个动作，效果等同于其菜单项或快捷键（如 `compile_now`、`toggle_grid` 等）。所有 ID 列于[动作与快捷键](actions-shortcuts.md)。未知 ID 会打印 `unknown action`。 |
| `tool NAME` | 切换工具：`select`、`camera`、`entity`、`block`、`texture`、`decal`、`overlay`、`clip`、`extrude`、`bevel`、`vertex`、`path`、`polygon`、`curve`、`sprinkle`、`displacement`、`cordon`、`road`。 |
| `tool_option KEY VALUE` | 设置当前激活工具的选项（参见下文“工具选项”）。值必须为单个词：列表内请使用逗号分隔（`custom_axis 0,0,1`）。未知键名或无效值会打印 `tool ... has no option ...`。 |
| `open PATH` | 打开地图并等待加载完成（最长 120 秒）。若地图已打开，则会切换到其标签页。 |
| `save PATH` | 将地图保存至 PATH，不弹出对话框。 |
| `material NAME` | 设置当前材质（新建笔刷和点击“应用”时使用的材质）。 |
| `select_id ID` | 选中具有该 ID 的实体；若无匹配实体，则选中具有该 ID 的固体。 |
| `grid SIZE` | 设置网格大小。 |
| `camera X Y Z YAW PITCH` | 放置 3D 相机位置与朝向。 |
| `player X Y Z YAW PITCH` | 在玩家视图中：将视点置于该位置并朝向指定方向（仰角向上为正），同时开启 noclip 模式以使玩家保持在该位置。 |
| `setting PATH VALUE` | 通过点分路径修改设置，方式与 MCP 工具 `set_setting` 相同。VALUE 可为 JSON 或普通字符串：`setting render.normal_maps false`。所有设置键位于[设置参考](settings.md)。 |
| `custom_folder PATH [\| prefix]` | 添加自定义纹理文件夹（已启用）并重新挂载内容。若未指定前缀，系统会根据文件夹名称自动建议一个前缀。 |
| `import_model PATH` | 使用指定文件（FBX、OBJ、glTF、GLB）打开模型导入对话框。 |
| `import_model_now PATH` | 使用默认选项直接导入模型。 |
| `mesh_to_disp PATH` | 使用网格文件（OBJ、FBX、glTF、GLB）打开[网格转置换](../features/displacement-tool.md#mesh-to-displacement)窗口。 |
| `mesh_to_disp_now PATH` | 读取网格文件并使用默认选项生成置换图块。 |
| `import_models_batch PATH` | 打开[批量导入](../features/model-import.md#batch-import)，并将此文件或文件夹（包含子文件夹）预读入预览表中。 |
| `import_model_scaled SCALE PATH` | 使用指定缩放比例（必须大于 0）导入模型。脚本运行时会将模型写入临时内容文件夹，绝不会写入游戏目录。 |

<a id="window-and-look"></a>
### 窗口与外观

| 命令 | 功能说明 |
|---|---|
| `theme dark` / `theme light` | 切换界面主题。 |
| `background OPACITY PATH` | 在窗口上方叠加显示一张参考图（等同于**设置 > 常规**中的背景图），不透明度范围为 0 到 1。 |
| `window_size W H` | 调整主窗口大小，单位为点（仍受最小窗口尺寸限制）。 |
| `window_maximize on` / `off` | 最大化或还原主窗口。 |

<a id="output-and-checks"></a>
### 输出与检查

| 命令 | 功能说明 |
|---|---|
| `screenshot PATH` | 将主窗口画面保存为 PNG 截图。 |
| `screenshot_window NAME PATH` | 对独立窗口形式的对话框截图：`compile`、`uv_editor` 或 `portals`（与 MCP 工具 `screenshot_window` 相同）。 |
| `log TEXT` | 向 stderr 打印 `script: TEXT`。 |
| `stats` | 打印帧率、帧时间、最差帧时间、固体数、面数、实体数、已选对象数、资源状态，以及渲染器、粒子和立方体贴图统计信息。在玩家视图下还会打印光照样式。 |
| `vram` | 打印显存使用情况：已用显存与预算（MB）、用量来源（`driver` 或 `estimate`）、内存压力等级（`normal`、`high`、`critical`）、估算分布（几何体、纹理、模型、光照贴图、已编译世界、其他、驻留在后台标签页中的地图）、纹理尺寸上限、已观察到的显存不足错误次数以及释放内存的次数。 |
| `history` | 打印撤销和重做步数、当前是否仍有未结束的编辑操作，以及当前选区的边界框。 |
| `assert_selected N` | 除非当前恰好选中了 N 个对象，否则以退出码 3 中止运行。 |
| `assert_tabs N` | 除非当前恰好打开了 N 张地图，否则以退出码 3 中止运行。 |
| `exit` | 关闭 Hammer Pro。 |
<a id="tool-options"></a>
## 工具选项

`tool_option` 使用与 MCP 工具 `get_tool_options` 和 `set_tool_options` 相同的选项名称。开关类参数接受 `on`/`off`、`true`/`false` 或 `1`/`0`。

<a id="selection-tool-tool-select"></a>
### 选择工具 (`tool select`)

| 键 | 值 |
|---|---|
| `handles` | `scale`、`rotate` 或 `skew`：选择框手柄在 2D 视图中的操作模式。 |
| `box` | `touching`、`inside` 或 `centers`：2D 视图中框选时包含哪些对象。 |
| `gizmo` | on/off：3D 视图中的变换操纵器。 |
| `edit_mode` | `gizmo`、`box` 或 `none`：3D 视图中选中对象上显示的编辑控件（Hammer++ 的 X 键）。 |
| `gizmo_mode` | `move`、`rotate` 或 `scale`。 |
| `gizmo_local` | on/off：单个点实体的操纵器跟随其角度（保存至设置）。 |
| `stretch_handles` | on/off：在 3D 视图中选中笔刷的面上显示拉伸箭头（保存至设置）。 |
| `box_confirm` | on/off（默认为 off）：在 2D 视图中绘制的框会等待按下 Enter 确认，期间可先调整大小和移动（保存至设置）。 |
| `pending_box` | `none` 或待确认的框；`x1 y1 x2 y2` 在 2D 视图中绘制一个框，`confirm`、`add` 或 `cancel` 对其进行操作。 |

<a id="block-tool-tool-block"></a>
### 方块工具 (`tool block`)

| 键 | 值 |
|---|---|
| `kind` | `block`、`wedge`、`cylinder`、`spike`、`sphere`、`arch`、`torus`、`stairs`、`spiral_stairs`、`ramp`、`pillar` 或 `doorway`。 |
| `sides` | 圆形基本体的边数，3 到 64。 |
| `wall` | 拱门墙体宽度（单位，1 或更大）。 |
| `arc` | 拱门圆弧角度，1 到 360 度。 |
| `start` | 拱门起始角度（度）。 |
| `rise` | 拱门增加的高度（单位）。 |
| `tube_sides` | 圆环管截面边数，3 到 64。 |
| `ring` | 圆环环宽（单位，1 或更大）。 |
| `torus_arc` | 圆环扫掠角度（度，超过 360 配合上升高度可生成螺旋）。 |
| `torus_start` | 圆环起始角度（度）。 |
| `torus_rise` | 圆环扫掠过程中增加的高度（单位）。 |
| `steps` | 楼梯和螺旋楼梯：台阶数量，1 到 256。 |
| `step_height` | 楼梯和螺旋楼梯：单级台阶高度（单位），0 表示使用 `steps`。 |
| `open` | on/off：使用开放式踏板（平板）而非实心柱体。 |
| `inner` | 螺旋楼梯：内半径（单位），0 表示扇形踏步。 |
| `spiral_angle` | 螺旋楼梯：总旋转角度，-3600 到 3600 度（超过 360 度需要开启 `open`）。 |
| `spiral_start` | 螺旋楼梯：起始角度（度）。 |
| `slope` | 斜坡：坡度角度，1 到 89 度。 |
| `direction` | 楼梯、螺旋楼梯和斜坡：上升朝向的一侧，`+y`（默认）、`-y`、`+x`、`-x` 或 `longest`。 |
| `base` | 柱子：底座高度（单位），0 表示无底座。 |
| `capital` | 柱子：柱头高度（单位），0 表示无柱头。 |
| `inset` | 柱子：柱身比底座和柱头窄多少。 |
| `door_width` | 门洞：开口宽度（单位），0 表示墙宽的一半。 |
| `door_height` | 门洞：开口高度（单位），0 表示墙高的四分之三。 |
| `thickness` | 门洞：墙体厚度（单位），0 表示填满选框深度。 |
| `door_arch` | on/off：带圆顶的门洞。 |
| `door_arch_radius` | 门洞拱顶：半径（单位），至少为开口宽度的一半，0 表示一半（半圆形）。 |
| `door_arch_segments` | 门洞拱顶：圆顶的直段数量，2 到 64。 |
| `reorient` | on/off：在前视图、侧视图或墙面上绘制的基本体沿视图深度方向立起（保存至设置）。 |
| `preview` | on/off：大型形状预览窗口。 |
| `tex_scale` | 新建面的纹理缩放，0.01 到 64。 |
| `create_as` | `world`，或笔刷实体类名（`func_detail`、`trigger_multiple`...）。 |
| `keep_active` | on/off：创建后保持在方块工具中。 |

<a id="curve-tool-tool-curve"></a>
### 曲线工具 (`tool curve`)

| 键 | 值 |
|---|---|
| `subdivisions` | 沿曲线的笔刷数量，2 到 4096。 |
| `thickness` | 跨曲线方向的笔刷宽度，1 到 1024 单位。 |
| `height` | 沿视图深度的高度，1 到 16384 单位（同时改变正在绘制的曲线），或 `auto`：像方块工具一样取自当前选择。 |
| `tex_scale` | 新建面的纹理缩放，0.01 到 64。 |
| `create_as` | `world`，或包含所有笔刷的笔刷实体类名（`func_detail`...）。 |
| `keep_active` | on/off：创建后保持在曲线工具中。 |

<a id="road-tool-tool-road"></a>
### 道路工具 (`tool road`)

| 键 | 值 |
|---|---|
| `selected_point` | 选中一个控制点，从 1 开始编号。 |
| `point_x`, `point_y`, `point_z` | 所选点的坐标。修改 Z 坐标会关闭跟随地形。 |
| `fit_width` | 设为 `on` 会缩小宽度直到适应当前的急弯；路径位置保持不变。 |
| `lanes` | 车道数，1 到 8。 |
| `lane_width` | 单条车道宽度，16 到 256 单位。 |
| `shoulder` | 每侧路肩宽度，0 或 1 到 256 单位。 |
| `thickness` | 路面下方路基平板的深度，2 到 128 单位。 |
| `step` | 目标分段长度，16 到 512 单位。 |
| `tex_scale` | 面的纹理缩放，0.01 到 64。 |
| `material`, `shoulder_material`, `line_material`, `center_material` | 车道、路肩、标线和中心线的材质（路肩或中心线材质留空时：与车道或标线相同）。 |
| `center_line`, `edge_line`, `divider_line` | `none`、`solid`、`dashed` 或 `double`。 |
| `line_width`, `dash`, `gap` | 标线宽度、虚线段长度和间隔长度。 |
| `roll_start`, `roll_end`, `auto_bank`, `auto_bank_limit` | 横向倾斜（Banking），与曲线工具中的设置相同。 |
| `follow_terrain` | on/off：道路跟随其下方的地面。 |
| `lift` | 跟随地形时高出地面的距离，-256 到 256。 |
| `base_height` | 未找到地面时第一个点的高度，-16384 到 16384。 |
| `create_as` | `world`，或包含所有笔刷的笔刷实体类名（`func_detail`...）。 |
| `keep_active` | on/off：创建后保持在道路工具中。 |

<a id="path-tool-tool-path"></a>
### 路径工具 (`tool path`)

| 键 | 值 |
|---|---|
| `class` | 新建点的实体类名：`path_corner`、`path_track`、`path_corner_crash`、`keyframe_rope`... |
| `base_name` | 点的基础名称（例如 `path` 会将其命名为 `path_1`、`path_2`...）。 |
| `loop` | on/off（也支持 yes/no）：结束路径时将最后一个点连接到第一个点。 |
| `relink` | on/off：在此工具中执行 Delete（删除）时，会自动连接被移除点相邻的前后节点。 |
| `offset` | 在 3D 视图中放置的点高出表面的距离，-1024 到 1024。 |

<a id="extrude--carve-tool-tool-extrude"></a>
### 挤出/挖切工具 (`tool extrude`)

| 键 | 值 |
|---|---|
| `mode` | `carve`（将轮廓挖入笔刷）或 `extrude`（从面上拉出）。 |
| `depth` | 深度（单位），0.125 到 16384。 |
| `through` | on/off：穿透挖切整个笔刷厚度。 |
| `new_faces` | 新建面使用的纹理：`face`（所点击面的纹理）或 `current`（当前材质）。 |

<a id="bevel-tool-tool-bevel"></a>
### 倒角工具 (`tool bevel`)

| 键 | 值 |
|---|---|
| `radius` | 圆角半径（单位），0.25 到 16384（倒角时受限于相邻面的尺寸）。 |
| `segments` | 圆角的分段面数，1（平斜角）到 32。 |
| `inverse` | on/off：内凹倒角（凹槽，或填充内角的圆角）。 |
| `new_faces` | 圆角面使用的纹理：`face`（环绕边周围的纹理并连续包裹）或 `current`（当前材质）。 |

要在脚本中执行倒角，请将光标指向目标边并发送快捷键：`move @v0:0.5,0.4`，然后 `key Ctrl+B`，`scroll @v0:0.5,0.4 2` 增加 2 个分段，`key B` 切换为内凹倒角，`key Enter` 应用。

<a id="texture-tool-and-uv-editor-tool-texture"></a>
### 纹理工具与 UV 编辑器 (`tool texture`)

| 键 | 值 |
|---|---|
| `uv_place` | `panel`（停靠在面编辑面板中）或 `window`（独立窗口）。 |
| `uv_all_faces` | on/off：UV 编辑器编辑所有选中的面，还是仅编辑当前正在编辑的面。 |
| `uv_mode` | `face`、`edge` 或 `vertex`。 |
| `uv_layer` | `base`、`base2`、`bump`、`bump2`、`detail`、`envmask` 或 `blendmod`（当材质包含该图层时）。 |
| `uv_keep_layers` | on/off：移动基础纹理时将其余图层保持在面上的原位。 |
| `uv_fit_tiles` | 沿边适配（Fit along the edge）时沿边的平铺次数，0.25 到 64。 |
| `uv_vertices` | 当前编辑面选中的顶点索引，以逗号分隔（空值或 `none`：无选中）。会切换到顶点模式。 |
| `uv_edges` | 当前编辑面选中的边（每条边第一个顶点的索引），以逗号分隔。会切换到边模式。 |

<a id="displacement-tool-tool-displacement"></a>
### 置换工具 (`tool displacement`)

| 键 | 值 |
|---|---|
| `mode` | `select`、`geometry`（也支持 `paint`）、`alpha`、`sculpt` 或 `tag`。 |
| `effect` | 几何绘制：`raise`、`lower`、`smooth`、`relax`、`set`（也支持 `raise_to`）或 `slope`。 |
| `axis` | `normal`、`subdiv`、`center`（也支持 `brush_center`）、`view`、`x`、`y`、`z` 或 `custom`。 |
| `custom_axis` | 自定义轴方向，`x,y,z`。 |
| `radius` | 笔刷半径（单位），1 到 16384。 |
| `strength` | 升高与降低的速度（单位/秒），0 到 8192。 |
| `smooth` | 平滑强度，0 到 1。 |
| `smooth_boost` | 平滑倍率，1 到 64（每次笔刷采样最多执行 16 次平均化处理）。 |
| `target_height` | `set` 效果及压平（flatten）`target` 平面的目标高度，-16384 到 16384。 |
| `height_reference` | `face`（目标高度相对于每个置换的基础面）或 `world`（沿轴向的世界坐标）。 |
| `slope_brush_start`, `slope_brush_end` | 斜坡效果的起止点，世界单位 `x y z`，或 `none`。 |
| `sample_point` | 在 3D 视图中标记的采样点，`x y z`，或 `none`。 |
| `slope_brush_strength` | 斜坡效果：每次笔刷采样向目标斜坡靠近的比例，0 到 1。 |
| `falloff` | `constant`、`linear` 或 `smooth`。 |
| `spatial` | on/off：沿表面的 3D 距离（可用于绘制墙面及跨图块绘制）。 |
| `line_of_sight` | on/off：仅绘制相机在笔刷处可见的部分。 |
| `autosew` | on/off：实时缝合相邻置换。 |
| `selected_only` | on/off：当有选中的置换时，仅绘制所选置换。 |
| `continuous` | on/off：按住鼠标按键不放时持续绘制。 |
| `alpha_effect` | `add`、`remove`、`set` 或 `smooth`。 |
| `alpha_value` | `set` 效果的目标 Alpha 值，0 到 255。 |
| `alpha_strength` | 每秒增加或减少 Alpha 的速率，0 到 16384。 |
| `blend_channel` | 双纹理混合时使用 `alpha`（也支持 `none`），四重混合时使用 `1` 到 `4` 指定其中一个纹理。 |
| `sculpt` | `push`、`carve`、`project`、`pinch`、`grab`、`inflate`、`flatten`、`relax`。 |
| `relax_strength` | 松弛强度，0 到 1；配合 `mode geometry` 和 `effect relax` 使用。 |
| `push_mode` | `absolute`（单位）或 `adaptive`（半径的百分比）。 |
| `sculpt_bounds` | `attenuated` 或 `additive`。 |
| `falloff_position` | 推挤（Push）：获得完整偏移量的半径百分比，0 到 100。 |
| `falloff_final` | 推挤（Push）：衰减永不低于的偏移量百分比，0 到 100。 |
| `push_distance` | 推挤偏移量（单位），0 到 4096。 |
| `push_percent` | 推挤偏移量占半径的百分比，0 到 400。 |
| `carve_depth` | 雕刻凹槽深度（单位），0 到 4096。 |
| `carve_profile` | `v`、`u`、`flat` 或以逗号分隔的 5 个 0 到 1 的深度值。 |
| `project_range` | 投影（Project）：超过此距离的笔刷将被忽略，1 到 16384。 |
| `scale_factor` | 缩放（Scale）按钮的系数，-16 到 16。 |
| `noise_type` | `random` 或 `fractal`：添加噪点（Add noise）的噪点类型。 |
| `noise_scale` | 分形噪点：最大地形特征的尺寸（单位），1 到 65536。 |
| `noise_octaves` | 分形噪点：细节层数，1 到 8。 |
| `noise_persistence` | 分形噪点：每一更精细层级的权重，0.05 到 1。 |
| `terrain_seed` | 分形噪点与水力侵蚀降雨的随机种子，0 到 4294967295。 |
| `thermal_iterations` | 热力侵蚀迭代次数，1 到 1000。 |
| `thermal_talus` | 热力侵蚀：物质能够稳定停留的最大休止角（度），0 到 89。 |
| `thermal_strength` | 热力侵蚀：每次迭代中超出休止角的物质滑落的比例，0 到 1。 |
| `hydraulic_iterations` | 水力侵蚀迭代次数，1 到 2000。 |
| `hydraulic_rain` | 水力侵蚀：每次迭代为每个顶点增加的水量，0 到 100。 |
| `hydraulic_evaporation` | 水力侵蚀：每次迭代蒸发的水分比例，0 到 1。 |
| `hydraulic_capacity` | 水力侵蚀：每单位水量与坡度可携带的泥沙量，0 到 10。 |
| `hydraulic_deposition` | 水力侵蚀：每次迭代中多余泥沙沉积的比例，0 到 1。 |
| `hydraulic_strength` | 水力侵蚀：每次迭代中未达携沙上限时溶解侵蚀的比例，0 到 1。 |
| `blend_width` | 高度混合：过渡区域的宽度（单位），0.01 到 65536。 |
| `blend_falloff` | 高度混合：`linear`、`smooth`、`ease_in` 或 `ease_out`。 |
| `blend_mode` | 高度混合：`average`、`a_over_b`、`b_over_a`、`max` 或 `min`。 |
| `blend_match_edges` | on/off：按接缝处的高差平移两侧以对齐边缘。 |
| `blend_alpha` | on/off：在过渡区域内混合纹理 Alpha。 |
| `blend_match_powers` | on/off：先将较低细分等级的置换重采样至最高细分等级。 |
| `slope_max_angle` | 坡度限制：三角形最大倾角（度），1 到 89。 |
| `slope_terrace` | on/off：在限制坡度前先将高度切分为平坦梯田。 |
| `slope_terrace_step` | 梯田台阶高度（单位），1 到 4096。 |
| `slope_terrace_strength` | 高度向梯田吸附的程度，0 到 1。 |
| `slope_ramp_angle` | 斜坡（Ramp）：精确坡度（度），0 到 89。 |
| `slope_ramp_direction` | 斜坡（Ramp）：爬升方向角度（0 为 +X，90 为 +Y）。 |
| `slope_ramp_pivot` | 斜坡（Ramp）：`average`、`lowest` 或 `highest`，保持位置不变的基准。 |
| `slope_ramp_strength` | 斜坡（Ramp）：向目标平面靠近的比例，0 到 1。 |
| `slope_ramp_detail` | 斜坡（Ramp）：保留当前地形起伏细节的比例，0 到 1。 |
| `slope_uniform_strength` | 均匀坡度：向恒定坡度靠近的比例，0 到 1。 |
| `slope_uniform_detail` | 均匀坡度：保留当前地形起伏细节的比例，0 到 1。 |
| `slope_path` | 恒定坡度路径：世界单位坐标点 `x y z; x y z`。 |
| `slope_path_width` | 路径：半宽（单位），0.001 到 65536。 |
| `slope_path_falloff` | 路径：`linear`、`smooth`、`ease_in` 或 `ease_out`。 |
| `slope_path_strength` | 路径：向目标坡度靠近的比例，0 到 1。 |
| `slope_smooth_passes` | 坡度平滑迭代次数，1 到 1000。 |
| `slope_smooth_strength` | 坡度平滑：每次迭代向相邻平均值移动的比例，0 到 1。 |
| `slope_select_angle` | 按坡度选择：相对于水平面的角度（度），0 到 90。 |
| `slope_select_mode` | 按坡度选择：`above` 或 `below`。 |
| `slope_select_match` | 按坡度选择：`any` 或 `all` 个三角形。 |
| `slope_select_op` | 按坡度选择：`replace`、`add` 或 `remove`。 |
| `tag_kind` | `walkable`、`buildable` 或 `remove`。 |
| `tag_value` | `on`、`off` 或 `auto`。 |
| `mask_grid` | on/off：隐藏所选置换的三角形网格。 |
| `mask_select` | on/off：不对所选置换进行着色高亮。 |
| `keep_shape` | on/off（默认为 on）：更改细分等级时重采样现有形状，而不是重建为平面。 |
| `create` | `2`、`3` 或 `4`：在选中的面上创建对应细分等级的置换（即 Create 按钮）。 |
| `select` | `all`、`adjacent`、`solids` 或 `none`：面板上的选择按钮。 |
| `cast_shadows` | 所选置换的 on/off 阴影投射开关。 |
| `lightmap_scale` | 所选置换的光照贴图比例，1 到 1024。 |
| `tag_selection` | 任意值：将当前的 `tag_kind` 和 `tag_value` 应用到整个选区。 |
<a id="example"></a>
## 示例

```text
# 在顶视图中绘制一个 256 单位的方块，检查选中状态，编译并保存截图
tool block
tool_option kind block
drag @top:0,0 @top:256,256
key Enter
wait 10
assert_selected 1
action compile_now
idle 3000
screenshot C:\temp\after.png
exit
```

<a id="related-pages"></a>
## 相关页面

- [命令行](command-line.md)
- [操作与快捷键](actions-shortcuts.md)
- [设置参考](settings.md)
- [MCP 服务器](mcp-server.md)
- [置换工具](../features/displacement-tool.md)
- [方块工具](../features/block-tool.md)

---
[返回文档索引](../README.md)
