[Hammer Pro](../../README.zh.md) > 文档 | [English](../en/README.md) | [Français](../fr/README.md) | [Русский](../ru/README.md)

<a id="hammer-pro-documentation"></a>
# Hammer Pro 文档

[团队制图 (Team Mapping)：协同编辑、安全性与限制](features/team-mapping.md)

欢迎来到 Hammer Pro 1.2.0 知识库。Hammer Pro 是专为 Garry's Mod 优先打造的 Source 引擎关卡编辑器。每个功能都有独立的页面，详细介绍其用途、打开方式、所有选项及其默认值、实用技巧以及简短的常见问题解答。各个页面之间相互链接，你可以从任意页面开始阅读。

初次使用 Hammer Pro？请按顺序阅读[安装](getting-started/installation.md)、[游戏设置](getting-started/game-setup.md)和[你的第一张地图](getting-started/first-map.md)。

<a id="getting-started"></a>
## 入门指南

| 页面 | 内容概览 |
| --- | --- |
| [安装](getting-started/installation.md) | 系统要求、下载、首次启动、更新与卸载。 |
| [游戏设置](getting-started/game-setup.md) | 首次运行向导、选择游戏、挂载内容（VPK、附加组件、创意工坊、`mount.cfg`、下载内容）与 FGD 文件。 |
| [界面导览](getting-started/interface-tour.md) | 标题栏、菜单、工具栏、工具条、四个视口、停靠面板标签页、状态栏与控制台。 |
| [你的第一张地图](getting-started/first-map.md) | 一步步创建一个房间、一盏灯光和玩家出生点，并在 Garry's Mod 中编译游玩。 |
| [VMF 兼容性](getting-started/vmf-compatibility.md) | 打开与保存、与 Hammer 及 Hammer++ 协同工作、附属文件（Sidecar）以及导入导出。 |

<a id="features"></a>
## 功能介绍

<a id="creating-and-editing-geometry"></a>
### 创建与编辑几何体

