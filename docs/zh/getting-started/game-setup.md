[文档](../README.md) > 入门指南 > 游戏设置 | [English](../../en/getting-started/game-setup.md) | [Français](../../fr/getting-started/game-setup.md) | [Русский](../../ru/getting-started/game-setup.md)

<a id="game-setup"></a>
# 游戏设置

Hammer Pro 会从游戏文件夹读取纹理、模型和实体定义，并针对该游戏编译地图。默认游戏为 Garry's Mod。本页介绍首次运行设置向导以及设置中的**游戏**页面。

<a id="the-setup-assistant"></a>
## 设置向导

首次启动时（尚未存在配置文件），会自动打开 **Hammer Pro 设置**向导。你可以随时通过**帮助 > 设置向导...**再次运行它。向导共分 3 步；按 `Enter` 进入下一步，**上一步**返回，**跳过**（或按 `Escape`）关闭向导并保留当前设置。

| 步骤 | 选择内容 |
|---|---|
| 1. 欢迎 | 界面语言（英语、法语、俄语或简体中文），以及**是否从 Hammer 或 Hammer++ 迁移而来？**：**否，使用 Hammer Pro 默认设置**、**Hammer** 或 **Hammer++**。该选项会同时设置快捷键预设和相机控制方式；你自行修改过的快捷键会保留。 |
| 2. 你为哪款游戏制作地图？ | 选择目标游戏（见下文）。对于 Garry's Mod，首次显示此步骤时会在你的 Steam 库中搜索其文件夹；显示“已找到所有必需内容。”即表示确认成功。 |
| 3. 内容 | **挂载附加组件**、**挂载创意工坊下载内容**、**使用 mount.cfg 中的游戏**（仅限 Garry's Mod）以及你的**自定义纹理文件夹**。 |

在最后一步点击**开始制图**会保存你的选择，重新挂载内容并加载实体定义（“设置完成。正在加载游戏内容...”）。

之后可以在**视图 > 语言**或**设置 > 常规**中更改界面语言。快捷键预设位于**设置 > 键盘**，相机控制方式位于**设置 > 视口**（请参阅[快捷键](../features/keyboard-shortcuts.md)和[相机与导航](../features/camera-navigation.md)）。

<a id="the-game-settings-page"></a>
## 游戏设置页面

打开**工具 > 选项...**（`Ctrl+,`），切换到**游戏**页面。每项更改都会立即保存；内容相关更改会在你点击窗口底部的**应用并重新加载内容**时，或关闭设置窗口时生效。

<a id="game"></a>
### 游戏

| 选项 | 作用 | 默认值 |
|---|---|---|
| 游戏列表 | 要为其制作地图的游戏：系统会挂载该游戏的内容、加载其实体定义，并按其格式和限制编译地图。在 Steam 库中找到的游戏会排在前面；未安装的游戏也会列出（地图仍可按其格式编译）。`steamapps/sourcemods` 中的模组同样会列出。 | Garry's Mod |
| **重新搜索** | 重新搜索 Steam 库（适用于安装或移除游戏之后）。 | |
| **游戏文件夹**（非 Garry's Mod） | 包含 `gameinfo.txt` 的文件夹。留空则从 Steam 中自动查找。下方摘要会显示找到的文件夹、格式（“Format: ..., BSP version ..., static props ..., limits”）、找到的 FGD 文件以及游戏可执行文件。 | 空 |

单张地图也可以拥有不同于此默认值的专属游戏，即编译窗口中的**目标游戏**，该设置会随地图文件一并保存（请参阅[目标游戏](../compiler/target-games.md)）。附加组件、创意工坊、`mount.cfg`、Lua 天空盒切换、使用桥接附加组件在游戏内测试以及创意工坊发布均为 Garry's Mod 专属功能：其他游戏下这些功能处于关闭状态。

<a id="garrys-mod-folder"></a>
### Garry's Mod 文件夹

| 选项 | 作用 | 默认值 |
|---|---|---|
| **Garry's Mod 文件夹** | 安装文件夹（包含 `garrysmod` 和 `bin` 的目录）。留空则启动时从 Steam 自动检测。设置此项可使用其他安装目录。 | 空（自动） |
| **检测** | 立即搜索你的 Steam 库。 | |
| **浏览...** | 手动选择文件夹。 | |
| 检查结果 | 显示“VPK 归档：N”和“附加组件：N”，并附带**重新检查**按钮。若文件夹中缺少 `garrysmod/gameinfo.txt`，则会提示该目录不是 Garry's Mod 安装目录。 | |

