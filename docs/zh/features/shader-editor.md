[文档](../README.md) > 功能 > 着色器编辑器 | [English](../../en/features/shader-editor.md) | [Français](../../fr/features/shader-editor.md) | [Русский](../../ru/features/shader-editor.md)

<a id="shader-editor"></a>
# 着色器编辑器

**着色器编辑器**是一个基于节点的图像与材质编辑器，设计理念类似于 s&box 的 Shader Graph。你可以通过连线将节点连接起来：图像、噪波、模糊、颜色渐变、由高度图生成的法线贴图……结果会实时显示在预览中。当效果满意时，点击**写入纹理**即可将其作为 VTF 文件和材质的 VMT 写入自定义纹理文件夹，其转换流程与[图像导入](custom-texture-folders.md)相同。

所有计算均在 CPU 上完成：编辑时采用较小的预览尺寸，写入文件时采用完整尺寸，因此不需要特殊的显卡特性。

<a id="opening-it"></a>
## 打开方式

- **工具 > 内容与编辑器 > 着色器编辑器...**（操作 `shader_editor`，也可在命令面板 `Ctrl+P` 中找到）：打开窗口并加载你上次编辑的图表，或打开一个空图表。
- **导入图像**窗口 > **着色器编辑器...**：针对列表中的第一张图像打开编辑器。如果存在与图像同名的图表文件（例如 `brick.png` 旁边的 `brick.hpshader`），则会直接打开该图表。
- [纹理浏览器](texture-browser.md)：右键单击缩略图 > **在着色器编辑器中编辑**。通过编辑器启用**将图表保存在纹理旁边**所写入的材质，会重新打开其自身的图表；其他任何材质则会以其基础纹理作为纹理节点打开。
- MCP：`open_shader_editor`。

该窗口可以像任何对话框一样调整大小和移动。关闭窗口后，你的图表会保留在内存中，直到关闭 Hammer Pro；随时可以从菜单重新打开。

<a id="the-window"></a>
## 窗口界面

| 区域 | 内容 |
|---|---|
| 工具栏 | **新建**（预设）、**打开...**、**保存**、**另存为...**、**撤销**、**重做**、**添加节点**、**适应视图**、**重新加载图像**、缩放比例，以及**节点预览**开关。 |
| 画布（左侧） | 图表区域：节点与连线。 |
| 侧边栏（右侧） | **预览**、**节点**（所选节点的参数）、**写入游戏**，以及出现问题时显示的**问题**面板。 |

<a id="working-in-the-canvas"></a>
### 画布操作

| 操作 | 功能 |
|---|---|
| 鼠标滚轮 | 以指针为中心缩放（25% 至 250%）。 |
| 在背景上按住中键或右键拖动 | 平移画布。 |
| 在背景上右键单击、双击或按 `空格` | 在指针位置打开节点库。 |
| 在背景上按住左键拖动 | 框选（按住 `Shift` 或 `Ctrl` 可加选）。 |
| 单击节点 | 选中节点（按住 `Shift` 或 `Ctrl` 可切换选中状态）。其参数会显示在**节点**部分。 |
| 拖动节点 | 移动节点（连同其他已选节点一起移动）。松开鼠标时位置会对齐到 8 单位网格。 |
| 从一个引脚拖动到另一个引脚 | 创建连线。一个输出可以连接到多个输入；一个输入只能接收一条连线。不允许形成循环。 |
| 从已连接的输入引脚拖动 | 拿起该连线：拖放到另一个输入引脚上可移动连线，拖放到背景上可删除连线。 |
| 从输出引脚拖出连线并放到背景上 | 打开节点库；你选择的节点会自动连接到该输出。 |
| 单击连线，然后按 `Del` | 删除该连线。 |
| `Del` 或 `退格` | 删除所选节点。 |
| `Ctrl+A` | 全选节点。 |
| `Ctrl+C`、`Ctrl+V`、`Ctrl+D` | 复制、粘贴和复制创建所选节点及其之间的连线。 |
| `F` | 框显整个图表（与**适应视图**相同）。 |
| `Ctrl+Z`、`Ctrl+Y`（或 `Ctrl+Shift+Z`） | 撤销与重做（最多 100 步；一次拖动或滑块移动算作一步）。 |
| 双击节点，或右键单击 > **预览此节点** | 在预览窗口中显示该节点，而不是最终输出。 |
| 右键单击节点 | **预览此节点**、**复制创建**、**断开连接**、**删除**。 |