| 页面 | 内容概览 |
| --- | --- |
| [选择工具](features/selection-tool.md) | 点击选择与框选、选择模式、2D 控制柄、3D 拉伸控制柄、操纵器（Gizmo）、模态变换与微调。 |
| [相机与导航](features/camera-navigation.md) | 3D 相机飞行漫游、键盘布局、鼠标观察、相机工具、2D 平移与缩放以及控制方案。 |
| [触控板](features/trackpad.md) | 触控板模式、双指滚动与捏合手势、用空格键 + 拖动替代鼠标中键。 |
| [方块工具](features/block-tool.md) | 笔刷以及每种基本几何体的选项说明。 |
| [多边形工具](features/polygon-tool.md) | 通过逐点点击轮廓创建凸笔刷。 |
| [曲线工具](features/curve-tool.md) | 弧形墙体与栏杆：沿 2D 视图中绘制的笔画生成带斜接头的方盒笔刷。 |
| [道路工具](features/road-tool.md) | 沿样条线生成道路：车道、路肩、标线、超高倾斜、高度、贴合地形以及带喇叭口的交叉路口。 |
| [管道工具](features/pipe-tool.md) | 由笔刷构成的管道与风道：空心或实心、方形或圆形、90 度弯头、法兰套环以及网格布线。 |
| [走道工具](features/catwalk-tool.md) | 由笔刷构成、沿路径生成的带立柱与护栏的走道。 |
| [样条工具](features/spline-tool.md) | 可编辑的 3D 路径，用于生成栅栏、护栏、线缆、笔刷管道、路缘石、装饰线条和道具排列线，保存在地图中并在编辑时自动重新生成。 |
| [按材质散布](features/scatter-by-material.md) | 仅在混合材质和置换表面的指定纹理区域放置道具，支持数量、间距、旋转、缩放和随机种子设置。 |
| [道路细节](features/road-details.md) | 人行道、路缘石、带排水槽的 V 型与 U 型边沟、圆角交叉路口转角，以及带纹理渐变的道路地形融合。 |
| [裁剪工具](features/clip-tool.md) | 使用平面切割笔刷。 |
| [切片工具](features/slice-tool.md) | 在 3D 视图中（`Shift+Y`，鼠标控制位置，滚轮控制分段数）将笔刷从左到右或从上到下切割为多个等分块。 |
| [挤出/挖切工具](features/extrude-tool.md) | 在面上点击绘制轮廓，并将其挖切进笔刷（凹槽或开口）或从笔刷向外挤出。 |
| [倒角工具](features/bevel-tool.md) | 在 3D 视图中（`Ctrl+B`，鼠标控制大小，滚轮控制分段数）对笔刷边缘进行圆角或斜角倒角，或向内倒角形成凹槽或填充内角的凹圆弧（拱门）。 |
| [顶点工具](features/vertex-tool.md) | 移动、合并、拆分与缩放顶点。 |
| [置换工具](features/displacement-tool.md) | 创建、雕刻、绘制 Alpha、标签、缝合与噪波。 |
| [地形](features/terrain.md) | 导入导出高度图（16 位和 32 位浮点）、用于 WorldVertexTransition 和四重混合的混合遮罩、程序化地形生成、侵蚀模拟以及自动纹理绘制。 |
| [笔刷操作](features/brush-operations.md) | 挖切（Carve）、抽壳（Make Hollow）、合并、绑定为实体、func_detail、无绘制（Nodraw）、提示笔刷与纹理锁定。 |
| [func_detail](features/func-detail.md) | 一键转为 func_detail（`Ctrl+Alt+D`）并附带密封检查、选中 func_detail 候选项、直接创建为细节笔刷以及在视图中为细节笔刷着色。 |
| [变换与对齐](features/transform-align.md) | 变换对话框、对齐、翻转、对齐网格、贴合地面与物理放置。 |
| [测量工具](features/measure-tool.md) | 无需选中任何对象即可在 2D 和 3D 视图中测量距离。 |
| [基于真实形状的放置](features/real-shape-placement.md) | 放置在顶部、靠墙对齐、紧邻放置、沉降悬空道具以及使桌腿贴合地面，均基于真实网格测量；支持显示真实尺寸、形状预览，以及悬空、下陷和重叠检查。 |
| [物理模拟器](features/physics-tool.md) | 播放、暂停、抓取、射击和引爆笔刷、道具与布娃娃；支持单步撤销并保留其姿态。 |
| [剪贴板](features/clipboard.md) | 剪切、复制、粘贴、选择性粘贴、原地复制，以及在多个 Hammer Pro 窗口间操作。 |
| [网格](features/grids.md) | 全局网格、每视图独立网格、自定义网格、对象网格、网格管理器与 3D 网格。 |

<a id="entities-and-gameplay"></a>
### 实体与游戏逻辑

| 页面 | 内容概览 |
| --- | --- |
| [实体工具](features/entity-tool.md) | 在表面和模型上放置点实体与预置件（Prefab）。 |
| [实体属性](features/entity-properties.md) | 实体属性面板、智能编辑（SmartEdit）、标志、颜色编辑器、键值（Keyvalues）、查找与替换、实体报告以及地图属性。 |
| [I/O 与逻辑视图](features/io-logical-view.md) | 输出与输入、连接线、逻辑视图窗口与 2D 逻辑视图。 |
| [路径工具](features/path-tool.md) | 创建 path_corner、path_track 及其他路径实体链。 |
| [贴花与覆盖层](features/decals-overlays.md) | 贴花工具与覆盖层工具。 |
| [撒布工具](features/sprinkle-tool.md) | 在表面上涂刷放置实体。 |
| [植被工具](features/foliage-tool.md) | 使用预设面板涂刷树木、岩石和草丛道具，并指定细节草丛的生长区域。 |
| [实例](features/instances.md) | func_instance：创建、编辑、塌陷与参数设置。 |
| [预置件](features/prefabs.md) | 预置件（Prefab）库。 |
| [天空相机](features/sky-cameras.md) | 多个 3D 天空盒以及天空盒切换实体。 |
| [声景](features/soundscapes.md) | 声景编辑器、声景视图以及在玩家视图中试听声景效果。 |
| [导航网格](features/nav-mesh.md) | 生成并显示地图的 `.nav` 文件。 |

<a id="textures-and-materials"></a>
### 纹理与材质

