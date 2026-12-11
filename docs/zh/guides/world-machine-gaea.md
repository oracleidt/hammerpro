[文档](../README.md) > 指南 > World Machine 与 Gaea | [English](../../en/guides/world-machine-gaea.md) | [Français](../../fr/guides/world-machine-gaea.md) | [Русский](../../ru/guides/world-machine-gaea.md)

<a id="world-machine-and-gaea-heightmaps-and-blend-masks"></a>
# World Machine 与 Gaea：高度图与混合遮罩

本指南介绍如何将在 World Machine 或 Gaea 中制作的地形以完整的高度精度及纹理图层导入 Source 地图，以及如何导出回地形工具。每一步也均有对应的 MCP 工具（括号内为工具名称）。

<a id="1-export-from-the-terrain-tool"></a>
## 1. 从地形工具导出

- **高度。** 导出 32 位浮点高度图：在 World Machine 中选择 R32（`.r32`，原始浮点）或 EXR，在 Gaea 中选择 EXR 或 R32。16 位 PNG 或 RAW（`.r16`）同样可用（65536 级精度）。避免使用 8 位图像，否则会出现明显的阶梯状断层。
- **尺寸。** 优先使用 2^n+1 像素（513、1025、2049）：这样边缘像素刚好落在地形边界上，**每像素一个顶点**（One vertex per pixel）无需重采样即可直接使用。1024 或 2048 的导出尺寸也可以工作：如果您的工具将像素视为区域，请选择 **像素网格 > 居中**（Pixel grid > Center）。
- **分块构建（Tiled builds）。** World Machine 中 2^n+1 像素的分块会共享边缘像素。请将它们保留为独立文件：Hammer Pro 会自动拼接。
- **图层。** 将纹理图层导出为泼溅图（splat map，一张 RGBA 图像，每个通道对应一个图层），或为每个图层导出单独的灰度遮罩，格式为 8 位或 16 位 PNG、TIFF 或 EXR，且尺寸与范围需与高度图一致。

<a id="2-import-the-heights"></a>
## 2. 导入高度

打开 **文件 > 导入 > 导入高度图...**（`import_heightmap`）：

1. **高度图（Heightmap）**：选择 `.r32` 或 `.exr` 文件。对于未指定尺寸的 `.r32` 文件，系统会根据文件大小自动推算尺寸（正方形）。对于分块构建，请改为打开 **分块导出（Tiled export）** 并点击 **添加分块...（Add tiles...）**。
2. **像素值（Pixel values）**：如果文件中保存的是真实高度，请选择 **绝对值（Absolute）**。**每值单位数（Units per value）**：若高度已采用 Source 单位则设为 1，若为米则设为 52.49（1 单位约等于 1.905 厘米）。若选择 **拉伸（Stretch）**，最低值和最高值则会分别映射到 **最低高度（Lowest height）** 和 **最高高度（Highest height）**。
3. **尺寸 X（Size X）** 与 **尺寸 Y（Size Y）**：地形的尺寸（单位：Source 单位）。将 **每像素一个顶点（One vertex per pixel）** 与 **分块细分等级（Tile power）** 4 配合使用，可将 1025 x 1025 的图像转换为 64 x 64 个分块，实现每像素对应一个顶点。若顶点数更少，双三次采样（bicubic sampling）也能保持地形形状平滑。
4. **材质（Material）**：选择混合材质：双纹理使用 `WorldVertexTransition`，四纹理使用 `Lightmapped_4WayBlend`。
5. **导入（Import）**。通知栏会显示实际使用的高度范围。生成地形只占一次撤销步骤，且其所有分块均处于选中状态。

<a id="3-import-the-texture-layers"></a>
## 3. 导入纹理图层

在新建分块仍保持选中的情况下，打开 **文件 > 导入 > 导入混合遮罩...**（`import_blend_masks`）：

1. **文件 1（File 1）**：选择泼溅图（或点击 **添加文件（Add a file）** 为每个图层分别指定遮罩）。
2. **与高度图范围相同（Same extent as the heightmap）**：勾选后遮罩会与地形精确对齐（MCP：传入 `import_heightmap` 返回的 `size_x`、`size_y`、`origin` 以及设为 false 的 `centered`）。
3. **写入目标（Write to）**：**自动（Auto）** 会将 4 向混合行数据写入 `Lightmapped_4WayBlend` 面，并将 Alpha 值写入其他面。
4. 映射通道：对于 `Lightmapped_4WayBlend` 材质的四个图层，可分配 **纹理 1（Texture 1）** 到 **纹理 4（Texture 4）**（例如将基础图层设为 **其余部分（1 减去其他图层）**）；对于 `WorldVertexTransition` 材质，则设置 **Alpha：通道（Alpha: Channel）**（白色显示 `$basetexture2`）。可通过 **反转（Invert）** 和 **色阶（Levels）** 调整单个通道。
5. 对于泼溅图，保留 **归一化为总和 1（Normalize to a sum of 1）** 和 **覆盖率（Coverage）**：这样每种纹理在游戏内都能按其比例覆盖。
6. 开启 **在 3D 视图中预览（Preview in the 3D views）** 即可在光照（Lit）或烘焙（Baked）视图中实时查看混合效果，然后点击 **应用（Apply）**（占一次撤销步骤）。

<a id="4-check-and-compile"></a>
## 4. 检查与编译

- 光照（Lit）与烘焙（Baked）视图会像游戏中一样绘制混合效果。您可以使用[置换工具](../features/displacement-tool.md)在其上继续绘制（**绘制 Alpha**、4 向纹理按钮）。
- 按常规流程编译：Alpha 数据会写入置换顶点，4 向混合行数据会写入置换多重混合数据块（multiblend lump），Garry's Mod、Source 2013 和 CS:GO 均支持读取该数据。

<a id="5-back-to-the-terrain-tool"></a>
## 5. 导回地形工具

- **文件 > 导出 > 导出高度图...**（`export_heightmap`）配合 `.r32` 或 `.exr` 文件会按每顶点一像素写出真实高度（数值模式选 **自动（Auto）** 或 **绝对值（Absolute）**）。
- **文件 > 导出 > 导出混合遮罩...**（`export_blend_masks`）会在同一像素网格上将图层导出为 16 位 RGBA PNG、浮点 EXR、Alpha 图像或每种纹理一张灰度图。
- 在 World Machine 或 Gaea 中加载这些文件进行编辑，再使用相同设置重新导入：往返流程可精确保留浮点高度，并将混合权重保留在 VMF 的 6 位小数精度范围内。

<a id="see-also"></a>
## 另请参阅

- [地形](../features/terrain.md)：导入与导出窗口的所有选项说明。
- [雕刻置换](sculpt-displacements.md)：手工绘制与雕刻置换表面。
- [MCP 工具参考](../../MCP.md)。
