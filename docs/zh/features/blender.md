[文档](../README.md) > 功能 > Blender 联动 | [English](../../en/features/blender.md) | [Français](../../fr/features/blender.md) | [Русский](../../ru/features/blender.md)

<a id="blender-link"></a>
# Blender 联动

Blender 联动是在 Hammer Pro 与 Blender 之间进行往返编辑的功能。它的主要用途是编辑**置换**：将一个或多个置换（无论是否已缝合）发送到 Blender，使用 Blender 的工具进行雕刻和重塑，结果会直接写回**原有的置换**并应用新形状，同时保留该置换上的其他所有数据。该功能同样适用于**笔刷**（返回后仍为笔刷）和**道具**（模型会重新编译，所有使用该模型的道具都会同步刷新）。

<a id="the-workflow-in-short"></a>
## 工作流程简介

1. 在 Hammer Pro 中选中置换（使用[置换工具](displacement-tool.md)选中置换面，或直接选中包含这些置换的笔刷），然后选择 **工具 > 集成 > 发送到 Blender**。
2. Blender 会自动启动并导入这些置换，每个置换对应一个独立对象，并带有地图中的材质纹理。
3. 在 Blender 中雕刻或编辑顶点（雕刻模式、衰减编辑、手动应用修改器等）。请保留每个对象的顶点和面：仅移动它们，不要添加或删除。
4. 点击 **Update in Hammer Pro**（位于顶部菜单栏的 **Hammer Pro** 菜单或侧边栏选项卡中），或者直接保存 `.blend` 文件。Hammer Pro 会在一秒内读取文件并重写置换。整个更新合并为单个撤销步骤：**从 Blender 更新**。
5. 继续工作：你可以随时重新发送，或根据需要反复执行第 3 和第 4 步。

<a id="opening-it"></a>
## 打开方式

- **工具 > 集成 > 发送到 Blender**（未选中任何内容时呈灰色不可用），以及工具面板中的对应按钮。
- **设置 > Blender 联动**：可配置程序路径、文件格式、Blender 中的缩放比例、实时联动，并提供与菜单对应的操作按钮。
- **工具 > 集成 > 从 Blender 更新**（无联动时呈灰色不可用）：立即读取导出文件。此外还有 **工具 > 集成 > 停止 Blender 实时联动** 和 **工具 > 集成 > 安装 Blender 插件**。
- 命令面板包含上述全部四项操作，默认未绑定快捷键。

<a id="what-is-sent"></a>
## 发送的内容

| 选中内容 | 导出的内容 | 返回的内容 |
|---|---|---|
| 置换：选中的置换面，或包含置换的选中笔刷与实体 | 每个置换导出为一个独立的网格对象，命名为 `HPDISP_<solid>_<side>_p<power>`（分别对应笔刷 ID、面 ID 和细分等级）。网格顶点严格按照置换的顶点顺序和三角剖分生成，包含最终位置、法线以及该面的 UV。在 glTF 格式中，每个对象还会以自定义属性携带标识信息（`hammerpro`：kind、solid、side、power、material）。当选中内容中包含置换时，仅发送置换。 | 原有置换更新为新形状。 |
| 笔刷、笔刷实体、编组（不含置换） | 每个可见面及其纹理坐标和法线。`tools/` 纹理会被忽略。 | 原位置生成新的笔刷以替换已发送的笔刷。 |
| 道具（带有 `.mdl` 的 `prop_*`） | 该模型的渲染网格，采用模型自身坐标系。所有选中且使用同一模型的道具都会联动到该文件。 | 模型会在 `models/hammerpro` 下重新编译，所有已联动的道具都会切换为该模型。 |

材质会保留原 Source 材质名称（例如 `dev/dev_measuregeneric01`）及其纹理（转换为最大 512 像素的 PNG：glTF 格式直接内嵌，OBJ 和 FBX 格式则保存在文件同级目录中），因此对象导入 Blender 后即可立刻呈现正确外观。

每次发送最多支持 1024 个置换。

<a id="formats"></a>
### 格式

| 格式 | 文件 | 说明 |
|---|---|---|
| **glTF**（默认） | 单个 `.glb` 文件 | 内嵌纹理，并在自定义属性中保存标识信息。最可靠的选择。 |
| **OBJ** | `.obj`、`.mtl` 以及 PNG 纹理 | 每个置换对应一个 `o` 对象。 |
| **FBX** | 二进制 `.fbx` 及同级目录中的 PNG 纹理 | 以 FBX 7.4 格式写入，每个置换对应一个模型。 |

所选格式会被保存（设置项 `blender.format`，默认为 `gltf`）。三种格式均可得到相同的结果；三种往返流程均已使用 Blender 5.2 验证。

