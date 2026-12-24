[文档](../README.md) > 功能 > 玩家视图 | [English](../../en/features/player-view.md) | [Français](../../fr/features/player-view.md) | [Русский](../../ru/features/player-view.md)

<a id="player-view"></a>
# 玩家视图

玩家视图允许你在 3D 视图中像 Garry's Mod 玩家一样在地图中行走：具备真实的移动、碰撞、门、列车、触发器、带有光照贴图的已编译世界，以及用于统计游戏实际渲染内容的计数器。试玩期间，地图中的任何内容都不会被修改。

<a id="opening-it"></a>
## 打开方式

- **视图 > 玩家视图**、工具栏上的玩家按钮，或按 `F6`。
- 它会占用鼠标指针下方的 3D 视图（若无则使用当前获得焦点的 3D 视图，再无则使用第一个 3D 视图）。当前布局中必须包含至少一个 3D 视图（提示：“玩家视图需要在布局中包含一个 3D 视图。”）。
- 你将从第一个 `info_player_start`（或 `info_player_deathmatch`、`info_player_combine`、`info_player_rebel`、`info_player_terrorist`、`info_player_counterterrorist`）处生成，并朝向其设定方向；如果地图中没有这些出生点实体，则会生成在 3D 相机下方的地面上。
- 按 `Escape` 或 `F6` 可返回编辑器，相机位置会恢复到进入前的位置。

<a id="keys"></a>
## 按键

| 按键 | 功能 |
| --- | --- |
| 鼠标 | 环顾四周。 |
| `W` `A` `S` `D`（使用**自动**相机按键布局的 AZERTY 键盘为 `Z` `Q` `S` `D`） | 移动。 |
| `Space` | 跳跃。 |
| `Ctrl` | 下蹲。 |
| `Shift` | 奔跑。 |
| `V` | 穿墙模式 (Noclip)：穿墙飞行。 |
| `C` | 切换至玩家模型后方的第三人称相机。 |
| 鼠标滚轮 | 调整第三人称相机的距离。 |
| `M` | 切换下一个玩家模型（同时切换为第三人称）。 |
| `X` | 依次切换 `mat_wireframe` 0、1、2、3（见下文）。 |
| `E` | 使用：开关门、按下按钮、使用道具、启动或停止你正注视的列车。 |
| `T` | 启动或停止地图中的所有列车（见下文）。 |
| `N` | 显示工具纹理（nodraw、clip、trigger 等），默认与游戏中一样隐藏。 |
| `B` | 在已编译世界与编辑器笔刷之间切换。 |
| `L` | 切换已编译地图的光照贴图与编辑器着色。 |
| `K` | 听觉：按距离播放当前激活的声景和 `ambient_generic` 声音，效果与引擎一致（默认关闭，参见[声景](soundscapes.md)）。 |
| `H` | 隐藏或显示计数器。 |
| `1` 到 `9` | 开启或关闭带有名称的灯光。 |
| `Escape`、`F6` | 退出玩家视图。 |

视图顶部的按键提示栏会随时提醒你这些按键。

<a id="movement"></a>
## 移动

移动参数采用 Garry's Mod 的 Source 引擎数值：步行速度每秒 200 单位，奔跑速度每秒 400 单位，重力 600，跳跃速度 200，碰撞箱尺寸为 32 x 32 x 72（下蹲时高度为 36），视角高度为 64（下蹲时为 28），最大可迈上 18 单位的台阶。碰撞检测使用笔刷（trigger、hint、skip、fog、区域门、遮挡体、隐形梯子以及 2D 天空面均可直接穿过）和道具的碰撞模型（`.phy`，与游戏一致：例如树木仅树干部分会阻挡通行）。玩家走近并撞到物理道具时会将其推开。玩家模型会播放 Garry's Mod 动作动画（待机、行走、奔跑、下蹲、跳跃、穿墙飞行）。

