[文档](../README.md) > 参考 > 设置 | [English](../../en/reference/settings.md) | [Français](../../fr/reference/settings.md) | [Русский](../../ru/reference/settings.md)

<a id="settings-reference"></a>
# 设置参考

Hammer Pro 1.0.2 的所有选项都保存在同一个 TOML 文件 `settings.toml` 中，在 Windows 上位于 `%APPDATA%\HammerPro`（其他系统上位于用户配置目录）。本页列出了该文件的每一个表和键、默认值及其作用，以及在界面中修改它们的位置。

通常情况下，你无需手动编辑此文件：[设置窗口](../features/settings-dialog.md)（**工具 > 选项...**，`Ctrl+,`）和各菜单都可以修改这些选项，且每次修改都会立即保存。手动编辑该文件也是安全的：

- 每个键都有默认值。缺失的键会采用默认值，未知的键会被忽略，因此新旧版本的 Hammer Pro 可以共用同一个文件。
- 只有当表中的某个值与默认值不同时，该表才会被写入文件，因此全新的配置文件非常简短。
- 如果文件无法读取（例如 TOML 语法拼写错误），Hammer Pro 会使用默认值启动并在日志中写入警告。手动编辑文件前请先关闭 Hammer Pro，否则你的修改会在下次保存时被覆盖。
- 文件采用原子写入方式（先写入临时文件，再重命名）。
- MCP 工具 `get_settings` 和 `set_setting` 通过点分路径（如 `render.water_preview`、`edit.grid_size`）读取和修改这些键。

表格中的值采用 TOML 语法：`true`、`16.0`、`"Dark"`。枚举类型使用表格中所示的变体名称。

<a id="top-level-keys"></a>
## 顶层键

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `language` | 系统语言 | `"En"`、`"Fr"`、`"Ru"` 或 `"Zh"`。界面语言。首次运行时来自系统语言。可在**设置 > 常规**中修改，或使用 `--lang` 参数在单次运行中指定。 |
| `language_chosen` | `false` | 首次选择语言后设置。 |
| `recent_files` | `[]` | **文件 > 最近打开的地图**中的地图列表，最新的排在最前，最多 12 个。可在**设置 > 常规 > 最近打开的地图**中清空。 |
| `keybindings` | `{}` | 你修改的快捷键：操作 ID = 快捷键文本（如 `undo = "Ctrl+Alt+Z"`，`""` 表示无快捷键）。仅写入修改过的操作。所有 ID 均列于[操作与快捷键](actions-shortcuts.md)。可在**设置 > 键盘**中修改。 |

<a id="view-viewports-and-camera"></a>
## `[view]`：视口与相机

大部分选项位于**设置 > 视口**；`show_*` 开关也位于**视图**菜单中。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `render_mode` | `"Textured"` | 3D 渲染模式：`Textured`、`Flat`、`Wireframe`、`TexturedWire`、`Lit`、`Unshaded`、`SmoothingGroups`、`Baked`、`LightmapGrid`。位于**视图 > 3D 渲染模式**。 |
| `fov_deg` | `75.0` | 3D 视图的视野角（FOV），单位为度。 |
| `camera_speed` | `1000.0` | 3D 相机的飞行速度，单位为每秒 Hammer 单位。 |
| `camera_fast_multiplier` | `3.0` | 按住 `Shift` 时的速度倍率。 |
| `wheel_camera_speed` | `true` | 在 3D 视图中飞行时，鼠标滚轮可调整并记住相机速度。为 `false` 时，仅可在设置中修改速度。 |
| `mouse_sensitivity` | `0.15` | 鼠标观察灵敏度。 |
| `invert_mouse_y` | `false` | 四处观察时反转鼠标垂直轴。 |
| `far_plane` | `32768.0` | 3D 视图的视距。**视图 > 缩放与绘制距离 > 缩短 / 延长绘制距离**也会修改此值。 |
| `msaa` | `true` | 视口抗锯齿。 |
| `show_models` | `true` | 将道具绘制为模型。位于**视图 > 显示选项 > 显示模型**。 |
| `show_helpers` | `true` | 绘制实体辅助元素和精灵（Sprite）。位于**视图 > 显示选项 > 显示辅助元素和精灵**。 |
| `show_tool_textures` | `true` | 绘制带有工具纹理的面。位于**视图 > 显示选项 > 显示工具纹理**。 |
| `show_fps` | `false` | 显示帧率。位于**设置 > 常规**。 |
| `show_3d_grid` | `false` | 在 3D 视图中显示网格（视口设置页）。 |
| `grid_highlight_every` | `8` | 每隔 N 条 2D 网格线进行高亮显示。 |
| `show_1024_grid` | `true` | 在 2D 视图中每隔 1024 单位绘制网格线。 |
| `background_2d` | `[20, 20, 22]` | 2D 视图的背景颜色（RGB）。 |
| `background_3d` | `[36, 38, 44]` | 3D 视图的背景颜色（RGB）。 |
| `selection_color` | `[255, 70, 70]` | 选中状态的颜色（RGB）。 |
| `face_fill_3d` | `0.4` | 在 3D 视图中使用纹理工具选中面时的红色填充透明度，范围为 0 到 1。 |
| `zoom_to_cursor` | `true` | 鼠标滚轮向光标位置缩放（关闭时向视图中心缩放）。 |
| `hover_outline` | `false` | 选择工具在 3D 视图中为鼠标悬停的对象显示轮廓。 |
| `label_max_px_2d` | `14.0` | 2D 视图中实体名称和注释的最大像素大小（6 到 64）；它们会随缩放放大，直至达到此上限。 |
| `label_min_px_2d` | `6.0` | 2D 视图中缩小时小于此像素大小的标签将被隐藏（设为 0 则全部保留）。 |
| `keyboard_layout` | `"Auto"` | 用于飞行相机的按键布局：`Auto`（按按键物理位置：AZERTY 键盘用 ZQSD，QWERTY 键盘用 WASD）、`Azerty`（按键帽字符：Z Q S D，A 向下，E 向上）、`Qwerty`（按键帽字符：W A S D，Q 向下，E 向上）。 |

<a id="edit-editing-defaults"></a>
## `[edit]`：编辑默认设置

位于**设置 > 编辑**、网格快捷键以及**地图**和**工具**菜单。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `grid_size` | `16.0` | 全局网格大小，范围为 0.01 到 4096。对应工具栏网格输入框、`[` 和 `]` 键。 |
| `snap_to_grid` | `true` | 对齐网格。位于**地图 > 对齐网格**（`Shift+W`）。 |
| `show_grid` | `true` | 绘制 2D 网格。位于**地图 > 显示网格**（`Shift+G`）。 |
| `texture_lock` | `true` | 移动和旋转笔刷时，纹理随之同步移动和旋转。位于**工具 > 纹理 > 纹理锁定**（`Shift+L`）。 |
| `texture_scale_lock` | `false` | 缩放笔刷时，纹理随之同步缩放。位于**工具 > 纹理 > 纹理缩放锁定**（`Shift+K`）。 |
| `select_mode` | `"Groups"` | 点击选择的对象粒度：`Groups`（组）、`Objects`（对象）、`Solids`（固体）。位于**编辑 > 选择模式**。 |
| `default_material` | `"dev/dev_measuregeneric01b"` | 新建笔刷的默认材质。 |
| `default_texture_scale` | `0.25` | 新建面的默认纹理缩放。 |
| `default_lightmap_scale` | `16` | 新建面的默认光照贴图比例。 |
| `default_point_entity` | `"info_player_start"` | 未选择其他实体时，实体工具默认使用的实体类。 |
| `default_brush_entity` | `"func_detail"` | **绑定为实体**默认使用的实体类。 |
| `undo_levels` | `500` | 保留的撤销步数上限。 |
| `autosave_minutes` | `5` | 自动保存间隔，单位为分钟（**设置 > 常规 > 自动保存**；设为 0 则关闭自动保存）。 |
| `autosave_keep` | `10` | 每张地图保留的自动保存副本数量。 |
| `arrow_key_nudge` | `true` | 方向键可在 2D 视图中微调选区。 |
| `paste_offset` | `true` | 粘贴的对象会进行偏移，以免与原对象完全重叠。 |
| `new_brush_color` | none | 赋予新建笔刷的显示颜色 `[r, g, b]`；为 none 时使用 Hammer 的随机默认颜色。 |
| `undo_restores_selection` | `true` | 选择变更也计入撤销步骤：`Ctrl+Z` 可恢复上一次选区（包括选中的面）。此类步骤绝不会将地图标记为已修改。 |
| `keep_displacements_on_cut` | `true` | 裁剪、切片、挖切和求交操作会在切割后的块上保留置换（位于网格线上时保持精确，其余位置重新采样并自动缝合接缝）；关闭时，切割面会像在 Hammer 中一样变为平面笔刷面。位于**设置 > 编辑**。 |
| `rename_updates_references` | `false` | 修改实体名称时，在同一次撤销步骤中同步更新引用旧名称的输出、父级（parent）、过滤器、名称键及名称参数（当仍有其他实体使用旧名称时保留原引用；通配符和 AddOutput 保持不变）。位于**设置 > 编辑**。 |
| `clean_keys_on_class_change` | `true` | 更改实体类时，在同一次撤销步骤中移除新 FGD 类未定义的键（例如原道具的 model、skin、solid 等）；名称、原点（origin）、角度（angles）和输出会保留。位于**设置 > 编辑 > 移除新类不使用的键值**。 |

<a id="ui-interface"></a>
## `[ui]`：界面

