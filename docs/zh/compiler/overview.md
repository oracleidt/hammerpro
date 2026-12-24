[文档](../README.md) > 编译器 > 概览 | [English](../../en/compiler/overview.md) | [Français](../../fr/compiler/overview.md) | [Русский](../../ru/compiler/overview.md)

<a id="the-built-in-compiler"></a>
# 内置编译器

Hammer Pro 可自行编译地图。几何体、传送门、泄漏检测与可见性由 `hammerpro --bspc` 构建，光照由 `hammerpro --rad` 计算，而自定义内容打包、复制到游戏目录以及启动游戏均在编辑器内部直接完成。你不需要 VBSP、VVIS、VRAD 或 bspzip，也无需配置任何编译器路径。它是默认编译器；你也可以为每个游戏改用游戏旁附带的 Valve 工具或自定义编译程序（参见[选择编译器](compilers.md)）。

<a id="the-stages"></a>
## 编译阶段

一次编译会按以下顺序执行各个步骤（模式设为 **否** 的步骤会被跳过）：

| 步骤 | 作用 | 程序 |
|---|---|---|
| **几何体** | 合并 `func_instance` 文件，读取笔刷，构建 BSP 树与传送门，查找泄漏，并在需要时计算可见性。输出 `<map>.bsp`、`<map>.prt`（封闭地图）或 `<map>.lin`（存在泄漏时）。 | `hammerpro --bspc` |
| **光照** | 直接在 BSP 文件上计算光照：光照贴图、环境光立方体、世界光源、细节道具，以及可选的静态模型顶点光照。 | `hammerpro --rad` |
| **打包内容** | 将地图使用的自定义材质、模型及其他文件打包进 BSP 的打包文件（Pakfile）中，随后回读打包文件并报告任何缺失项。 | 内置 |
| **复制到 maps 文件夹** | 将 BSP 复制到 `garrysmod/maps`（或你选择的文件夹），通过临时文件写入再重命名的方式确保游戏不会读取到未写完的地图。游戏内已构建的立方体贴图也会一并保留。 | 内置 |
| **启动游戏** | 启动游戏并加载该地图，或在已运行的游戏实例中直接加载。 | 内置 |

在几何体阶段内部，编译器遵循 Valve 的 VBSP 流程：平面、材质内容属性（来自 VMT 中的 `%compile` 键）、带碰撞倒角的笔刷、纹理与光照贴图映射、用于确定地图内部空间并检测泄漏的首轮结构笔刷 BSP 树、包含细节笔刷的最终 BSP 树、面处理（合并、按光照贴图切分、消除 T 型接缝）、区域与区域门、`func_viscluster`、遮挡体、`env_cubemap` 采样点、细节道具（`detail.vbsp`）、水体，最后写入文件的各个数据块（lump）。可见性计算遵循 Valve 的 VVIS 流程（基础传送门可见性、传送门流、簇合并、PAS）。

<a id="how-f9-runs-it"></a>
## F9 如何运行编译

- **F9**（**文件 > 编译 > 立即编译**）使用上次的设置直接开始编译，不打开任何窗口。状态栏会显示编译进度。
- **Ctrl+F9**（**文件 > 编译 > 编译并运行...**）打开[编译并运行窗口](compile-window.md)，你可以在其中选择预设及各项参数。
- **文件 > 编译 > 取消编译** 会停止正在运行的编译任务（终止整个进程树）。

编译操作绝不会自动覆盖保存当前打开的地图。Hammer Pro 会对当前文档创建快照并将其写入 `<map folder>/.hammerpro_build/`，你的原始 VMF 文件不会被改动（**先保存地图** 选项只是顺便同时保存你的工作成果）。从未保存过的地图会先提示你选择保存位置。

<a id="files-produced"></a>
## 生成的文件

| 文件 | 位置 | 生成时机 |
|---|---|---|
| `<map>.vmf`（快照文件） | 地图同级目录下的 `.hammerpro_build/` | 每次编译 |
| `<map>.bsp` | `.hammerpro_build/`，随后复制到 maps 文件夹 | 每次几何体阶段成功时 |
| `<map>.prt` | `.hammerpro_build/` | 封闭地图（存在泄漏的地图不会生成传送门文件） |
| `<map>.lin` | `.hammerpro_build/` | 地图存在泄漏时（会自动加载为泄漏路径），或启用 `-trace` 参数时 |
| `<map>.log` | `.hammerpro_build/` | 每次编译：逐行追加编译器输出，与 Valve 工具一样采用 CRLF 换行符 |
| `<map>_cordon.bsp` | 同上 | 启用 **仅编译隔离区** 时：绝不会覆盖完整地图 |

