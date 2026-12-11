[文档](../README.md) > 快速入门 > VMF 兼容性 | [English](../../en/getting-started/vmf-compatibility.md) | [Français](../../fr/getting-started/vmf-compatibility.md) | [Русский](../../ru/getting-started/vmf-compatibility.md)

<a id="vmf-compatibility"></a>
# VMF 兼容性

Hammer Pro 可以打开和保存标准的 `.vmf` 文件，因此你可以将其与 Hammer 和 Hammer++ 搭配使用来编辑同一张地图。本页介绍打开、保存、导出以及文件中保留的内容。

<a id="opening-maps"></a>
## 打开地图

| 方式 | 作用 |
|---|---|
| **文件 > 打开地图...** (`Ctrl+O`) | 打开 `.vmf`、`.vmx` 或 `.vmm` 文件。也支持导入 Quake 风格的 `.map` (Valve 220) 文件：它会作为新文档打开，使用**另存为**即可将其保存为 VMF 格式。 |
| 拖放 | 将 `.vmf`、`.vmx` 或 `.vmm` 文件拖放到窗口中即可打开。其他拖入的文件也会自动分配到对应功能：点文件 (`.lin`、`.pts`) 会直接加载，传送门文件 (`.prt`) 和打包文件 (`.bsp`、`.gma`、`.vpk`) 会在各自的查看器中打开，图像会打开纹理导入，模型 (`.fbx`、`.obj`、`.gltf`、`.glb`) 会打开模型导入。 |
| **文件 > 最近打开的地图** | 按编号列出最近打开的 12 张地图。**清空最近打开的地图**可清空该列表（也可在**设置 > 常规**中操作）。 |
| 命令行 | `hammerpro path\to\map.vmf`。 |
| [命令面板](../features/command-palette.md) | 按下 `Ctrl+P`，然后输入最近地图的名称。 |

地图会在后台打开：当前地图仍可正常操作，状态栏会显示“正在打开 <名称>... N 秒”并附带一个停止按钮。每张打开的地图都会拥有自己的选项卡；如果地图已经打开，则会直接切换到该地图，而不会重复加载（请参阅[同时打开多张地图](../features/multiple-maps.md)）。如果关闭了**设置 > 常规 > 在新选项卡中打开地图**，打开新地图时会先询问是否保存当前地图的更改，然后再替换当前地图。

当存在更新的地图自动保存文件时，Hammer Pro 会弹出**是否恢复自动保存？**，并提供**打开自动保存**或**保留已保存的地图**选项（请参阅[自动保存与崩溃恢复](../features/autosave-crash.md)）。

<a id="damaged-files"></a>
### 损坏的文件

文件解析采用宽松模式。没有值的键和多余的右大括号会被忽略，没有有效 id 的对象会被分配一个新的 id，无法读取的值则会保持原样；提示框会显示“已打开 <名称>，共发现 N 个问题”，且控制台会列出这些问题。截断的文件（如未闭合的块、在中间被截断的字符串）会作为名为“<名称> (damaged)”的新文档打开，这样保存时不会覆盖原损坏文件：请使用**另存为**将其以其他名称保存。

<a id="saving"></a>
## 保存

| 命令 | 作用 |
|---|---|
| **文件 > 保存** (`Ctrl+S`) | 保存地图。保存操作具有原子性（先写入临时文件，再重命名），且与 Hammer 一样，会先将先前的旧文件复制为 `<name>.vmx`。 |
| **文件 > 另存为...** (`Ctrl+Shift+S`) | 以新名称保存。如果在**设置 > 游戏**中设置了**地图文件夹**，保存对话框将默认从该文件夹打开。 |
| **文件 > 另存为新版本...** | 询问新的地图名称（默认建议：`gm_x` 变为 `gm_x_v2`，`gm_x_v2` 变为 `gm_x_v3`；仅允许小写字母、数字、`_` 和 `-`），以该名称保存地图，然后将已编译的地图（重命名其中生成的路径，使已构建的立方体贴图继续生效）、导航网格以及每张地图专属脚本（粒子、关卡声音、声景）复制为新名称。现有文件绝不会被替换。从未保存过的地图将改为执行**另存为**。 |

与 Hammer 一样，保存时会将当前的 3D 相机位置以及网格设置（`viewsettings` 中的 `nGridSpacing`、`bSnapToGrid`、`bShowGrid`）写入地图文件。

