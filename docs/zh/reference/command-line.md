[文档](../README.md) > 参考 > 命令行 | [English](../../en/reference/command-line.md) | [Français](../../fr/reference/command-line.md) | [Русский](../../ru/reference/command-line.md)

<a id="command-line"></a>
# 命令行

`hammerpro.exe` 集编辑器、地图编译器和 MCP 桥接程序于一体。本页列出了它支持的所有命令行参数。

<a id="usage"></a>
## 用法

```text
hammerpro [map.vmf] [--lang en|fr|ru|zh] [--size WxH] [--screenshot out.png] [--frames N]
          [--maximize-view 0..3] [--tool NAME] [--script file.txt] [--bench-open map.vmf]
hammerpro --mcp
hammerpro --bspc [compiler options] <map.vmf>
hammerpro --rad [lighting options] <map.bsp>
hammerpro --import-models FILE_OR_DIR... --out DIR [options]
```

`--mcp`、`--bspc`、`--rad`、`--import-models` 和 `--light-preview` 必须作为**第一个**参数：它们会以无窗口模式启动。其余参数均属于编辑器，可按任意顺序传入。

`--no-save-settings` 会加载常规设置，但仅在当前会话的内存中保留偏好设置的更改，同时正常编辑、撤销和保存地图功能仍可正常使用。这在临时测试界面缩放或渲染选项时非常实用。

<a id="editor-arguments"></a>
## 编辑器参数