<a id="content-garrys-mod"></a>
### 内容（Garry's Mod）

| 选项 | 作用 | 默认值 |
|---|---|---|
| **挂载附加组件** | 从 `garrysmod/addons` 加载材质和模型（文件夹形式的附加组件和 `.gma` 文件）。 | 开启 |
| **挂载创意工坊下载内容** | 加载你订阅的创意工坊附加组件内容，包括 `.gma` 和旧版 `.bin`（会减慢启动速度）。 | 关闭 |
| **使用 mount.cfg 中的游戏** | 挂载 `garrysmod/cfg/mount.cfg` 中列出的其他 Source 游戏。 | 开启 |
| **挂载从服务器下载的内容** | 加载 `garrysmod/download` 和 `garrysmod/cache/workshop`。其他玩家可能没有这些文件：发布检查会自动打包地图用到的资源。 | 开启 |

创意工坊和服务器下载内容会在其余内容之后于后台打开：在准备完成前，状态栏会显示“Workshop N / M”。

优先级顺序（从高到低）：自定义纹理文件夹、附加组件、`garrysmod.vpk`、`garrysmod` 散装文件、`gameinfo.txt` 中的其他 VPK、游戏模式 `content` 文件夹、`sourceengine` 散装文件、`mount.cfg` 中的游戏、额外游戏文件夹、按 AppID 挂载的 Steam 游戏（按列表顺序）、创意工坊物品、服务器下载内容。高优先级来源中找到的文件会覆盖（隐藏）低优先级来源中的同名文件。

<a id="custom-texture-folders"></a>
### 自定义纹理文件夹

点击**添加文件夹...**可添加任意包含 VTF/VMT 文件或普通图片（PNG、JPG、TGA、BMP）的文件夹。每一行包含一个启用复选框、路径、**前缀**以及移除按钮。图片会生成名为 `prefix/file` 的材质，并在编译时转换为 VTF + VMT。当文件夹内包含 `materials` 子文件夹或本身位于 `materials` 文件夹内时，不会使用前缀；若为现成材质包，则会从其 VMT 文件中“检测”前缀。详情请参阅[自定义纹理文件夹](../features/custom-texture-folders.md)。

<a id="extra-game-folders"></a>
### 额外游戏文件夹

一并挂载的模组文件夹（包含 `gameinfo.txt` 或散装内容）。点击**添加**加入，点击叉号移除。

<a id="steam-games-by-appid"></a>
### 按 AppID 挂载 Steam 游戏

按 AppID 挂载其他已安装 Steam 游戏的内容，适用于任意目标游戏（无论是否为 Garry's Mod）：例如 220 Half-Life 2、240 Counter-Strike: Source、300 Day of Defeat: Source、380 Half-Life 2: Episode One、420 Half-Life 2: Episode Two、400 Portal、440 Team Fortress 2、4000 Garry's Mod。

| 控件 | 作用 |
|---|---|
| **AppID** 输入框与**添加** | 添加单个或多个 AppID（`240, 440`），也支持按 `Enter` 添加。非数字的值会被拒绝并显示提示信息。 |
| **已安装的游戏** | 列出你的 Steam 库中已安装的 Source 游戏及其 AppID：点击即可添加。 |
| 重新搜索（环形箭头） | 安装或移动游戏后，重新搜索 Steam 库。 |
| 列表行 | 显示 AppID 与游戏名称（悬停可查看其游戏文件夹）。若此电脑上的 Steam 中没有该游戏，会以橙色显示*未安装*。上下箭头可调整优先级；叉号可移除该游戏。 |

