[文档](../README.md) > 开发 > 架构 | [English](../../en/development/architecture.md) | [Français](../../fr/development/architecture.md) | [Русский](../../ru/development/architecture.md)

<a id="architecture"></a>
# 架构

Hammer Pro 被拆分为位于 `crates/` 目录下的多个小而专注的 crate，依赖关系保持单向流动（无循环依赖）。本页用一句话列出每个 crate 的职责，并说明它们之间的依赖关系。完整的开发者文档（包含目标、约定、坐标系、数据流）请参阅 [ARCHITECTURE.md](../../ARCHITECTURE.md)（英文）。

<a id="crates"></a>
## Crate 列表

<a id="file-formats-and-libraries"></a>
### 文件格式与基础库

| Crate | 职责 |
|---|---|
| `hp-kv` | 快速且宽容的 Valve KeyValues 文本解析器与写入器（支持 VMF、VMT、`gameinfo.txt`、Steam `.vdf`）。 |
| `hp-vmf` | VMF 文档模型、加载器与写入器：无损、快速，兼容 Hammer 与 Hammer++。 |
| `hp-vmt` | VMT 材质解析与写入（着色器、参数、代理、回退）。 |
| `hp-vtf` | Valve 纹理格式（VTF）解码器与编码器。 |
| `hp-vpk` | 线程安全的 VPK 归档读取器。 |
| `hp-gma` | 线程安全的 Garry's Mod 附加组件归档（GMA）读取器，包含旧版 LZMA `.bin` 格式。 |
| `hp-fgd` | FGD 实体定义文件解析器（含继承与引用解析）。 |
| `hp-mdl` | Studio 模型加载器（`.mdl` + `.vvd` + `.vtx`），支持 MDL 44 至 49 版本。 |
| `hp-bsp` | 经过加固的 BSP 文件读取器与写入器，支持 19 至 21 版本：数据块（Lump）、打包文件（Pakfile）、立方体贴图、游戏数据块（Game Lump）以及 BSP 保护功能。 |
| `hp-nav` | 导航网格（`.nav`）读取器，支持 1 至 16 版本。 |
| `hp-pcf` | `.pcf` 文件（二进制 DMX 格式）中的粒子系统解析与轻量级预览模拟。 |
| `hp-meshio` | 读取 OBJ、glTF/GLB 与 FBX 模型并将其编译为游戏模型文件。 |
| `hp-shader` | 着色器编辑器引擎：节点图（`.hpshader` JSON）、节点目录、CPU 求值、预设，以及将输出写入 VTF 与 VMT。不包含 UI 代码。 |

<a id="geometry-content-and-compiling"></a>
### 几何、内容与编译

| Crate | 职责 |
|---|---|
| `hp-geom` | 笔刷几何：平面、多边形、纹理数学计算、CSG、基本图元、拾取、置换。 |
| `hp-fs` | 游戏文件系统与资源索引：游戏检测、`gameinfo.txt`、VPK、附加组件、创意工坊、`mount.cfg` 以及自定义纹理目录。 |
| `hp-light` | 供编译器、烘焙预览与编辑器预览光源共用的光照辅助库（光源解析、`.rad` 文件、光线层次结构）。 |
| `hp-bspc` | 地图编译器：从零编写的 VMF 到 BSP 编译器，遵循 Valve 的 VBSP 流程，并包含可见性计算与光照计算。 |
| `hp-compile` | 编译管线：运行 `hammerpro --bspc` 与 `--rad`，打包自定义内容，复制地图并启动游戏，同时实时输出日志流。 |
| `hp-decompile` | 参考 BSPSource 的思路，从已编译的 BSP 重建可编辑的地图。 |

<a id="editor-core-and-application-services"></a>
### 编辑器核心与应用服务

| Crate | 职责 |
|---|---|
| `hp-editor` | 编辑核心：文档、选择、撤销/重做、编辑操作、拾取。不包含 UI 或 GPU 代码。 |
| `hp-render` | GPU 渲染器（wgpu）：3D 与 2D 视图、合批渲染、叠加层渲染。 |
| `hp-app` | 共享应用核心：状态、设置、操作（Action）、国际化（i18n）、主题、视图数学计算、工具接口以及功能包的扩展点。 |
| `hp-assets` | 资源系统：后台挂载游戏内容与 FGD、流式加载材质、模型与精灵（Sprite），以及渲染器的场景同步。 |
| `hp-mcp` | 窗口内置的 MCP 服务器、`--mcp` stdio 桥接器与 AI 应用安装器（参见 [MCP.md](../../MCP.md)）。 |
| `hp-discord` | 通过本地 Discord IPC 协议实现的 Discord Rich Presence 状态显示。 |
| `hp-update` | 自动更新：GitHub 发布版本检查、下载（WinHTTP）、ZIP 读取器以及替换程序本体的辅助程序（参见 [更新](../features/updates.md)）。 |