| 参数 | 说明 | 默认值 |
|---|---|---|
| `map.vmf` | 任何不以 `--` 开头的参数都会被视为启动时要打开的地图（相当于**文件 > 打开地图...**）。如果传入多个，则以最后一个为准。 | 无（空地图） |
| `--lang en` / `--lang fr` / `--lang ru` / `--lang zh` | 仅限本次会话使用的界面语言。不会修改设置中保存的语言。其他值将被忽略。 | 已保存的语言 |
| `--size WxH` | 窗口内容区域的尺寸（以逻辑像素点为单位），例如 `--size 1920x1080`。窗口边框边距会额外计算在外围，最小尺寸为 960x600。 | `1600x960` |
| `--screenshot out.png` | 自动化运行：绘制 N 帧（见 `--frames`），将整个窗口保存为指定路径的 PNG 截图后关闭。 | 关闭 |
| `--frames N` | 在执行 `--screenshot` 截图前绘制的帧数（至少 2 帧）。 | `90` |
| `--maximize-view N` | 启动时最大化其中一个视图。N 为视图索引：在默认布局中，`0` 为 3D，`1` 为顶视图，`2` 为前视图，`3` 为侧视图。 | 无 |
| `--tool NAME` | 启动时激活的工具。名称（不区分大小写）：`select`、`camera`、`entity`、`block`、`texture`、`decal`、`overlay`、`clip`、`vertex`、`path`、`polygon`、`curve`、`sprinkle`、`displacement`、`cordon`。未知名称将被忽略。 | `select` |
| `--script file.txt` | 自动化运行：回放脚本文件中的命令（鼠标、按键、操作、截图、断言）。详见[脚本命令](script-commands.md)。 | 关闭 |
| `--bench-open map.vmf` | 自动化运行：打开地图，等待其完成绘制且游戏内容加载稳定后，以 `key=value` 键值对形式向标准输出（stdout）打印启动和打开耗时并关闭。 | 关闭 |
| `--backend vulkan` / `--backend dx12` / `--backend auto` | 仅限本次会话使用的图形 API，替代 `render.graphics_backend` 设置（**设置 > 渲染 > 性能 > 图形 API**）。如果显卡不支持所选 API，将回退至自动选择。环境变量 `WGPU_BACKEND` 仍具有最高优先级。详见[编辑器性能](../troubleshooting/performance.md#slow-first-start-shaders)。 | 已保存的设置（`Auto`） |
| `--restore-session list.txt` | 打开由 Hammer Pro 在图形设备丢失后重启时写入的地图列表（每张地图一个标签页，已修改的地图会从其已保存的更改恢复），随后删除该列表文件。详见[图形设备丢失](../troubleshooting/graphics-device-lost.md)。 | 关闭 |

任何以 `--` 开头的未知参数都会向标准错误（stderr）输出 `unknown argument: ...` 并被忽略。

<a id="modes-without-a-window"></a>
## 无窗口模式

| 参数 | 说明 |
|---|---|
| `--mcp` | 供 AI 应用自行启动的 MCP 桥接程序。它不会打开窗口，而是将工具调用转发给已开启 MCP 服务器的 Hammer Pro 窗口。标准输出（stdout）仅传输 MCP 消息。详见[MCP 服务器](mcp-server.md)。 |
| `--bspc [options] <map>` | Hammer Pro 地图编译器（几何体、传送门、泄漏检测与可见性），兼容 VBSP 的参数（`-game`、`-leaktest` 等）。它会在地图同级目录下生成 `<map>.bsp`，地图发生泄漏时生成 `<map>.lin`，密封地图生成 `<map>.prt`，同时生成 `<map>.log`。 |
| `--rad [options] <map>` | Hammer Pro 光照编译器，兼容 VRAD 的参数（`-ldr`、`-hdr`、`-both`、`-final`、`-fast`、`-bounce N` 等）以及 Hammer Pro 独有选项（`-nostaticpropshadows`、`-nodispshadows` 等）。它会直接对 `<map>.bsp` 进行光照计算并就地更新。 |
| `--import-models FILE_OR_DIR... --out DIR [options]` | 在无窗口且无需游戏环境的情况下，将 OBJ、FBX、glTF 和 GLB 文件批量转换为 Garry's Mod 模型（详见[模型导入](../features/model-import.md#batch-import)中的“批量导入”）。 |
| `--light-preview ...` | 内部参数：用于烘焙光照预览的光照计算，由编辑器自行启动，用户无需手动运行。 |
| `--apply-update <zip> <program> <pid> [<sha256>]` | 内部参数：点击**更新**时由编辑器从自身副本启动的更新辅助程序。它无窗口运行：等待进程 `<pid>` 结束，校验 `<zip>` 是否仍匹配已验证下载包的 SHA-256 校验和 `<sha256>`（若提供），从 `<zip>` 中解压 `hammerpro.exe`，替换 `<program>`（保留 `<program>.old`，失败时回滚）并启动新程序。详见[更新](../features/updates.md)。 |

`--bspc` 和 `--rad` 的每个标志及其作用与默认值均记录在[编译器命令行](../compiler/command-line.md)中。

<a id="batch-model-import"></a>
## 批量模型导入

```text
hammerpro --import-models FILE_OR_DIR... --out DIR [options]
```

必须作为**第一个**参数。每个文件或文件夹都会被转换为 `DIR/models/hammerpro/<name>.mdl`（连同 `.vvd`、`.dx90.vtx` 和 `.phy`），其纹理则会输出至 `DIR/materials/models/hammerpro/<name>/`。整个过程不会从游戏中读取或向游戏写入任何内容。细节层次（LOD）和材质参数的默认值取自已保存的设置。

| 选项 | 说明 | 默认值 |
|---|---|---|
| `--out DIR` | 输出文件夹（必填，使用 `--dry-run` 时除外）。 | 无 |
| `--recursive`, `-r` | 递归搜索文件夹。 | 关闭 |
| `--formats LIST` | 从文件夹中提取的格式：`obj`、`fbx`、`gltf`（含 `glb`），以逗号分隔。 | 全部 |
| `--template T` | 名称模板，支持 `{name}`、`{folder}` 和 `{index}`。 | `{name}` |
| `--prefix P` | 添加在每个名称前的文本前缀。 | 无 |
| `--scale S` | 额外缩放比例，范围 0.001 至 1000。 | `1` |
| `--no-units` | 将文件中的 1 个单位直接视为 1 个 Source 单位（不进行米制换算）。 | 关闭 |
| `--up auto\|y\|z` | 文件的向上轴（Up axis）。 | `auto` |
| `--no-center` | 保留文件原始原点，而非对齐到底部中心。 | 关闭 |
| `--kind static\|physics` | `prop_static` 或 `prop_physics`。 | `static` |
| `--surface NAME` | 表面属性。 | `default` |
| `--mass KG` | 物理道具的质量，范围 0.1 至 50000。 | `20` |
| `--collision pieces\|hull\|decompose\|box\|none` | 碰撞模型：每个连通部件一个凸包、单个凸包、凸分解（多块）、包围盒或无碰撞。 | `lab.model_collision`（`pieces`） |
| `--max-pieces N` | `decompose` 模式下允许的最大凸块数量，范围 1 至 40。 | `lab.collision_max_pieces`（16） |
| `--max-hull-vertices N` | `hull` 和 `decompose` 模式下每个凸块的最大顶点数，范围 8 至 128。 | `lab.collision_max_hull_vertices`（32） |
| `--own-collision`, `--no-own-collision` | 当文件中存在碰撞网格（`UCX_`、`*_col` 等）时予以使用。 | `lab.model_own_collision`（开启） |
| `--folder F` | `models/` 下用于存放模型的子文件夹（材质将输出至 `materials/models/F/<name>/`）。 | `hammerpro` |
| `--no-lod`, `--lod-levels N`, `--lod-keep PCT` | 细节层次（LOD）：关闭、3 至 6 级、每级保留 20% 至 90%。 | 已保存的设置 |
| `--no-material-params` | 在 VMT 中仅保留颜色、Alpha 和双面属性。 | 已保存的设置 |
| `--overwrite` | 替换已存在的模型（默认跳过）。 | 关闭 |
| `--threads N` | 同时转换的文件数量。 | 处理器线程数的一半，1 至 4 |
| `--dry-run` | 仅读取文件并打印三角形数量、尺寸、名称和警告信息。 | 关闭 |
| `--quiet`, `-q` | 仅打印摘要信息。 | 关闭 |

每个文件会输出一行状态（`OK`、`Warning`、`Error` 或 `Skipped`，后接文件路径、模型名称及原因），最后输出汇总信息。退出码：`0` 表示所有文件均已转换或跳过，`1` 表示至少有一个文件失败或未找到任何文件，`2` 表示选项错误（会打印错误信息和用法说明）。

<a id="automated-runs"></a>
## 自动化运行

`--script`、`--screenshot` 和 `--bench-open` 会触发自动化运行模式。该模式的设计原则是绝不修改用户自己的文件或游戏目录：

- 从**默认设置**启动，且绝不写入 `settings.toml`。不会显示首次运行向导。
- 自动保存处于关闭状态，编译后的地图不会复制到游戏的 `maps` 文件夹，且绝不会启动游戏（编译、启动、游戏会话、发布等操作均会被拒绝，并提示 "skipped: automated runs never write into the game folder or start the game"）。
- 不生成日志文件、崩溃报告、崩溃恢复提示，不启用 Discord 在线状态，也不执行更新检查（除非设置了 `HP_UPDATE_API_URL`）。缩略图缓存和单地图附属文件均仅保存在内存中。
- 不使用原生窗口边框（将绘制 Hammer Pro 自身的窗口边框）。

退出码：`0` 表示正常结束，`2` 表示脚本文件无法读取或某一行无法解析（错误信息中会指明具体行号），`3` 表示 `assert_selected` 或 `assert_tabs` 命令失败。

<a id="environment-variables"></a>
## 环境变量

| 变量 | 说明 |
|---|---|
| `WGPU_BACKEND` | 强制指定图形 API，例如 `dx12`、`vulkan` 或 `gl`。在默认后端无法在你的显卡上正常运行时非常有用。 |
| `WGPU_DX12_COMPILER` | DirectX 12 着色器编译器：`dxc`（需要 `dxcompiler.dll`）或 `fxc`。会覆盖 `render.dx12_compiler` 设置（默认为 FXC；仅在开启时使用 DXC）。 |
| `HAMMERPRO_INSTANCE` | 供 `--mcp` 使用：指定桥接程序必须连接的 Hammer Pro 窗口进程 ID。 |
| `HAMMERPRO_MCP_DIR` | 更改 MCP 实例记录的存放目录（用于测试与自动化检查）。 |
| `HP_UPDATE_API_URL` | 替换更新检查使用的 GitHub 发布地址（用于测试）。详见[更新](../features/updates.md)。 |
| `HP_UPDATE_CURRENT_VERSION` | 模拟已安装的其他版本号（用于更新功能测试）。 |

<a id="examples"></a>
## 示例

```bat
rem 以法语界面打开地图
hammerpro.exe "C:\maps\gm_mymap.vmf" --lang fr

rem 使用方块工具并最大化 3D 视图对编辑器截图
hammerpro.exe gm_mymap.vmf --tool block --maximize-view 0 --screenshot shot.png --frames 120

rem 从批处理文件编译地图
hammerpro.exe --bspc -game "C:\...\GarrysMod\garrysmod" "C:\maps\gm_mymap.vmf"
hammerpro.exe --rad -both -final -game "C:\...\GarrysMod\garrysmod" "C:\maps\gm_mymap.bsp"
```

<a id="related-pages"></a>
## 相关页面

- [脚本命令](script-commands.md)
- [MCP 服务器](mcp-server.md)
- [编译器命令行](../compiler/command-line.md)
- [文件与文件夹](files-and-folders.md)
- [主题与语言](../features/themes-languages.md)

---
[返回文档目录](../README.md)