<a id="units-and-axes"></a>
### 单位与坐标轴

导出文件遵循 Blender 的预期规范，采用米为单位、Y 轴朝上，其中 1 米等于 39.37 Source 单位（与[模型导入](model-import.md)所用的换算一致）。Blender 导入时会将其转换为自身的 Z 轴朝上（glTF），或保留文件坐标轴并通过旋转对象来对齐（OBJ、FBX）：你只需照常在视口中编辑，导出时会自动转换回原坐标系。请勿更改场景单位缩放，也不要以会移动顶点位置的方式应用或重置置换对象的物体变换。

**Blender 中的缩放比例**（**设置 > Blender 联动**，设置项 `blender.scale`）用于决定几何体在 Blender 中的尺寸大小：

| 选项 | 在 Blender 中的表现 | 适用场景 |
|---|---|---|
| **米**（默认，`meters`） | 1 米等于 39.37 Source 单位：一堵 128 单位高的墙为 3.25 米，因此地图数值看起来是 Hammer Pro 中的 0.0254 倍。 | 真实世界尺寸，符合 Blender 内置工具及插件预期的比例。 |
| **Source 单位 (1:1)**（`source_units`） | 1 个 Blender 单位等于 1 个 Source 单位：位于 x 为 512、尺寸为 128 的笔刷，在 Blender 中同样位于 x 为 512、尺寸为 128。 | 为地图中的精确位置制作道具模型：坐标和尺寸与地图完全保持一致。 |

每次联动都会记住发送时使用的缩放比例，更新返回时会按相同的比例反向还原，因此几何体始终会回到原来的位置和尺寸（在联动期间修改该设置仅对下一次发送生效）。`link.json` 文件会告知插件当前使用的缩放比例：当使用 Source 单位时，插件会自动调大 3D 视图的裁剪距离以确保整张地图可见，并在其面板中显示当前缩放比例。

<a id="what-the-update-does-to-displacements"></a>
## 更新对置换的处理方式

系统会按名称检查文件中的每个对象：