节点标题栏中的彩色圆点表示存在问题（红色：错误，橙色：警告）；将鼠标悬停在上面或查看**问题**列表即可了解详情。白色圆环表示当前预览显示的是该节点。引脚颜色含义：橙色代表颜色，绿色代表数值，蓝色代表坐标。任意引脚之间都可以互相连接：数值会转换为灰度颜色，而作为数值读取的颜色会取其亮度值。

<a id="the-node-library"></a>
### 节点库

按 `空格`、右键单击或双击背景即可打开节点库。输入文字可按名称、ID 或分类进行搜索（使用 `上`、`下`、`Enter` 选择，`Esc` 关闭）。节点按分类分组显示。

<a id="preview"></a>
### 预览

**预览**部分显示最终输出（第一个**输出**节点）或你选择的节点。其旁边包含：显示的通道（棋盘格背景上的**颜色与 Alpha**、**仅颜色**、**Alpha**、**红**、**绿**、**蓝**）、用于检查纹理平铺接缝效果的 1x1、2x2 或 3x3 平铺模式，以及预览分辨率（长边 128、256 或 512 像素）。图像下方的一行文字会显示尺寸以及上次计算的耗时。

预览在后台线程上计算。拖动时分辨率会暂时降至 128 像素；它绝不会阻塞编辑器，且过时的计算会被自动中止。**节点预览**会在每个节点内显示一个小缩略图（输出节点会显示接入其中的内容）；对于非常庞大的图表，建议将其关闭。

<a id="nodes"></a>
## 节点

所有节点均基于每像素四个通道进行运算（红、绿、蓝、Alpha，标称范围为 0 到 1）。数学节点对颜色通道进行运算，并保留其第一个输入的 Alpha 通道。未连接的输入会使用默认值，你可以在**节点**部分中修改（点击**重置**按钮可恢复默认值）。未连接的坐标输入会使用图像的 UV 坐标。输入端与参数的名称均与界面中的一致。

<a id="input"></a>
### 输入

| 节点 | 输入 | 参数 | 功能 |
|---|---|---|---|
| Texture | UV | Image、Wrap（Repeat、Clamp、Mirror）、Filter（Linear、Nearest） | 读取图像：可以是文件路径（绝对路径，或相对于图表文件或地图的路径），也可以是游戏纹理名称（例如 `brick/brickwall001a`）。输出 RGBA 以及 R、G、B、A。较大的图像会使用多级渐远纹理 (Mipmap) 采样，因此平铺时依然清晰干净。 |
| Color | | Color | 带有 Alpha 的常量颜色。 |
| Number | | Value | 常量数值。 |
| Vector 2、Vector 3 | | Value 或 X、Y、Z | 常量向量。 |
| UV | | | 图像的坐标，横向与纵向均为 0 到 1。 |

<a id="coordinates"></a>
### 坐标

| 节点 | 输入 | 参数 | 功能 |
|---|---|---|---|
| Tiling and offset | UV | Tiling、Offset | 重复并平移坐标。 |
| Rotate UV | UV | Angle、Pivot | 旋转坐标。 |
| Warp UV | UV、Map | Strength | 根据贴图的红、绿通道偏移坐标（0.5 表示无偏移），实现扭曲效果。 |

<a id="math"></a>
### 数学

