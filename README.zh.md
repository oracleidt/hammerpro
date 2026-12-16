<p align="center"><img src="assets/hammer-pro.png" width="96" alt="Hammer Pro 徽标：黑色方块上的白色锤子"></p>

# Hammer Pro

**一款现代、高速的 Source 引擎关卡编辑器，优先面向 Garry's Mod 打造。**

[English](README.md) | [Lire en français](README.fr.md) | [Русский](README.ru.md) | [中文文档](docs/zh/README.md) | [English Documentation](docs/en/README.md) | [Documentation en français](docs/fr/README.md) | [Документация на русском](docs/ru/README.md) | [Discord](https://discord.gg/eAEWWKRNAe)

Hammer Pro 直接打开并保存标准 `.vmf` 文件，可以与 Hammer 和 Hammer++ 并行使用。它采用 Rust 编写，通过 wgpu 利用 GPU 渲染，在超大型地图上依然流畅，并内置独立编译器，无需依赖 VBSP、VVIS 或 VRAD 即可编译地图。

当前版本 **2.5.0**。

界面与[文档](docs/zh/README.md)现已原生支持简体中文（并同时提供英语、法语与俄语）。编译设置现已开放所选外部编译器的 VBSP、VVIS 和 VRAD 选项。静态布景默认可使用支持物理的模型；缺失天空材质会报告回退方案，黑色光照贴图现提供独立诊断。

[道路工具](docs/zh/features/road-tool.md)新增局部控制点撤销/重做、更宽的单车道，以及可编辑的 T 形路口、十字路口、Y 形路口和圆形尽头路预设。侧边面板可在编辑器内部独立浮动，BSP 输出可直接生成在 VMF 同目录，相机平滑移动提供清晰开关，并保留预定义实体模型与启动主题。

[笔刷转道具（Propper）](docs/zh/features/propper.md)在生成模型前可选择静态或可移动物理行为、碰撞模型、质量与细节层次（LOD）设置。

[风场预览](docs/zh/features/particles.md#wind-from-env_wind)可在 3D 视图中直观展示 `env_wind` 的风向与阵风，配合受风驱动的扬尘以及遵循各实体风力设置的可选绳索模拟。

<a id="highlights"></a>
## 核心特性

每项功能在[文档](docs/zh/README.md)中均有独立说明页面。

- **集成粒子编辑器。** 可在 **工具 > 内容与编辑器 > 粒子编辑器** 中创建与编辑 `.pcf` 粒子系统，支持类型化参数、算子库、撤销、实时预览、附加组件导出与 MCP 控制。详见[粒子系统](docs/zh/features/particles.md)。
- **瞬时加载。** 包含 100,000 个笔刷的 VMF 文件约 0.3 秒即可解析完成。游戏内容（VPK、附加组件、创意工坊）在后台挂载。详见[游戏配置](docs/zh/getting-started/game-setup.md)。
- **无损 VMF 读写往返。** Hammer 写入的地图保存后保持原貌，Hammer++ 的扩展数据（`vertices_plus`、`*_plus` 数据块）也会完整保留。详见[VMF 兼容性](docs/zh/getting-started/vmf-compatibility.md)。
- **挂载全部内容。** 支持基础游戏 VPK、附加组件与 `.gma` 文件、创意工坊内容（含旧版 `.bin`）、`mount.cfg` 挂载游戏、服务器下载内容，以及[自定义纹理文件夹](docs/zh/features/custom-texture-folders.md)（普通 PNG、JPG、TGA 和 BMP 图片可直接作为材质使用）。
- **完整覆盖 Hammer 工具集。** 包含带控制柄、3D 拉伸柄和操纵器的[选择工具](docs/zh/features/selection-tool.md)、[方块工具与基本几何体](docs/zh/features/block-tool.md)、[多边形工具](docs/zh/features/polygon-tool.md)、[曲线工具](docs/zh/features/curve-tool.md)、[道路工具](docs/zh/features/road-tool.md)、[道路细节](docs/zh/features/road-details.md)、[实体工具](docs/zh/features/entity-tool.md)、[裁剪工具](docs/zh/features/clip-tool.md)、[切片工具](docs/zh/features/slice-tool.md)、[顶点工具](docs/zh/features/vertex-tool.md)、[置换工具](docs/zh/features/displacement-tool.md)、[纹理应用工具](docs/zh/features/texture-tool.md)、[贴花与覆盖层](docs/zh/features/decals-overlays.md)、[路径工具](docs/zh/features/path-tool.md)、[撒布工具](docs/zh/features/sprinkle-tool.md)、[隔离区（Cordon）](docs/zh/features/cordons.md)、[编组](docs/zh/features/groups.md)、[可见组（Visgroup）](docs/zh/features/visgroups.md)、[实例（Instance）](docs/zh/features/instances.md)、[预置件（Prefab）](docs/zh/features/prefabs.md)、[I/O 与逻辑视图](docs/zh/features/io-logical-view.md)以及[检查问题](docs/zh/features/check-problems.md)。
- **超越传统 Hammer。** 提供[倒角工具](docs/zh/features/bevel-tool.md)（在 3D 视图中按 `Shift+J` 或配置键位对笔刷边进行圆角、斜切、内凹或拱形处理）、[UV 编辑器](docs/zh/features/uv-editor.md)、[材质编辑器](docs/zh/features/material-editor.md)、基于节点的[着色器编辑器](docs/zh/features/shader-editor.md)（噪波、模糊、色带、法线贴图、平铺混合，直接输出 VTF 与 VMT）、[VTF 编辑器](docs/zh/features/vtf-editor.md)（支持 VTFEdit 或内置编辑器）、[自定义网格](docs/zh/features/grids.md)（独立轴步进、旋转网格、附着于对象）、[命令面板](docs/zh/features/command-palette.md)、[大纲视图](docs/zh/features/outliner.md)、[逻辑视图](docs/zh/features/io-logical-view.md)、[选择撤销](docs/zh/features/undo-history.md)、[自动保存与崩溃恢复](docs/zh/features/autosave-crash.md)以及[多标签页编辑多张地图](docs/zh/features/multiple-maps.md)。
- **所见即所得的预览体验。** 支持带阴影、法线贴图和立方体贴图反射的[实时光照预览](docs/zh/features/lighting-preview.md)、烘焙光照预览，以及可在已编译世界中结合光照贴图漫游的[玩家视图](docs/zh/features/player-view.md)（`F6`）。
- **道具与模型管线。** [Propper](docs/zh/features/propper.md) 可将笔刷转换为静态道具（含 LOD 与碰撞体）、将道具还原为笔刷，并将多个道具合并为单个模型；[模型导入](docs/zh/features/model-import.md)可将 FBX、OBJ 和 glTF 直接导入游戏；[模型浏览器](docs/zh/features/model-browser.md)可实时 3D 预览所有模型。
- **内置独立编译器。** 面向 Garry's Mod 及其他 Source 引擎游戏，完整涵盖几何、可见性与光照（LDR/HDR、静态模型光照），支持智能重编译、后台预编译和可点击定位错误的编译日志。同时也可为每个游戏切换使用 Valve 官方的 VBSP、VVIS、VRAD 或自定义编译程序。详见[内置编译器](docs/zh/compiler/overview.md)、[选择编译器](docs/zh/compiler/compilers.md)与[目标游戏](docs/zh/compiler/target-games.md)。
- **地图健康检查。** 实时问题检测、带泄漏路径的瞬时泄漏检测、按游戏区分的引擎限制检查、传送门文件与可见性分析。详见[泄漏与点文件](docs/zh/features/leaks-pointfiles.md)。
- **便捷发布。** [地图资源](docs/zh/features/map-assets.md)列出并收集地图用到的全部文件；[构建并保存为内容包](docs/zh/features/build-content-release.md)可生成附带发布清单、可直接分享并上传至创意工坊的附加组件；[保护 BSP](docs/zh/features/bsp-protection.md) 可分发受保护的地图副本。
- **玩法辅助工具。** [导航网格生成](docs/zh/features/nav-mesh.md)、[多组 3D 天空盒与天空盒切换实体](docs/zh/features/sky-cameras.md)、[声景](docs/zh/features/soundscapes.md)、[粒子预览](docs/zh/features/particles.md)以及[游戏启动与重载](docs/zh/features/game-launch.md)。
- **AI 助手集成。** 内置 [MCP 服务器](docs/zh/reference/mcp-server.md)允许 Claude、Codex 或 Gemini 读取和编辑当前打开的地图、检查问题、编译地图并截取画面，且每次修改均作为独立撤销步骤。
- **个性化编辑器。** 支持深色与浅色主题、[英语、法语、俄语与简体中文](docs/zh/features/themes-languages.md)、[Hammer 与 Hammer++ 快捷键方案](docs/zh/features/keyboard-shortcuts.md)、[Discord Rich Presence](docs/zh/features/discord.md) 以及[自动更新](docs/zh/features/updates.md)。

<a id="requirements"></a>
## 系统要求

- 预编译版本支持 Windows 10 或 Windows 11（64 位）。**预编译程序仅面向 Windows 提供**：如需在 Linux 或 macOS 上使用 Hammer Pro，请自行从源码编译（详见[从源码编译](#building-from-source)）。从源码编译的版本请通过 `git pull` 并重新编译来更新，不使用内置更新程序。
- 支持 Vulkan、DirectX 12 或 Metal 的显卡。
- 通过 Steam 安装的 Garry's Mod（自动检测）。同时支持将其他 Source 引擎游戏设为目标游戏。

<a id="download-and-install"></a>
## 下载与安装

1. 在本仓库的 Releases 页面下载 `hammerpro.exe`，或[从源码编译](docs/zh/development/building.md)。
2. 将其放入任意文件夹直接运行即可，无需安装程序。
3. 首次启动时，设置向导会引导你选择界面语言、习惯的编辑器预设（Hammer、Hammer++ 或 Hammer Pro 默认方案）以及游戏内容。

详情参阅[安装指南](docs/zh/getting-started/installation.md)与[游戏配置](docs/zh/getting-started/game-setup.md)。

<a id="quick-start"></a>
## 快速上手

1. 打开 `.vmf` 文件（**文件 > 打开地图...**、`Ctrl+O`，或直接拖入窗口），或新建地图（`Ctrl+N`）。
2. 使用方块工具（`Shift+B`）绘制房间，使用实体工具（`Shift+E`）放置实体，按 `Shift+A` 打开纹理应用工具为面贴图。
3. 按 `F9` 编译并在 Garry's Mod 中运行地图。

完整步骤请参阅[你的第一张地图](docs/zh/getting-started/first-map.md)。

| 操作 | 快捷键 |
|---|---|
| 移动 3D 相机 | 按住鼠标右键 + `W A S D`（AZERTY 键盘为 `Z Q S D`），按住 `Shift` 加速 |
| 切换自由视角 | `Z` |
| 平移 / 缩放 2D 视图 | 鼠标中键或 `空格` + 拖动 / 鼠标滚轮 |
| 缩小 / 放大网格 | `[` / `]` |
| 选择、方块、实体、纹理、裁剪、顶点工具 | `Shift+S`、`Shift+B`、`Shift+E`、`Shift+A`、`Shift+X`、`Shift+V` |
| 命令面板 | `Ctrl+P` |
| 立即编译 | `F9` |
| 玩家视图 | `F6` |
| 查看全部快捷键 | `F1` |

所有快捷键列表见[操作与快捷键](docs/zh/reference/actions-shortcuts.md)，并可在 **设置 > 键盘** 中自定义。

<a id="building-from-source"></a>
## 从源码编译

```bash
git clone <this repository>
cd HammerPro
cargo build --release -p hammerpro
```

生成的可执行文件位于 `target/release/hammerpro.exe`。需要 Rust 1.95 或更高版本。可使用 `cargo test --workspace` 运行测试套件（未安装 Garry's Mod 时，依赖游戏文件的测试会自动跳过）。构建配置与技巧见[从源码编译](docs/zh/development/building.md)，各 crate 职责见[项目架构](docs/zh/development/architecture.md)。

<a id="documentation"></a>
## 文档

- [团队制图（Team Mapping）](docs/zh/features/team-mapping.md)：多人协作会话、邀请、参与者、安全机制与限制。[English](docs/en/features/team-mapping.md) | [Français](docs/fr/features/team-mapping.md) | [Русский](docs/ru/features/team-mapping.md)。
- [中文文档](docs/zh/README.md)：快速入门、逐项功能详解、编译器手册、参考资料（设置项、快捷键、命令行、脚本、MCP）、实战指南、故障排查与开发文档。
- [English documentation](docs/en/README.md)。
- [Documentation en français](docs/fr/README.md)。
- [Документация на русском](docs/ru/README.md)。
- [MCP 工具参考](docs/MCP.md)（自动生成）与[扩展 Hammer Pro 开发指南](docs/EXTENDING.md)。

<a id="community-and-contact"></a>
## 社区与联系

- Discord 服务器：[discord.gg/eAEWWKRNAe](https://discord.gg/eAEWWKRNAe)（求助、反馈、问题报告与动态）
- 作者 Discord：`oracleidt`

<a id="contributing"></a>
## 参与贡献

欢迎提交贡献，请先阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。英语和法语界面文本位于各个 crate 的 `TR` 表中；俄语和简体中文界面词条分别打包在 `crates/hp-app/src/i18n/ru.json` 与 `crates/hp-app/src/i18n/zh.json`；文档位于 `docs/en`、`docs/fr`、`docs/ru` 和 `docs/zh`。

<a id="license"></a>
## 许可证

MIT 许可证，详见 [LICENSE](LICENSE)。

Hammer Pro 与 Valve 或 Facepunch Studios 无关。Source、Hammer 和 Garry's Mod 均为其各自所有者的商标。Hammer Pro 不包含也不再分发任何 Valve 代码或游戏内容。
