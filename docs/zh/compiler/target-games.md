[文档](../README.md) > 编译器 > 目标游戏 | [English](../../en/compiler/target-games.md) | [Français](../../fr/compiler/target-games.md) | [Русский](../../ru/compiler/target-games.md)

<a id="target-games"></a>
# 目标游戏

Hammer Pro 首要面向 Garry's Mod 打造，但其编译器也支持写入多个 Source 引擎分支的 BSP 格式。目标游戏决定了 BSP 版本、静态道具记录、世界光源记录、检查的上限以及默认光照通道。

<a id="choosing-the-game"></a>
## 选择游戏

- **设置 > 游戏** 用于选择编辑器使用的游戏（资源内容、FGD 文件）。参见[游戏设置](../getting-started/game-setup.md)。
- [编译并运行窗口](compile-window.md)中的 **目标游戏** 行用于选择当前打开地图的目标游戏（保存在其伴随文件中）。选择已安装的游戏会挂载其资源内容与 FGD 文件。未安装的游戏仍可进行编译（使用当前已挂载的内容，并按该游戏的格式输出），但地图不会被复制，也不会启动游戏。
- 在命令行中：可在 `--bspc` 与 `--rad` 上同时使用 `-target <id>`（参见[命令行](command-line.md)）。若未指定 `-target`，则使用 `-game` 目录对应的游戏（对于 `garrysmod` 或未指定目录的情况，默认为 Garry's Mod）。

已安装的游戏会从 Steam 库目录中自动检测（`appmanifest_*.acf`、`steamapps/common`、`steamapps/sourcemods`）。

<a id="supported-games"></a>
## 支持的游戏

| ID | 游戏 | 引擎分支 | BSP 版本 | 默认光照 |
|---|---|---|---|---|
| `gmod` | Garry's Mod | Garry's Mod | 20 | LDR + HDR |
| `hl2` | Half-Life 2 | Source 2013 | 20 | LDR + HDR |
| `episodic` | Half-Life 2: Episode One | Source 2013 | 20 | LDR + HDR |
| `ep2` | Half-Life 2: Episode Two | Source 2013 | 20 | LDR + HDR |
| `lostcoast` | Half-Life 2: Lost Coast | Source 2013 | 20 | LDR + HDR |
| `hl1` | Half-Life: Source | Source 2013 | 20 | LDR + HDR |
| `portal` | Portal | Source 2013 | 20 | LDR + HDR |
| `sdk2013sp` | Source SDK Base 2013 Singleplayer | Source 2013 | 20 | LDR + HDR |
| `synergy` | Synergy | Source 2013 | 20 | LDR + HDR |
| `hl2mp` | Half-Life 2: Deathmatch | Source 2013 | 20 | LDR + HDR |
| `cstrike` | Counter-Strike: Source | Source 2013 | 20 | LDR + HDR |
| `dod` | Day of Defeat: Source | Source 2013 | 20 | LDR + HDR |
| `tf` | Team Fortress 2 | Source 2013 | 20 | LDR + HDR |
| `sdk2013mp` | Source SDK Base 2013 Multiplayer | Source 2013 | 20 | LDR + HDR |
| `nmrih` | No More Room in Hell | Source 2013 | 20 | LDR + HDR |
| `zps` | Zombie Panic! Source | Source 2013 | 20 | LDR + HDR |
| `fof` | Fistful of Frags | Source 2013 | 20 | LDR + HDR |
| `sdk2007` | Source SDK Base 2007 | Source 2007 | 20 | LDR + HDR |
| `bms` | Black Mesa | Black Mesa | 20 | LDR + HDR |
| `ship` | The Ship | The Ship | 20 | LDR + HDR |
| `pm` | Bloody Good Time | Bloody Good Time | 20 | LDR + HDR |
| `left4dead` | Left 4 Dead | Left 4 Dead | 20 | LDR + HDR |
| `left4dead2` | Left 4 Dead 2 | Left 4 Dead 2 | 21 | LDR + HDR |
| `swarm` | Alien Swarm | Alien Swarm | 21 | 仅 HDR |
| `nucleardawn` | Nuclear Dawn | Alien Swarm | 21 | 仅 HDR |
| `portal2` | Portal 2 | Portal 2 | 21 | 仅 HDR |
| `csgo` | Counter-Strike: Global Offensive（旧版） | CS:GO | 21 | 仅 HDR |
| `insurgency` | Insurgency | Insurgency | 21 | 仅 HDR |
| `doi` | Day of Infamy | Insurgency | 21 | 仅 HDR |

“默认光照”指该游戏官方地图所包含的光照类型。对于仅支持 HDR 的游戏，即使在编译窗口中选择 **LDR**，编译器也会改用 HDR 进行计算（这类游戏仅渲染 HDR 光照贴图）。