| 节点 | 输入 | 参数 | 功能 |
|---|---|---|---|
| Add、Subtract、Multiply、Divide | A、B | | 四则运算（除以 0 结果为 0）。 |
| Minimum、Maximum | A、B | | 取较小值或较大值。 |
| Lerp | A、B、T | | 混合：T 为 0 时输出 A，T 为 1 时输出 B。 |
| Clamp | Value、Min、Max | | 将数值限制在指定范围内。 |
| Saturate | Color | | 将数值限制在 0 到 1 之间。 |
| Power | Value、Exponent | | 计算幂次方。 |
| Absolute、One minus | Color | | 取绝对值；1 减去该值。 |
| Remap | Color | Input min and max、Output min and max | 将一个数值范围映射到另一个范围。 |
| Smoothstep | Color | Edge 0、Edge 1 | 在两个边界值之间进行平滑阶梯插值。 |

<a id="color"></a>
### 颜色

| 节点 | 输入 | 参数 | 功能 |
|---|---|---|---|
| Invert | Color | Invert alpha | 反转颜色（除非指定反相 Alpha，否则保留 Alpha）。 |
| Brightness and contrast | Color | Brightness、Contrast | |
| Hue, saturation, value | Color | Hue (degrees)、Saturation、Value | |
| Tint | Color、Tint | Amount | 乘以一个着色颜色。 |
| Grayscale | Color | Mode（Luminance、Average、Lightness）、Amount | |
| Posterize | Color | Levels | 减少色调层次。 |
| Levels | Color | Black point、White point、Gamma | |
| Threshold | Value | Threshold、Softness | 根据亮度生成黑白图像。 |
| Color ramp | Value | Ramp、Mode（Linear、Steps） | 为每个亮度值指定一种颜色。渐变条支持 2 到 16 个色标，每个色标包含位置和颜色（**添加色标**，点击叉号可移除一个色标）。 |
| Blend | Base、Layer、Opacity | Mode | Normal、Multiply、Screen、Overlay、Soft light、Hard light、Add、Subtract、Difference、Darken、Lighten、Color dodge、Color burn、Exclusion。图层的 Alpha 也会参与混合计算。 |

<a id="filters"></a>
### 滤镜

半径值均以 1024 像素图像为基准，并随尺寸按比例缩放，因此预览效果与写入的纹理一致。

| 节点 | 输入 | 参数 | 功能 |
|---|---|---|---|
| Blur | Color | Radius | 类似高斯的模糊，会在边缘处环绕采样，从而保持无缝平铺。 |
| Sharpen | Color | Amount、Radius | |
| Edge detect | Color | Strength、Radius | 检测亮度边缘。 |
| Height to normal | Value | Strength、Format（DirectX (Source)、OpenGL） | 从高度图生成法线贴图。Source 引擎使用 DirectX 规范（绿色通道朝下），这也是默认选项。 |
| Normal strength | Normal | Strength | 增强或减弱凹凸起伏感。 |
| Pixelate | Color | Cells X、Cells Y | 生成大块方形像素效果。 |
| Make seamless | Color | Width | 将图像与其偏移半个周期的副本混合，使其平铺时没有接缝。 |

<a id="procedural"></a>
### 程序化生成

| 节点 | 输入 | 参数 | 功能 |
|---|---|---|---|
| Noise | UV | Type（Perlin、Simplex、Voronoi、White noise）、Scale、Octaves、Lacunarity、Gain、Seed、Voronoi output（Distance、Edges、Cells）、Jitter | Perlin、Voronoi 和白噪波均可精确平铺；Simplex 也经过了平铺处理。Scale 表示图像横向包含的单元格数量。 |
| Checker | UV | Tiles X、Tiles Y、Color A、Color B | 棋盘格图案；同时输出颜色和 0/1 遮罩。 |
| Gradient | UV | Type（Linear、Radial、Angular、Diamond）、Angle | 0 到 1 的渐变。 |

<a id="channels"></a>
### 通道