| 页面 | 内容概览 |
| --- | --- |
| [纹理浏览器](features/texture-browser.md) | 搜索语法、过滤器、收藏夹与拖放应用。 |
| [纹理工具](features/texture-tool.md) | 面编辑：应用、缩放、偏移、旋转、对齐、贴合与光照贴图比例。 |
| [查找与替换纹理](features/find-replace-textures.md) | 在选区或整张地图中替换材质。 |
| [自定义纹理文件夹](features/custom-texture-folders.md) | 使用个人文件夹、将普通图片用作材质以及图像导入。 |
| [内容索引与扫描](features/content-index.md) | 已保存的游戏文件索引、机械硬盘与固态硬盘扫描以及重复文件夹处理。 |
| [UV 编辑器](features/uv-editor.md) | 面、边和顶点模式、图层以及独立窗口模式。 |
| [材质编辑器](features/material-editor.md) | 单个或批量编辑 VMT 文件。 |
| [VTF 编辑器](features/vtf-editor.md) | 使用 VTFEdit（或其他已安装的 VTF 编辑器）或内置编辑器编辑纹理：通道、多级渐远纹理（Mipmap）、帧、立方体贴图、标志、格式与法线贴图。 |
| [着色器编辑器](features/shader-editor.md) | 基于节点的图像与材质编辑器：噪波、模糊、颜色渐变、法线贴图、平铺混合，并输出为 VTF 和 VMT。 |

<a id="models-sounds-and-effects"></a>
### 模型、声音与特效

| 页面 | 内容概览 |
| --- | --- |
| [模型浏览器](features/model-browser.md) | 模型网格列表、3D 预览、模型检查器与相关工具。 |
| [模型导入](features/model-import.md) | 将 FBX、OBJ、glTF 和 GLB 直接导入游戏。 |
| [Blender 联动](features/blender.md) | 将笔刷、置换或道具发送至 Blender，并在编辑后自动同步回编辑器。 |
| [Propper](features/propper.md) | 将笔刷转换为静态道具（支持 LOD、碰撞模型、置换烘焙）、将道具还原为笔刷，以及使用 Combine props 将多个道具合并为单个模型。 |
| [声音浏览器](features/sound-browser.md) | 游戏声音、声音脚本（Soundscript）与声音选择器。 |
| [声音编辑器](features/sound-editor.md) | 对任意游戏声音进行裁剪、增益调节、循环标记以及 WAV 输出。 |
| [色彩校正](features/color-correction.md) | 颜色查找表编辑器（.raw）与 color_correction 实体的 3D 预览。 |
| [粒子系统](features/particles.md) | PCF 系统编辑器、运算符库、实时预览、浏览器与附加组件导出。 |

<a id="views-and-rendering"></a>
### 视图与渲染

| 页面 | 内容概览 |
| --- | --- |
| [细节道具预览](features/detail-props-preview.md) | 无需编译即可在 3D 视图中显示 `%detailtype` 材质的草丛与细节物体。 |
| [渲染模式与显示选项](features/render-modes-display.md) | 3D 渲染模式、各项显示开关、背景参考图与帧率显示。 |
| [光照预览](features/lighting-preview.md) | 光照模式、烘焙光照、阴影、法线贴图、立方体贴图反射与光照贴图工具。 |
| [玩家视图](features/player-view.md) | 以玩家视角在地图中漫游，支持查看已编译世界、光照贴图与计数器。 |

<a id="organizing-the-map"></a>
### 组织地图

| 页面 | 内容概览 |
| --- | --- |
| [编组](features/groups.md) | 编组操作与选择模式。 |
| [可见组](features/visgroups.md) | 用户可见组与自动可见组。 |
| [显示颜色](features/display-colors.md) | 为 2D 视图中的每个笔刷或实体设置颜色，并保存在地图中。 |
| [隐藏与隔离](features/hide-isolate.md) | 隐藏对象与隔离选中项。 |
| [隔离区](features/cordons.md) | 隔离区工具、隔离区列表以及仅编译地图的一部分。 |
| [大纲视图](features/outliner.md) | 以树状结构浏览与管理地图。 |
| [撤销与历史记录](features/undo-history.md) | 撤销、重做、选择撤销与历史记录面板。 |

<a id="map-health-and-compiled-maps"></a>
### 地图健康度与已编译地图

