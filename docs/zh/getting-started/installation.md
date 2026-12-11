[文档](../README.md) > 快速入门 > 安装 | [English](../../en/getting-started/installation.md) | [Français](../../fr/getting-started/installation.md) | [Русский](../../ru/getting-started/installation.md)

<a id="installation"></a>
# 安装

Hammer Pro 1.0.2 是一个独立程序 `hammerpro.exe`，无需安装程序。它自带地图编译器，因此不需要 Valve 的 VBSP、VVIS 或 VRAD。

<a id="requirements"></a>
## 系统要求

| 项目 | 要求 |
|---|---|
| 操作系统 | 预编译版本支持 64 位 Windows 10 或 11。在 Linux 和 macOS 上需要从源码自行构建。 |
| 显卡 | 支持 Vulkan、DirectX 12 或 Metal。 |
| 游戏 | 通过 Steam 安装的 Garry's Mod（会自动检测）。其他 Source 游戏可作为编译目标使用，请参阅[游戏设置](game-setup.md)。 |

<a id="download-and-install"></a>
## 下载与安装

1. 下载 Hammer Pro 发行版（其中包含 `hammerpro.exe`），或从源码自行构建（请参阅[从源码构建](../development/building.md)）。
2. 将 `hammerpro.exe` 放入任意文件夹，例如 `C:\Tools\HammerPro\`。无需复制其他任何文件。
3. 运行该程序。桌面或开始菜单快捷方式为可选项。

<a id="first-start"></a>
## 首次启动

- 尚未存在设置文件时，Hammer Pro 会打开 **Hammer Pro 设置** 助手：用于选择语言、你此前使用的编辑器（Hammer、Hammer++ 或 Hammer Pro 默认配置）、游戏文件夹以及要加载的内容。请参阅[游戏设置](game-setup.md)。
- 界面语言默认跟随你的系统语言（英语、法语、俄语或简体中文）。你可以通过 `hammerpro --lang en`、`--lang fr`、`--lang ru` 或 `--lang zh` 在单次运行中强制指定语言（请参阅[命令行参考](../reference/command-line.md)）。
- 游戏内容（VPK、附加组件、创意工坊）会在后台挂载：加载期间编辑器仍可正常使用，视图上方会显示进度卡片。
- 你可以直接打开地图：`hammerpro path\to\map.vmf`，或将 `.vmf` 文件拖放到窗口中。

<a id="updating"></a>
## 更新

在 Windows 上，Hammer Pro 支持自动更新（请参阅[更新](../features/updates.md)），也可以手动用新版本替换 `hammerpro.exe`。预编译版本仅针对 Windows 发布：在 Linux 和 macOS 上，请使用 `git pull` 更新克隆仓库并再次执行 `cargo build --release -p hammerpro` 构建。你的设置、自动保存以及各张地图的数据都会保留在原位：未知或缺失的设置键会被容错忽略，因此新旧版本可以共用同一个设置文件。

<a id="where-files-go"></a>
## 文件存放位置

| 项目 | Windows 路径 |
|---|---|
| 设置 (`settings.toml`) | `%APPDATA%\HammerPro\` |
| 崩溃报告 | `%APPDATA%\HammerPro\crash\` |
| 日志文件 (`hammerpro.log`，上一次运行为 `hammerpro.old.log`) | `%LOCALAPPDATA%\HammerPro\logs\` |
| 自动保存与紧急保存 | `%LOCALAPPDATA%\HammerPro\autosave\` |
| 缓存（缩略图，以及 `maps\` 中的各地图编辑器数据） | `%LOCALAPPDATA%\HammerPro\` |

Hammer Pro 也可能会向游戏目录写入文件：编译后的地图会输出到 `garrysmod/maps`（编译窗口中的**复制到 maps 文件夹**选项），测试构建的自定义内容会写入 `garrysmod/addons/hammerpro_dev` 附加组件，可选的桥接附加组件会写入 `garrysmod/addons/hammerpro_bridge`。完整列表请参阅[文件与文件夹](../reference/files-and-folders.md)。

<a id="uninstalling"></a>
## 卸载

1. 删除 `hammerpro.exe`。
2. 如需同时清除设置与数据，请删除 `%APPDATA%` 和 `%LOCALAPPDATA%` 下的 `HammerPro` 文件夹。
3. 如果此前使用过，请删除 `garrysmod/addons/hammerpro_dev` 和 `garrysmod/addons/hammerpro_bridge`（桥接附加组件也可以在**设置 > 游戏**中点击**移除**来卸载）。

你的 `.vmf` 地图文件永远不会存放在这些文件夹中：它们会保留在你当初保存的位置。

<a id="faq"></a>
## 常见问题

**需要预先安装 Source SDK 或 Hammer 吗？** 不需要。Hammer Pro 会直接读取游戏内容并自行编译地图。也不需要安装 Hammer++，不过如果已安装，其 FGD 也会一并加载。

**还能继续使用 Hammer 或 Hammer++ 吗？** 可以。Hammer Pro 读写标准的 `.vmf` 文件，请参阅[VMF 兼容性](vmf-compatibility.md)。

**窗口打开后一直是空白或立即崩溃。** 请参阅[崩溃与日志](../troubleshooting/crashes-and-logs.md)（其中说明了图形后端以及原生窗口边框选项）。

<a id="related-pages"></a>
## 相关页面

- [游戏设置](game-setup.md)
- [界面导览](interface-tour.md)
- [你的第一张地图](first-map.md)
- [文件与文件夹](../reference/files-and-folders.md)
- [从源码构建](../development/building.md)

---
[返回文档首页](../README.md)