<a id="user-interface-and-tools"></a>
### 用户界面与工具

| Crate | 职责 |
|---|---|
| `hp-ui-shell` | 菜单栏、工具栏、工具面板、状态栏、控制台、提示通知（Toast）、设置窗口、命令面板、快捷键与“关于”对话框、首次运行向导。 |
| `hp-ui-viewports` | 2x2 视图：布局、分隔条、相机导航、渲染、向各工具路由输入、右键菜单、拖放操作。 |
| `hp-ui-textures` | 纹理浏览器、纹理应用工具（面编辑）、查找和替换纹理、材质（VMT）编辑器、图像导入、着色器编辑器窗口。 |
| `hp-ui-entities` | 实体属性（智能编辑、标志、I/O、键值）、类选择器、模型浏览器、查找实体、实体报告、地图属性。 |
| `hp-ui-mapping` | 可见组、大纲视图、带实时日志的编译窗口、检查问题、变换、选择性粘贴、转到 ID、地图信息、点文件。 |
| `hp-ui-lab` | 大型功能模块：逻辑视图、导航网格显示、打开已编译地图、粒子预览、地图对比。 |
| `hp-tools-select` | 选择工具（点选与框选、控制柄、克隆拖拽、3D 操纵器、微调）与相机工具。 |
| `hp-tools-create` | 创建工具：方块（基本图元）、实体、多边形、曲线、道路、路径、裁剪、贴花、覆盖层、隔离区、撒布。 |
| `hp-tools-mesh` | 顶点工具与置换工具。 |
| `hammerpro` | 主应用程序（eframe/egui）：功能包装配、操作分发、MCP 工具、脚本、命令行处理、崩溃处理。 |

<a id="dependency-direction"></a>
## 依赖方向

依赖关系始终沿以下层级列表向下指向，绝不反向依赖（在 UI 层内部，`hp-ui-lab` 还会使用 `hp-ui-viewports`）：

```
hammerpro                      主应用程序，依赖下方所有层
hp-ui-*, hp-tools-*            UI 与工具
hp-assets                      资源流式加载
hp-app                         共享状态、设置、操作、i18n
hp-editor, hp-render           编辑核心、渲染器
hp-bspc, hp-decompile          编译器、反编译器
hp-light, hp-compile           光照辅助库、编译管线
hp-fs, hp-geom                 游戏文件系统、笔刷几何
hp-vmf, hp-vmt                 基于 hp-kv 构建的格式库
hp-kv, hp-bsp, hp-vpk, hp-gma, hp-vtf, hp-mdl, hp-fgd, hp-nav, hp-pcf, hp-meshio
hp-discord, hp-mcp, hp-update  独立模块（无内部依赖）
```

部分具体依赖边示例：

```
hp-kv <- hp-vmf <- hp-geom <- hp-editor <- hp-app <- hp-ui-*, hp-tools-* <- hammerpro
hp-kv, hp-vpk, hp-gma, hp-vtf, hp-vmt, hp-mdl, hp-bsp <- hp-fs <- hp-light <- hp-bspc
hp-bsp, hp-kv <- hp-compile
hp-vmf, hp-geom, hp-bsp <- hp-decompile <- hp-ui-lab
hp-discord <- hp-ui-shell
```

基础库在遇到错误输入时会返回错误而绝不触发 panic；耗时操作在工作线程上运行并通过通道（channel）回报结果，从而保持 UI 线程流畅不阻塞。

<a id="adding-a-feature"></a>
## 添加新功能

功能包通过接入 `hp-app` 的共享注册表（操作、设置、菜单、设置页面、状态栏分段、叠加层、附属数据）来扩展功能，而无需直接修改核心代码。参见 [扩展 Hammer Pro](extending.md)。

<a id="related-pages"></a>
## 相关页面

- [ARCHITECTURE.md](../../ARCHITECTURE.md)（完整开发者文档，英文）
- [从源码构建](building.md)
- [参与贡献](contributing.md)
- [扩展 Hammer Pro](extending.md)

---
[返回文档目录](../README.md)
