[文档](../README.md) > 故障排除 > 实时联动 | [English](../../en/troubleshooting/live-link.md) | [Français](../../fr/troubleshooting/live-link.md) | [Русский](../../ru/troubleshooting/live-link.md)

<a id="live-link-troubleshooting"></a>
# 实时联动故障排除

当[与 Garry's Mod 的实时联动](../features/live-link.md)出现异常时，请先打开 **工具 > 集成 > 实时联动状态...**：其中的 **状态**、**需要编译**、**未发送** 和 **错误** 行通常会说明问题所在。AI 助手也可以通过 MCP 工具 `live_link_status` 读取相同信息。

<a id="the-panel-stays-on-waiting-for-the-game"></a>
## 面板一直显示“等待游戏”

1. **地图需在 Garry's Mod 中运行。** 实时联动只与正在运行的地图通信，不会与主菜单通信。请通过 **文件 > 编译 > 在游戏中运行地图** 启动地图。
2. **运行相同的地图。** 游戏必须运行与当前打开的 VMF 同名的地图（例如 `gm_mymap.vmf` 与 `gm_mymap.bsp`）。否则状态会显示为*正在运行另一张地图*。
3. **游戏未处于暂停状态。** 在单人游戏中，打开 Esc 菜单或控制台时游戏会暂停，实时联动也会随之中断。请关闭菜单或控制台。
4. **检查游戏文件夹设置。** **设置 > 游戏** 必须指向你正在运行的 Garry's Mod 目录（面板和 `live_link_status` 都会显示 `game_folder`）。实时联动会将数据写入该目录下的 `garrysmod/data/hammerpro_livelink`。
5. **在启动实时联动前已启动游戏。** 实时联动会在启动 3 秒后自动加载到运行中的游戏（日志会显示 *Live link: the addon was loaded into the running game*）。如果关闭了 **加载实时联动到已在运行的游戏**，或者未能找到游戏窗口，请从 Hammer Pro 重新启动地图（**在游戏中运行地图**）或重启游戏：此时该附加组件已经位于 addons 文件夹中，会随游戏一同加载。
6. **游戏中出现 Lua 错误。** 打开游戏控制台（在启动选项中添加 `-console` 后按 `~` 键）：如果出现提及 `hammerpro_livelink` 的错误，说明附加组件无法运行。请点击 **移除附加组件**，再点击 **启动** 重新写入一份完整副本。

<a id="connection-lost"></a>
## “连接已断开”

游戏超过 3 秒没有响应：可能是游戏已关闭、崩溃、处于暂停状态，或正在加载新地图。当游戏恢复响应时，实时联动会自动重连；如果地图已重新加载，它会重新查找实体并重新发送编辑内容。

<a id="an-edit-does-not-show-in-game"></a>
## 编辑内容未在游戏中显示

- **查看“需要编译”。** 笔刷、置换、`light_environment`、已移除的输出以及类名更改无法在运行时直接生效，需要重新编译。
- **查看“未发送”。** *not_in_game* 表示在游戏里找不到该地图实体（可能是编译器移除了它，或者它在编译后被重命名或移动过）。*brush_entities* 表示添加了新的笔刷实体，需要重新编译。用于执行命令的类永远不会被发送。
- **查看“错误”。** *entity not found in game* 表示该实体已在游戏中被移除（例如被游戏逻辑移除或已损坏）。点击 **重新发送** 会重新发送全部内容。
- **“在游戏中找到的地图实体”数量过低：** 游戏正在运行比实时联动预期更旧的编译版本。请重新编译并重新加载地图；如果游戏运行的确实是当前打开的地图版本，请点击 **游戏与地图匹配**。
- **部分键值仅在生成时生效。** 引擎仅在实体生成时读取少数键值（例如部分笔刷实体的模型或少数生成标志）。可以删除该实体并撤销以用新键值重新生成它，或者重新编译地图。

<a id="the-static-prop-shows-twice"></a>
## 静态道具显示了两个

这是正常现象：引擎无法隐藏已编译进地图的 `prop_static`。实时联动会将新的模型作为客户端模型绘制出来；旧的模型会在下次编译时消失。

<a id="the-light-preview-does-not-look-like-the-compiled-light"></a>
## 光照预览与编译后的光照不一致

预览使用的是动态光源（`light`）或投影纹理（`light_spot`），属于标记为 *Hammer Pro preview* 的近似效果。已编译地图中的烘焙光照、光线反弹和阴影只有在重新编译后才会更新。如果不需要预览，请关闭 **在游戏中预览光照更改**。

<a id="the-player-moves-by-itself"></a>
## 玩家会自动移动

这是因为开启了 **玩家跟随 3D 相机**：每次移动相机都会传送玩家。请在 **工具 > 集成** 或状态面板中关闭该选项。点击 **将玩家送回原位** 可以返回到第一次传送前的位置。

<a id="the-latency-is-high"></a>
## 延迟很高

正常延迟通常在 30 到 100 ms 之间。更高的延迟通常是由于游戏运行非常卡顿（帧率过低）、Garry's Mod 所在磁盘速度很慢，或杀毒软件正在扫描 `garrysmod/data` 目录。将 `garrysmod/data/hammerpro_livelink` 添加到实时扫描排除列表会有所帮助。

<a id="removing-everything"></a>
## 完全移除

**工具 > 集成 > 从 Garry's Mod 移除实时联动附加组件**（或通过 MCP 调用带 `remove_addon` 参数的 `live_link_stop`）会删除 `garrysmod/addons/hammerpro_livelink` 以及 `garrysmod/data/hammerpro_livelink` 中的文件。如需手动移除，请先关闭 Garry's Mod，然后删除这两个文件夹。此外没有安装任何其他文件。
