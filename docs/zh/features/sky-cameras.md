[文档](../README.md) > 功能特性 > 天空相机 | [English](../../en/features/sky-cameras.md) | [Français](../../fr/features/sky-cameras.md) | [Русский](../../ru/features/sky-cameras.md)

<a id="sky-cameras"></a>
# 天空相机

`sky_camera` 放置在小房间（3D 天空盒）中，游戏会按其缩放比例将其绘制在地图周围。Hammer Pro 可在 3D 视图中预览 3D 天空盒，支持包含多个天空相机的地图，并内置天空盒切换实体 `point_hammerpro_skybox`，用于在游戏内切换 3D 天空盒（例如昼夜切换或按区域切换天空盒）。

<a id="opening-it"></a>
## 打开方式

| 操作 | 菜单 | 默认快捷键 |
| --- | --- | --- |
| **3D 天空盒**（预览） | **视图 > 环境预览 > 3D 天空盒** | `Alt+V` |
| **天空预览**（2D 天空） | **视图 > 环境预览 > 天空预览** | 无 |
| **3D 天空盒相机** | **视图 > 环境预览 > 3D 天空盒相机**（当地图中有两个或更多天空相机时显示） | 无 |
| **在游戏中使用当前预览的天空相机** | **视图 > 显示选项**，或 **3D 天空盒相机** 子菜单 | 无 |

<a id="previewing-the-3d-skybox"></a>
## 预览 3D 天空盒

启用 **3D 天空盒**（默认开启，`render.skybox_3d`）后，天空相机周围的房间会像游戏内一样按其 `scale` 绘制在地图周围。**天空预览**（`render.sky_preview`，开启）会在其后方绘制 `worldspawn` 的 `skyname` 所对应的 2D 天空。天空面（`toolsskybox`）会保留其工具纹理，除非在 **设置 > 渲染** 中开启了 **透过 toolsskybox 显示天空**。按下 `Alt+V` 会提示“已显示 3D 天空盒”或“已隐藏 3D 天空盒”。

