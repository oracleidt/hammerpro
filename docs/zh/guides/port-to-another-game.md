[文档](../README.md) > 指南 > 将地图移植到其他游戏 | [English](../../en/guides/port-to-another-game.md) | [Français](../../fr/guides/port-to-another-game.md) | [Русский](../../ru/guides/port-to-another-game.md)

<a id="port-a-map-to-another-game"></a>
# 将地图移植到其他游戏

Hammer Pro 首先面向 Garry's Mod 设计，但其编译器也支持为其他 Source 游戏生成地图：Half-Life 2 及其章节、Counter-Strike: Source、Team Fortress 2、Portal、Portal 2、Left 4 Dead 2 等（完整列表见[目标游戏](../compiler/target-games.md)）。本指南介绍如何将地图从 Garry's Mod 迁移到其他游戏。

<a id="how-the-game-of-a-map-works"></a>
## 地图所属游戏的运作方式

- **默认游戏**在**工具 > 选项...** 的**游戏**页面中的**游戏**字段里设置。所有未单独指定游戏的地图都会使用该设置。
- 每张地图都可以拥有**各自的游戏**，在编译窗口中（**目标游戏**）选择。该设置会保存在地图对应的附属文件（`game` 节）中，而不是写入 VMF：Hammer 和其他编辑器不会受影响。
- 当当前游戏变更时，系统会挂载该游戏的内容并重新加载其实体定义（FGD）。编译时会写入对应的 BSP 格式、检查其限制，并运行相应的光照阶段。

<a id="step-1-install-the-game"></a>
## 第 1 步：安装目标游戏

通过 Steam 安装目标游戏。Hammer Pro 会读取 Steam 库目录并自动识别。在游戏列表中，已安装的游戏会排在前面；其余游戏会标注为**（未安装）**。如果游戏安装在 Steam 目录之外，请在设置的**游戏**页面中指定其文件夹（**游戏文件夹**，也可点击**重新搜索**再次读取 Steam 库目录）。

<a id="step-2-make-a-copy-of-the-map"></a>
## 第 2 步：创建地图副本

使用**文件 > 另存为新版本...**，或以新名称保存副本（例如从 `gm_mymap.vmf` 保存为 `de_mymap.vmf`），以保留原有的 Garry's Mod 版本。地图所属的游戏设置绑定于具体文件，因此副本可以指向其他游戏。

<a id="step-3-choose-the-target-game"></a>
## 第 3 步：选择目标游戏

1. 打开地图副本并按 `Ctrl+F9`（**文件 > 编译 > 编译并运行...**）。
2. 在顶部的**目标游戏**一行中，选择对应游戏。Hammer Pro 会挂载其内容并加载其 FGD。
3. 该行下方的说明会提示以此游戏为目标进行编译时的具体含义：包括其 BSP 版本与静态道具版本、**Valve 的限制**（Garry's Mod 放宽了这些限制），以及当游戏缺失时显示的**未安装**状态（此时地图会使用当前已挂载的内容进行编译，既不会复制到游戏目录，也不会启动游戏运行）。

<a id="step-4-fix-what-does-not-exist-in-the-new-game"></a>
## 第 4 步：修复新游戏中不存在的内容

- **内容**：Garry's Mod 或你的附加组件中的纹理和模型可能在新游戏中不存在。打开**地图 > 地图资源**并筛选**缺失**，然后通过**工具 > 纹理 > 查找并替换纹理...**（`Ctrl+Shift+R`）或编辑实体来进行替换。
- **实体**：部分实体类仅适用于 Garry's Mod。运行**地图 > 检查问题**（`Alt+P`）：未知实体类与缺失目标都会连同对应对象一并列出。
- **Garry's Mod 专属功能**：对于其他游戏，附加组件、创意工坊、`mount.cfg`、Lua 天空盒切换实体（`point_hammerpro_skybox`）、通过桥接附加组件在游戏中测试以及创意工坊发布功能均会关闭。**构建并保存为内容**同样仅限 Garry's Mod：请通过编译窗口（`F9`）编译其他游戏的地图。
- **限制**：地图现在需遵守 Valve 的限制。请查看**地图 > 地图信息**和编译日志。

<a id="step-5-compile-and-test"></a>
## 第 5 步：编译并测试

按 `F9`。如果目标游戏已安装，BSP 文件会被复制到该游戏的 `maps` 文件夹中并启动游戏加载地图，流程与 Garry's Mod 相同（参见[在 Garry's Mod 中编译并测试](compile-and-test-gmod.md)）。

<a id="going-back"></a>
## 切回原游戏

在**目标游戏**中重新选择 Garry's Mod 即可。使用默认游戏的地图不会额外保存任何游戏选择：选择默认游戏会清除地图本身的独立设置。

<a id="faq"></a>
## 常见问题

**我想要的游戏不在列表中。** 列表中仅显示编译器支持的游戏。Source 2 游戏以及部分引擎分支（例如 Counter-Strike 2、Dota 2、Vampire: The Masquerade - Bloodlines）虽已被识别但暂不支持。

**我的地图编译成功了，但在其他游戏中纹理缺失。** 地图仍然引用了 Garry's Mod 的内容。请随地图一起打包这些文件，或将其替换为目标游戏自身的内容（参见第 4 步）。

<a id="related-pages"></a>
## 相关页面

- [目标游戏](../compiler/target-games.md)
- [游戏设置](../getting-started/game-setup.md)
- [编译窗口](../compiler/compile-window.md)
- [检查问题](../features/check-problems.md)
- [地图资源](../features/map-assets.md)
- [文件与文件夹](../reference/files-and-folders.md)

---
[返回文档索引](../README.md)
