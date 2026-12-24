[文档](../README.md) > 编译器 > 命令行 | [English](../../en/compiler/command-line.md) | [Français](../../fr/compiler/command-line.md) | [Русский](../../ru/compiler/command-line.md)

<a id="compiler-command-line"></a>
# 编译器命令行

编译器集成在 `hammerpro.exe` 中。`hammerpro --bspc` 用于构建 VMF 的几何体、传送门、执行泄漏测试并计算可见性；`hammerpro --rad` 用于为 BSP 计算光照。两者均沿用 Valve 的选项名称（`--bspc` 对应 VBSP 和 VVIS，`--rad` 对应 VRAD），因此现有的脚本和 Hammer 命令序列可直接迁移使用。`hammerpro.exe` 的其他参数请参见[命令行参考](../reference/command-line.md)。

<a id="usage"></a>
## 用法

```
hammerpro --bspc [options] <map>
hammerpro --rad  [options] <map>
hammerpro --cubemaps [options] <map>
```

- `<map>` 为地图路径，可带或不带扩展名。`--bspc` 读取 `<map>.vmf`；`--rad` 会原地对 `<map>.bsp` 计算光照。地图路径应放在最后（任何不以 `-` 开头的参数都会被视为地图路径）。
- `hammerpro --cubemaps` 仅用于为已完成光照计算的 `<map>.bsp` 构建立方体贴图（即**编译时构建立方体贴图**在 Valve 的 `vrad.exe` 之后执行的步骤）；它接受 `--rad` 的 `-final`、`-game`、`-gmod`、`-target`、`-insert_search_path` 选项以及挂载相关选项。
- 选项不区分大小写。如果某个需要值的选项未提供值，或数值参数不是有效数字，程序会输出 `Error: ...` 并以退出码 1 终止。
- 每一行输出都会打印到标准输出（stdout），并追加写入到地图同目录下的 `<map>.log`（采用与 Valve 工具一致的 CRLF 换行符）。
- 成功时返回退出码 0；发生任何错误（以及启用 `-leaktest` 时检测到泄漏）均返回退出码 1。

<a id="files-written"></a>
## 输出文件

| 文件 | 生成阶段 | 生成时机 |
|---|---|---|
| `<map>.bsp` | `--bspc`，并由 `--rad` 重写 | 始终生成，除非启用 `-leaktest` 且存在泄漏 |
| `<map>.prt` | `--bspc` | 仅限封闭地图 |
| `<map>.lin` | `--bspc` | 泄漏路径；或在启用 `-trace` 时记录视线路径 |
| `<map>.log` | 两者均会写入 | 追加写入 |
| 打包文件（Pakfile）中的 `materials/maps/<map>/...` | `--bspc` | 立方体贴图补丁材质与占位贴图（参见[立方体贴图](cubemaps.md)） |

<a id="--bspc-options"></a>
## `--bspc` 选项

用于几何体构建与可见性计算。下表中的默认值仅适用于命令行单独调用；通过编辑器编译时会附加编辑器自身的默认配置（参见[编译选项](compile-options.md)）。