启用 **雾效预览** 后，3D 天空盒会采用对应天空相机的雾效设置（**Fog Enable**、颜色、混合、方向、起始距离、结束距离、最大密度），单位为天空盒单位，而不会使用地图自身的雾效，这与游戏内一致；请参阅[地图雾效](render-modes-display.md#map-fog)。

未设置有效 `scale`（至少为 1 的整数）的天空相机将使用 FGD 默认值 16，并在菜单中标记为“invalid”（无效）。

<a id="several-sky-cameras"></a>
## 多个天空相机

一张地图中可以包含多个天空相机，每个相机位于各自的房间中。Garry's Mod 和 Source 2013 游戏会显示**地图中最后一个 `sky_camera`**（即最后生成的那个）的 3D 天空盒。当地图包含多个天空相机时，[检查问题](check-problems.md)会提醒你这一点。

**视图 > 环境预览 > 3D 天空盒相机** 子菜单会列出：

- **与游戏一致：<camera>**：预览跟随游戏实际使用的相机（默认）；
- 所有天空相机，显示为“name (#id, scale N)”或“sky_camera #id (scale N)”，游戏当前使用的相机旁会标注“游戏中使用”。选择其中一项即可预览它（并自动开启 3D 天空盒预览）；
- **在游戏中使用当前预览的天空相机**：通过将该相机移动到地图其他实体的后面，使其成为游戏实际使用的相机。此操作占一个撤销步骤，并会显示“游戏现在使用 <camera>”作为确认。

<a id="the-skybox-switch-point_hammerpro_skybox"></a>
## 天空盒切换器：point_hammerpro_skybox

游戏一次只能显示一个 3D 天空盒。`point_hammerpro_skybox` 是 Hammer Pro 添加到实体列表中的一个 Garry's Mod Lua 实体（其 FGD 在游戏自带 FGD 之后加载），可在收到 `Activate` 输入时显示另一个 `sky_camera` 的 3D 天空盒。

设置方法：

1. 为目标 `sky_camera` 设置一个 **Name**（Hammer Pro 为此向 `sky_camera` 添加了 `targetname` 键值）。
2. 放置一个 `point_hammerpro_skybox`，并将其 **Sky camera** 设为该名称。视图中会显示一条连线将两者连接起来。
3. 通过触发器、按钮或 `logic_timer` 等触发 `Activate`。

键值与标志：

| 键值 | 作用 | 默认值 |
| --- | --- | --- |
| **Name** | 切换器的名称。 | |
| **Sky camera**（`skycamera`） | 此切换器要显示其 3D 天空盒的 `sky_camera` 名称。 | |
| **Mode**（`mode`） | **Global (everyone)**（全局，所有玩家）：为所有玩家切换 3D 天空盒。**Per player**（按玩家）：在每个客户端单独为触发该切换器的玩家绘制，因此多名玩家可以同时看到不同的天空盒。按玩家模式仅绘制所选相机的 3D 天空盒几何体；远处的 2D 天空和雾效仍保持地图自身的设置。 | Global |
| **Start active (global)**（生成标志 1） | 在地图开始时即显示此天空盒（仅限全局模式）。 | 关闭 |

| 输入 | 作用 |
| --- | --- |
| `Activate` | 显示指定天空相机的 3D 天空盒。 |
| `Deactivate` | 当当前显示的是此切换器的天空盒时，恢复显示地图自身的 3D 天空盒。 |
| `Toggle` | 未激活时执行激活，已激活时执行停用。 |

| 输出 | 触发时机 |
| --- | --- |
| `OnActivated` | 此切换器的天空盒开始显示时。 |
| `OnDeactivated` | 此切换器的天空盒停止显示时。 |

编译地图时，每个切换器都会将对应天空相机的键值（`sky_origin`、`sky_scale`、雾效键值等）写入自身，因此在游戏内无需再去查找相机实体即可正常工作。在全局模式下会复制相机的雾效键值。

<a id="shipping-the-script"></a>
### 打包脚本

该切换器在游戏内需要其 Lua 脚本（`lua/entities/point_hammerpro_skybox.lua` 和 `lua/autorun/hammerpro_skybox.lua`）。Hammer Pro 会自动为你随附这些脚本：

- 测试编译时，脚本会放入**开发附加组件**（位于“编译设置”中）；
- 使用**构建并保存为内容**时，如果编译的地图包含切换器，脚本会自动打包进附加组件。

如果编译包含切换器的地图时未启用开发附加组件，编译日志会给出提示。[检查问题](check-problems.md)会对目标天空相机不存在的切换器以及按玩家切换器发出警告（如果服务器同时运行了也会绘制天空的附加组件，例如天气附加组件，它们之间可能会产生冲突）。

<a id="tips"></a>
## 提示

- 单张地图实现昼夜交替：准备两个天空盒房间、两个带名称的天空相机和两个切换器，通过 `logic_timer` 或按钮触发即可。
- 如果不想使用切换器而只是想更改游戏默认使用的相机，可以先预览目标相机，然后选择**在游戏中使用当前预览的天空相机**。
- MCP 工具：`list_sky_cameras`、`preview_sky_camera`、`use_sky_camera_in_game`、`create_skybox_switch`（参阅 [MCP 工具参考](../../MCP.md)）。

<a id="faq"></a>
## 常见问题

**游戏里显示了错误的 3D 天空盒。** 游戏默认使用地图中的最后一个 `sky_camera`。请在 **视图 > 环境预览 > 3D 天空盒相机** 中预览正确的相机，然后选择**在游戏中使用当前预览的天空相机**。

**切换器在游戏里没有任何效果。** 缺少其 Lua 脚本：测试编译请开启**开发附加组件**，发布地图请使用**构建并保存为内容**。同时检查 **Sky camera** 是否与目标相机的 **Name** 完全一致。

**这个切换器能在其他游戏里使用吗？** 不能。它是一个 Garry's Mod Lua 实体。

<a id="related-pages"></a>
## 相关页面

- [渲染模式与显示选项](render-modes-display.md)
- [构建并保存为内容](build-content-release.md)
- [编译与运行窗口](../compiler/compile-window.md)
- [实体属性](entity-properties.md)

---
[返回文档首页](../README.md)