位于**设置 > 常规**、**视图 > 面板**菜单以及界面布局本身。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `theme` | `"Dark"` | `Dark`（深色）或 `Light`（浅色）。 |
| `ui_scale` | `1.0` | 界面缩放比例。 |
| `accent_color` | none | 高亮、当前激活工具和选中状态的强调色（RGB）；缺省时使用黑白配色风格。 |
| `show_texture_browser` | `true` | 右侧停靠栏的“纹理”选项卡。 |
| `show_entity_properties` | `true` | “实体”选项卡。 |
| `show_visgroups` | `true` | “可见组”选项卡。 |
| `show_outliner` | `false` | “大纲视图”选项卡。 |
| `show_model_browser` | `false` | “模型”选项卡。 |
| `show_console` | `true` | “控制台”面板。 |
| `dock_width` | `380.0` | 右侧停靠栏的宽度，单位为点（可拖动其左边缘调整；最小 220）。 |
| `console_height` | `150.0` | 控制台的高度，单位为点（可拖动其上边缘调整；最小 60）。 |
| `floating_panels` | `[]` | 在编辑器内以独立可移动窗口显示的侧边面板。使用**浮动面板**或**停靠面板**进行管理。 |
| `collapsed_dock` | `[]` | 通过分隔线箭头折叠的右侧边栏区域（`selection`、`tabs`）。 |
| `thumbnail_size` | `96.0` | 纹理浏览器缩略图的大小。 |
| `split_x`、`split_y` | `0.5`、`0.5` | 2x2 视口分隔条的位置（0 到 1）。 |
| `quadrants` | `[0, 1, 2, 3]` | 每个象限对应的视图：0 = 3D，1 = 顶视图，2 = 前视图，3 = 侧视图，4 = 2D 逻辑视图。 |
| `background_image` | `""` | 绘制在整个窗口上的背景图像（空字符串表示无）。 |
| `background_opacity` | `0.15` | 背景图像的不透明度，0 到 1。 |
| `background_offset` | `[0.0, 0.0]` | 背景图像相对于居中位置的偏移量，单位为点。 |
| `background_zoom` | `1.0` | 背景图像在刚好覆盖窗口尺寸基础上的缩放倍数。 |
| `background_hide_3d` | `true` | 不在 3D 视图上方绘制背景图像。 |
| `native_frames` | `false` | 使用系统的标题栏和窗口边框，而非 Hammer Pro 自绘边框（适用于远程桌面或部分窗口管理器）。立即生效。 |
| `start_fullscreen` | `true` | **启动时最大化**的历史键名。在 Windows 工作区内最大化启动，保持任务栏可访问且最小化、最大化/还原和关闭按钮可见。`F11`（**最大化窗口**）可在最大化与还原状态间切换，并保留之前的窗口位置和大小。下次启动时生效。 |
| `uv_window`、`portals_window` | none | UV 编辑器窗口和传送门窗口作为独立窗口时的上次位置（由 Hammer Pro 自动写入）。 |

<a id="game-game-content-and-entity-definitions"></a>
## `[game]`：游戏、内容与实体定义