**置换笔刷**的行为与游戏中一致：编译器（如 VBSP）在笔刷带有置换表面时只保留该置换表面，因此其其余面既不会被绘制，也不具备碰撞体积。无论在已编译世界还是编辑器笔刷模式下，玩家视图均遵循这一规则：置换方块的侧面不会被绘制，行走和“使用”按键都会直接穿透它们，两块置换之间留出的缝隙也保持敞开，与 Garry's Mod 中完全一致。编辑器视图同样按此方式绘制置换笔刷。如果某个笔刷的置换无法构建（例如编辑后某面不再恰好有 4 个角，或细分等级超出 1 到 4 的范围），编译器会将其完全丢弃：玩家视图会隐藏它并直接穿过它，编辑器视图会将其标红显示，而**检查问题**也会报告并修复该问题。

<a id="compiled-world-and-lighting"></a>
## 已编译世界与光照

- 编译完成后，视图会绘制**已编译世界**（即经编译器切割后的面）而非编辑器笔刷。按 `B` 可切换回编辑器笔刷。若尚未编译，则会显示：“编辑器笔刷：编译地图以查看游戏实际切割后的世界”。如果在编译后地图发生过改动，还会有一行提示请你重新编译。
- 按 `L` 可使用已编译地图的光照贴图来照亮已编译世界，并像游戏中一样照亮道具（对应设置**玩家视图：已编译光照**，`render.player_compiled_lighting`，默认开启）：当存在烘焙顶点光照数据（`sp_*.vhv`）时，静态道具使用该数据；否则使用其光照原点处的环境立方体（ambient cube）和世界灯光；其他道具若其键值指定了 `lightingorigin` 实体，则取该实体处的光照，否则取其模型中心处的光照。未启用光照编译的地图会呈现全亮（Fullbright）状态，与游戏中一致。
- 启动玩家视图时，系统会利用多个处理器核心同时准备已编译世界。其光照贴图将 BSP 的精度（每个纹理像素带一个共享指数，共 4 字节）保存在仅按需分配大小的图集中，并且整个世界会从少量大缓冲区中按材质逐一绘制：从你当前所站位置游戏本就不会绘制的面（由可见性和区域门决定），在送往显卡之前就会被剔除。
- 已编译地图的**灯光样式（light styles）**按游戏中的方式播放（每秒 10 个样式字符）。带有名称的可开关灯光会响应其输入以及按键 `1` 到 `9`。
- 立方体贴图反射在已编译地图包含游戏内构建的立方体贴图时优先使用它们，否则使用 Hammer Pro 绘制的立方体贴图。
- 开启**雾效预览**（默认开启）时，会应用当前预览的 `env_fog_controller` 的地图雾效，效果与游戏中一致（当其 **Fog Enable** 为 No 时不生效；参见[地图雾效](render-modes-display.md#map-fog)）。
- 当视角位于 `fog_volume` 内部时，由其 **Fog Name** 指定的 `env_fog_controller` 的雾效会替代地图雾效，与游戏中一致（范围为其笔刷的包围盒，勾选 **Start Disabled** 的体积会被跳过；对应设置**雾体积预览**，参见[雾体积](render-modes-display.md#fog-volumes)）。

<a id="counters"></a>
## 计数器

视图一角会显示以下统计信息（按 `H` 隐藏）：

- 当前绘制内容：绘制调用次数（draw calls）、三角形数量、材质切换次数、视野内及被遮挡的世界区块数、模型数、实例数、精灵（sprites）数；
- 视野内的已编译世界：面数、三角形数、置换数、材质数、被跳过的背面数；
- **游戏中**：你当前所在的簇（cluster）、其所属区域、游戏从该处会绘制多少个簇（PVS 与区域门），以及游戏实际会绘制的面、三角形、置换、道具和覆盖层数量。若缺少可见性数据，则会显示：“请使用 VVIS 编译地图”；
- **区域门**：当前打开的数量、视线穿过的数量以及绘制的区域数。同时会给出不使用区域门时的相同数值以供对比；
- 正在使用的光照与立方体贴图、正在使用的灯光样式；
- 移动速度与脚部高度、帧率以及相机模式（第一人称、第三人称、穿墙模式）；
- **听觉**：关闭，或显示正在播放的声景及其循环声音、`ambient_generic` 声音与音量（按 `K` 切换，参见[声景](soundscapes.md)）。

<a id="wireframe-x"></a>
## 线框模式 (X)

| 数值 | 显示效果 |
| --- | --- |
| `mat_wireframe 0` | 关闭。 |
| `mat_wireframe 1` | 透视显示世界三角形，模型以线框显示。 |
| `mat_wireframe 2` | 仅在可见表面显示世界三角形，模型以线框显示。 |
| `mat_wireframe 3` | 透视显示世界多边形轮廓，模型以线框显示。 |

在线框模式下，道具会以游戏实际绘制的细节层次（LOD）显示。

<a id="trains"></a>
## 列车

地图中的列车在玩家视图中会像游戏中一样运行，无论是在编辑器笔刷模式还是已编译世界模式下均如此（位于已编译地图中对应位置的列车已编译模型也会以相同方式移动）。

- **`func_tracktrain` 与 `func_tanktrain`** 会从其 **First Stop Target**（`target`）所指定的 `path_track` 出发：其原点移动到该轨道节点上方 **Height above track**（`height`）的高度处，并朝向后续轨道。**Initial Speed**（`speed`）为生成时的初始速度：`0` 表示等待启动。**Max Speed**（`startspeed`）是列车被启动（`E`、`T`、`StartForward`、`Toggle` 等）时获得的速度，同时会限制 `SetSpeed`、`SetSpeedDir` 和 `SetSpeedReal` 的上限。列车会沿着 `target` 键值链行驶，在闭合环路中循环运行，并在尽头或被禁用的轨道节点前停下。与引擎一致，它每秒 66 次朝前方 0.1 秒处的路径点转向：因此其原点在弯道处会略微切角（在每秒 150 单位速度下约 12 单位），并在实际抵达每个轨道节点前的瞬间触发经过事件（`OnPass`、速度变化）。
- **转向**：当 **Change angles**（`orientationtype`）设为 **Near path_tracks** 时，列车车头会朝向路径前方 **Distance Between the Wheels**（`wheels`）距离处的点，从而像引擎一样平滑过弯。**Linear blend** 和 **Ease in/ease out** 会在一个 `path_track` 与下一个 `path_track` 的朝向之间进行插值（取决于节点自身的 **Orientation Type**：朝向运动方向、使用节点角度或保持不变）。**Never**、**Fixed Orientation** 生成标志以及 `LockOrientation` 输入则会锁定角度。**No Pitch** 使列车在坡道上保持水平，**Bank Angle on Turns**（`bank`）使其在转弯时侧倾，**Allow Roll** 会采用轨道角度的翻滚角（roll），**GoldSrc rotation** 则像《半衰期 1》那样将列车反向旋转（适用于朝向 -X 构建的模型）。
- **速度变化**：与引擎一致，`path_track` 的 **New Train Speed** 仅会改变带有 **No User Control**（生成标志 2）的列车的速度，或在经过带有 **Disable train** 的轨道节点后生效；由玩家驾驶的列车会保持自身速度。**Change Velocity**（`velocitytype`）用于在两个轨道节点之间平滑过渡速度。
- **轨道**：处于 **Disabled** 状态的轨道节点（或经由 `DisablePath` 禁用）会使列车停在其前方，`EnablePath` 可恢复通行。带有 **Branch Path**（`altpath`）的分岔节点默认走常规 `target` 路径，直到收到 `EnableAlternatePath` 或 `ToggleAlternatePath`；**Branch Reverse** 会在倒车时走分支路径。**Teleport to THIS path track** 会使列车直接瞬移到该轨道节点（触发输出 `OnTeleport`）。**Fire once** 使 `OnPass` 仅在首次经过时触发。
- **`func_train`** 会以自身的 **speed** 从一个 `path_corner`（或 `path_track`）移动到下一个，并在每个路径点等待其 **wait** 所设时长（`-1` 表示一直等到再次被启动），离开路径点时会采用该路径点的 **speed**，并可通过 **Teleport** 瞬移到路径点。未命名的 `func_train` 会自动开始移动；已命名的 `func_train` 则与游戏中一致，需要等待 `Start` 或 `Toggle`（或按 `E` 与 `T`）才会启动；**Wait for retrigger** 会使其在该路径点停下等待再次触发。
- **乘车**：站在列车上时玩家会随列车一同移动（并随其一起转向），列车也会将挡路的玩家推开。带有 **Passable** 标志的列车不产生碰撞。
- **父级绑定实体**：**Parent**（`parentname`）设为该列车或间接绑定到该列车的实体会随列车一同移动与旋转，包括：道具、精灵（`env_sprite` 等）、光照预览中的灯光、笔刷实体（其笔刷同样参与碰撞）、触发器（会在列车当前所在位置触发）、`trigger_teleport` 及其传送目标，以及 `point_teleport`。
- **输入与输出**：轨道列车支持 `StartForward`、`StartBackward`、`Stop`、`Toggle`、`Resume`、`Reverse`、`SetSpeed`、`SetSpeedDir`、`SetSpeedDirAccel`、`SetSpeedReal`、`SetMaxSpeed`、`TeleportToPathTrack`、`TeleportToPathNode`、`LockOrientation`、`UnlockOrientation`；`func_train` 支持 `Start`、`Stop`、`Toggle`、`SetSpeed`；`path_track` 支持 `EnablePath`、`DisablePath`、`TogglePath`、`EnableAlternatePath`、`DisableAlternatePath`、`ToggleAlternatePath`，`path_corner` 支持 `SetNextPathCorner`。带有 `OnMapSpawn` > `StartForward` 的 `logic_auto` 会在开始时立即启动对应列车。轨道节点会触发 `OnPass`，列车会触发 `OnStart`。
- 对着列车按 `E` 会以最大速度启动或停止它（带有 **No User Control** 的列车除外，此时日志会给出相应提示）；当没有任何列车在移动时，按 `T` 会启动所有列车，否则会停止所有列车。计数器会显示当前正在运行的列车数量。
- 退出玩家视图后，所有列车都会回到各自的初始位置。

<a id="inputs-and-outputs"></a>
## 输入与输出

实体的输出会在延迟结束后向目标发送输入，机制与游戏中一致。走进和走出触发器时会触发相应事件，按 `E` 可使用按钮、门和道具，`logic_auto` 会在开始时触发，`logic_timer` 会按时触发。模拟系统支持的输入会直接作用于玩家视图：门会打开、列车会启停、笔刷和道具会消失、区域门会开启、传送触发器会将你传送至目标位置。其余输入则会记录在视图的 **Inputs and outputs:** 日志中。地图本身不会发生任何修改。

<a id="tips"></a>
## 实用技巧

- 试玩前先编译一次（`F9`）：计数器、区域门以及光照贴图均需要已编译的地图数据。
- 在启用光照完成编译后，可通过**地图 > 光照 > 将立方体贴图写入已编译地图**将玩家视图中绘制的立方体贴图保存到地图中（参见[光照预览](lighting-preview.md)）。
- MCP 工具：`player_view`（用于进入或退出、切换线框、通过 `train` 和 `start` 启停列车、在 `trains` 中查看所有列车的当前状态等；参见 [MCP 工具参考](../../MCP.md)）。

<a id="faq"></a>
## 常见问题

**玩家会掉穿地板。** 这是因为地板使用了玩家可直接穿过的材质（如 trigger、skip、hint、fog、区域门等）。请检查地板所使用的材质。

**我看到的是编辑器笔刷，而不是已编译世界。** 请先编译地图；如果此前曾切换到编辑器笔刷模式，按 `B` 即可切回。

**开门会修改我的地图吗？** 不会。门仅在玩家视图中移动，退出后就会恢复关闭状态。

**我的列车不会动。** 其 **Initial Speed**（`speed`）为 `0`：可对着它按 `E` 或按 `T`，或通过 `logic_auto` 启动它。请检查其 `target` 是否指向了一个 `path_track`（对于 `func_train` 则应为 `path_corner`），并确认已命名的 `func_train` 收到了 `Start` 或 `Toggle` 输入。

**我的列车忽略了轨道节点上的速度设置。** 与游戏中一致，`path_track` 的 **New Train Speed** 仅对勾选了 **No User Control** 生成标志的列车生效（或在经过带有 **Disable train** 的轨道节点后生效）。
<a id="related-pages"></a>
## 相关页面

- [光照预览](lighting-preview.md)
- [泄漏与点文件](leaks-pointfiles.md)
- [I/O 与逻辑视图](io-logical-view.md)
- [启动游戏](game-launch.md)
- [相机与导航](camera-navigation.md)

---
[返回文档索引](../README.md)
