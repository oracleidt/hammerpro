[文档](../README.md) > 功能特性 > 色彩校正 | [English](../../en/features/color-correction.md) | [Français](../../fr/features/color-correction.md) | [Русский](../../ru/features/color-correction.md)

<a id="color-correction"></a>
# 色彩校正

Hammer Pro 可创建 Garry's Mod 用于 `color_correction` 实体的色彩查找表，并按照游戏实际应用的方式在 3D 视图中预览这些实体。

包含两个工具：

- **色彩校正编辑器**：构建并编辑色彩查找表，支持实时对比校正前后的图像，并可在 3D 视图中展示效果；
- **color_correction 预览**：根据相机距离，应用地图中 `color_correction` 和 `color_correction_volume` 实体所指定的查找表。

<a id="the-file-format-and-where-it-goes"></a>
## 文件格式与存放位置

色彩校正表是一个大小严格为 98304 字节的 `.raw` 文件：它是一个 32 x 32 x 32 的 RGB 字节立方体（32 x 32 x 32 x 3），其中红色变化最快，其次是绿色，最后是蓝色。单位表（Identity table）会使所有颜色保持不变。

`color_correction` 实体通过 **Lookup Filename** 键（`filename`）指定其查找表。引擎通过文件系统相对于游戏目录或附加组件读取该路径，因此该键值必须是文件随地图或附加组件打包发布时的路径。编辑器提供三个可选文件夹：

| 文件夹 | 说明 |
|---|---|
| `scripts/colorcorrection`（默认） | `scripts/colorcorrection/cc_name.raw`。 |
| `materials/colorcorrection` | 机制相同，仅位置不同。 |
| `materials/correction` | Source SDK 约定路径（`materials/correction/cc_name.raw`）。 |

无论选择哪个文件夹，编辑器都会显示需要填写的精确 `Lookup Filename`，并附带**复制**按钮。如果你将附加组件发布到创意工坊，请检查所选文件夹是否位于 Garry's Mod 附加组件打包器的白名单允许范围内。

<a id="opening-the-editor"></a>
## 打开编辑器

- **工具 > 内容与编辑器 > 色彩校正编辑器...**（操作 `color_correction_editor`）可打开窗口，再次执行则关闭。
- MCP：调用 `open_media_editor`，将 `editor` 设为 `color`（可选传入 `path` 以加载 `.raw` 文件）。

<a id="the-editor"></a>
## 编辑器界面

左侧栏为参数控件，右侧栏为预览与保存功能。

| 分区 | 参数 |
|---|---|
| **预设** | 中性、黑白、怀旧褐色、暖色调、冷色调、高对比度、褪色、夜景、鲜艳、电影感、恐怖、反相。选择预设会替换当前设置。 |
| **基本** | 曝光（EV，线性光照空间）、亮度、对比度、伽马、饱和度、自然饱和度（对暗淡色彩的增强幅度更大）、色相（角度）、反相。 |
| **色彩平衡** | 色温（从冷到暖）、绿 / 品红、阴影与高光（仅提升或降低暗部或亮部）。 |
| **色调与着色** | 色调将图像颜色与指定颜色相乘；着色在保留亮度的同时将色相替换为指定颜色（如怀旧褐色、双色调）。两者均带有强度参数。 |
| **色阶** | 输入黑场与白场、中间调（伽马）、输出黑场与白场，分别支持 RGB 主通道以及红、绿、蓝通道。 |
| **曲线** | 每个通道（RGB 主通道、红、绿、蓝）各自拥有一条平滑曲线。左键点击添加控制点，拖动控制点移动位置，右键点击控制点将其删除。 |

右键点击任意滑块可将其重置。各项操作的执行顺序为：曝光、色温与色调平衡、亮度、对比度、阴影与高光、色阶、曲线、伽马、色相、饱和度与自然饱和度、色调、着色、反相。

<a id="preview"></a>
### 预览

**校正前**与**校正后**画面会显示内置测试图样（天空、色相条、灰阶渐变、肤色、色块），或者通过**使用图像...**加载的任意图片。图像下方的一行文字用于显示查找表对色彩的偏移程度。

打开编辑器时，**在 3D 视图中预览**会自动启动，并随控件调整实时更新。在打开编辑器前先选中一个 `color_correction` 或 `color_correction_volume` 实体，即可通过该实体来预览草稿效果：它的距离衰减、最大权重、启用状态以及体积范围限制均会生效。地图中的其他色彩校正实体则继续使用各自的查找表。若未选中任何校正实体，草稿将以满权重全局应用。关闭窗口或取消勾选该选项可恢复地图原有的预览效果。