<a id="what-changes-between-branches"></a>
## 不同分支之间的差异

| 引擎分支 | BSP | 静态道具 (`sprp`) | 世界光源 | 上限 |
|---|---|---|---|---|
| Garry's Mod | 20 | v10（72 字节） | v0（88 字节） | Garry's Mod |
| Source 2013 | 20 | v10（72） | v0 | Source SDK 2013 |
| Source 2007 | 20 | v6（64） | v0 | Source SDK 2013 |
| Black Mesa | 20 | v11（80） | v0 | Source SDK 2013 |
| The Ship | 20 | v5 + targetname（188） | v0 | Source SDK 2013 |
| Bloody Good Time | 20 | v6 + targetname（192） | v0 | Source SDK 2013 |
| Left 4 Dead | 20 | v8（68） | v0 | Source SDK 2013 |
| Left 4 Dead 2 | 21（版本号前置的 lump 表） | v9（72） | v0 | Source SDK 2013 |
| Alien Swarm、Nuclear Dawn | 21 | v9（72） | v1（100 字节） | Source SDK 2013 |
| Portal 2 | 21 | v9（72） | v1（100） | Source SDK 2013 |
| CS:GO | 21 | v11 CS:GO（80） | v1（100） | Source SDK 2013 |
| Insurgency、Day of Infamy | 21 | v10 CS:GO（76） | v1（100） | Source SDK 2013 |

其余所有数据（可视叶、面、笔刷面、纹理信息、置换、覆盖层、立方体贴图、细节道具、光照 lump）在各分支中均保持一致。Alien Swarm 系列分支（Alien Swarm、Nuclear Dawn、Portal 2、CS:GO、Insurgency）还会额外写入 lump 61，即覆盖层的 CPU 与 GPU 级别信息。Garry's Mod 的光照贴图在每个面的单边上最高支持 125 个光素（Luxel，参数 `-maxlightmapdim`），而其他游戏为 32。Garry's Mod 的上限高于 Valve 的默认上限（参见[上限与日志](limits-and-logs.md)）。

<a id="mods-and-other-game-folders"></a>
## 模组与其他游戏目录

- 位于 `steamapps/sourcemods` 中的模组会获得 `mod:<folder>` 形式的 ID，并使用其 `SteamAppId` 所指向游戏的引擎分支（若该游戏未知，则默认使用 Source 2013）。
- 手动选择的其他任意游戏目录会获得 `dir:<folder>` 形式的 ID，并按相同方式解析。
- 系统会根据 `gameinfo.txt` 自动识别 Mapbase 模组：其中支持视差校正立方体贴图（`parallax_obb`）。
- 资源内容会严格按照引擎读取 `gameinfo.txt` 的方式挂载（按顺序读取搜索路径、VPK 包、`custom/*` 目录，对于 Left 4 Dead 及之后的分支还会挂载各目录及 DLC 目录中的 `pak01_dir.vpk`）。

<a id="not-supported"></a>
## 不支持的游戏

以下游戏虽可被识别，但本编译器无法为其输出地图：Counter-Strike 2 与 Dota 2（使用 Source 2 引擎，地图并非 BSP 文件）、Contagion（BSP 27 版本，格式未公开文档化）、Dark Messiah of Might and Magic、Dear Esther 与 Zeno Clash（采用了各自专有的静态道具或其他记录格式，未公开文档化）、Vampire: The Masquerade - Bloodlines（BSP 17 版本）、Vindictus（采用独立的自定义 BSP 格式）、SiN Episodes: Emergence 与 Source SDK Base 2006（光照 lump 格式早于本编译器支持写入的版本）。选择上述任一目标时，编译会中止并说明原因。

<a id="faq"></a>
## 常见问题

**我可以用 Hammer Pro 制作 TF2 地图吗？** 可以：将目标游戏选为 Team Fortress 2 即可。地图会采用 TF2 的格式与 Valve 的上限，若本机已安装 TF2，编译后会自动复制到 TF2 的 `maps` 目录。

**为什么即使选择了 LDR，Portal 2 仍然会按 HDR 编译？** Portal 2 及其所属分支的游戏不包含 LDR 光照贴图。

**不同游戏的可见性或光照计算方式有区别吗？** 没有区别，仅文件格式、上限与默认光照通道有所不同。

<a id="related-pages"></a>
## 相关页面
- [游戏设置](../getting-started/game-setup.md)
- [将地图移植到其他游戏](../guides/port-to-another-game.md)
- [上限与日志](limits-and-logs.md)
- [命令行](command-line.md)

---
[返回文档目录](../README.md)
