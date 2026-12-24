[文档](../README.md) > 功能特性 > 细节道具预览 | [English](../../en/features/detail-props-preview.md) | [Français](../../fr/features/detail-props-preview.md) | [Русский](../../ru/features/detail-props-preview.md)

<a id="detail-props-preview"></a>
# 细节道具预览

带有 `%detailtype` 键的材质（例如 Garry's Mod 中的草地纹理等）在地图编译时会生成细节对象：草丛精灵图（Sprite）和小型模型。此预览功能会在你编辑时直接将这些相同的对象散布显示在 3D 视图中，因此无需编译即可看到每种纹理上的草丛效果。

<a id="turning-it-on"></a>
## 开启方式

- 工具栏中的**细节道具预览（草丛）**按钮（树叶图标），位于雾效按钮旁边。
- **设置 > 渲染 > 细节道具预览（草丛）**，对应设置项 `render.detail_preview`（默认关闭）。
- 执行 `toggle_detail_preview` 操作，或调用 MCP 工具 `detail_preview` 并传入 `enabled` 为 `true` 或 `false`。不带参数调用 `detail_preview` 时仅报告当前状态。

<a id="what-is-drawn"></a>
## 绘制内容

- 当地图所使用的 `detail.vbsp` 中定义了对应名称的分组时，所有材质带有 `%detailtype` 的置换表面以及笔刷面（世界笔刷和 `func_detail`）都会进行绘制。该文件优先使用 `worldspawn`（地图属性）中的 `detailvbsp` 属性，其次使用 `detail.vbsp`，若均未指定则使用游戏内容中的 `scripts/detail.vbsp`。
- 放置规则与 VBSP 一致：包括分组在单位表面积上的密度、置换表面上绘制的顶点 Alpha（根据各分组的 `alpha` 值在分组间选择）、与表面坡度对比的 `minAngle` 和 `maxAngle`、`upright` 朝向以及 `amount` 权重。同一表面每次都会生成完全相同的对象。
- 精灵条目（Sprite）会作为公告板，根据其矩形区域、`spritesize` 和 `spriterandomscale` 从 `worldspawn` 的 `detailmaterial` 精灵图集（默认为 `detail/detailsprites`）中裁剪生成；`sprite_shape` 为 `cross` 和 `tri` 时分别绘制为两个或三个交叉的四边形；`sway` 会使精灵顶部随时间摆动（受**材质动画**选项控制）；`detailOrientation` 也会按规则生效。模型条目则会直接作为模型进行绘制。
- 仅填充 3D 相机周围的表面，按由近及远的顺序生成，最远达到游戏的视距上限（1200 单位并在最后 400 单位淡出，或遵循 `env_detail_controller` 中的 `fademindist` 与 `fademaxdist`），上限为 60000 个精灵和 1500 个模型。对象每帧仅针对少数几个表面生成，以保持相机操作流畅，并采用实例化渲染绘制。
- 玩家视图会绘制已编译地图中的细节道具，并隐藏此预览。

<a id="reading-the-state"></a>
## 读取状态

MCP 工具 `detail_preview` 会返回读取的文件路径及其包含的类型数量、精灵材质、使用 `%detailtype` 的表面数量、处于视距范围内的表面数量、精灵和模型计数、是否因数量上限而被裁剪，以及每个材质所指定的细节类型（当文件中不存在该分组时，`known` 为 `false`）。

<a id="same-as-the-compile"></a>
## 与编译结果保持一致

此预览功能与 Hammer Pro 编译器运行完全相同的放置代码，逐个道具精确匹配。与 Valve VBSP 一样，编译过程会按编译后的面生成细节道具：被其他笔刷和 BSP 切割后的笔刷面会分成若干块，每一块都以面的 ID 作为随机种子，按编译面的顺序依次生成，且精灵的随机缩放状态会从一个面延续到下一个面。因此，每次编辑后不久，预览功能就会像编译时一样精确分割这些面（使用你将用于编译的相同选项：编译窗口中的 BSP 选项与附加参数、当前激活的专家配置文件、目标游戏、是否编译隐藏对象以及隔离区设置；在后台线程执行，并在这些设置发生变化时重新计算），然后按相同顺序在相同的面片上放置道具。在分割完成之前，笔刷面会先按完整表面显示；一旦预览结果与编译一致，MCP 工具便会报告 `exact` 为 `true`。如果使用的是外部编译器（Valve VBSP 或在编译器设置中选择的其他编译器），由于外部编译器会自行切割面，因此预览结果会非常接近，但 `exact` 会为 `false`。

<a id="choosing-where-grass-grows"></a>
## 选择草丛生长的位置

- 绘制置换 Alpha：在混合材质上，Alpha 值会像 VBSP 中一样根据 `alpha` 阈值来选择对应的细节分组。在**细节 Alpha** 模式下使用[植被工具](foliage-tool.md)可以实时更新预览，使用置换工具的 Alpha 笔刷也是如此。
- 为单个面指定独立类型：在**按面设置细节**模式下使用植被工具，或调用 MCP 工具 `set_face_detail_type`，可以为面指定 `detail.vbsp` 中的某个分组或设为 `none`（不在该面上生成细节道具），从而覆盖材质本身的 `%detailtype`。该设置会以面的键 `hp_detailtype` 保存，编译器和此预览都会遵循该键值，而原版 Hammer 会忽略它。

<a id="checking-without-drawing"></a>
## 无需绘制即可检查

- `preview_detail_props` 可以针对整张地图、部分固体或指定区域，计算编译时将生成的内容（对象、精灵、模型，按类型与按表面统计，是否超过 65535 上限，以及采样位置）。
- `list_detail_types` 会列出 `detail.vbsp` 中的所有分组及其条目、使用各类型的材质，以及设置了独立细节类型的面。

另请参阅[渲染模式与显示选项](render-modes-display.md)、[按材质散布](scatter-by-material.md)。