| 节点 | 输入 | 功能 |
|---|---|---|
| Split channels | Color | 将 R、G、B、A 作为数值输出。 |
| Merge channels | R、G、B、A | 构建一个颜色（例如将三个遮罩打包到同一张纹理中）。 |
| Set alpha | Color、Alpha | 替换 Alpha 通道。 |

<a id="output"></a>
### 输出

每个要写入的文件对应添加一个**输出**节点。输入端包括：**Color**（红、绿、蓝）和 **Alpha**（如果 Alpha 未连接任何节点，则使用 Color 的 Alpha 通道）。参数：

| 参数 | 作用 | 默认值 |
|---|---|---|
| **Writes** | 文件类型：**基础纹理**（`$basetexture`）、**法线贴图**（`$bumpmap`，写入时带有法线贴图标志以及法线感知的 Mipmap 过滤器）、**反射遮罩**（`$envmapmask`，同时会添加 `$envmap env_cubemap`）、**自发光遮罩**（`$selfillum 1` 与 `$selfillummask`）、**其他文件**（仅写入 VTF）。 | 基础纹理 |
| **File suffix** | 附加到名称末尾。留空时使用各类型的默认后缀：无后缀、`_normal`、`_envmask`、`_illum`、`_custom`。 | 空 |
| **Format** | **自动**（不透明时为 DXT1，否则为 DXT5；法线贴图以未压缩格式写入）、**DXT1**、**DXT5**、**BGRA8888**、**BGR888**。 | 自动 |
| **Mipmaps** | 写入多级渐远纹理 (Mipmap)。 | 开启 |
| **Clamp edges** | 设置 clamp S 和 T 标志（用于精灵和贴花）。 | 关闭 |

两个输出节点不能写入同一个文件：否则会在**问题**中显示为错误。

<a id="writing-to-the-game"></a>
## 写入游戏

**写入游戏**部分：

| 选项 | 作用 | 默认值 |
|---|---|---|
| **目标路径** | 接收文件的自定义纹理文件夹（参见[自定义纹理文件夹](custom-texture-folders.md)）。 | 第一个文件夹 |
| **名称** | 纹理名称：仅允许字母、数字、`_` 和 `-`（其他字符会转换为 `_`）。 | 图像名称 |
| **尺寸** | **自动**（取图表中第一张图像的尺寸，若无图像则为 512），或长边 64 至 2048 像素。VTF 边长会取整为 2 的幂次。 | 自动 |
| **表面属性** | VMT 的 `$surfaceprop` 参数。 | **无** |
| **覆盖现有文件** | 替换已存在的文件（否则会拒绝写入）。 | 关闭 |
| **将图表保存在纹理旁边** | 同时在同一文件夹中写入 `name.hpshader`，以便之后从纹理浏览器打开该材质时能还原其图表。 | 开启 |
| **写入纹理** | 在后台线程按完整尺寸计算并写入文件。 | |

选项下方的列表会显示将要写入的 VTF 文件。系统会为**基础纹理**输出生成 VMT：使用 `LightmappedGeneric` 着色器、`$basetexture`，当 Alpha 仅包含完全不透明或完全透明时添加 `$alphatest 1`，包含半透明时则添加 `$translucent 1`（与[图像导入](custom-texture-folders.md)相同）；如果存在对应输出，还会添加 `$bumpmap`、`$envmapmask` 和 `$selfillummask`。如果没有基础纹理输出，则仅写入 VTF 文件。写入成功后，该材质会自动成为纹理浏览器的当前材质。

保存在纹理旁边的图表是体积很小的 JSON 文件。它们不会被打包进 BSP，但如果某个工具将整个自定义文件夹复制到创意工坊附加组件中，可能会拒绝不认识的文件；对于这类文件夹，请关闭该选项或将 `.hpshader` 文件移至别处。

<a id="saving-and-loading-graphs"></a>
## 保存和加载图表