<a id="importing-a-raw"></a>
### 导入 .raw

点击**导入 .raw...**可选择本地文件；其旁的输入框用于加载游戏路径（`scripts/colorcorrection/cc_name.raw`）。导入的查找表会作为基础表，之后的所有调整都会叠加应用在其上，方便你对现有查找表进行微调。点击**移除**可恢复为单位基础表。

<a id="saving"></a>
### 保存

选择**游戏或附加组件文件夹**（根目录，可通过**浏览...**指定）、其下的**子文件夹**以及**名称**，然后点击**保存 .raw**。根目录默认指向已保存地图所在 `maps` 文件夹的上一级目录，否则默认指向游戏文件夹。仅当勾选**替换现有文件**时，才会覆盖同名现有文件。

<a id="previewing-the-color_correction-entities-in-the-3d-views"></a>
## 在 3D 视图中预览 color_correction 实体

最快捷的方式是切换到 **3D 色彩校正**渲染模式（**视图 > 3D 渲染模式**，`Alt+9`、工具栏上的模式列表，或 MCP 工具 `set_render_mode` 传入 `color_corrected`）：即在带纹理视图上直接应用地图实体的查找表，无需开启下方的设置项。它相当于纹理模式叠加预览效果，因此遵循相同的规则。

**视图 > 环境预览 > 预览 color_correction 实体**（操作 `toggle_color_correction_preview`，设置项 `lab.color_correction_preview`，默认关闭）会在 3D 视图中应用地图实体的查找表，依据编辑器相机位置生效；在[玩家视图](player-view.md)中则依据玩家相机位置生效。其规则与游戏内一致：

| 键值 | 效果 |
|---|---|
| `filename` | 查找表路径。没有可读查找表的实体不会生效（MCP 工具会报告 `no_file` 或 `file_not_found`）。 |
| `minfalloff`、`maxfalloff` | 在 `minfalloff` 单位距离内保持满权重，并在 `maxfalloff` 处衰减至 0。当任一值为 -1 或两者相等时，权重不随距离变化。 |
| `maxweight` | 最终权重会乘以该值。 |
| `fadeInDuration`、`fadeOutDuration` | 实体激活时淡入以及停止时淡出所需的秒数。 |
| `exclusive` | 当某个独占（exclusive）实体具有一定权重时，所有非独占实体都会被忽略。 |
| `StartDisabled` | 实体初始处于禁用状态（`Enable` 与 `Disable` 输入仅在游戏运行时存在）。 |

多个实体可以混合：它们的权重会相加（当总和超过 1 时会按比例一同缩减），剩余部分则保留原图不变。`color_correction_volume` 实体（`filename`、`maxweight`、`fadeDuration`、`StartDisabled`）会在相机位于其笔刷内部时生效。

查找运算在 3D 渲染通道本身中完成：最终画面会先转换为显示色彩，使用三线性过滤在查找表中查询，然后再转换回原空间。该校正在所有着色模式下均会生效，且独立于光照设置中的全图范围 Hammer++ 色彩校正（后者仍遵循烘焙光照显示设置）。

<a id="mcp"></a>
## MCP

| 工具 | 用途 |
|---|---|
| `color_correction_presets` | 获取预设列表、调色参数及其取值范围、文件格式与路径约定。 |
| `color_correction_generate` | 根据 `preset` 或 `grade`（以及可选的 `base` 基础表）生成查找表并保存为 `root/folder/name.raw`；返回精确的 `filename` 键值。`dry_run` 仅报告结果而不写入文件。 |
| `color_correction_inspect` | 检查 `.raw` 文件（大小、是否为单位表、平均颜色、色彩偏移幅度）。 |
| `color_correction_preview` | 对应编辑器中的“在 3D 视图中预览”：预览指定预设、调色参数或 `.raw` 文件，直到设为 `off`。 |
| `color_correction_zones` | 列出每个 color_correction 实体的文件、距离、衰减、权重与状态。 |
| `open_media_editor` | 打开编辑器窗口。 |

该预览开关也可通过 `set_setting`（`lab.color_correction_preview`）和 `run_action`（`toggle_color_correction_preview`）进行控制。

<a id="see-also"></a>
## 另请参阅

- [声音编辑器](sound-editor.md)
- [光照预览](lighting-preview.md)
- [玩家视图](player-view.md)