- **名称为 `HPDISP_...` 且网格拓扑保持完整**（三角形数量相同、顶点顺序未变、纹理坐标未变）：新的顶点位置会直接写入对应的置换。仅会修改你移动过的顶点（小于约 0.02 单位的移动视为未移动）。Alpha 混合、标签、标志（碰撞）、光照贴图比例、细分等级、纹理对齐、混合行（四向混合）以及允许顶点等数据均保持不变。被移动的顶点会保留其方向向量：其高度变为沿该方向的距离，侧向位移则存储为顶点偏移。三角形标签（可行走、可建造）会根据新形状重新计算。
- **名称为 `HPDISP_...` 但经过重新建模**（进行了细分、删除、合并或顶点重排）：新网格会沿该置换的平均法线方向投影到置换上，效果类似于[贴合网格](displacement-tool.md#conform-to-mesh)。Alpha 混合、标志和标签会被保留，形状则贴合新网格。
- **任何其他对象**，或名称不在已发送列表中的对象：会在对应位置通过**网格转置换**分块生成新的置换（256 单位分块、自动细分等级、使用当前材质）。

随后，已更新的置换之间的接缝会重新**缝合**，效果与置换工具中的**缝合**相同。与已更新置换相邻但未被发送的置换不会被改动：如果希望接缝随之同步，请将相邻置换一并发送。

整个过程合并为单个撤销步骤。控制台和提示通知会报告更新了多少个置换、移动了多少个顶点，以及有多少个置换被重塑为新网格、新建或跳过（自发送以来已被删除或细分等级发生变化的置换会被跳过）。

如果在发送后你在地图中做了修改，那么你在 Blender 中未触碰的顶点会保留地图当前的最新状态：系统仅写入在 Blender 中发生过移动的顶点。

<a id="brushes-and-props"></a>
## 笔刷与道具

- **笔刷**：网格会通过[将道具转换为笔刷](propper.md)的构建器（形状为 "render"）转换为笔刷：原有已发送的笔刷会被删除，新生成的笔刷会在原位取而代之（保持在同一个 func_detail 中，或在世界中编组）并处于选中状态。如果网格无法转换为笔刷（超过 20000 个三角形，或超过 1024 个分块），系统会将其编译为模型并以 `prop_static` 的形式放置在地图原点，使其恰好与旧笔刷位置重合；此后联动将转为跟踪该道具。如果执行了撤销操作，下一次更新会替换重新恢复的笔刷。
- **道具**：模型会使用当前的[模型导入](model-import.md)选项以及已保存的 LOD 和材质参数设置重新编译（包括将纹理转换为 VTF 和 VMT、生成碰撞模型与细节层次），输出到 `models/hammerpro/<name>.mdl`。其中 `<name>` 会复用 `models/hammerpro` 中已有模型的名称，或在原模型名称后追加 `_blender`。随后游戏内容会重新挂载，所有已联动的道具都会使用该新模型。

材质名称：Blender 会为重名材质自动添加 `.001` 后缀，Hammer Pro 会在导入时自动移除该后缀。你在 Blender 中新建的材质会直接以其名称作为 Source 材质名，因此按 Source 材质路径命名即可在笔刷上获得正确的纹理。

<a id="starting-blender"></a>
## 启动 Blender

Hammer Pro 按以下顺序查找 Blender：设置项 `blender.path`、Windows 注册表（`.blend` 文件关联与 Blender Foundation 注册表项）、标准安装目录（`Program Files\Blender Foundation\Blender x.y`、当前用户的 `Programs` 目录、`/Applications`、`/opt`）、Steam 库，最后是 `PATH` 环境变量。若找到多个版本，将优先使用已安装的最新版本。**设置 > Blender 联动**中会显示检测到的结果。

启动 Blender 时，Hammer Pro 会运行一段自动生成的简短 Python 脚本（位于工作目录中的 `startup.py`），用于清空默认场景、加载插件、导入文件并将视图聚焦到导入对象。你的 Blender 个人设置不会被修改。如果由 Hammer Pro 启动的 Blender 窗口仍然打开着，再次发送时不会启动新实例：其中的插件会在一秒内检测到新文件并用它替换当前场景。

如果未找到 Blender，文件仍会正常导出，同时弹出提示窗口，提供 **浏览...** 按钮用于选择 `blender.exe`（或 `blender-launcher.exe`），以及 **启动 Blender** 按钮用于重试。你选择的程序路径会保存在 `blender.path` 中。

<a id="the-hammer-pro-bridge-add-on"></a>
## Hammer Pro Bridge 插件

该插件是内置于 Hammer Pro 程序中的 Python 文件，会按需写入磁盘。它兼容 Blender 2.8 及更高版本（已通过 5.2 验证）。

- **无需手动安装**：每次通过 Hammer Pro 启动 Blender 时都会自动加载。
- **在所有 Blender 会话中永久启用**：选择 **工具 > 集成 > 安装 Blender 插件**（或在 **设置 > Blender 联动 > 安装 Blender 插件**，或调用带 `install_addon` 参数的 `blender_setup`）。该操作会将 `hammerpro_bridge.py` 写入 Blender 配置目录中所有已安装版本的 `scripts/addons` 文件夹（Windows 为 `%APPDATA%\Blender Foundation\Blender\<version>\scripts\addons`，Linux 为 `~/.config/blender/<version>/scripts/addons`，macOS 为 `~/Library/Application Support/Blender/<version>/scripts/addons`）。接着在 Blender 中打开 **编辑 > 偏好设置 > 插件**（Edit > Preferences > Add-ons）并启用 **Hammer Pro Bridge**（在 Blender 4.2 及更高版本中，它位于旧版插件列表中；若列表中未显示，请通过 **从磁盘安装** / Install from Disk 选择该文件）。
- 如果尚未存在 Blender 配置目录，文件会写入工作目录，提示消息会告知具体路径，方便你使用 **从磁盘安装**。

在 Blender 中，该插件提供以下功能：

- 顶部菜单栏中的 **Hammer Pro** 菜单，以及 3D 视图侧边栏（按 `N` 键打开）中的 **Hammer Pro** 选项卡，内含当前联动文件的名称以及 **Update in Hammer Pro** 按钮（点击后会将场景导出到 Hammer Pro 正在监视的文件）。
- **Export on save**（保存时导出，复选框，默认勾选）：每次保存 `.blend` 文件时，都会以相同方式自动导出场景。
- 内置定时器：当 Hammer Pro 再次发送数据时自动加载新文件。

插件通过环境变量 `HAMMERPRO_LINK`（由 Hammer Pro 启动 Blender 时设置）或工作目录中的联动文件 `link.json` 来定位被监视的文件。执行 **停止 Blender 实时联动** 后，按钮会显示当前没有联动。

<a id="live-link"></a>
## 实时联动

发送完成后，Hammer Pro 会监视导出的文件（设置项 `blender.live_link`，默认开启）。当 Blender 写入该文件且文件内容短暂停止变动后，Hammer Pro 会在后台读取并应用更改。如果关闭了实时联动，你可以在需要同步更改时手动使用 **从 Blender 更新**（或 `blender_pull`）。选择 **停止 Blender 实时联动** 可结束文件监视。

在文件未发生变化时，监视几乎不消耗任何资源：一个轻量的后台线程每秒检查四次文件的修改时间和大小，仅在发生变化时才唤醒编辑器，因此在开启联动的情况下，空闲的 Hammer Pro 不会触发多余重绘。

<a id="mcp"></a>
## MCP

| 工具 | 功能说明 |
|---|---|
| `send_to_blender` | 与 **发送到 Blender** 相同，支持 `format`、`launch`、`live_link`、`scale`（`meters` 或 `source_units`）参数。返回导出文件路径、联动类型（`displacements`、`brushes` 或 `prop`），以及 Blender 的启动状态（新启动、已打开或未找到）。 |
| `blender_status` | 返回是否找到 Blender、当前设置、工作目录、当前联动状态（文件、格式、缩放比例、类型、项目数量、已完成更新次数）以及上一条消息。 |
| `blender_pull` | 立即执行 **从 Blender 更新**（合并为单个撤销步骤），并返回已更新的内容详情。 |
| `blender_setup` | 支持 `path`（会校验其为 Blender 程序或安装目录）、`format`、`live_link`、`scale`、`detect`、`install_addon`、`stop_link`。 |

设置项 `blender.format`、`blender.live_link` 和 `blender.scale` 也可以通过 `set_setting` 修改；而 `blender.path` 需通过 `blender_setup` 修改，该工具会验证目标文件是否为 Blender 程序。请参阅[MCP 工具参考](../../MCP.md)。

在自动化运行模式（`--script`、`--screenshot`）下，系统不会启动 Blender，且工作目录为临时目录。
<a id="settings"></a>
## 设置

所有设置均位于 **设置 > Blender 联动** 以及 `settings.toml` 的 `[blender]` 表中。

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `blender.path` | `""` | Blender 程序路径（`blender.exe`、`blender-launcher.exe` 或 Blender 文件夹）；留空时 Hammer Pro 会自动搜索（参见“启动 Blender”）。点击 **浏览...** 选择路径，点击 **检测** 清除该设置。 |
| `blender.format` | `"gltf"` | 发送时使用的文件格式：`gltf`（即 `.glb` 文件）、`obj` 或 `fbx`。 |
| `blender.live_link` | `true` | 发送后监视导出的文件，并在 Blender 写入文件时自动更新地图。 |
| `blender.scale` | `"meters"` | 几何体在 Blender 中的缩放比例：`meters`（1 米 = 39.37 单位，几何体缩放为原来的 0.0254 倍）或 `source_units`（1:1）。更新回传时会自动还原发送联动时使用的缩放比例。 |

使用的文件：工作文件夹位于你账户本地应用数据文件夹中的 `HammerPro/blender`（可通过设置环境变量 `HAMMERPRO_BLENDER_DIR` 移动其位置）；其中保存了导出的文件、纹理、`link.json`、`startup.py` 和 `hammerpro_bridge.py`。每次发送时，该文件夹中的旧导出文件都会被替换。

<a id="faq"></a>
## 常见问题

**在 Blender 中保存时没有任何反应。** 检查联动是否仍处于活动状态（设置 > Blender 联动中会显示已关联的文件），确认 Hammer Pro 选项卡中的 **保存时导出**（Export on save）已开启，或者点击 **在 Hammer Pro 中更新**（Update in Hammer Pro）。正在编辑的文件必须是工作文件夹中的那个文件。

**更新时提示某个置换已按新网格重塑。** 该置换的顶点或面被添加、删除或重新排序，导致无法读取精确的网格结构。系统改为将形状投影到置换上；若要获得精确结果，请保持网格结构不变（仅移动顶点，不要更改拓扑结构）。

**某个置换没有变化。** 该置换在发送后可能已被删除、其细分等级（Power）发生了变化（例如你对其进行了细分），或者移动幅度小于容差。请重新发送。

**接缝裂开了。** 系统只会缝合你发送过去的置换表面。请将相邻的置换一并发送，或者在之后使用 **缝合** 功能。

**我的道具在 3D 视图中没有变化。** 重新编译后会重新挂载游戏内容，在大型配置中这需要片刻时间。完成后控制台会显示“Blender update: ... rebuilt”。

**更新后笔刷上的纹理显示不正确。** 与 Source 材质同名的材质会被保留。请在 Blender 中将材质重命名为对应的 Source 材质路径。

<a id="related-pages"></a>
## 相关页面

- [置换工具](displacement-tool.md)
- [模型导入](model-import.md)
- [Propper](propper.md)
- [BSP 工具：导出 OBJ](bsp-tools.md#export-obj)
- [MCP 服务器](../reference/mcp-server.md)

---
[返回文档索引](../README.md)