图表是 `.hpshader` 文件，采用纯 JSON 格式（格式版本 1）：包含节点及其参数、位置以及连线信息。**另存为...**可选择保存位置（项目文件夹、纹理旁边或任意位置）；**保存**则会直接保存更改。位于图表所在文件夹内部的图像路径会以相对路径保存，因此图表和其图像可以一起移动。**打开...**用于加载图表；损坏的文件会尽可能修复（未知节点、损坏的连线和循环会被丢弃并在控制台中列出），非图表文件则会被拒绝加载。

当存在未保存的更改时，窗口标题会显示文件名和 `*`。
<a id="presets"></a>
## 预设

**新建 (New)** 列出了起始节点图（如果当前节点图已有图像，它们会沿用该图像）：

| 预设 | 生成内容 |
|---|---|
| Image to base texture | 单个 Texture 节点直接连接到基础纹理输出。 |
| Tint | Texture、Tint 与输出。 |
| Normal map from height | 一张基础纹理，以及根据模糊后的亮度计算出的法线贴图。 |
| Tile blend | 通过噪点遮罩将图像与其旋转、偏移并重新调色后的副本混合，用于打破平铺重复感。 |
| Seamless tile | Texture、Make seamless 与输出。 |
| Color grade | 色相与饱和度、亮度与对比度、色阶。 |
| Grunge | 将噪点与 Voronoi 噪点通过颜色渐变映射后叠加到图像上。 |
| Material set | 从单张图像生成基础纹理、法线贴图和反射遮罩。 |
| Empty graph | 空节点图（不包含任何节点）。 |

选择预设会替换当前节点图；使用**撤销 (Undo)** 可恢复原来的节点图。

<a id="limits-and-robustness"></a>
## 限制与健壮性

- 每个节点图最多包含 512 个节点和 2048 条连线；导出图像的长边最大为 2048 像素。
- 缺失或无法读取的图像会在对应节点上显示警告并按灰色处理；未连接的输入端口会使用默认值；如果存在环路，系统会在闭合环路的连线处切断并报告问题。节点图在任何情况下都不会中断求值。
- 与大多数图像编辑器一样，颜色会直接按图像中存储的数值进行混合（不进行 Gamma 转换）。

<a id="tips"></a>
## 实用技巧

- 将 **Height to normal** 节点连接到略微模糊的灰度纹理副本上；提高 **Strength**，直到在 3x3 平铺预览中能清楚看到凹凸立体感。
- 在混合之前，可先对 **Noise** 节点使用**预览此节点 (Preview this node)** 来调整参数。
- 编辑过程中可将长边保持在 256 像素以加快预览，最后再使用 2x2 平铺检查最终效果。
- 使用 **Merge channels** 将类似粗糙度的遮罩写入基础纹理的 Alpha 通道：系统会自动选择 DXT5 格式。

<a id="for-ai-assistants"></a>
## AI 助手集成

该编辑器完全支持通过 [MCP](../../MCP.md) 访问：`list_shader_nodes`、`list_shader_presets`、`create_shader_graph`、`read_shader_graph`、`edit_shader_graph`、`validate_shader_graph`、`render_shader_graph`（返回渲染图像）、`bake_shader_graph` 以及 `open_shader_editor`。`live: true` 可直接作用于当前窗口中打开的节点图。MCP 仅会从地图目录和自定义纹理目录读取图像与节点图。

<a id="faq"></a>
## 常见问题

**预览显示为灰色。** Texture 节点未指定图像或无法加载该图像：请查看节点上的橙色圆点提示以及**问题 (Problems)** 列表。相对路径会在节点图文件所在目录和地图所在目录中查找。

**为什么法线贴图是平的？** 请提高 **Strength** 参数，或检查高度输入是否为常量。

**它能替代 VTFEdit 或 Photoshop 吗？** 不能：它主要用于程序化纹理变体和快速纹理处理，并导出标准的 VTF 和 VMT 文件。