Hammer Pro 会通过 Steam 查找每款游戏：先定位 Steam 文件夹（注册表项 `SteamPath`，否则使用默认安装路径），再读取 `steamapps/libraryfolders.vdf` 中的每个库，接着查找 `steamapps/appmanifest_<AppID>.acf` 及其 `installdir`。随后，它会在地图所属游戏自身的内容之后，挂载该游戏 `gameinfo.txt` 中列出的内容（其 VPK、文件夹以及所依赖的基础游戏）。资源浏览器、3D 视图以及编译过程（编辑器会通过 `-insert_search_path` 将这些游戏文件夹传递给编译器）都会使用这些挂载内容。该设置会保存在 `settings.toml` 的 `[game]` 表中的 `mount_app_ids` 字段里。在 Garry's Mod 中，`garrysmod/cfg/mount.cfg` 仍然有效（**使用 mount.cfg 中的游戏**）。AI 助手可使用 MCP 工具 `list_app_mounts` 和 `set_app_mounts`；编译器命令行支持 `-mount_appid 240,440` 参数（请参阅[编译器命令行](../compiler/command-line.md)）。

<a id="entity-definitions-fgd"></a>
### 实体定义 (FGD)

| 选项 | 作用 | 默认值 |
|---|---|---|
| **主 FGD** | 替换游戏自带的 FGD（Garry's Mod 为 `bin/garrysmod.fgd`，其他游戏为对应游戏的 FGD）。 | 空（游戏自带 FGD） |
| **额外 FGD 文件（在主 FGD 之后加载）** | 游戏模式 FGD、Mapbase 或你自己的 FGD。 | 无 |

加载顺序：首先是主 FGD（或游戏自带 FGD），如果游戏的 `bin/win64/hammerplusplus` 或 `bin/hammerplusplus` 文件夹中安装了 Hammer++，则接着加载 Hammer++ 的 FGD（`hammerplusplus_fgd.fgd`），最后加载额外 FGD 文件。支持 `@include`、`@mapsize`、材质排除项和自动可见组，在磁盘上编辑 FGD 后数秒内即可自动重新加载。若文件缺失，会在控制台中报错。

<a id="maps"></a>
### 地图

| 选项 | 作用 | 默认值 |
|---|---|---|
| **地图文件夹** | **打开**和**另存为**的默认起始文件夹。 | 空 |

<a id="testing-in-game-garrys-mod"></a>
### 在游戏中测试（Garry's Mod）

**Hammer Pro 桥接插件**是位于 `garrysmod/addons/hammerpro_bridge` 的一个小型附加组件，它允许 Hammer Pro 将你传送到编辑器相机位置，并导入你在游戏中摆放的道具。它永远不会被打包进你的地图，且仅在本地游戏（监听服务器）中生效。可通过**安装**、**更新**和**移除**进行管理，操作后请重启游戏。**在编辑器相机处生成**（需要桥接插件）会在地图加载时将玩家放置在 3D 相机所在位置。请参阅[启动游戏](../features/game-launch.md)。

<a id="reloading-content"></a>
## 重新加载内容

- **应用并重新加载内容**（设置窗口底部）：使用新设置重新挂载游戏内容。
- **工具 > 内容与编辑器 > 从磁盘重新加载内容**：在不更改设置的情况下重新加载游戏内容和实体定义，例如向附加组件添加文件之后。

<a id="faq"></a>
## 常见问题

**找不到 Garry's Mod。** 点击**检测**，或点击**浏览...**手动定位到其文件夹（包含 `garrysmod` 和 `bin` 的目录，通常为 `steamapps/common/GarrysMod`）。在未设置前，状态栏会显示“无游戏内容”；点击该提示即可打开本页面。

**我可以为 Counter-Strike: Source 或 Team Fortress 2 制作地图吗？** 可以：在列表中选择对应的游戏即可。编辑器会使用该游戏的内容和 FGD，并按其格式编译地图。请参阅[目标游戏](../compiler/target-games.md)和[将地图移植到其他游戏](../guides/port-to-another-game.md)。

**我的创意工坊纹理缺失。** 请开启**挂载创意工坊下载内容**，然后点击**应用并重新加载内容**。

**在哪里添加游戏模式 FGD？** 在本页面的**额外 FGD 文件**中添加。

<a id="related-pages"></a>
## 相关页面

- [安装](installation.md)
- [自定义纹理文件夹](../features/custom-texture-folders.md)
- [设置窗口](../features/settings-dialog.md)
- [目标游戏](../compiler/target-games.md)
- [启动游戏](../features/game-launch.md)
- [设置参考](../reference/settings.md)

---
[返回文档索引](../README.md)