Hammer Pro 还会在其缓存文件夹（Windows 下为 `%LOCALAPPDATA%\HammerPro`）中保存以下内容：阶段构建缓存（`builds`，包含每张地图保留的可见性缓存 `vis-*.hpvis`，上限 2 GB，按最旧优先淘汰）、后台预编译结果（`spec`）、耗时历史记录（`compile_history/<map>.jsonl`）以及渐进式光照构建缓存（`progressive`）。
<a id="differences-from-vbsp-vvis-and-vrad"></a>
## 与 VBSP、VVIS 和 VRAD 的区别

以下是代码及其注释中所说明的差异：

- **一个程序，两个步骤。** 可见性计算属于几何体步骤的一部分（在 `--bspc` 上使用 `-vis` 或 `-fastvis`）。为 VBSP、VVIS、VRAD 和 bspzip 编写的命令序列仍然可以运行：它们的步骤会自动映射到 Hammer Pro 对应的步骤（参见[编译与运行窗口](compile-window.md)）。
- **相同的命令行参数。** `--bspc` 读取 VBSP 和 VVIS 的选项，`--rad` 读取 VRAD 的选项。本编译器不支持的 Valve 选项（如 VBSP 调试输出、VVIS MPI、`-glview`、`-nocsg` 等）会给出警告并被忽略；未知选项绝不会静默跳过。参见[命令行](command-line.md)。
- **开放地图中无实体时的处理。** 内部没有任何实体的地图（例如刚导入新地图中的地形）没有可供泛洪填充的内部空间。此时它会按泄漏地图的方式进行编译，包含从虚空可见的所有面以及所有置换，但不计算可见性，以便光照预览和测试编译能够正常工作；日志会说明此情况，并提示在封闭地图中添加一个 info_player_start。仅由置换构成（不含固体笔刷）的世界会生成一个分割节点，以使 BSP 保持有效。
- **相同的日志措辞。** 编译器有意输出 VBSP 格式的消息（`**** leaked ****`、`Entity X (x y z) leaked!`、`Brush N: ...`），以便编辑器将其设为可点击项并给出解释。
- **更快的可见性计算。** 在大型开放地图上，VVIS 的传送门流（portal flow）可能需要数小时。默认情况下，Hammer Pro 会对传送门流进行约束优化（共享分离平面、合并流计算，并在双向复用结果）。每项优化只会跳过冗余工作或使多边形绕序（winding）更大，因此结果始终保持保守：绝不会将某个可见簇从能够看到它的另一个簇中隐藏。计算结果不依赖于线程数。`-fastvis` 生成与 VVIS `-fast` 完全相同的可见性行数据。
- **更快的光照计算，相同的公式。** 光源、衰减、聚光灯锥体、纹理光源和静态模型光照均遵循 VRAD 的代码（基于 Source SDK 2013，并与 Garry's Mod 的工具对照校验）。Hammer Pro 对每个光素（luxel）仅追踪一次天空光，而不是对每个超采样点追踪一次；在超采样之前会先在光素的四角和中心测试各个光源，并使用更少的光线来采集可视叶环境光采样。单个面的天空光会每隔一个光素进行追踪，并在已追踪光素结果一致的区间内进行插值填充；柔和太阳光（`SunSpreadAngle`）会先尝试其中的 6 条光线，仅在半影区追踪其余光线；静态模型会对朝向相同的每小组顶点统一追踪一次天空光和反弹光。天空只能透过天空面看到：离开地图的光线不会照亮任何物体。与 VRAD 一样，`_distance` 仅写入游戏读取的世界光源数据中，光照贴图在该距离之外仍保留光照。打包在地图 pakfile 中的模型也会被读取，用于生成道具阴影和道具光照。无论运行多少次、使用多少线程，光照烘焙写入的字节都完全一致。
- **可追踪的编译进度。** 光照烘焙会播报当前阶段，并输出类似 `Lighting 41%: direct lighting 60% (stage 2 of 7), 27 s elapsed, about 17 s left` 的进度行（每推进 5% 输出一次，在较慢阶段每 1% 输出一次，且至少每 30 秒输出一次，进度绝不倒退）；当某个阶段停滞超过 1 分钟或运行超过 10 分钟时会发出警告。编译窗口和 MCP 服务器都会显示当前阶段、百分比以及预计剩余时间。
- **新增功能。** 提供 `-nostaticpropshadows`、`-nodispshadows`、`-wsaddons`、`-serveraddons`、`-blocksize`、`-propdebug`、`-cullverts`、`-culltjunc`、`-cullbrushes`（VBSP 没有道具统计报告），日志末尾附带统计信息与优化提示，并对写入的每个 BSP 执行完整性校验（每个索引均在其数据块范围内，每项计数均在引擎限制之内）：通过校验的地图即可正常加载。
- **光线追踪。** `-raytracing`（编译窗口中的**光线追踪**选项，默认关闭）会在 GPU 上使用基于物理的路径追踪器烘焙光照（并支持 CPU 回退），输出相同的光照贴图格式。参见[光线追踪](compile-options.md#ray-tracing)。
- **与编辑器一致的内容挂载。** 编译时会挂载与编辑器所显示相同的内容来源（创意工坊物品、服务器下载内容），因此在编辑器中可见的材质绝不会在编译后缺失。
- **支持其他游戏。** 单个编译器即可输出多个 Source 引擎分支的 BSP 格式（`-target`），参见[目标游戏](target-games.md)。
- **未设置原点的列车实体。** 对于没有 `origin` 键值也没有原点笔刷的 `func_tracktrain`、`func_tanktrain` 或 `func_train`，编译器会将其笔刷的几何中心设为原点，并在日志中输出警告（`has no origin key nor origin brush`）。VBSP 会将这类列车留在世界原点，导致游戏在远离其路径的位置渲染它。由 Hammer 保存的地图总是带有该键值。
- **嵌套实例参数。** 逐级传递参数的嵌套 `func_instance`（例如 `replace01` `$color $color`）可以正常工作：只有其替换键的值部分会接收父级传入的值；在文件的 `func_instance_parms` 中声明了默认值但未显式设置的参数也会自动采用该默认值。而 VBSP 会把变量名本身也一并替换，从而破坏嵌套文件（参见[实例](../features/instances.md)）。
- **海岸线过渡。** `info_overlay_transition` 会根据其岸边面和水面计算生成水面覆盖层（lump 50），效果与编辑器中所绘制的一致：每个岸边面生成一条直立条带，沿海岸线首尾相连并具有无缝纹理坐标（游戏不会绘制存在镜像坐标轴的水面覆盖层）。Garry's Mod 的 VBSP 仅会写入 Valve 原版 Hammer 保存在 VMF 中的条带，且缺少位置数据（实测原点、法线和角点均为零），因此游戏根本不会渲染它们。反编译器也可以将这些水面覆盖层重新读回。
- **位于 func_detail 中的置换。** 笔刷被绑定到 `func_detail` 上的置换会按世界置换来编译（拥有相同的面、碰撞与光照），同时日志中会记录警告（`displacement found on a(n) func_detail entity ... compiled as a world displacement`）。遇到这种情况时，VBSP 会直接中止编译。位于其他任何笔刷实体中的置换仍会中止编译，因为游戏只在世界中渲染置换。置换所依附的笔刷本身绝不会写入 BSP（它既不会封闭地图，也不会切割可见性或阻挡玩家：置换表面拥有自身的碰撞体），因此生成的 BSP 与将置换直接放在世界中时逐数据块完全一致（已通过测试验证）。
- **可开关光源支持光线反弹。** VRAD 只对样式 0（style 0）的光源计算反弹：命名（可开关）光源只照亮其直射到的表面，不会产生任何反弹光，因此一盏灯只要命名，房间就会立刻变暗。Hammer Pro 会在各自独立的光照贴图图层中计算每个可开关样式的反弹光，使用与其他光源相同的光线数量和反弹次数，使灯具的反弹光随开关同步切换。每个面最多容纳 4 种光照样式：微弱到肉眼不可见的反弹（低于半个光照单位）或已占满 4 种样式的面不会再分配额外图层。无论是在正式编译中，还是在预览的实时重打光中，反弹光图层都绝不会挤掉某个样式的直接光照。它们的直接光照和衰减参数（`_fifty_percent_distance`、`_zero_percent_distance`、`_hardfalloff`）与未命名光源完全相同。当有超过 4 种样式照射到同一个面时（例如存在多个命名光源组或命名的 light_environment），无论在经典光照还是光线追踪光照下，该面都会保留样式 0 以及按含阴影强度测得贡献最大的 3 种样式：命名的太阳光或大厅里的灯具绝不会被墙后的一组光源挤掉。使用 `-nostylebounce`（或在光照参数中启用**可开关光源不反弹**）可恢复 VRAD 的行为。
- **与 VRAD 对照测量的反弹光。** 在测试地图上（使用 Garry's Mod 的 VRAD 烘焙同一份 BSP），笔刷面的反弹光与 VRAD 的误差在约 5% 以内，置换的总光照误差在 1% 以内。置换背面会像笔刷面背面一样阻挡反弹光（被照亮的正面不再穿透背面发光），水面也会像 VRAD 那样将反弹光反射回入射一侧，因此水池底部能够接收到水面反射回去的光线。置换收集反弹光的方式与 VRAD 的置换面片一致：来自约 8 光素宽的平面面片（`-dispchop`），绝不接收自身表面的反弹，仅从自身位于其平面前方的置换收集光线，并会被站在其上的道具所遮挡。在测试地图上，置换的反弹光与 VRAD 的误差在约 2% 以内（在 2.0.6 之前，在起伏地形、岩石以及带有道具的墙面上曾偏亮约 22%）。
- **模型光照在光线终点处停止。** 游戏在运行时仅依据世界光源的三个衰减项及其半径来照亮模型（道具、玩家、NPC），因此设置了 `_zero_percent_distance` 和 `_hardfalloff`（或衰减曲线重新回升）的光源，会在其光照贴图光线已经归零的位置之外很远的地方继续照亮模型。Hammer Pro 会将该衰减终点写入世界光源的半径（如果 `_distance` 更短，仍以 `_distance` 为准）。VRAD 则只写入 `_distance`。
- **长面拆分不留裂缝。** 顶点数超过 32 个的面（例如楼梯旁的长墙，与其他面相交时会产生额外顶点）会被拆分为多块。VBSP 会沿该面自身的边进行切割，这会留下没有面积的狭长碎片，并在切缝处产生 T 形接缝（T-junction），导致漏光闪烁；Hammer Pro 会从某个顶点出发沿穿过面内部的线段进行切割，并且对仍然包含共线顶点的世界面片生成涵盖每个顶点的三角形列表。
- **四重混合（4-way blend）。** 置换的四重混合行数据（Hammer++ 的 `multiblend`、`alphablend`、`multiblend_color_N`）会连同每个置换的 multiblend 标志一起写入置换多重混合数据块（lump 63），针对 Garry's Mod、Source 2013 和 CS:GO 目标，写入结果与 Garry's Mod 的 VBSP 逐字节完全一致。对于未包含行数据的 Lightmapped_4WayBlend 置换，编译器会根据其顶点 Alpha 生成行数据（绘制处对应纹理 2），效果与编辑器中显示的一致；而 VBSP 对此不会写入任何数据。反编译器也会将该数据块重新读回为行数据。
- **不会写入的数据。** 置换光照贴图采样位置数据块（仅 VRAD 读取）以及带 `generatelightmaps` 属性的道具逐纹素光照贴图。

<a id="compared-to-hammer"></a>
## 与 Hammer++ 的对比

Hammer Pro 支持读取 Hammer++ 为编译新增的配置内容：worldspawn 键值 `_lightsrad`（单张地图专用的光源文件，参见[Worldspawn 与光照键值](worldspawn-keys.md)）以及其命令序列文件 `hammerplusplus_sequences.cfg`（导入为专家配置方案）。地图信息对话框中的 **VBSP++** 限制配置方案会显示这些工具对应的上限（参见[限制与日志](limits-and-logs.md)）。

<a id="faq"></a>
## 常见问题

**需要安装 Source SDK 或 Hammer 吗？** 不需要。只需安装游戏本体（用于提供资源内容和运行地图）。

**我还可以继续使用 VBSP、VVIS 和 VRAD 编译吗？** 可以：在编译窗口的**编译器**一栏中选择 **Valve (bin)** 或 **Valve (bin/win64)**，或者自行配置一个编译器。参见[选择编译器](compilers.md)。

**生成的 BSP 会与 VBSP 输出的文件逐字节完全相同吗？** 不会，这也不是它的目标。编译器的目标是生成一张正确且在游戏内显示正常的地图；文件格式、上限与计算公式均遵循 Valve 的工具规范。

**可以在编辑器之外运行编译器吗？** 可以，`hammerpro --bspc` 和 `hammerpro --rad` 均可直接在终端或脚本中运行。参见[命令行](command-line.md)。

**AI 助手可以执行编译吗？** 可以，通过 `compile_map`、`compile_with_options`、`get_compile_log` 等 MCP 工具即可完成。参见[MCP 服务器](../reference/mcp-server.md)。

<a id="related-pages"></a>
## 相关页面
- [编译与运行窗口](compile-window.md)
- [选择编译器](compilers.md)
- [编译选项](compile-options.md)
- [命令行](command-line.md)
- [Worldspawn 与光照键值](worldspawn-keys.md)
- [目标游戏](target-games.md)
- [限制与日志](limits-and-logs.md)
- [编译性能](performance.md)
- [在 Garry's Mod 中编译和测试](../guides/compile-and-test-gmod.md)
- [泄漏与点文件](../features/leaks-pointfiles.md)

---
[返回文档目录](../README.md)