<a id="lossless-round-trip"></a>
## 无损往返

- 任何 Hammer Pro 无法识别的内容（未知键、未知块、无法解码的数据）都会被完整保留并在保存时原样写回。加载和保存文件绝不会静默丢弃数据。
- 加载时检测到的文本格式会被保留：Windows-1252 文本编码、CRLF 换行符以及 Hammer 的数字格式写法。由 Hammer 编写且未作修改保存的地图，导出后会与 Hammer 原本写入的内容完全一致。
- ID、编组、可见组 (Visgroup)、隔离区 (Cordon)、相机、隐藏对象和实体连接都会像在 Hammer 中一样完整保留。

<a id="hammer-data"></a>
### Hammer++ 数据

Hammer++ 添加的数据块也会被保留：每个面中 `vertices_plus` 的精确面顶点，以及地图级别的 `*_plus` 数据块（`palette_plus`、`colorcorrection_plus`、`light_plus`、`bgimages_plus` 等）。地图可以在 Hammer++ 和 Hammer Pro 之间自由切换使用。

<a id="the-sidecar-file"></a>
## 附属配置文件

不属于 VMF 格式的编辑器数据会单独存放在每张地图对应的一个小型 TOML 文件中：`%LOCALAPPDATA%\HammerPro\maps\<map key>.toml`（该键值对应地图的完整路径）。其中保存了视图状态、已忽略的问题、上次编译指纹、地图的目标游戏、上次导出路径以及创意工坊 ID 等便捷信息。它会在地图保存和关闭时写入。如果该附属文件丢失或损坏，程序只会按默认值读取：它绝不是你作品的唯一副本，而 VMF 文件本身始终是供 Hammer 使用的纯标准 VMF。请参阅[文件和文件夹](../reference/files-and-folders.md)。

<a id="importing-and-exporting"></a>
## 导入和导出

| 命令 | 作用 |
|---|---|
| **文件 > 导入 > 将地图导入当前地图...** | 将另一个 VMF 合并到当前打开的地图中，并作为单个撤销步骤。编组、可见组 (Visgroup) 和隐藏对象都会被保留。 |
| **文件 > 导出 > 将所选内容导出为 VMF...** | 将所选对象写入新的 VMF 文件（默认名称为 `prefab.vmf`），同时保留其所属的编组和可见组 (Visgroup)。 |
| **文件 > 导出 > 导出副本...** | 将整张地图写入另一个 VMF 文件，而不重命名当前打开的文档。该导出路径会随地图一起记忆。 |
| **文件 > 导出 > 再次导出** (`Alt+B`) | 无需再次询问，直接将副本重新写入该地图上次的导出路径。 |
| **文件 > 导出 > 导出 OBJ...** | 导出包含纹理坐标的笔刷和置换几何体，供 3D 工具使用（请参阅[BSP 工具](../features/bsp-tools.md)）。 |

导出操作会在工作线程上以原子方式写入。

<a id="faq"></a>
## 常见问题

**在 Hammer Pro 中编辑地图后，还能在 Hammer 中再次打开吗？** 可以。生成的文件是标准的 VMF。Hammer Pro 特有的大多数数据都存放在附属配置文件中。唯一的例外是地图的自定义网格，它会写入 VMF 的 `hammerpro_grids` 块中（请参阅[网格](../features/grids.md)）。

**如果在 Hammer Pro 中保存地图，Hammer++ 的额外数据会丢失吗？** 不会。`vertices_plus` 和 `*_plus` 数据块都会原样写回。

**地图旁边的 `.vmx` 文件是什么？** 这是每次保存时像 Hammer 一样自动备份的上一版本地图。使用**文件 > 打开地图...**打开它即可回退到之前的版本。

**Hammer Pro 可以打开已编译的 `.bsp` 文件吗？** 可以，通过**文件 > 导入 > BSP 反编译器...**，可以将其反编译为一张新地图（请参阅[BSP 工具](../features/bsp-tools.md)）。

<a id="related-pages"></a>
## 相关页面

- [同时打开多张地图](../features/multiple-maps.md)
- [自动保存与崩溃恢复](../features/autosave-crash.md)
- [剪贴板](../features/clipboard.md)
- [BSP 工具](../features/bsp-tools.md)
- [文件和文件夹](../reference/files-and-folders.md)

---
[返回文档索引](../README.md)