| 页面 | 内容概览 |
| --- | --- |
| [检查问题](features/check-problems.md) | 问题检测与修复、实时检查、引擎限制、地图信息与 func_detail 建议。 |
| [泄漏与点文件](features/leaks-pointfiles.md) | 泄漏检查、泄漏路径、传送门文件（.prt）、可见性与区域门。 |
| [立方体贴图](features/cubemaps.md) | 立方体贴图放置助手：识别反射房间、确定每个面对应的 env_cubemap、检测缺失/错位/冗余的立方体贴图、提供视线高度与侧面的建议供你采纳修复，以及立方体贴图分配视图。 |
| [BSP 工具](features/bsp-tools.md) | BSP 反编译器、归档文件（BSP、GMA、VPK）、OBJ 导出与地图对比。 |
| [BSP Sniffer](features/bsp-sniffer.md) | 加入 Garry's Mod 服务器并恢复游戏加载的地图为 VMF、BSP 及相关内容（仅限 Garry's Mod，仅限授权使用）。 |

<a id="testing-and-releasing"></a>
### 测试与发布

| 页面 | 内容概览 |
| --- | --- |
| [游戏启动](features/game-launch.md) | 在游戏中运行和重新加载地图、快速启动选项与桥接附加组件。 |
| [与 Garry's Mod 实时联动](features/live-link.md) | 无需重新编译即可在运行中的游戏里实时呈现实体修改、灯光预览、触发输入、传送以及相机同步。 |
| [地图资源](features/map-assets.md) | 查看地图使用的所有文件及其来源，并将其收集打包。 |
| [构建并保存为内容](features/build-content-release.md) | 发布窗口、检查清单、附加组件与创意工坊发布。 |
| [保护你的 BSP](features/bsp-protection.md) | 分发受保护的地图副本与服务器锁定。 |

<a id="the-application"></a>
### 应用程序

| 页面 | 内容概览 |
| --- | --- |
| [设置窗口](features/settings-dialog.md) | 设置窗口的每个分页。 |
| [快捷键](features/keyboard-shortcuts.md) | 快捷键方案、重新绑定、冲突检测与 `F1` 速查参考。 |
| [命令面板](features/command-palette.md) | `Ctrl+P`：按名称执行所有命令。 |
| [多地图标签页](features/multiple-maps.md) | 标签页、切换地图与已保存的布局。 |
| [主题与语言](features/themes-languages.md) | 深色与浅色主题、强调色、缩放、背景图片，支持英语、法语、俄语和简体中文。 |
| [窗口边框与独立窗口](features/window-frames.md) | Hammer Pro 自定义边框、系统原生边框与多屏幕独立窗口。 |
| [自动保存与崩溃恢复](features/autosave-crash.md) | 自动保存、紧急保存与崩溃报告。 |
| [Discord 丰富状态](features/discord.md) | 在制图时你的 Discord 个人资料所显示的状态。 |
| [更新](features/updates.md) | 启动时检查新版本、更新窗口与自动安装。 |
| [存储空间](features/storage.md) | Hammer Pro 占用的磁盘空间、占用最多的项目以及安全清理缓存与临时文件。 |
<a id="compiler"></a>
## 编译器

| 页面 | 内容简介 |
| --- | --- |
| [内置编译器](compiler/overview.md) | 几何体、可见性与光照，以及它们与 VBSP、VVIS 和 VRAD 的区别。 |
| [编译与运行窗口](compiler/compile-window.md) | 预设、步骤、选项、专家模式、批量编译、历史记录与统计信息。 |
| [编译选项](compiler/compile-options.md) | 所有编译标志及其效果和默认值。 |
| [选择编译器](compiler/compilers.md) | 使用 Valve 的 vbsp、vvis 和 vrad 或你自己的程序替代内置编译器，以及各项选项说明。 |
| [编译器命令行](compiler/command-line.md) | `hammerpro --bspc` 与 `hammerpro --rad` 的全部参数说明。 |
| [worldspawn 与光照键值](compiler/worldspawn-keys.md) | `_lightsrad` 及编译器读取的其他键值。 |
| [目标游戏](compiler/target-games.md) | 支持的 Source 游戏与引擎分支。 |
| [立方体贴图](compiler/cubemaps.md) | 构建立方体贴图、将其写入地图以及视差校正立方体贴图。 |
| [限制与日志](compiler/limits-and-logs.md) | 各游戏的引擎限制，以及如何阅读编译日志与统计信息。 |
| [编译性能](compiler/performance.md) | 加快编译速度的方法。 |

<a id="reference"></a>
## 参考

| 页面 | 内容简介 |
| --- | --- |
| [设置参考](reference/settings.md) | `settings.toml` 中每个键及其默认值。 |
| [操作与快捷键](reference/actions-shortcuts.md) | 所有命令、所属菜单、ID 及在各快捷键方案中的按键绑定。 |
| [命令行](reference/command-line.md) | `hammerpro.exe` 的全部参数。 |
| [脚本命令](reference/script-commands.md) | `--script` 文件中的命令说明。 |
| [MCP 服务器](reference/mcp-server.md) | 连接 AI 助手（Claude、Codex、Gemini）。 |
| [MCP 工具参考](../MCP.md) | 所有 MCP 工具（自动生成）。 |
| [文件与文件夹](reference/files-and-folders.md) | Hammer Pro 读取或写入的所有文件。 |

<a id="guides"></a>
## 指南

| 指南 | 操作内容 |
| --- | --- |
| [在 Garry's Mod 中编译与测试](guides/compile-and-test-gmod.md) | 从编辑到游玩的最快工作流循环。 |
| [使用 Propper 制作模型道具](guides/make-a-prop-with-propper.md) | 将笔刷转换为带细节层次 (LOD) 和碰撞模型的静态模型。 |
| [雕刻置换](guides/sculpt-displacements.md) | 从基础笔刷制作地形并绘制混合纹理。 |
| [World Machine 与 Gaea](guides/world-machine-gaea.md) | 导入浮点高度图和权重分布图（splat map）、编译并导出。 |
| [光照](guides/lighting.md) | 灯光、预览、LDR 与 HDR，以及静态模型光照。 |
| [优化地图](guides/optimizing-a-map.md) | 使用“优化地图”窗口和 MCP 工具处理可视叶 (Visleaf)、func_detail、提示笔刷、区域门和相干光源。 |
| [用于楼梯的自定义网格](guides/custom-grids-for-stairs.md) | 为规则楼梯设置各轴步进大小的网格。 |
| [收集发布所需内容](guides/collect-content-for-release.md) | 汇总地图所需的全部自定义文件。 |
| [将地图移植到其他游戏](guides/port-to-another-game.md) | 更改目标游戏并修复差异项。 |
| [配合 AI 助手使用 Hammer Pro](guides/mcp-with-ai-assistant.md) | 配置 MCP 并与助手协同工作。 |

<a id="troubleshooting"></a>
## 故障排除

| 页面 | 内容简介 |
| --- | --- |
| [常见问题 (FAQ)](troubleshooting/faq.md) | 大家最常问到的问题。 |
| [常见错误](troubleshooting/common-errors.md) | 泄漏、缺失纹理、引擎限制与编译失败。 |
| [崩溃与日志](troubleshooting/crashes-and-logs.md) | 崩溃报告、日志文件、GPU 问题与原生调用栈。 |
| [内存不足](troubleshooting/out-of-memory.md) | 显存预算、同时打开多个大型地图与系统内存。 |
| [图形设备丢失](troubleshooting/graphics-device-lost.md) | 驱动重置、已保存的数据以及带原有标签页重启。 |
| [编辑器性能](troubleshooting/performance.md) | 在超大型地图上保持编辑器流畅运行。 |
| [Discord 状态未显示](troubleshooting/discord-presence.md) | 修复 Discord Rich Presence 状态显示。 |
| [实时联动 (Live Link)](troubleshooting/live-link.md) | 游戏无法连接、修改未生效以及移除附加组件。 |
| [报告问题](troubleshooting/reporting-bugs.md) | 为了便于修复问题需要提交哪些信息。 |

<a id="development"></a>
## 开发

| 页面 | 内容简介 |
| --- | --- |
| [从源码构建](development/building.md) | Rust 工具链、构建配置文件与测试。 |
| [架构](development/architecture.md) | 各个 crate 及其相互依赖关系。 |
| [参与贡献](development/contributing.md) | Pull Request 规范。 |
| [扩展 Hammer Pro](development/extending.md) | 代码中的扩展点说明。 |

---
[返回 README](../../README.md)
