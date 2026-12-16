[文档](../README.md) > 参考 > 文件与文件夹 | [English](../../en/reference/files-and-folders.md) | [Français](../../fr/reference/files-and-folders.md) | [Русский](../../ru/reference/files-and-folders.md)

<a id="files-and-folders"></a>
# 文件与文件夹

Hammer Pro 在你自己的地图之外读取或写入的所有文件和文件夹，以及它在地图旁边写入的文件。此处给出的路径适用于 Windows：`%APPDATA%` 通常为 `C:\Users\<用户名>\AppData\Roaming`，`%LOCALAPPDATA%` 通常为 `C:\Users\<用户名>\AppData\Local`。

自动化运行（`--script`、`--screenshot`、`--bench-open`）不会写入以下任何每用户文件：请参阅[命令行](command-line.md)。

<a id="per-user-files-roaming-appdatahammerpro"></a>
## 每用户文件（漫游）：`%APPDATA%\HammerPro`

| 路径 | 说明 |
|---|---|
| `settings.toml` | 以 TOML 格式保存所有设置：每个类别对应一个表（`[view]`、`[edit]`、`[ui]`、`[game]`、`[compile]`、`[mcp]` 等）。仅写入与默认值不同的表，因此文件保持简短。未知或缺失的键会被容错处理，无效文件会被替换为默认值（并记录一条警告日志）。该文件不存在表示首次启动：此时会显示首次运行向导。键名列表请参阅[设置参考](settings.md)。 |
| `crash\` | 崩溃报告：`crash-<time>.txt` 表示编辑器本身崩溃，`crash-<time>-worker.txt` 表示在编辑器继续运行期间后台线程失败。`pending.txt` 指向下次启动时要显示的报告，`running-<pid>.txt` 用于标记正在运行的会话（正常关闭时会删除，因此如果会话未生成报告就异常终止，下次启动时就能检测到）。 |
| `prefabs\` | 预置件库，新建的预置件会写入此处。可以在设置（`placement.prefab_library`）中选择其他文件夹。 |
| `sprinkle\` | 你自己的撒布定义文件。 |

<a id="per-user-files-local-localappdatahammerpro"></a>
## 每用户文件（本地）：`%LOCALAPPDATA%\HammerPro`

| 路径 | 说明 |
|---|---|
| `autosave\` | 自动保存和紧急保存文件：`<map>_<hash>_<unix seconds>.vmf`，其中哈希值标识地图的完整路径（即使两张地图同名，也绝不会共享轮换队列）。默认每 5 分钟保存一次，每张地图保留 10 个副本（可通过设置 `edit.autosave_minutes` 和 `edit.autosave_keep` 调整，设为 `0` 分钟可关闭自动保存）。 |
| `logs\hammerpro.log` | 当前会话的日志，逐行写入。上一次会话的日志保留为 `hammerpro.old.log`。 |
| `mcp\instances\<pid>.json` | 每个开启了 MCP 服务器的窗口的记录（包含端口和密钥令牌）。服务器停止时会删除该文件。请参阅[MCP 服务器](mcp-server.md)。 |
| `maps\<map key>.toml` | 每张地图的附属文件（见下文）。 |
| `thumbs\` | 生成较慢的材质和模型缩略图，在多次会话之间保留。 |
| `prefab_thumbs\` | 预置件库的缩略图。 |
| `pack\` | 打包进已编译地图中的文件缓存（转换后的图像、提取的文件）。 |
| `compile_content\` | 生成的游戏文件夹，用于使地图使用的自定义材质（自定义纹理文件夹、普通图像）和自定义模型对编译器可见。 |
| `shaders-dx12\` | 为 DirectX 12 编译的着色器（FXC 或 DXC），在多次会话之间保留，以便后续启动时跳过耗时的编译过程。 |
| `pipelines\` | 每张显卡和驱动程序的 Vulkan 管线缓存。 |
| `builds\` | 编译器的阶段缓存：相同的几何体或光照步骤会直接恢复，而不是重新运行。 |
| `content_index.bin` | 保存的游戏、自定义及已挂载文件夹索引，使启动时只需扫描发生变化的内容（请参阅[内容索引与扫描](../features/content-index.md)）。 |
| `compile_history\<map key>.jsonl` | 每张地图编译的耗时历史记录（编译窗口中的“历史记录”选项卡）。 |
| `progressive\`、`spec\` | 渐进式编译（立即游玩）和后台预编译的构建目录。 |
| `untitled\` | 从未保存过的地图的编译文件夹。 |
| `release\<map>\` | **构建并保存为内容**的工作文件。 |
| `propsrc\` | 由 Propper 生成的模型源文件。 |
| `decompiled\` | 从使用 **BSP 反编译器...** 打开的已编译地图中复制出来的内容。 |
| `sniffer\` | [BSP 嗅探器](../features/bsp-sniffer.md)的默认输出文件夹（包含每次运行的 VMF、BSP、内容和报告；对应设置 `sniffer.output_dir`）。 |

此文件夹中除 `autosave\` 和 `logs\` 以外的所有内容均为缓存：你可以在 Hammer Pro 关闭时删除它们，需要时会重新生成（附属文件仅保存便利性信息，见下文）。

<a id="the-sidecar-file-of-each-map"></a>
## 每张地图的附属文件

不属于 VMF 的编辑器数据按地图保存在 `%LOCALAPPDATA%\HammerPro\maps\<map key>.toml` 中，其中 `<map key>` 是地图文件名后接其完整路径的哈希值（从未保存过的地图为 `untitled`）。它在打开地图时读取，并在保存地图和关闭地图时以原子方式写入。附属文件缺失或损坏时只会按默认值读取：它绝不是你作品的唯一副本。

| 节 | 记录的内容 |
|---|---|
| `startup_view` | 3D 和 2D 相机位置以及当前激活的工具，打开地图时会恢复这些状态。 |
| `workflow` | 精确的网格大小（VMF 为兼容 Hammer 仅存储整数）。 |
| `game` | 地图所属的游戏（请参阅[将地图移植到另一款游戏](../guides/port-to-another-game.md)）。 |
| `compile` | 地图各个构建配置的上一次成功编译信息，用于智能重新编译。 |
| `content` | “构建并保存为内容”选项：附加组件标题、标签、忽略列表、描述、输出文件夹、创意工坊 ID、上次更新说明、上次发布摘要、导航网格和立方体贴图指纹，以及“保护 BSP”中材质随机化器的密钥盐值。 |
| `health_ignored` | 你选择忽略的问题。 |
| `placement` | `&i` 预置件令牌的计数器。 |
| `startup_export` | 上一次导出设置，用于“再次导出”。 |

<a id="files-next-to-your-map"></a>
## 地图旁的文件

| 路径 | 说明 |
|---|---|
| `<map>.vmf` | 你的地图文件。编译操作绝不会保存或修改它。 |
| `.hammerpro_build\` | 编译文件夹：正在编译的地图快照（`<map>.vmf`，若仅编译隔离区则为 `<map>_cordon.vmf`），以及编译器在旁写入的文件：`<map>.bsp`、`<map>.log`、地图发生泄漏时的 `<map>.lin`，以及封闭地图的 `<map>.prt`。`.hammerpro_build\portals\` 保存**构建传送门（仅几何体）**的仅几何体构建结果。 |
| `<map>.nav` | 由 Hammer Pro 生成的导航网格（导航网格查看器和“构建并保存为内容”会在此查找该文件）。 |
| `<map>_content\` | **构建并保存为内容**的默认输出文件夹（也可以选择其他文件夹）。 |

当你自己运行 `hammerpro --bspc` 时，`.bsp`、`.log`、`.lin` 和 `.prt` 文件会直接写入你所指定地图的旁边。

<a id="the-build-and-save-as-content-folder"></a>
### “构建并保存为内容”文件夹

```text
<out>/<addon>/addon.json
<out>/<addon>/maps/<map>.bsp, <map>.nav, thumb/<map>.png
<out>/<addon>/materials/..., models/..., sound/...   (创意工坊附加组件)
<out>/<addon>.gma
<out>/<addon>_icon.jpg
<out>/fastdl/...                                     (服务器套件)
<out>/.hammerpro_release.toml
```

`.hammerpro_release.toml` 是发布清单：记录每次发布写入的每一个文件的源文件大小与修改时间，以及写入副本的大小与修改时间。下一次构建会跳过未更改的文件，并仅在输入文件发生变化时重写 GMA。Hammer Pro 只会删除此清单中列出的文件。

<a id="files-in-the-game-folder"></a>
## 游戏文件夹中的文件

| 路径 | 说明 |
|---|---|
| `garrysmod\maps\<map>.bsp` | 编译后的地图，编译完成后会复制到此处（选项 `compile.copy_to_maps`，默认开启；可在 `compile.maps_dir_override` 中设置其他文件夹）。 |
| `garrysmod\addons\hammerpro_dev\` | 开发用附加组件：草稿（Draft）和标准（Normal）编译不会将自定义内容（材质、模型、声音、带地图粒子清单的粒子文件、地图脚本）打包进 BSP，而是将其复制到这个文件夹式附加组件中，使地图在游戏中正常显示。复制过程为增量复制，绝不会写入此文件夹之外。在默认打包策略下，最终（Final）编译和发布会进行打包。对应设置 `compile.dev_addon`，默认开启。 |
| `garrysmod\addons\hammerpro_bridge\` | HammerPro 桥接附加组件，这是一个仅按需安装的轻量 Lua 文件（绝不会打包进地图）。地图加载完成后，它会将玩家传送到相机位置、触发输入（Inputs），并将你在游戏中放置的道具传回给**从游戏导入道具**功能。 |
| `garrysmod\addons\hammerpro_livelink\` | 实时联动附加组件，当你启动[实时联动](../features/live-link.md)时写入的单个 Lua 文件（绝不会打包进地图）。执行**从 Garry's Mod 移除实时联动附加组件**会将其删除。 |
| `garrysmod\data\hammerpro_livelink\` | 实时联动会话文件：`session.json`（令牌和心跳）、`cmd.json`（发送给游戏的编辑操作）、`game.json` 和 `ents.json`（游戏返回的响应）、`addon.txt`（加载到正在运行游戏中的副本）。会随附加组件一起被删除。 |
| `garrysmod\data\hammerpro\` | 编辑器与游戏通过桥接交换的文件：`cmd.json`（由编辑器写入）、`ack.json` 和 `props.json`（由游戏写入）。 |
| `garrysmod\console.log` | 当开启 `-condebug` 快速启动选项时由游戏写入；Hammer Pro 会读取该文件以生成地图加载报告。 |

<a id="files-of-the-update"></a>
## 更新相关文件

| 路径 | 说明 |
|---|---|
| `hammerpro.exe.old` | 位于程序同级目录：上次更新时被替换的旧版本，保留作备份（请参阅[更新](../features/updates.md)）。 |
| `%TEMP%\HammerPro-update-<process>-<tag>\` | 下载的发布版压缩包。会在后续启动时删除。 |
| `%TEMP%\HammerPro-updater-<process>\` | 用于安装更新的程序副本及其 `update.log`。会在后续启动时删除。 |

<a id="related-pages"></a>
## 相关页面

- [设置参考](settings.md)
- [自动保存与崩溃恢复](../features/autosave-crash.md)
- [崩溃与日志](../troubleshooting/crashes-and-logs.md)
- [启动游戏](../features/game-launch.md)
- [构建并保存为内容](../features/build-content-release.md)
- [VMF 兼容性](../getting-started/vmf-compatibility.md)
- [编译窗口](../compiler/compile-window.md)

---
[返回文档索引](../README.md)

<a id="map-resource-preload"></a>
## 地图资源预加载

打开 VMF 会在显示地图之前准备好材质、模型皮肤与身体组、实体精灵图（sprite）、天空面以及粒子材质引用。每个加载完成的资源计为显示计数中的一个单位；百分比表示已完成的资源比例，而非耗时或字节数。模型资源包含其所选皮肤和身体组对应的材质。最后执行的加载操作会显示在进度条下方。缺失的资源会以警告状态结束，并保留在控制台中。

你可以在准备过程中取消操作并保留上一张地图。最终上传阶段会先隐藏地图，直到其几何体和当前渲染依赖项全部上传完成。同时打开多个文件时会保持其顺序，且未保存更改提示仍会正常生效。