| 选项 | 参数值 | 作用 | 默认值 |
|---|---|---|---|
| `-game`, `-vproject` | 文件夹 | 游戏目录：包含材质、模型、`lights.rad`、`detail.vbsp` 与实例。 | Garry's Mod 的 `garrysmod` |
| `-gmod` | 文件夹 | 指定要挂载内容的 Garry's Mod 安装目录。 | 自动检测到的安装目录 |
| `-target` | 游戏 ID | 地图所面向的目标游戏：决定其 BSP 格式与引擎上限（参见[目标游戏](target-games.md)）。 | Garry's Mod，或由 `-game` 对应的游戏决定 |
| `-insert_search_path` | 文件夹 | 像 `-game` 一样额外挂载的其他游戏目录（可重复指定多次）。 | 无 |
| `-threads` | 数值 | 工作线程数（1 或更大）。 | 全部 CPU 核心 |
| `-low` | | 以空闲进程优先级运行。 | 关闭 |
| `-v`, `-verbose` | | 打印当前启用的选项。 | 关闭 |
| `-leaktest` | | 检测到泄漏时立即中止：写出 `<map>.lin`，不生成 BSP，返回退出码 1。 | 关闭：存在泄漏的地图仍会生成 BSP |
| `-vis` | | 执行完整可见性计算。 | 关闭：不计算可见性 |
| `-fastvis` | | 执行快速粗略可见性计算。 | 关闭 |
| `-fast` | | 等同于 VVIS 的 `-fast`：与 `-vis` 联用时执行快速可见性计算。 | 关闭 |
| `-forceskyvis`, `-skyvis` | | 同时对 3D 天空盒内部执行可见性计算。 | 关闭 |
| `-onlyents` | | 仅更新现有 `<map>.bsp` 中的实体数据。 | 关闭 |
| `-onlyprops` | | 仅更新现有 BSP 中的静态模型与细节道具。 | 关闭 |
| `-nodetail` | | 编译时忽略 `func_detail` 笔刷。 | 关闭 |
| `-nowater` | | 编译时忽略水体笔刷。 | 关闭 |
| `-fulldetail` | | 将细节笔刷像结构笔刷一样用于切割可见性。 | 关闭 |
| `-micro` | 体积 | 微型笔刷（Microbrush）警告阈值。 | 1 |
| `-blocksize` | 单位 | 0（不划分区块）或 128 至 32768；其他值将被忽略并输出提示。 | 1024 |
| `-luxelscale` | 系数 | 将所有面的光照贴图比例乘以该系数。 | 1 |
| `-minluxelscale` | 比例 | 最小光照贴图比例（至少为 1）。 | 1 |
| `-defaultluxelsize` | 比例 | 光照贴图比例为 0 的面所使用的默认比例（1 或更大）。 | 16 |
| `-maxlightmapdim` | 光素 (Luxel) | 单个面的最大光照贴图尺寸，范围 1 至 125（其他目标游戏会将其限制在 32 并发出警告）。 | 32 |
| `-bumpall` | | 为所有受光照表面生成凹凸光照贴图（Bumped lightmap）。 | 关闭 |
| `-lightifmissing` | | 为缺失材质或无光照材质同样生成光照贴图。 | 关闭 |
| `-nodrawtriggers` | | 不绘制触发器（Trigger）面。 | 关闭 |
| `-AllowDynamicPropsAsStatic` | | 保留模型包含 `prop_data` 的静态模型（`prop_static`）。 | 关闭 |
| `-replacematerials` | | 应用游戏目录中的 `cfg/materialsub.cfg` 材质替换配置。 | 关闭 |
| `-keepstalezip` | | 保留上一个 BSP 中已打包的文件。 | 关闭 |
| `-autolightmapscale` | | 对不会被近距离观察到的面自动采用更粗糙的光照贴图比例，参见[编译选项](compile-options.md#optimization)。 | 关闭 |
| `-cleanpak` | | 移除打包文件（Pakfile）中未使用的文件，并使用 LZMA 进行压缩。 | 关闭 |
| `-autocubemaps` | | 根据默认尺寸立方体贴图所反射的区域面积自动调整其分辨率，并移除未使用的立方体贴图。 | 关闭 |
| `-rtautocubemaps` | | Hammer Pro 专属选项，由光线追踪自动立方体贴图功能传入：当地图中没有 `env_cubemap` 时，仅在编译后的地图中于反射表面需要的位置自动放置立方体贴图（分辨率取自立方体贴图分析结果），随后启用 `-autocubemaps`。若地图本身已包含立方体贴图，则仅启用 `-autocubemaps`。 | 关闭 |
| `-parallaxcubemaps` | | Hammer Pro 专属选项：视差校正立方体贴图。每个 `env_cubemap` 会获取其所在房间的包围盒（通过 `hp_pcbox` 键值或其 `parallaxobb` 笔刷指定），其对应的反射 `LightmappedGeneric` 世界笔刷面将获得由打包进地图的着色器绘制的盒投影反射叠加层（参见[立方体贴图](cubemaps.md#parallax-corrected-cubemaps-in-garrys-mod)）。 | 关闭 |
| `-embed` | 文件夹 | 将整个文件夹打包进 BSP 中（仅支持完整编译，与 `-onlyents`/`-onlyprops` 联用时将被拒绝）。 | 无 |
| `-dxlevel` | 级别 | 剔除因 `mindxlevel`/`maxdxlevel` 设置而被排除的实体。 | 无 |
| `-radius_override` | 单位 | 可见性计算半径。 | 雾效 `farz`，否则无限制 |
| `-nosort` | | 计算可见性时不对传送门进行排序。 | 关闭 |
| `-viscache` | 文件夹 | 将可见性结果缓存在此文件夹中，当后续编译具有相同的传送门与可见性选项时直接复用（编辑器会传入其构建缓存目录）。 | 无 |
| `-trace` | 簇号 簇号 | 将两个可视簇（Cluster）之间的视线路径写入 `<map>.lin`。 | 无 |
| `-nomerge`, `-nosubdiv`, `-notjunc`, `-noprune` | | 调试开关，参见[编译选项](compile-options.md)。 | 关闭 |
| `-novirtualmesh` | | 以三角形集合（Triangle soup）形式生成置换碰撞体。 | 关闭 |
| `-mergestaticprops` | | 将附近相同的静态模型合并为打包静态模型，参见[优化](compile-options.md#optimization)。 | 关闭 |
| `-autohints` | | 添加经评估可降低可见性总开销的提示笔刷。 | 关闭 |
| `-autofade` | | 为未设置淡出距离的道具（包括细节道具）根据其尺寸自动计算淡出距离。 | 关闭 |
| `-autooccluders` | | 在遮挡大量道具的大型墙体上自动生成 func_occluder。 | 关闭 |
| `-modelcompiler` | 文件 | `-mergestaticprops` 所使用的模型编译器（编辑器会传入其“模型编译器”设置）。 | 游戏自带的 studiomdl |
| `-modelcompilerargs` | 文本 | 传递给上述模型编译器的额外参数。 | 无 |
| `-propdebug` | | 报告模型行为异常的道具。 | 关闭 |
| `-cullverts`, `-culltjunc`, `-cullbrushes` | | 优化选项：在保持外观一致的前提下减少顶点、T 形连接（T-junction）顶点和笔刷数量，参见[编译选项](compile-options.md)。 | 关闭 |
| `-noaddons` | | 不挂载文件夹形式的附加组件。 | 挂载附加组件 |
| `-wsaddons` | | 同时挂载已订阅的创意工坊物品。 | 关闭 |
| `-nowsaddons` | | 既不挂载文件夹形式的附加组件，也不挂载创意工坊物品。 | 关闭 |
| `-serveraddons` | | 同时挂载从服务器下载的内容。 | 关闭 |
| `-mount_appid` | AppID[,AppID] | 按 AppID 额外挂载已安装的 Steam 游戏（可重复使用，如 `-mount_appid 240,440`），通过 Steam 游戏库查找，与**设置 > 游戏 > 按 AppID 挂载 Steam 游戏**一致。 | 无 |

为保持兼容性而接受但无实际效果的选项：`-novconfig`、`-allowdebug`、`-steam`、`-verboseentities`、`-tmpout`、`-tmpin`。

已知但不受本编译器支持的 Valve 选项（会输出警告，编译继续进行）：`-glview`、`-nocsg`、`-noshare`、`-noweld`、`-noopt`、`-nomergewater`、`-snapaxial`、`-dumpcollide`、`-dumpstaticprop`、`-dumpstaticprops`、`-allowdetailcracks`、`-notjuncsdetail`、`-xbox`、`-fullminidumps`、`-block`（2 个参数值）、`-blocks`（4 个参数值），以及所有 `-mpi...` 选项。任何其他未知选项都会输出 `Warning: VBSP: Unknown option "..." (ignored)`。

在没有游戏内容（未检测到 Garry's Mod 且未指定 `-game`）的情况下，编译器会根据材质名称推断其属性，并在日志中注明。
<a id="--rad-options"></a>
## `--rad` 选项

光照计算。未指定动态范围选项时，`--rad` 仅计算 LDR 光照。

| 选项 | 参数值 | 作用 | 默认值 |
|---|---|---|---|
| `-ldr` / `-hdr` / `-both` | | 要计算的动态范围。 | LDR |
| `-game` | 文件夹 | 游戏目录：用于查找 `lights.rad`、材质和模型。 | 安装目录下的 `garrysmod` |
| `-gmod` | 文件夹 | Garry's Mod 安装目录。 | 自动检测到的安装目录 |
| `-target` | 游戏 ID | 地图面向的目标游戏（决定其限制与内容）。 | Garry's Mod |
| `-insert_search_path` | 文件夹 | 用于加载模型的额外游戏目录。 | 无 |
| `-threads` | 数量 | 工作线程数。 | 所有 CPU 核心 |
| `-low` | | 以空闲进程优先级运行。 | 关闭 |
| `-fast` | | 草稿质量：少量光线、不计算静态道具顶点光照、不切分纹理光源。 | 关闭 |
| `-final` | | 最终质量（更多天空光线和间接光线，静态道具光线数 x4）。 | 关闭 |
| `-bounce` | 次数 | 最大光线反弹次数。 | 100 |
| `-noextra` | | 禁用超采样。 | 关闭 |
| `-extrasky` | 倍率 | 增加天空光线和间接光线数量（同时作用于光照贴图和道具）。 | 无 |
| `-smooth` | 角度 | 平滑角度阈值。 | 45 |
| `-softsun` | 角度 | 太阳光扩散角度，用于产生更柔和的阴影。 | 0 |
| `-luxeldensity` | 倍率 | 降低光照贴图精度，仅小于 1 的值生效（其他值会产生警告）。 | 1 |
| `-noskyboxrecurse` | | 禁用穿透 3D 天空盒的光照与阴影传递。 | 关闭 |
| `-fastambient` | | 更快速地计算道具环境光。 | 关闭 |
| `-centersamples` | | 已接受（始终默认启用）。 | |
| `-lights` | 文件 | 额外的纹理光源文件。 | 无 |
| `-chop` / `-maxchop` / `-dispchop` | 光素 | 纹理光源面片大小，最小为 1。`-dispchop` 同时用于设置置换表面反弹面片的大小。 | 4 / 4 / 8 |
| `-StaticPropLighting` | | 逐顶点静态道具光照。 | 关闭 |
| `-StaticPropPolys` | | 使用道具的实际渲染三角形投射阴影。 | 关闭 |
| `-textureshadows` | | 启用基于 Alpha 测试的道具阴影（需配合 `-StaticPropPolys`）。 | 关闭 |
| `-nossprops` | | 禁用道具自阴影。 | 关闭 |
| `-staticpropsamplescale` | 倍率 | 增减道具采样光线数量（须大于 0）。 | 1 |
| `-StaticPropNormals` | | 调试：在道具上显示其法线方向。 | 关闭 |
| `-nostaticpropshadows` | | Hammer Pro：完全禁用静态道具阴影。 | 关闭 |
| `-buildcubemaps` | | Hammer Pro：在光照计算结束时构建立方体贴图：从已完成光照的地图中渲染每个 `env_cubemap` 以及默认立方体贴图并写入打包文件 (Pakfile)，效果类似 `buildcubemaps`。同时支持传统光照和光线追踪光照。 | 启用光线追踪的最终质量（Final、Optimal） |
| `-nobuildcubemaps` | | Hammer Pro：不构建立方体贴图（在运行 `buildcubemaps` 前保留占位纹理）。 | |
| `-nodispshadows` | | Hammer Pro：禁用置换表面阴影。 | 关闭 |
| `-nostylebounce` | | Hammer Pro：带名称（可开关）的光源不产生光线反弹，与 VRAD 行为一致。 | 关闭 |
| `-raytracing` | 质量等级（可选） | Hammer Pro：使用路径追踪器（优先 GPU，回退至 CPU）而非辐射度算法烘焙光照。可选参数为 `draft`、`normal`、`final` 或 `optimal`。下方任意 `-rt` 选项也会自动启用路径追踪。参见[光线追踪](compile-options.md#ray-tracing)。 | 关闭 |
| `-rtquality` | `draft`、`normal`、`final`、`optimal` | 光线追踪质量等级。 | `normal` |
| `-rtdevice` | `auto`、`gpu`、`cpu` | 路径追踪器的运行设备。`auto` 在可用时优先使用 GPU。 | `auto` |
| `-rtseed` | 数值 | 随机种子：相同的种子与设置将生成完全一致的光照贴图。 | 0 |
| `-rtsamples` | 1 到 65536 | 每个光素的最小采样数。 | 16、64、256（对应 draft、normal、final） |
| `-rtmaxsamples` | 1 到 65536 | 噪点较高区域每个光素的最大采样数。 | 64、256、1024 |
| `-rtbounces` | 0 到 64 | 最大光线反弹次数。 | 3、6、12 |
| `-rtthreshold` | 0 到 1 | 自适应采样：光素噪点低于此阈值时停止继续采样。 | 0.08、0.04、0.02 |
| `-rtlightsize` | 0 到 64 | 光源尺寸缩放倍率（用于柔化阴影；0 表示锐利阴影）。 | 1 |
| `-rtsunangle` | 0 到 45 度 | 太阳的张角大小。 | 取自 `light_environment` |
| `-rtluxels` | 1 到 4 | 光线追踪烘焙的光照贴图精细度（将每个面单边的光素数乘以该倍率，受引擎上限及单通道 32 MB 内存预算限制）。 | 1、1、2 |
| `-rtlook` | `classic`、`cinematic`、`auto` | 光线追踪光照风格：类似 VRAD 的手工衰减，或基于物理的光斑、顶灯效果、更丰富的光线反弹与接触阴影。 | Final 和 Optimal 下为 cinematic |
| `-rtskysamples` | 1 到 64 | 每次反弹的天空穹顶采样数。 | 1、1、2 |
| `-rtdenoise` | 0 到 4 | 边缘感知降噪器强度，0 表示关闭。 | 1 |
| `-rtsupersample` | 1 到 8 | 每个光素单边的采样点数。 | 2、3、4 |
| `-rtnobump` | | 不在法线贴图表面上生成凹凸光照贴图。 | 启用凹凸光照贴图 |
| `-rtpropsamples` | 1 到 4096 | 静态道具顶点光照中每个顶点的光线采样数。 | 由质量等级决定 |
| `-rtchunk` | 光素数 | 每个 GPU 批次处理的光素数量；0 表示自动。 | 自动 |
| `-rtlang` | `en`、`fr`、`ru` | 日志中光线追踪消息的语言。编辑器会自动传入其当前界面语言。 | `en` |
| `-rtgpushare` | `auto`，0.1 到 1 | 编辑器光线追踪预览占用的显卡算力比例；正式编译会忽略此项并使用全部显卡算力。 | `auto` (0.6) |
| `-rtnoao` / `-rtao` | | 光线追踪：关闭 / 开启烘焙环境光遮蔽（在墙角、静态道具下方及底部生成接触阴影，同时作用于道具顶点光照）。 | 开启 |
| `-rtaostrength` | 0 到 1 | 环境光遮蔽强度。 | 0.5 |
| `-rtaoradius` | 4 到 1024 单位 | 环境光遮蔽半径。 | 48 |
| `-rtnoshafts` / `-rtshafts` | | 关闭 / 开启体积光束：在阳光和强聚光灯光锥穿过窗户、门和孔洞的位置生成加法混合的体积感光束（无碰撞、不投射阴影，随距离和视角淡出）。自 2.3.0 起默认关闭：穿过圆形开口时，光束外壳可能会出现直条状痕迹。 | 关闭 / 开启体积光束：穿过带框开口及强聚光灯光锥下方的烘焙体积光束，由几何体裁切（无碰撞、不投射阴影）。 |
| `-rtshaftintensity` | 0 到 8 | 体积光束亮度。 | 1 |
| `-rtshaftlength` | 0.1 到 8 | 体积光束长度倍率。 | 1 |
| `-rtshaftsoftness` | 0 到 4 | 体积光束边缘柔和度。 | 1 |
| `-rtshaftwhite` | | 使用白色光束，而非对应光源的颜色。 | 光源颜色 |
| `-rtshaftsource` | `sun`、`sun_and_spots` | 产生体积光束的光源类型。 | `sun_and_spots` |
| `-rtshaftdust` | | 光束中的浮尘微粒。 | 光束中的浮尘效果（更具颗粒感的密度表现）。 |
| `-rtglow` | | 在强光源周围生成光晕。 | 关闭 |
| `-rtglowintensity` | 0 到 8 | 光晕亮度。 | 1 |
| `-rtnocubemaps` | | 禁用自动放置立方体贴图（仅当地图中没有 `env_cubemap` 时才会自动放置）。 | 自动放置 |
| `-rtreflections` | | 等同于 `-buildcubemaps`（为兼容旧脚本而保留）。 | Final 和 Optimal |
| `-rtnoreflections` | | 等同于 `-nobuildcubemaps`。 | |
| `-rtnotonemap` | | 禁用自动添加 `env_tonemap_controller`（仅当地图中没有该实体时才会自动添加）。 | 自动添加 |
| `-rtcolorcorrection` | | 启用轻微的自动色彩校正。 | 关闭 |
| `-ao` / `-ambientocclusion` | | 烘焙环境光遮蔽，类似 VRAD++（`-ao 0`、`-noao` 表示关闭）。参见[环境光遮蔽](compile-options.md#ambient-occlusion)。 | 关闭 |
| `-aoradius` | 单位 | 环境光遮蔽半径（在 3D 天空盒中会除以 `sky_camera` 的缩放比例）。 | 32 |
| `-aoscale` | 0 到 1 | 环境光遮蔽强度（`-aostrength` 具有相同作用）。 | 0.5 |
| `-aofacesamples` | 光线数 | 每个光素的环境光遮蔽采样光线数（`-aosamples` 具有相同作用）。 | 32，`-fast` 时为 16，`-final` 时为 64 |
| `-aopropsamples` | 光线数 | 每个静态道具顶点的环境光遮蔽采样光线数（需配合 `-StaticPropLighting`）。 | 32，`-fast` 时为 16，`-final` 时为 64 |
| `-aodebug` | | 光照贴图仅显示环境光遮蔽项。会自动启用 `-ao`。 | 关闭 |
| `-noaddons`、`-wsaddons`、`-nowsaddons`、`-serveraddons`、`-mount_appid` | | 为加载模型而挂载的内容，用法与 `--bspc` 相同。 | 挂载附加组件和创意工坊物品 |
| `-radius_override` | 单位 | 已接受并跳过（一个常被同时传给所有编译工具的 VVIS 选项）。 | |

其他所有未列出的选项都会输出 `Warning: option ... is not supported by this lighting compiler: ignored`；已知带有参数值的 VRAD 选项（`-vproject`、`-sunsamplesarealight`、`-leafambientsamplereduction`、`-maxdispsamplesize`、`-disppatchradius`、`-mpi_workercount`、`-dumptrace`）也会一并跳过其参数值。

纹理光源文件按以下顺序读取：游戏的 `lights.rad`（依次为游戏目录、Garry's Mod 安装目录下的各目录，最后是其 `bin` 目录）、通过 `-lights` 指定的文件、worldspawn 键值 `_lightsrad` 指定的文件，以及地图同目录下的 `<map>.rad`。

在计算光照期间，`--rad` 会列出各个处理阶段（`Lighting stages: direct lighting, bounce rays, bounced light, leaf ambient, static props, writing`），随后报告每个耗时超过 1 秒的阶段：

```
Lighting 41%: direct lighting 60% (stage 2 of 7), 27 s elapsed, about 17 s left
```

第一个百分比表示整体光照进度，第二个表示当前阶段进度。进度每推进 5% 会输出一行；当某阶段较慢时每 1% 输出一行（此类输出最多每 10 秒一次），并且至少每 30 秒输出一次，且进度百分比永远不会回退：对于在噪点区域增加采样次数的光线追踪阶段，额外的采样轮次会均匀分摊到剩余进度条中。如果某个阶段持续一分钟没有进展，就会打印 `Warning: the lighting stage "..." has not advanced for ...` 并说明导致该阶段变慢的原因；如果某个阶段运行超过十分钟，则会打印 `Warning: the lighting stage "..." has run for ...`。编辑器会读取这些日志行来驱动进度条。计算结束后，`--rad` 会按实际挂钟时间（秒）打印各阶段的耗时分布（未运行的阶段显示为 0.00 s）：

```
Light phase times: setup 0.15 s, faces 0.63 s, static prop models 0.41 s, shadow tree 1.56 s, surface tree 0.19 s, blocker tree 0.04 s, direct light 13.50 s, displacement blend 1.24 s, displacement bounce blend 1.00 s, bounce rays 3.23 s, bounce passes 3.02 s, seams 0.31 s, leaf ambient 0.45 s, write 0.77 s
```

`direct light` 包含光源、太阳和天空光照，`ambient occlusion` 为烘焙环境光遮蔽（启用 `-ao` 时），`static prop models` 为读取道具模型的耗时（仅读取投射阴影或接收顶点光照的道具模型），`seams` 为匹配相邻面之间共享光素的耗时；`light probes` 和 `detail props` 会在对应阶段执行时出现。如果最终检查发现的问题在光照计算前的 BSP 中便已存在（例如由其他工具编译的地图），则仅作为警告输出；只有新引入的问题才会中止写入。

<a id="examples"></a>
## 示例

快速测试一张 Garry's Mod 地图：

```
hammerpro --bspc -fastvis -leaktest -game "D:\Steam\steamapps\common\GarrysMod\garrysmod" C:\maps\gm_test
hammerpro --rad -ldr -fast -bounce 1 C:\maps\gm_test
```

正式发布构建：

```
hammerpro --bspc -vis -leaktest C:\maps\gm_test.vmf
hammerpro --rad -both -final -StaticPropLighting C:\maps\gm_test
```

将同一张地图编译为 Team Fortress 2 版本：

```
hammerpro --bspc -target tf -vis C:\maps\ctf_test
hammerpro --rad -target tf -both C:\maps\ctf_test
```

仅修改了实体时：

```
hammerpro --bspc -onlyents C:\maps\gm_test
```

<a id="faq"></a>
## 常见问题

**运行 `hammerpro --bspc` 后，我的地图没有可见性数据。** 命令行仅在指定 `-vis` 或 `-fastvis` 时才会计算可见性（没有单独的 VVIS 步骤）。

**我可以继续使用旧的 VBSP/VVIS/VRAD 批处理文件吗？** 将 `vbsp.exe` 替换为 `hammerpro --bspc`，删除 `vvis.exe` 那一行并在 `--bspc` 命令中加入 `-vis`（或 `-fastvis`），再将 `vrad.exe` 替换为 `hammerpro --rad` 即可。

**编译日志在哪里？** 位于地图同目录下的 `<map>.log`，每次运行时都会追加写入。

<a id="related-pages"></a>
## 相关页面
- [编译选项](compile-options.md)
- [命令行参考](../reference/command-line.md)
- [目标游戏](target-games.md)
- [编译器概览](overview.md)

---
[返回文档目录](../README.md)