位于**设置 > 游戏**。更改会在点击**应用并重新加载内容**或关闭窗口时生效。参见[游戏设置](../getting-started/game-setup.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `game` | `"gmod"` | 制作地图所针对的目标游戏：游戏目录中的 ID（`gmod`、`tf`、`portal2` 等）、`steamapps/sourcemods` 下模组的 `mod:<folder>`，或其他游戏目录的 `dir:<path>`。系统会挂载其内容、加载其 FGD 并按其格式编译地图。参见[目标游戏](../compiler/target-games.md)。 |
| `game_dirs` | `{}` | 你手动指定的游戏目录（游戏 ID = 包含 `gameinfo.txt` 的目录），用于替代在 Steam 中自动查找到的目录。 |
| `gmod_root` | none | Garry's Mod 目录（包含 `garrysmod` 和 `bin` 的目录）。缺省时在启动时自动检测。 |
| `mount_addons` | `true` | 挂载 `garrysmod/addons`（文件夹和 `.gma`）。 |
| `mount_workshop` | `false` | 挂载创意工坊附加组件（包括旧版 `.bin`）。 |
| `mount_cfg` | `true` | 挂载 `mount.cfg` 中配置的游戏。 |
| `mount_server_content` | `true` | 挂载从服务器下载的内容（`garrysmod/download`、`garrysmod/cache/workshop`）。 |
| `extra_game_dirs` | `[]` | 额外挂载的游戏目录。 |
| `mount_app_ids` | `[]` | 按 AppID 和优先级顺序挂载内容的 Steam 游戏（例如 `[240, 440]`）。每个游戏都会在 Steam 库中查找并从其 `gameinfo.txt` 挂载。参见[游戏设置](../getting-started/game-setup.md#steam-games-by-appid)。 |
| `custom_texture_dirs` | `[]` | 自定义纹理目录：包含 `path`、`prefix`（当目录不在 `materials` 目录树下时使用的材质名称前缀）以及 `enabled`、`include_models` 的表。参见[自定义纹理目录](../features/custom-texture-folders.md)。 |
| `extra_fgds` | `[]` | 在游戏主 FGD 之后加载的额外 FGD 文件。 |
| `fgd_override` | none | 替换游戏的主 FGD 文件。 |
| `map_dir` | none | 新建地图和打开对话框的默认目录。 |
<a id="compile-compiling"></a>
## `[compile]`：编译

**设置 > 编译** 以及 [编译窗口](../compiler/compile-window.md)。旧版本写入的已移除设置项（外部编译器路径）的键会被忽略。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `preset` | `"Normal"` | `Draft`、`Normal`、`Final` 或 `Custom`（下方对应的分步模式）。 |
| `lighting` | `"Ldr"` | `Ldr`、`Hdr` 或 `Both`。 |
| `run_bsp`, `run_vis`, `run_rad` | `true` | `Custom` 预设的步骤：几何体、可见性、光照。 |
| `bsp_mode` | `"Normal"` | `Custom` 预设的几何体模式：`Normal`、`OnlyEnts`、`OnlyProps`。 |
| `vis_mode` | `"Normal"` | `Custom` 预设的可见性模式：`Fast` 或 `Normal`。 |
| `rad_mode` | `"Normal"` | `Custom` 预设的光照模式：`Draft`、`Normal`、`Final`。 |
| `pack_custom_content` | `true` | 将自定义内容打包到 BSP 中（参见 `pack_policy`）。 |
| `pack_policy` | `"ReleaseOnly"` | `ReleaseOnly`（仅在 Final 编译和发布时打包；迭代构建使用开发附加组件）或 `Always`。 |
| `dev_addon` | `true` | 迭代构建会将自定义内容复制到 `garrysmod/addons/hammerpro_dev`，而不是直接打包。 |
| `export_custom_materials` | `false` | 导出自定义材质。 |
| `copy_to_maps` | `true` | 将 BSP 复制到游戏的 `maps` 文件夹。 |
| `bsp_beside_vmf` | `false` | 将最终 BSP 保存在源 VMF 旁，中间文件存放在应用程序缓存中，而非本地构建文件夹。 |
| `maps_dir_override` | 无 | BSP 复制到的目标文件夹（未设置时默认为 `garrysmod/maps`）。 |
| `launch_game` | `true` | 编译完成后运行游戏。 |
| `launch_via_steam` | `false` | 通过 Steam 启动游戏。 |
| `game_exe_path` | 无 | 游戏可执行文件路径（未设置时自动检测）。 |
| `model_compiler` | 无 | Propper、合并道具和编译 QC 所使用的模型编译器程序（未设置时使用游戏的 `bin/win64/studiomdl.exe`，否则为 `bin/studiomdl.exe`）。诸如 NekoMDL 等直接替代品也适用。**设置 > 编译 > 模型编译器**。程序缺失时会按名称报错。MCP：`set_model_compiler`（需 `confirm`）。 |
| `model_compiler_args` | `""` | 模型编译器的额外参数，添加在 `-game <folder> -nop4 -verbose` 之后、QC 文件之前。 |
| `game_args` | `"-console -dev"` | 游戏启动参数；启动弹出框中的快速启动选项会修改该项。 |
| `threads` | 无 | 编译器线程数（未设置时自动分配，启用 `low_priority` 时会为编辑器保留一个核心）。 |
| `low_priority` | `true` | 为编辑器保留一个核心。 |
| `extra_bsp_args` | `""` | `hammerpro --bspc` 的额外参数。 |
| `extra_rad_args` | `""` | `hammerpro --rad` 的额外参数。 |
| `bsp_flag_choices`, `rad_flag_choices` | `{}` | 在选项菜单中强制开启或关闭的标志：flag = `{ on = true, value = "4" }`。参见 [编译选项](../compiler/compile-options.md)。 |
| `save_before_compile` | `false` | 编译前保存地图（编译始终使用快照，绝不会修改原地图文件）。 |
| `load_pointfile_on_leak` | `true` | 地图发生泄漏时加载泄漏路径点文件。 |
| `finish_sound` | `true` | 编译结束时播放提示音（成功时清脆明亮，失败或泄漏时柔和低沉，取消时不播放）。 |
| `finish_sound_volume` | `0.6` | 该提示音的音量，范围 0 到 1。 |
| `stop_on_leak` | `true` | 地图发生泄漏时在几何体编译阶段后停止。 |
| `compile_hidden` | `false` | 同时编译在编辑器中隐藏的对象。 |
| `compile_cordon_only` | `true` | 启用隔离区时，仅编译隔离区内的区域（输出为 `<map>_cordon`）。 |
| `cordon_material` | `"TOOLS/TOOLSSKYBOX"` | 已不再读取：封闭材质由 `visibility.cordon_material` 控制。 |
| `smart_recompile` | `true` | 根据更改内容选择开销最低的编译管线（Draft 和 Normal）。 |
| `background_precompile` | `false`（2.1.1 更新中已为所有用户关闭） | 当编辑器空闲时在后台以最低优先级编译，最多使用一半逻辑核心（始终保留 2 个空闲核心）。需要 8 个或更多逻辑核心。 |
| `progressive` | `false` | 立即游玩：先以 Draft 质量编译并启动游戏，然后在后台完成光照计算并热替换地图。 |
| `progressive_preset` | `"Normal"` | 该后台光照的质量（窗口中无对应控件）。 |
| `history` | `true` | 为每张地图保留编译耗时历史记录。 |
| `static_prop_lighting` | `true` | 在 Normal 和 Final 质量下允许使用 `-StaticPropLighting`。 |
| `static_prop_shadows` | `true` | 静态道具投射阴影（关闭时会添加 `-nostaticpropshadows`）。 |
| `raytracing` | `on = false`, `quality = "Normal"`, `device = "Auto"`, `seed = 0`, `bump = true` | 光照步骤的光线追踪（`[compile.raytracing]`）：`on`、`quality`（`Draft`、`Normal`、`Final`、`Optimal`）、`device`（`Auto`、`Gpu`、`Cpu`）、`seed`、`bump`、`config`（`Default`、`Optimal`、`Custom`）、各项效果 `ao`、`ao_strength`、`ao_radius`、`shafts`、`shaft_intensity`、`shaft_length`、`shaft_softness`、`shaft_light_color`、`shaft_source`（`Sun`、`SunAndSpots`）、`shaft_dust`、`glow`、`glow_intensity`、`auto_cubemaps`、`tonemap`、`color_correction`、`preview_gpu_share`（光线追踪预览占用的显卡比例，0 表示自动，否则为 0.1 到 1；从不用于正式编译），以及参数 `min_samples`、`max_samples`、`bounces`、`threshold`、`light_size`、`sun_angle`、`sky_samples`、`denoise`、`supersample`、`prop_samples`、`chunk`（未设置时自动采用所选质量对应的默认值）。参见 [光线追踪](../compiler/compile-options.md#ray-tracing)。 |
| `expert` | `false` | 专家模式：运行选定的配置方案而非预设。 |
| `profiles` | `[]` | 专家配置方案：`name` 和 `steps`（`enabled`、`action`、`program`、`args`、`continue_on_error`）。 |
| `active_profile` | `0` | 当前选中配置方案的索引。 |
| `compilers` | `[]` | 自定义编译器及你对已检测编译器的修改：`id`（`user:N` 或 `detected:...`）、`name`、`mode_flags`、`steps`（`kind`：`bsp`、`vis`、`rad`、`copy`、`game` 或 `custom`；`enabled`、`exe`、`options`（标志到值的映射，开关类标志为 `""`）、`extra`、`args`、`workdir`、`continue_on_error`）。参见 [选择编译器](../compiler/compilers.md)。MCP 可通过 `create_compiler` 和 `set_compiler` 修改。 |
| `compiler_by_game` | `{}` | 各游戏使用的编译器：游戏 ID 到编译器 ID 的映射。未列出的游戏使用 Hammer Pro 自带编译器。MCP 可通过 `select_compiler` 修改。 |
| `separate_window` | `true` | 编译并运行窗口作为独立窗口显示。 |
| `window` | 无 | 该窗口上次的位置。 |

<a id="browser-asset-browsers"></a>
## `[browser]`：资产浏览器

纹理、模型、声音和粒子浏览器，以及 **设置 > 实体与浏览器**。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `favorites` | `[]` | 收藏的材质。 |
| `recent_materials` | `[]` | 最近使用的材质（最多 64 个）。 |
| `hide_tool_textures` | `false` | 在纹理浏览器中隐藏工具纹理。 |
| `hidden_shaders` | `[]` | 需要隐藏其材质的着色器（例如 `vertexlitgeneric` 会隐藏模型材质）。 |
| `only_used_in_map` | `false` | 仅显示地图中已使用的材质。 |
| `last_filter` | `""` | 上次搜索的文本。 |
| `excluded_folders` | `[]` | 在纹理浏览器中隐藏的材质文件夹（`folder` 或 `folder/sub`）。 |
| `fgd_exclusions` | `true` | 同时隐藏 FGD 中排除的文件夹（`@MaterialExclusion`）。 |
| `show_alpha` | `false` | 在棋盘格背景上绘制带 Alpha 通道材质的缩略图。 |
| `show_sound_browser` | `false` | 声音浏览器停靠标签页。 |
| `show_particle_browser` | `false` | 粒子浏览器停靠标签页。 |
| `model_grid_view` | `true` | 模型浏览器以渲染模型的网格视图显示（关闭时为列表视图）。 |
| `tile_size` | `96.0` | 模型和粒子图块大小，48 到 256 磅。 |
| `gmod_only` | `false` | 模型、声音和粒子浏览器仅列出 Garry's Mod 原生内容。 |
| `model_prop_class` | `""` | 从模型浏览器放置模型时的道具类型（拖放、**用于新道具**、双击）：留空为自动选择，或指定为 `prop_static`、`prop_physics`、`prop_physics_multiplayer`、`prop_dynamic`。没有物理模型的模型会从 `prop_physics` 回退。 |
| `sound_volume` | `0.8` | 声音预览音量，0 到 1。 |
| `sound_autoplay` | `true` | 选中声音时自动播放。 |

<a id="selection"></a>
## `[selection]`

**设置 > 选择**。参见 [选择工具](../features/selection-tool.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `clone_keeps_visgroups` | `true` | 拖动复制生成的副本保留原对象所在的可见组。 |
| `rotation_snap_deg` | `15.0` | 旋转手柄和操纵器圆环的旋转步长，1 到 180 度。 |
| `free_rotation_with_alt` | `false` | 按住 Alt（而非 Ctrl）进行无步长自由旋转。 |
| `handle_size` | `7.0` | 2D 手柄大小，4 到 16 磅。 |
| `shift_arrow_clones` | `true` | `Shift` + 方向键将选中项向对应方向复制移动一个网格步长；1 单位微调则改为 `Alt` + 方向键。 |
| `gizmo_local` | `false` | 单个点实体的操纵器跟随其自身角度（`Ctrl+J`）。 |
| `click_to_zoom` | `false` | 相机工具点击 2D 视图时放大（`Ctrl` + 点击为缩小）。 |
| `stretch_handles` | `true` | 在 3D 视图中选中项表面显示用于拉伸的箭头手柄。 |
| `live_transform` | `true` | 与 Hammer++ 相同，在拖动、旋转或缩放期间在所有视图中实时绘制新位置上的真实对象（原位置显示淡色轮廓）。`false`：仅显示轮廓预览。 |
| `live_transform_limit` | `1500` | 超过此对象数量的选区将保持轮廓预览（1 到 100000）。若实时预览过慢而无法保持流畅帧率，也会回退到轮廓预览。 |
| `click_cycles_gizmo` | `true` | 在 3D 视图中，点击选中项或右键点击操纵器会像 Hammer++ 一样在移动、旋转、缩放模式间循环切换。`false`：在同一位置再次点击会穿透选取后方的对象。 |
| `middle_click_selects` | `true` | 使用选择工具时，不拖动的鼠标中键点击会选中光标下的对象。`false`：中键仅用于平移视图。 |
| `box_confirm` | `false` | 可调整框选：在 2D 视图中绘制选择框后等待按 `Enter` 确认（Hammer++ 风格），其手柄可调整选框大小，在框内拖动可移动选框，按 `Esc` 取消。`false`（自 2.0.3 起的默认值）在松开鼠标时立即选中。由 2.0.2 保存的设置会在升级时一次性切换为 `false`。 |
| `random_yaw_min` | `0.0` | **随机 Z 轴旋转**：最小旋转角度（-360 到 360 度）。 |
| `random_yaw_max` | `360.0` | **随机 Z 轴旋转**：最大旋转角度（最多比最小值高 360 度）。 |
| `random_yaw_snap` | `0.0` | **随机 Z 轴旋转**：旋转步长，单位为度（0 为自由角度，最大 180）。 |
| `random_tilt` | `false` | **随机 Z 轴旋转** 同时略微倾斜俯仰角 (pitch) 和翻滚角 (roll)。 |
| `random_tilt_deg` | `3.0` | 俯仰角和翻滚角的最大倾斜角度，0 到 45 度。 |

<a id="brush"></a>
## `[brush]`

**设置 > 笔刷**。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `reorient_primitives` | `true` | 在前视图或侧视图中绘制的基本几何体会沿该视图的深度轴朝向摆放。 |
| `block_draw.direction_preview` | `true` | 3D 中的方块工具：拖动前显示带轴向标签的箭头并高亮目标面。 |
| `block_draw.snap_contact` | `true` | 3D 中的方块工具：高度会在与基底区域射线命中的第一个表面齐平处停止。 |
| `block_draw.limit_to_face` | `false` | 3D 中的方块工具：基底区域限制在起始点击的那个面内部。 |
| `block_draw.no_overlap` | `false` | 3D 中的方块工具：高度会在与方块相交的第一个笔刷处停止；无法创建重叠的方块。 |
| `block_draw.hover_ignores_depth` | `true` | 3D 中的方块工具：悬停高亮绘制在所有物体之上；关闭时会被前方物体遮挡。 |
| `block_draw.hover_opacity` | `0.16` | 3D 中的方块工具：悬停高亮的填充不透明度，0 到 1。 |
| `clip_measurements` | `true` | 裁剪工具显示裁剪线的长度和角度。 |
| `clip_current_material` | `false` | 切面使用当前材质（关闭时复制最相似面的材质）。 |
| `detail.split` | `"selection"` | **设为 func_detail**：每个选区生成一个 func_detail（`"selection"`）或每组相连笔刷生成一个（`"cluster"`）。 |
| `detail.check_sealing` | `true` | **设为 func_detail** 会将用于封闭地图的笔刷保留为世界笔刷（操作前会先询问）。 |
| `detail.tint` | `false` | func_detail 笔刷在 3D 视图中带有蓝色着色，在 2D 视图中显示蓝色轮廓。 |
| `detail.max_size`, `detail.steps`, `detail.trims`, `detail.pillars`, `detail.small`, `detail.complex`, `detail.in_selection` | `1024`, `true`, `true`, `true`, `true`, `true`, `false` | **选择 func_detail 候选项** 的过滤条件（参见 [func_detail](../features/func-detail.md)）。 |
<a id="workflow"></a>
## `[workflow]`

**设置 > 视口**（控制）、**设置 > 常规**（地图）、**设置 > 键盘**（快捷键方案），以及**视图**和**窗口**菜单。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `keymap_preset` | `"HammerPro"` | 快捷键方案：`HammerPro`、`Hammer`、`HammerPlusPlus`。你自定义的快捷键会保留在最上层。 |
| `nav_scheme` | `"HammerPro"` | 相机控制方案：`HammerPro`（右键拖动旋转视角，WASD 飞行，中键拖动平移）、`Hammer`（额外支持空格 + 左键拖动旋转视角、空格 + 右键拖动平移、左键 + 右键拖动移动、方向键旋转视角）、`HammerPlusPlus`（类似 Hammer++：中键拖动在 3D 视图中旋转视角并飞行，右键绝不移动相机而留给工具使用，同时保留 Hammer 的 `Space`（空格）和双键手势）。 |
| `invert_mouse_x` | `false` | 环顾四周时反转鼠标水平轴。 |
| `camera_smoothing` | `true` | 平滑 3D 相机：飞行加减速，以及跟随队友时平滑过渡。`false`：按下或松开移动键的当帧立即启动和停止。操作：`toggle_camera_smoothing`。 |
| `fly_response` | `0.07` | 飞行相机达到目标速度所需的秒数，范围 0 到 0.5（0 表示立即达到）。 |
| `grid_step_factor` | `2.0` | `[` 和 `]` 的缩放倍率，范围 1.25 到 10。设为 2 时，对应从 1/8 到 4096 的 2 的幂次。 |
| `ctrl_wheel` | `"GridSize"` | 在 2D 视图中按住 `Ctrl` 滚动滚轮：`GridSize` 或 `ZoomAll2d`。 |
| `link_2d_zoom` | `false` | 缩放一个 2D 视图时同步缩放其他 2D 视图。 |
| `drag_autopan` | `false` | 在 2D 视图中按住左键将对象拖近或拖出视图边缘时自动滚动视图，光标越远滚动越快，与 Hammer 相同。 |
| `units` | `"Units"` | 状态栏显示的长度单位：`Units`、`Inches`、`FeetInches`、`Meters`（1 单位 = 2.54 厘米）。 |
| `show_view_info` | `false` | 在 3D 视图中显示帧率、相机位置和角度（`O`）。 |
| `show_bounds` | `false` | 显示可见对象的黄色包围盒。无快捷键（`I` 为交互式内嵌操作）：可在**视图 > 显示选项 > 包围盒**中切换。 |
| `show_toolbar`, `show_tool_palette`, `show_status_bar` | `true` | **视图 > 面板**。 |
| `tool_palette_columns` | `1` | 将工具面板设为单列或双列（`2`：按钮并排显示）。右键单击工具面板、选择**视图 > 面板 > 双列工具面板**，或在**设置 > 常规 > 工具面板**中设置。 |
| `toolbar_rows` | `1` | `2`：当窗口过窄时工具栏会换行到第二行，而不是把工具组收纳进 **»**。右键单击工具栏、选择**视图 > 面板 > 双行工具栏**，或在**设置 > 常规 > 工具栏**中设置。 |
| `toolbar_order` | `[]` | 工具栏分组的排列顺序（ID 为 `file`、`edit`、`grid`、`groups`、`hide`、`cordon`、`display`、`show`、`render`）；未列出的分组按默认顺序紧随其后，`compile` 始终保持在最右端。留空则使用默认顺序。 |
| `toolbar_hidden` | `[]` | 隐藏的工具栏分组（上述 ID 以及 `compile`）和按钮（按钮的操作 ID，或 `grid_size`、`render_mode`、`props_2d`、`primitive_stats`；编译按钮通过其分组 ID `compile` 隐藏）。右键单击工具栏 > **自定义工具栏**；**重置工具栏**会将其清空。 |
| `show_history` | `false` | 撤销历史记录选项卡。 |
| `layouts` | `{}` | 已保存的布局（**窗口 > 布局 > 保存布局...**），最多 32 个：`quadrants`、`split_x`、`split_y`、`maximized`、`panels`。 |
| `open_in_new_tab` | `true` | 打开的地图各自占用新选项卡（关闭时：替换当前地图）。 |
| `team_live_edits` | `true` | 团队制图 (Team Mapping)：在绘制或拖动过程中实时将操作发送给其他参与者（关闭时：仅在操作结束时发送）。参见[团队制图 (Team Mapping)](../features/team-mapping.md)。 |
| `team_share_scripts` | `true` | 团队制图主机：共享脚本和命令实体及其输入（`lua_run`、`logic_script`、`point_servercommand`、`point_clientcommand`、`Command`、`RunScriptCode`、`RunScriptFile`、`RunPassedCode`）。关闭时：主机将其保留在自己的电脑上，并拒绝其他参与者添加或修改这些内容。参见[团队制图 (Team Mapping)](../features/team-mapping.md)。 |

<a id="instances"></a>
## `[instances]`

**设置 > 实例**与**工具 > 实例化**。参见[实例](../features/instances.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `display` | `"Tinted"` | `func_instance` 的内容显示方式：`Hidden`、`Tinted`、`Normal`。 |
| `folder` | `"instances"` | 新建实例的文件夹，相对于地图文件夹的路径（或绝对路径）。 |
| `collapse_skips_hidden` | `true` | 折叠实例时跳过实例文件中被隐藏的对象。 |
| `outline_selected` | `true` | 为选中实例的内容绘制轮廓并标出其文件名。 |
| `show_context` | `true` | 在编辑实例时，以着色且只读的方式绘制周围的地图上下文。 |

<a id="visibility"></a>
## `[visibility]`

**设置 > 隔离区与可见组**。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `cordon_material` | `"tools/toolsskybox"` | 隔离区编译时用于封闭边界的笔刷材质。 |
| `shade_outside_2d` | `true` | 在 2D 视图中对隔离区外部区域进行遮罩着色。 |
| `shade_opacity` | `0.45` | 该遮罩的不透明度，范围 0 到 1。 |
| `show_cordon_names` | `true` | 在 2D 视图中显示隔离区名称。 |
| `move_remove_others` | `true` | **移动到可见组**时将对象从其他所属可见组中移除。 |
| `move_hide` | `false` | 执行**移动到可见组**后隐藏该可见组。 |

<a id="helpers"></a>
## `[helpers]`

**设置 > 辅助对象**与**视图 > 显示选项**。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `helper_scope` | `"Selected"` | 辅助对象（半径、圆锥、目标连线）的显示范围：`Selected`（仅选中实体）或 `All`（全部实体）。与 Hammer 相同，在两种模式下都会为所有实体绘制 `line()` 和 `cylinder()` 辅助对象（`path_track`、`path_corner`）的路径连线。 |
| `connections` | `"Selected"` | I/O 连线：`Off`、`Selected`、`All`。 |
| `show_overlays` | `true` | 在对应的面上绘制 `info_overlay`。 |
| `show_editor_objects` | `true` | 辅助几何体与标签（不包含实体图标）。 |
| `show_entity_icons` | `true` | 点实体在 3D 视图中像 Hammer 一样绘制其 FGD 图标精灵，当游戏内容缺少该图标时显示内置图标；关闭则显示彩色方块。此项独立于 `show_editor_objects`。 |
| `show_entity_names` | `true` | 在 2D 视图中显示点实体的名称。 |
| `show_brush_centers` | `true` | 在 2D 视图中为每个可见笔刷的中心绘制一个保持屏幕固定大小的小 x 标记。 |
| `show_ropes` | `true` | 按游戏内的下垂效果绘制绳索。 |
| `simulate_ropes` | `false` | 对绳索进行物理模拟动画，使其自然垂落并在未启用 NoWind 时响应 env_wind。 |

<a id="mesh"></a>
## `[mesh]`

**设置 > 顶点与置换**。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `uv_lock` | `false` | 顶点工具：纹理跟随移动的顶点变化。 |
| `live_preview` | `true` | 顶点工具：拖动时实时预览固体的新形状。 |
| `four_way_blends` | `true` | 绘制 Alpha 时可绘制四向混合材质（4-way blend）的 4 张纹理。 |
| `noise_min`, `noise_max` | `-4.0`, `4.0` | **为置换添加噪点**的高度范围。 |
| `mesh_export_meters` | `false` | **置换转网格**导出时使用米而不是 Source 单位。 |
| `mesh_export_z_up` | `false` | **置换转网格**导出时采用 Z 轴朝上而不是 Y 轴朝上。 |
| `disp_tool` | `{}` | 按名称存储置换工具面板上的所有选项（由该工具自动写入）。 |

<a id="vertex"></a>
## `[vertex]`

**设置 > 顶点与置换**，**顶点工具**部分。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `merge_prompt` | `"off"` | 当顶点移动结束时，若同一固体的顶点彼此重合：`"off"` 与早期版本一样静默合并，`"ask"` 弹出提示**这些顶点彼此重合。是否合并？**，`"always"` 始终合并，`"never"` 撤销该次移动。 |

<a id="entities"></a>
## `[entities]`

**设置 > 实体与浏览器**；`[entities.path]` 来自路径工具选项。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `io_esc_delimiter` | `true` | 新建输出时使用 ESC 分隔符（允许参数中包含逗号）。 |
| `paste_targetname` | `false` | **粘贴键值**时同时粘贴实体名称。 |
| `texture_decimals` | `4` | 面编辑输入框的小数位数，范围 0 到 6。 |
| `texture_shift_step` | `1.0` | 偏移输入框的拖动步长。 |
| `texture_scale_step` | `0.005` | 缩放输入框的拖动步长。 |
| `crowbar_exe` | none | 在模型检视器中选定的 Crowbar 可执行文件路径。 |
| `path.class` | `"path_corner"` | 新建路径点的类名。 |
| `path.base_name` | `"path"` | 路径点的基础名称（`path_1`、`path_2`...）。 |
| `path.close_loop` | `false` | 结束路径时将最后一个点连接到第一个点。 |
| `path.relink_on_delete` | `true` | 删除路径点时自动重新连接其相邻点。 |
| `path.surface_offset` | `0.0` | 在 3D 视图中放置路径点时高出表面的高度，范围 -1024 到 1024。 |
<a id="render"></a>
## `[render]`

**设置 > 渲染** 与 **视图 > 显示选项**。参见 [渲染模式与显示](../features/render-modes-display.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `grid_3d` | `false` | 笔刷表面上的 3D 网格（`P`）。 |
| `grid_3d_opacity` | `0.45` | 其不透明度。 |
| `grid_3d_fade_cells` | `64.0` | 超出此数量的网格单元后淡出。 |
| `near_plane` | `1.0` | 近裁剪距离，范围为 0.5 到 16 单位。 |
| `model_distance` | `0.0` | 距离超过此值的模型将显示为边界框（0 表示无限制）。 |
| `lod_distances` | `[0.0, 0.0]` | 复杂模型的 LOD 1 与 LOD 2 切换距离（0 表示始终全细节）。窗口中没有此项控件。 |
| `models_in_2d` | `"SelectedOnly"` | `Boxes`、`Wireframe`、`SelectedOnly`。 |
| `collision_models` | `false` | 在模型上方显示碰撞模型。**视图 > 诊断 > 碰撞模型**。 |
| `collision_only` | `false` | 仅显示碰撞模型。 |
| `fill_selected_2d` | `true` | 在 2D 视图中填充已选中的面。 |
| `fill_selected_2d_opacity` | `0.2` | 该填充的不透明度。 |
| `camera_in_2d` | `true` | 在 2D 视图中绘制 3D 相机。 |
| `vertex_dots_2d` | `true` | 放大时将笔刷顶点显示为圆点。 |
| `icons_in_2d` | `true` | 在 2D 视图中显示实体图标。 |
| `icons_in_2d_px` | `16.0` | 图标的像素大小。 |
| `use_visgroup_colors` | `false` | 2D 线框颜色来自可见组。 |
| `object_colors_2d` | `true` | 2D 视图以对象的显示颜色绘制对象（参见 [显示颜色](../features/display-colors.md)）；关闭时为经典外观。 |
| `object_colors_3d` | `false` | 3D 视图在线框和平直模式下也使用显示颜色。 |
| `highlight_invalid` | `true` | 将无效笔刷绘制为红色。 |
| `render_effects` | `true` | 预览渲染量、渲染模式、颜色、身体组、动画与缩放。 |
| `sky_preview` | `true` | 3D 视图后方的 2D 天空盒。 |
| `skybox_3d` | `true` | `sky_camera` 周围的 3D 天空盒（`Alt+V`）。 |
| `sky_see_through` | `false` | 隐藏 `toolsskybox` 面，使天空直接透出。 |
| `water_preview` | `true` | 按游戏内效果绘制水面。 |
| `detail_preview` | `false` | 在 3D 相机周围散布 `%detailtype` 材质的草丛与细节物体（参见 [细节道具预览](../features/detail-props-preview.md)）。 |
| `water_detail` | `"ReflectAll"` | 类似于游戏中的“水面细节”视频选项：`ReflectAll`（相当于 r_waterforceexpensive 与 r_waterforcereflectentities：在所有距离均使用高质量水面，反射世界、道具、笔刷实体、天空以及沿水面镜像重绘的 3D 天空盒）、`ReflectWorld`（相机附近使用高质量水面，超过 `$cheapwaterenddistance` 后使用简化水面，仅在存在 `$reflectentities` 时反射道具与笔刷实体；遵循 `$reflectskyboxonly` 与 `$reflect3dskybox 0`）、`Simple`（所有位置均使用简化水面）。 |
| `fog_preview` | `true` | 在 3D 视图和玩家视图中预览 `env_fog_controller` 的雾效（Fog Enable、颜色、混合、起始距离、结束距离、最大密度、farz）。 |
| `fog_volume_preview` | `true` | 为 `fog_volume` 笔刷绘制轮廓并填充其雾效（使用控制器的雾效，或带有警告标签的默认外观）；玩家视图在进入其中时会采用该控制器的雾效。 |
| `fog_volume_texture` | `true` | 在 3D 视图中绘制 `fog_volume` 笔刷的材质。 |
| `fish_preview` | `true` | 绘制 `func_fish_pool` 实体的鱼群。 |
| `fish_swim` | `true` | 预览的鱼群会游动。 |
| `normal_maps` | `true` | 法线贴图为表面提供凹凸立体感。 |
| `player_compiled_lighting` | `true` | 玩家视图使用已编译地图的光照贴图。 |
| `cubemaps` | `true` | `$envmap` 材质反射其立方体贴图。 |
| `cubemaps_auto` | `true` | 地图修改后自动重新生成立方体贴图。 |
| `light_shadows` | `16` | 光照（Lit）模式下带阴影的点光源与聚光灯数量，0 到 64（视野中最亮的优先）。 |
| `lit_indirect` | `true` | 光照（Lit）模式通过后台使用编译器烘焙地图，获取天空光以及其他表面反弹的间接光照。 |
| `model_lods` | `true` | 每个道具均按照游戏为其选择的细节层次（LOD）绘制，依据其模型的切换距离及在屏幕上所占大小。关闭时始终绘制每个模型的最高精度层级。 |
| `game_pixel_grid` | `true` | 3D 视图在与游戏（Direct3D 9）相同的像素网格上采样，这与 Vulkan 和 Direct3D 12 使用的网格相差半个像素，从而使预览截图与游戏截图对齐。 |
| `sun_glow` | `true` | 在 3D 视图中像游戏内一样绘制 `env_sun` 实体的太阳精灵与辉光（包括方向、`size`、`overlaysize`、`rendercolor`、`overlaycolor`、`material`、`overlaymaterial`、`HDRColorScale`、视野中心周围 40 度范围内的淡出以及被遮挡后的淡出）。 |
| `light_preview_hdr` | `true` | 光照（Lit）模式使用 HDR 光照数值（`_lightHDR`、`_lightscaleHDR`、`_ambientHDR`、`_AmbientScaleHDR`）。 |
| `projected_textures` | `true` | `env_projectedtexture` 实体（前 16 个）在光照（Lit）模式、烘焙预览与玩家视图中投射其纹理和光照。 |
| `sky_occlusion` | `true` | 在光照（Lit）模式下，`_ambient` 天空光仅能照亮可以看到天空的表面。 |
| `tone_mapping` | `"Auto"` | 带光照的视图（光照模式、烘焙预览以及使用已编译 HDR 光照的玩家视图）如何像游戏一样将光照转换为像素：`Auto` 像引擎一样根据画面自适应曝光（`mat_autoexposure_min`、`mat_autoexposure_max`、`mat_tonemap_percent_target`），`Fixed` 使用 `exposure`，`Off` 按原始光照显示。**工具 > 选项... > 渲染 > HDR 色调映射**。 |
| `exposure` | `1.0` | `Fixed` 模式下的曝光缩放值，0.05 到 16（`mat_force_tonemap_scale`）。 |
| `exposure_min` | `0.5` | 自动曝光绝不会低于此值，0.05 到 16（`mat_autoexposure_min`）。 |
| `exposure_max` | `2.0` | 自动曝光绝不会高于此值，0.05 到 16（`mat_autoexposure_max`）。 |
| `bloom` | `1.0` | 明亮表面周围泛光（Bloom）的强度，0 到 8（`mat_bloom_scalefactor_scalar`）；0 表示关闭。 |
| `map_tonemap` | `true` | 地图中的 `env_tonemap_controller` 像游戏中一样设置曝光范围与泛光缩放（来自其 `logic_auto` 的 `SetAutoExposureMin`、`SetAutoExposureMax`、`SetBloomScale`）。 |
| `prop_shadows` | `"Auto"` | `prop_static` 实体在光照（Lit）模式下用于投射阴影的几何体：`Auto` 跟随编译设置（使用 `-StaticPropPolys` 时为模型三角形，否则为碰撞模型，使用 `-nostaticpropshadows` 时不投射），`Mesh` 为模型三角形，`Collision` 为碰撞模型。 |
| `animate_materials` | `true` | 播放动态材质与精灵动画。 |
| `animate_models` | `true` | 模型实体在 3D 视图中播放动画（优先 DefaultAnim，否则播放第一个或待机序列）。 |
| `model_fade` | `false` | 道具在其淡出距离之间逐渐淡出。 |
| `force_opaque` | `false` | 将半透明材质按不透明绘制。 |
| `walkable` | `false` | 为过陡而无法行走的表面着色提示。 |
| `radius_culling` | `false` | 隐藏超出 `cull_radius` 的内容。 |
| `cull_radius` | `4096.0` | 半径剔除的距离半径。 |
| `show_displacements` | `true` | 显示置换表面。 |
| `displacements_in_2d` | `true` | 在 2D 视图中绘制置换表面。 |
| `displacements_only` | `false` | 仅显示置换表面。 |
| `displacements_2d` | `"Mesh"` | `Mesh`、`SelectedMesh`、`Outline`。 |
| `displacements_2d_views` | `["Global", ...]` | 按象限视图单独覆盖 `displacements_2d` 的设置。 |
| `disp_source_2d` | `true` | 在 2D 视图中显示置换表面原始笔刷的淡色轮廓。 |
| `disp_walkable` | `false` | 按可行走性为置换三角形着色。 |
| `disp_walk_mode` | `Source` | 可行走性显示的颜色模式：`Source`（引擎的三种分类）、`Limit`（不超过设定角度为绿色，超过为红色）或 `Gradient`（围绕角度的渐变色带）。 |
| `disp_walk_angle` | `45.573` | `Limit` 与 `Gradient` 模式下的可行走角度（单位：度，1 到 89）；45.573 为 Source 引擎的限制值。 |
| `occlusion_culling` | `false` | 跳过被较近几何体遮挡的分块。自 2.2.4 起默认关闭（现有配置会一次性自动关闭）：由于分块较大，它几乎无法隐藏任何内容，开销反而大于节省的消耗。 |
| `selection_outline` | `false` | 透墙显示选中对象的轮廓线。 |
| `grid_dotted` | `false` | 将 2D 网格显示为点阵。 |
| `grid_highlight_64` | `false` | 每隔 64 单位显示更亮的网格线。 |
| `grid_min_px` | `4.0` | 隐藏像素间距密于此值的 2D 网格层级。 |
| `hide_nodraw`, `hide_clips`, `hide_triggers`, `hide_hints` | `false` | 在 3D 视图中隐藏的工具纹理分组。 |
| `max_fps` | `0` | 帧率上限（0 表示跟随屏幕刷新率，通过垂直同步或 `frame_cap_refresh` 实现）。 |
| `frame_cap_refresh` | `true` | 在 `vsync` 关闭且 `max_fps` 为 0 时，将每秒绘制帧数限制为不超过窗口所在屏幕的刷新率（从 Windows 读取，未知时取 60），而不是无上限全速渲染。现有配置文件也会自动开启此项。**设置 > 渲染 > 帧率 > 限制为屏幕刷新率**。 |
| `unfocused_fps` | `30` | 窗口未处于焦点状态时的帧率（0 表示不设上限）。 |
| `animation_fps` | `30` | 当没有其他内容移动时，动态材质、摇曳细节精灵、粒子特效与闪烁灯光的每秒帧数（0 表示每帧更新，最高 240）。 |
| `animation_idle_pause_s` | `10` | 无鼠标或键盘输入多少秒后暂停动画，直至下一次输入（0 表示永不暂停）。 |
| `animate_in_background` | `false` | 在其他窗口处于活动状态时保持动画运行。 |
| `vsync` | `true` | 等待显示器刷新（立即生效）。 |
| `vram_budget_mb` | `0` | Hammer Pro 可使用的显存大小，单位 MB（0 表示自动，即系统分配给程序可用显存的 90%）。超过 85% 时，其他标签页的地图会从显卡中释放；超过预算时，纹理会以较低分辨率显示。参见 [内存不足](../troubleshooting/out-of-memory.md)。 |
| `graphics_memory` | `Auto` | Hammer Pro 计划使用的显存容量：`Auto`（集成显卡和 3 GB 以下显卡为 Low，12 GB 及以上为 High，其余为 Normal）、`Low`（系统分配量的一半，最高 1 GB，纹理从一开始最高限制为 1024 像素，更小的阴影贴图，关闭多重采样，更少的光照贴图层与缩略图）、`Normal`（90%，集成显卡最高 2 GB）或 `High`（95%）。`vram_budget_mb` 会覆盖此模式的预算。参见 [内存不足](../troubleshooting/out-of-memory.md#low-graphics-memory-mode)。 |
| `keep_background_maps_on_gpu` | `true` | 在显存空间允许时，将其他标签页的地图保留在显卡上，以实现瞬间切换标签页。 |
| `texture_streaming` | `true` | 按距离控制纹理细节：仅在远离所有视图处使用的纹理会保留在较小尺寸（该距离下视觉效果相同，按完整 mip 层级计算，绝不低于 128 像素），并在相机靠近前恢复为完整尺寸。地图的加载界面会保持显示，直到靠近相机的所有纹理都达到完整尺寸。关闭时，所有纹理始终保持完整尺寸。参见 [编辑器性能](../troubleshooting/performance.md#texture-detail-by-distance)。 |
| `performance_mode` | `Auto` | `Auto` 与 `Off` 以完整画质绘制预览。仅当 3D 视图连续数秒低于 20 FPS 时，`Auto` 才会将画质降低一档（并在 3D 视图上方显示提示和“恢复完整画质”按钮）。在此之前，`Auto` 还会针对较慢的显卡逐级自适应调整光照预览开销并在性能恢复时回升（参见 [编辑器性能](../troubleshooting/performance.md#fine-adaptation-of-the-lighting-auto)）；性能足够的显卡始终获得完整画质。`Lightweight` 以全分辨率按经典 Hammer 风格绘制（无 MSAA、泛光、阴影、反射、法线贴图、雾体积、太阳辉光、3D 天空盒或动态纹理，纹理最高 1024 像素）；在集成显卡、2.5 GB 以下显卡以及使用电池供电的笔记本电脑上，`Auto` 会以该模式启动。`Low`（75% 分辨率、无 MSAA 或泛光、4 个带阴影光源、2048 太阳阴影、纹理最高 1024 像素）和 `VeryLow`（50% 分辨率、无光源阴影、反射、法线贴图或雾体积、纹理最高 512 像素）则始终降低画质。**设置 > 渲染 > 性能**，`set_setting render.performance_mode`。参见 [编辑器性能](../troubleshooting/performance.md)。 |
| `lit_quality` | `Auto` | 3D 视图在光照（Lit）模式和烘焙预览中为每个部分绘制的光源数量。`High`：最多 128 个（始终保持完整效果）。`Balanced`：每个部分仅绘制最强的 32 个光源，在包含数百个光源的地图上更快，会略过少数较暗的光源。`Auto`：仅在相机移动时切换为 `Balanced`，一旦停止便立即恢复 `High`，因此静止画面始终是完整效果。在相机移动期间，`Auto` 还会每帧仅绘制 3 个光源阴影面而非 6 个，并且在光照、烘焙、光线追踪及玩家视图中，当显卡处理依赖分辨率的渲染通道（视图本身、其特效和显示，不含阴影贴图）耗时超过 10 ms 时降低 3D 视图分辨率（最低降至一半）；静止后恢复全分辨率（MCP `get_performance` 中的 `lighting_motion_scale`）。**设置 > 渲染 > 性能 > 光照预览质量**，`set_setting render.lit_quality`。参见 [编辑器性能](../troubleshooting/performance.md#lighting-previews-at-full-speed)。 |
| `render_scale` | `1.0` | 按此比例（0.25 到 1）绘制 3D 视图并拉伸铺满窗口。1.0 为完整画质。 |
| `graphics_backend` | `Auto` | 图形 API，下次启动时生效：`Auto`（优先选择最佳显卡，其次选择 Vulkan；仅在没有 Vulkan 驱动时使用 DirectX 12）、`Vulkan` 或 `Dx12`。**设置 > 渲染 > 性能 > 图形 API**，`set_setting render.graphics_backend`，命令行参数 `--backend`。参见 [编辑器性能](../troubleshooting/performance.md#slow-first-start-shaders)。 |
| `graphics_adapter` | `""` | 用于绘制编辑器的显卡，下次启动时生效：留空表示自动选择（存在独立显卡时始终优先独显，包括笔记本电脑，绝不使用软件渲染器），否则可填写显卡名称的一部分，或 `integrated`、`dedicated`、`software`。`HP_ADAPTER` 环境变量会覆盖此设置。若未找到指定显卡，则会回退到自动选择并显示提示。**设置 > 渲染 > 性能 > 显卡**。 |
| `adapter_notice_seen` | `""` | 记录已显示过的显卡提示（例如软件渲染器，或存在独立显卡时使用了集成显卡），使每张显卡仅提示一次。 |
| `dx12_compiler` | `Fxc` | DirectX 12 着色器编译器，下次启动时生效：`Fxc`（Windows 内置）或 `Dxc`（实验性，需要在 `hammerpro.exe` 同级目录下放置 `dxcompiler.dll`，缺失时将使用 FXC）。DXC 绝不会自动启用。**设置 > 渲染 > 性能 > DirectX 12 着色器编译器**，`set_setting render.dx12_compiler`。 |
| `perf_hud` | `false` | 在 3D 视图中显示 FPS、帧时间、各阶段的 CPU 和 GPU 耗时、内存占用以及画质等级。 |
<a id="lighting"></a>
## `[lighting]`

**设置 > 光照**和光照选项卡。预览烘焙本身的选项（采样数、反弹次数等）属于每张地图各自的配置（对应其 Hammer++ `light_plus` 数据块）。请参阅[光照预览](../features/lighting-preview.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `auto_bake` | `true` | 开启烘焙预览且当前没有烘焙结果时自动开始烘焙。默认针对整张地图；可选的区域模式也适用于此自动启动。 |
| `threads` | `0` | 烘焙线程数（`0` 表示使用除四分之一核心外的全部核心）。系统始终至少保留两个空闲核心：若设置数值过大，上限会被限制为总核心数减二。 |
| `max_luxels_millions` | `16` | 以全分辨率烘焙的光素（Luxel）数量，范围为 1 到 64 百万。 |
| `auto_scope` | `false` | 针对大型地图自动开启预览时的可选区域模式。该区域会跟随相机移动；显式执行**烘焙光照**始终会计算整张地图。 |
| `auto_scope_luxels_millions` | `2` | 可选自动区域模式的阈值，范围为 1 到 64 百万光素。 |
| `auto_scope_radius` | `3072` | 可选自动区域的半径，范围为 256 到 32768 单位。与光照选项卡中的手动相机半径相互独立。 |
| `visible_first` | `true` | 在包含 6000 个及以上固体的地图上，先烘焙相机周围区域，随后在后台烘焙整张地图并替换之。 |
| `prepare` | `false`（在 2.1.1 更新中已为所有用户默认关闭） | 地图打开且编辑暂停后，以最低优先级在后台编译并计算整张地图的光照（但不绘制），以便开启烘焙预览时能立即显示。窗口最小化或其他窗口处于活动状态时不运行。需要启用 `auto_bake`。 |
| `priority` | `"BelowNormal"` | 需要等待完成的烘焙任务的 CPU 优先级：`Idle`、`BelowNormal` 或 `Normal`。后台准备以及模型道具的光照计算始终以 `Idle` 优先级运行。 |
| `pause_minimized` | `true` | 窗口最小化时停止正在进行的烘焙与重新打光；窗口恢复后重新开始。 |
| `pause_unfocused` | `false` | 其他窗口处于活动状态时执行同样的暂停行为。 |
| `drag_pause_ms` | `120` | 拖动光源时，鼠标停留达到此时长后（0 到 2000 毫秒；0 表示持续更新）以及松开鼠标时重新计算该光源光照。 |
| `upload_mb_per_frame` | `4` | 每帧上传到显卡的光照贴图数据量，范围为 1 到 64 MB。 |
| `tiny_scale` | `4` | 判定为极小面的光照贴图比例上限，范围为 1 到 64。 |
| `budget_styles` | `1` | 光照贴图预算统计的光照样式数量，范围为 1 到 4。 |
| `show_budget` | `true` | 在状态栏中显示光照贴图预算仪表。 |
| `quality` | `"Draft"` | `Draft`、`Normal` 或 `Final`。 |

已保存的现有 `auto_scope` 值会被保留。如果缺少该字段，则默认为 `false`。**烘焙相机周围**仍是对固定区域的手动烘焙；而自动区域模式会在相机离开中心一半范围并静止一秒后跟随相机移动。

漫游浏览期间会复用整张地图的烘焙结果。几何体、光源、材质和计算设置会影响其有效性；相机移动、选择、预览亮度、色彩校正和更新延迟不会使其失效。光源编辑会在预热的光照进程中增量重新打光（仅重新计算发生变更的光源及其反弹光照）；发生其他相关更改后，动态更新会调度新的烘焙；否则光照选项卡会将结果标记为已过期，并提供**重新烘焙**按钮。

<a id="placement"></a>
## `[placement]`

**设置 > 预置件**。`[placement.sprinkle]` 来自撒布工具的选项。请参阅[预置件](../features/prefabs.md)和[撒布工具](../features/sprinkle-tool.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `show_prefabs` | `true` | 预置件选项卡。 |
| `prefab_library` | 无 | 新建预置件的存放文件夹（缺省时为设置文件夹中的 `prefabs`）。 |
| `prefab_dirs` | `[]` | 更多预置件文件夹（只读）。 |
| `game_prefabs` | `true` | 同时列出游戏安装目录中的预置件。 |
| `prefab_tile` | `96.0` | 预置件平铺图块大小，范围为 56 到 192 点。 |
| `group_prefabs` | `true` | 将插入的预置件内的对象编为一组。 |
| `sprinkle.kind` | `""` | 当前选中的撒布类型。 |
| `sprinkle.mode` | `"Add"` | `Add`、`Subtract`、`Replace`、`Overwrite`。 |
| `sprinkle.density` | `50.0` | 每个网格单元的生成概率（百分比）。 |
| `sprinkle.radius` | `128.0` | 笔刷半径，范围为 8 到 4096。 |
| `sprinkle.use_grid` | `false` | 使用编辑器网格而非定义网格。 |
| `sprinkle.random_yaw` | `true` | 随机偏航角（Yaw）。 |
| `sprinkle.random_offset` | `50.0` | 随机偏移，按半个单元格的百分比计算。 |
| `sprinkle.z_offset` | `0.0` | 沿表面法线方向的距离偏移。 |
| `sprinkle.align_to_normal` | `false` | 使实体倾斜以贴合表面法线。 |
| `sprinkle.extra_dirs` | `[]` | 更多撒布定义文件夹。 |
| `problem_checks` | `true` | 检查问题功能会列出悬空和下陷的道具（请参阅[基于真实形状放置](../features/real-shape-placement.md)）。 |
| `overlap_check` | `false` | 检查问题功能同时列出与其他对象重叠的道具。 |
| `auto_settle_on_create` | `false` | 使用实体工具、模型浏览器或 MCP 创建的新道具会自动落到下方表面上（属于同一次撤销步骤）。 |
| `show_real_dimensions` | `false` | 在状态栏、属性面板和视图中显示所选对象的真实尺寸（`Alt+M`）。 |

<a id="launch"></a>
## `[launch]`

编译窗口的启动弹出菜单以及**设置 > 游戏 > 在游戏中测试**。快速启动选项属于 `compile.game_args` 的参数标志。请参阅[游戏启动](../features/game-launch.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `timing` | `"AtEnd"` | 编译完成后启动游戏（`AtEnd`），或在编译开始时启动（`AtStart`）。 |
| `reuse_running` | `true` | 在已在运行的游戏实例中加载地图。 |
| `skip_unused_content` | `false` | 当地图未使用任何创意工坊和附加组件内容时跳过它们。 |
| `load_report` | `false` | 报告游戏加载地图所花费的时间（`-condebug`）。 |
| `spawn_at_camera` | `false` | 将玩家生成在编辑器相机位置（需要桥接附加组件）。 |
| `args_version` | `0` | 内部字段：游戏参数一次性更新的版本号。 |

<a id="content"></a>
## `[content]`

**构建并另存为内容**窗口与地图资产选项卡。请参阅[构建并另存为内容](../features/build-content-release.md)和[保护你的 BSP](../features/bsp-protection.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `mode` | `"WorkshopAddon"` | `WorkshopAddon`（BSP、内容目录树与 `.gma`）、`SelfContained`（全部内容打包进 BSP）、`ServerKit`（独立 BSP 与 FastDL 目录树）。 |
| `compile_first` | `true` | 先执行一次 Final 编译。 |
| `compress_pakfile` | `false` | 对打包文件（Pakfile）进行 LZMA 压缩（Garry's Mod 会对每个条目打印警告）。 |
| `lzma_level` | `6` | LZMA 压缩预设级别，范围为 0 到 9。 |
| `pack_workshop` | `true` | 打包来自创意工坊项目的内容（否则将其列为前置需求项目）。 |
| `pack_mounted` | `true` | 打包通过 `mount.cfg` 或 AppID 挂载的游戏内容（基础版 Garry's Mod 自带的文件除外）。在 2.3.1 版本中已一次性启用（设置修订版 3）。 |
| `missing_as_errors` | `false` | 缺失的文件和粒子系统会直接中止构建，而不是询问是否继续。 |
| `keep_cubemaps` | `true` | 复制上一个 BSP 中已构建的立方体贴图。 |
| `game_session` | `false` | 在游戏中构建立方体贴图和导航网格。 |
| `write_gma` | `true` | 生成 `.gma` 文件。 |
| `open_folder` | `false` | 完成后打开输出文件夹。 |
| `protect` | `false` | 保护你的 BSP。 |
| `protect_watermark` | `""` | 受保护副本的水印。 |
| `protect_strip_original_faces` | `true` | 清空原始面（original faces）数据块。 |
| `protect_lock` | `false` | 服务器锁定。 |
| `protect_lock_key` | `""` | 服务器锁定的密钥（仅将其哈希值写入地图）。 |
| `protect_lock_block` | `false` | 在未授权的服务器上阻止游玩。 |
| `protect_randomize` | `true` | 材质随机化器。 |
| `protect_shuffle_lumps` | `true` | 随机打乱数据块（Lump）的物理排列顺序。 |
| `protect_junk_gaps` | `true` | 在数据块之间插入随机垃圾数据间隙。 |
| `protect_decoys` | `true` | 添加未被引用的诱饵数据块。 |
| `protect_scramble_header` | `true` | 随机化游戏会忽略的文件头字段。 |
| `protect_shuffle_game_lumps` | `true` | 打乱游戏数据块（game lump）目录。 |
| `protect_random_pak` | `true` | 将打包文件（Pakfile）置于随机位置。 |
| `protect_reorder_tables` | `true` | 重排平面、顶点、边、texinfo 和 texdata 表。 |
| `protect_reorder_world` | `true` | 重排笔刷和面（叶节点列表仍保持原有顺序）。 |
| `protect_layout_seed` | `""` | 结构混淆器的随机种子（留空则每次编译随机生成）。 |
| `show_map_assets` | `false` | 地图资产选项卡。 |
| `collect_folder` | `""` | **收集**（Collect）功能上一次使用的输出文件夹。 |

<a id="health"></a>
## `[health]`

**设置 > 地图健康度**。请参阅[检查问题](../features/check-problems.md)和[泄漏与点文件](../features/leaks-pointfiles.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `live_checks` | `true` | 在后台检查地图问题。 |
| `check_delay_ms` | `1500` | 在编辑暂停达到此时长后（0 到 10000 毫秒）检查地图，拖动期间永不触发。检查以最低优先级在三分之一的核心上运行；某次编辑后，仅会重新检查其附近道具的放置问题。 |
| `pause_minimized` | `true` | 窗口最小化时停止后台检查；窗口恢复后重新运行。 |
| `live_leak_check` | `true` | 在后台执行即时泄漏检查。 |
| `show_leak_path` | `true` | 绘制该泄漏的路径。 |
| `limit_profile` | `"auto"` | 估算所使用的限制配置：`auto`（跟随当前地图的游戏）或指定的配置文件 ID。 |
| `visible_only` | `false` | 仅列出当前可见对象的问题。 |
| `portal_width` | `1.0` | 传送门线条宽度，范围为 1 到 6 像素。 |
| `leaf_grid` | `false` | 绘制用于划分可视叶的 1024 单位网格。 |
| `leaf_width` | `1.0` | 该网格的线条宽度，范围为 1 到 6。 |
| `offer_portals` | `true` | 编译后提示是否加载新的传送门文件。 |
| `portal_heat` | `false` | 按渲染开销为传送门着色。 |
| `portal_xray` | `true` | 在 3D 视图中透视墙体显示传送门。 |
| `warn_duplicates` | `true` | 当新建的笔刷或实体与同一位置的另一对象完全相同时发出警告。 |
<a id="lab"></a>
## `[lab]`

**设置 > 导航网格与粒子**以及 Propper 和 Unpropper 选项。请参阅[导航网格](../features/nav-mesh.md)、[粒子](../features/particles.md)和[Propper](../features/propper.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `show_nav_mesh` | `false` | 绘制导航网格。 |
| `nav_connections` | `true` | 绘制区域之间的连接。 |
| `nav_fill` | `true` | 在 3D 中填充区域。 |
| `show_particles` | `true` | 播放 `info_particle_system` 特效。 |
| `particles_selected_only` | `false` | 仅播放所选粒子系统。 |
| `show_entity_fx` | `true` | 预览 `func_smokevolume`、`env_embers`、`func_dustcloud` 和 `func_dustmotes`。 |
| `soundscape.view` | `false` | 绘制声景实体、其半径和目标，以及 `ambient_generic` 半径。请参阅[声景](../features/soundscapes.md)。 |
| `soundscape.areas` | `true` | 在声景视图中，用该位置听到的声景颜色为地面着色。 |
| `soundscape.hearing` | `false` | 在玩家视图（在其中按 `K`）中播放当前活动的声景和 `ambient_generic` 声音。 |
| `soundscape.volume` | `0.8` | 声景试听和预览的音量，范围 0 到 1。 |
| `soundscape.mute` | `false` | 静音声景试听和预览。 |
| `soundscape.ambient_generic` | `true` | 试听时同时播放循环的 `ambient_generic` 声音。 |
| `color_correction_preview` | `false` | 根据相机距离将 `color_correction` 和 `color_correction_volume` 实体的查找表应用到 3D 视图。请参阅[色彩校正](../features/color-correction.md)。 |
| `unprop_detail` | `true` | **将模型转换为笔刷**时将笔刷放入 `func_detail` 中。 |
| `unprop_keep_prop` | `false` | 保留原模型道具。 |
| `unprop_shape` | `"auto"` | `auto`、`collision` 或 `render`。 |
| `model_lod.enabled` | `true` | 为生成的模型创建细节层次 (LOD)。 |
| `model_lod.levels` | `4` | 完整模型以下的级别数，范围 3 到 6。 |
| `model_lod.reduction` | `0.5` | 每个级别保留的三角形比例，范围 0.2 到 0.9。 |
| `propper_physics` | `false` | 从笔刷创建可移动的物理道具。 |
| `propper_static` | `true` | 编译 `$staticprop` 并创建 `prop_static`；关闭时创建 `prop_dynamic`。对物理道具禁用。 |
| `propper_collision` | `true` | 生成碰撞模型；物理道具必需。 |
| `propper_collision_mode` | `"brushes"` | 创建窗口启动时的精确碰撞模式：`brushes`（每个笔刷一个碰撞块）、`hull` 或 `decompose`。 |
| `propper_collision_snap` | `true` | 拖动的碰撞顶点对齐网格；边和面按网格步长移动。 |
| `model_collision` | `"pieces"` | 导入模型时的碰撞模式：`pieces`、`hull`、`decompose`、`box` 或 `none`。 |
| `model_own_collision` | `true` | 导入模型时，如果文件中存在碰撞网格（`UCX_`、`*_col`...），则使用这些碰撞网格。 |
| `collision_max_pieces` | `16` | 凸分解的最大凸块数，范围 1 到 40。 |
| `collision_max_hull_vertices` | `32` | 每个生成的凸块的最大顶点数，范围 8 到 128。 |
| `propper_mass` | `10.0` | 物理道具质量（单位 kg），范围 0.1 到 50000。 |
| `propper_model_folder` | `""` | 上一次通过**从笔刷创建模型**制作的模型所在文件夹（相对于 `models/`）；下一次将从该目录及空闲名称开始。为空时自动使用 `hammerpro/` 名称。 |
| `propper_name_prefix` | `""` | 上一次创建的模型名称（不含末尾数字）；下一次的名称为此前缀加上第一个空闲编号（`doorway01`、`doorway02`...）。 |
| `propper_recent_folders` | `[]` | 最多 8 个最近使用的模型文件夹（最新的在前），由模型路径旁的箭头下拉提供。 |
| `propper_export_dir` | `""` | 上一次导出的内容文件夹。为空时使用游戏文件夹。 |
| `propper_source_dir` | `""` | 上一次使用的 QC/SMD 源文件夹。为空时使用缓存的 `propsrc` 文件夹。 |
| `propper_material_dir` | `""` | 上一次使用的自定义 `$cdmaterials` 文件夹。为空时跟随模型路径。 |
| `propper_reuse_materials` | `true` | **重用现有 VertexLitGeneric 材质**的上次状态。 |
| `propper_surface` | `""` | 上一次使用的 `$surfaceprop`；为空时自动选择。 |
| `propper_lod_auto` | `false` | 创建窗口中细节层次预览的**按距离自动调整**：显示的 LOD 级别像游戏中一样随相机距离变化。 |
| `combine_origin` | `"center"` | **合并模型**所生成模型的原点：选中对象的 `center`（中心）或 `bottom`（底部中心）。 |
| `combine_keep_originals` | `true` | **合并模型**将原始模型保留在隐藏可见组 `Combined props (originals)` 中；关闭时删除它们。 |
| `combine_collision` | `true` | **合并模型**根据各模型的 .phy 碰撞块构建碰撞模型。 |
| `combine_max_pieces` | `32` | 合并后模型的最大凸碰撞块数，范围 1 到 128。 |
| `combine_model_folder` | `""` | 上一次**合并模型**的模型文件夹；下一次将从该目录开始。为空时使用 `hammerpro/combined`。 |
| `combine_export_dir` | `""` | 上一次**合并模型**的目标文件夹。为空时使用游戏文件夹。 |
| `model_keep_params` | `true` | 导入模型时将文件中的法线贴图、高光、自发光和纹理平铺写入 VMT。 |

<a id="sniffer"></a>
## `[sniffer]`

[BSP Sniffer](../features/bsp-sniffer.md) 面板（文件 > 导入 > BSP Sniffer...）。仅会写入与默认值不同的键。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `address` | `""` | 格式为 `ip:port` 的服务器地址。 |
| `authorized` | `false` | 确认你有权测试该服务器（开始前必需勾选）。 |
| `consent_seen` | `false` | 已接受警告对话框。 |
| `output_dir` | `""` | 输出文件夹（为空时使用 `sniffer` 缓存文件夹）。 |
| `file_name_template` | `"{map}_sniffed"` | 文件名模板；支持占位符 `{map}` `{ip}` `{port}` `{date}` `{time}` `{datetime}`。 |
| `gmod_dir` | `""` | Garry's Mod 文件夹（为空时自动检测）。 |
| `launch_options` | 窗口化，800 x 450，低画质，静音 | 附加到 Steam 启动项的参数。 |
| `insecure` | `"auto"` | `-insecure` 参数策略：`auto`、`always` 或 `never`。 |
| `game_bits` | `"auto"` | `auto`、`64` 或 `32`：启动并读取安装目录中的哪个版本游戏。 |
| `use_map_file` | `false` | 同时读取客户端的地图文件以交叉校验内存并补全缺失数据。关闭时不打开地图文件。 |
| `read_ldr_lighting` | `true` | 通过第二次以 LDR 模式加载地图来读取另一套光照数据。 |
| `attach_running` | `false` | 附加到已在运行的游戏进程。 |
| `process_timeout_secs` | `180` | 等待游戏进程的超时时间。 |
| `load_timeout_secs` | `900` | 等待地图加载的超时时间。 |
| `settle_secs` | `6` | 地图数据必须保持完全一致的稳定等待时长。 |
| `poll_secs` | `3` | 轮询间隔。 |
| `save_models`、`save_materials`、`save_sounds`、`save_other` | `true` | 要保存的内容类型。 |
| `only_non_stock` | `true` | 跳过基础游戏自带的文件。 |
| `keep_bsp` | `true` | 保留恢复出的 BSP 文件。 |
| `kill_game` | `true` | 完成后关闭所启动的游戏。 |
| `auto_disconnect` | `true` | 当游戏保持打开状态时自动断开连接。 |
| `open_when_done` | `true` | 完成后自动打开生成的 VMF。 |
| `decompile.*` | `true` | `brushes`、`displacements`、`entities`、`brush_entities`、`static_props`、`overlays`、`cubemaps`、`areaportals`、`occluders`、`group_details`。 |

<a id="grid"></a>
## `[grid]`

**地图 > 网格**、工具栏网格菜单以及网格管理器。请参阅[网格](../features/grids.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `mode` | `"Global"` | `Global`、`PerView`、`Custom`、`Selection`。 |
| `custom` | `""` | Custom 模式下所使用的自定义网格名称。 |
| `per_view` | 全部为 16 | `perspective`、`top`、`front`、`side`：各自包含 `size`、`origin`、`major_every`、`angle`（单位为度，该视图中网格的旋转角度）。 |
| `presets` | `[]` | 在每张地图中均可用的自定义网格（最多 64 个）：`name`、`step`（按轴向）、`origin`、`angles`、`major_every`，以及可选的 `bounds` 和 `color`。 |
| `object_grids` | `true` | 编辑带有网格的对象时对齐到其网格。 |
| `plane_3d` | `true` | 在 3D 视图中绘制自定义网格或分视图网格的平面。 |

<a id="mcp-and-discord"></a>
## `[mcp]` 与 `[discord]`

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `mcp.start_with_app` | `false` | 在 Hammer Pro 启动时自动开启 MCP 服务器。**设置 > MCP**。请参阅[MCP 服务器](mcp-server.md)。 |
| `discord.enabled` | `true` | 在 Discord 上显示当前活动状态。 |
| `discord.show_map` | `true` | 显示地图名称。 |
| `discord.show_elapsed` | `true` | 显示已花费时间。 |
| `discord.show_tool` | `true` | 显示当前使用的工具。 |
| `discord.application_id` | `""` | 你自己的 Discord Application ID（17 至 20 位数字）；为空时使用 Hammer Pro 自带的应用。 |
| `discord.project_url` | `""` | 状态按钮的链接（为空时不显示按钮）。 |

请参阅[Discord Rich Presence](../features/discord.md)。

<a id="scan"></a>
## `[scan]`

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `scan.use_index` | `true` | 保留已保存的内容索引（缓存文件夹中的 `content_index.bin`），以便启动时只扫描发生变更的文件夹。**设置 > 游戏 > 内容扫描**。 |
| `scan.mode` | `"auto"` | `"auto"`（按卷区分，机械硬盘一次扫描一个文件夹，SSD 和 NVMe 上并行扫描）、`"parallel"` 或 `"sequential"`。在下次加载内容时生效。 |

请参阅[内容索引与扫描](../features/content-index.md)。

<a id="update"></a>
## `[update]`

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `update.check_on_startup` | `true` | Hammer Pro 启动时在后台检查新版本。**设置 > 更新**。 |
| `update.show_dialog` | `true` | 发现新版本时显示更新窗口。重新开启此选项时也会清除 `update.skipped_version`。**设置 > 更新**。 |
| `update.skipped_version` | `""` | 用户选择不再询问（**不再提示**）的版本标签，例如 `"v1.0.3"`。为空表示无。 |

请参阅[更新](../features/updates.md)。

<a id="blender"></a>
## `[blender]`

**设置 > Blender 联动。**请参阅[Blender 联动](../features/blender.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `blender.path` | `""` | Blender 主程序路径（`blender.exe`）；为空表示由 Hammer Pro 自动搜索。MCP 可通过 `blender_setup` 修改并校验该路径。 |
| `blender.format` | `"gltf"` | 发送时使用的文件格式：`gltf`、`obj` 或 `fbx`。 |
| `blender.live_link` | `true` | 监视导出的文件，并在 Blender 写入更新时同步更新地图。 |

<a id="livelink"></a>
## `[livelink]`

**工具 > 集成 > 实时联动状态...**（按钮下方的设置项）。请参阅[与 Garry's Mod 实时联动](../features/live-link.md)。这些选项仅在实时联动开启时生效。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `livelink.camera_to_game` | `false` | 运行中游戏的玩家视角跟随编辑器 3D 相机。开启此项会自动关闭 `camera_from_game`。 |
| `livelink.camera_from_game` | `false` | 编辑器 3D 相机跟随玩家视线。开启此项会自动关闭 `camera_to_game`。 |
| `livelink.highlight_selection` | `true` | 在游戏中高亮显示编辑器当前选中的对象（光晕与包围盒）。 |
| `livelink.light_previews` | `true` | 在游戏中将 `light` 和 `light_spot` 的改动显示为标记为预览的动态光源或投影纹理。 |
| `livelink.load_into_running_game` | `true` | 将联动附加组件加载到已在运行的 Garry's Mod 中（通过控制台命令 `lua_run`），无需重启游戏。 |
| `livelink.remove_addon_on_stop` | `false` | 每次停止联动时从 Garry's Mod 文件夹中删除该附加组件。 |

<a id="vtf"></a>
## `[vtf]`

**设置 > VTF 编辑器。**请参阅[VTF 编辑器](../features/vtf-editor.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `vtf.editor_path` | `""` | 外部 VTF 编辑器（VTFEdit、VTFEdit++、VTFEdit Reloaded...）；为空表示由 Hammer Pro 自动搜索。仅允许用户自行修改。 |
| `vtf.prefer_integrated` | `false` | 即使检测到外部编辑器，也优先使用内置 VTF 编辑器打开纹理。 |

<a id="input"></a>
## `[input]`

**设置 > 输入。**请参阅[触控板](../features/trackpad.md)。

| 键 | 默认值 | 作用 |
| --- | --- | --- |
| `input.trackpad_mode` | `"Auto"` | `Auto` 会在检测到触控板手势时开启触控板模式，并在首次滚动鼠标滚轮刻度时关闭；`On` 始终开启；`Off` 始终关闭（使用鼠标行为）。 |
| `input.trackpad_scroll_3d` | `"Orbit"` | 3D 视图中的双指滚动行为：`Orbit` 围绕视图中心点旋转环绕，或 `Move` 左右及上下平移相机。 |
| `input.trackpad_pan_speed` | `1.0` | 0.25 到 4：触控板平移速度倍率。 |
| `input.trackpad_zoom_speed` | `1.0` | 0.25 到 4：双指捏合与 Ctrl + 滚动缩放速度倍率。 |
| `input.trackpad_orbit_speed` | `1.0` | 0.25 到 4：3D 环绕旋转速度倍率。 |

<a id="related-pages"></a>
## 相关页面

- [设置窗口](../features/settings-dialog.md)
- [文件与文件夹](files-and-folders.md)
- [操作与快捷键](actions-shortcuts.md)

---
[返回文档目录](../README.md)
