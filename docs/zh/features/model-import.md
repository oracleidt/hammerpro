[文档](../README.md) > 功能 > 模型导入 | [English](../../en/features/model-import.md) | [Français](../../fr/features/model-import.md) | [Русский](../../ru/features/model-import.md)

<a id="model-import"></a>
# 模型导入

模型导入可将 3D 模型文件 (FBX、OBJ、glTF 或 GLB) 直接转换为 Garry's Mod 道具，无需使用 Crowbar 或 Valve 的编译器：Hammer Pro 会将其纹理转换为 VTF 和 VMT，使用内置编译器编译模型，然后将其设为新道具的模型，并可在相机前方放置一个该模型的道具。

<a id="opening-it"></a>
## 打开方式

- **文件 > 导入 > 导入模型 (FBX, OBJ, glTF)...** 会打开文件对话框 (筛选器为“3D 模型”：`.fbx`、`.obj`、`.gltf`、`.glb`)。
- [模型浏览器](model-browser.md)中的 **+** 按钮具有相同功能。其 **++** 按钮会打开[批量导入](#batch-import)。
- **文件 > 导入 > 批量导入模型...** 可一次转换多个文件。
- 将 `.fbx`、`.obj`、`.gltf` 或 `.glb` 文件拖放到 Hammer Pro 窗口上。每次仅限导入一个模型：在导入进行期间进行第二次拖放将被拒绝并显示提示消息。一次拖放多个模型文件则会改用这些文件打开[批量导入](#batch-import)。
- `--script` 脚本文件提供 `import_model PATH`、`import_model_now PATH` (使用默认选项导入) 以及 `import_model_scaled SCALE PATH` (参见[脚本命令](../reference/script-commands.md))。

文件会在后台读取 (“正在读取...”)，随后**导入模型**窗口会显示相关选项。

<a id="supported-files"></a>
## 支持的文件

| 格式 | 读取内容 |
|---|---|
| Wavefront OBJ (`.obj` 及其 `.mtl`) | 网格与材质。没有法线的面会按平滑组获得平滑法线 (`s off` 为平面着色)；当文件没有平滑组时，会在不太尖锐的边之间生成平滑法线。 |
| glTF 2.0 (`.gltf`、`.glb`) | 默认场景中的网格及其节点变换 (蒙皮网格处于绑定姿势)；材质 (基础颜色纹理及其纹理坐标集与 `KHR_texture_transform`、颜色因子、Alpha 模式、双面属性，以及“材质参数”中的法线、金属度与粗糙度、自发光值)。经过 Draco 或 meshopt 压缩的网格会被拒绝并显示提示消息。 |
| FBX 7.x，二进制与 ASCII | 由其模型节点定位的网格 (平移、旋转及其旋转顺序、枢轴点、偏移、缩放、几何变换、父级关系)、材质 (颜色、文件形式或嵌入式的漫反射纹理、法线、凹凸和自发光纹理，以及高光和自发光值)、文件的轴系与单位。 |

仅导入静态几何体：动画会被忽略。纹理支持 PNG、JPG、TGA 或 BMP 格式。

<a id="options"></a>
## 选项

窗口顶部会首先显示文件路径及摘要信息：三角形数量、材质数量以及以单位计的尺寸。当三角形超过 65000 个 (较重的道具)，或模型尺寸小于 2 单位或大于 4096 单位 (请检查缩放比例) 时，会显示警告。

| 选项 | 作用 | 默认值 |
|---|---|---|
| **$modelname** | 模型路径和名称，与 QC 中相同：`models/<folder>/<name>.mdl` (如果省略，会自动补全 `models/` 前缀和 `.mdl` 扩展名)。仅允许字母、数字、`_`、`-`、`.` 和 `/`，不能包含 `..` 或空格：路径无效时**导入**按钮会变灰并显示提示消息。如果同名模型已存在，会显示警告：原模型将被替换。 | `models/hammerpro/<file name>.mdl` |
| **$cdmaterials** | `materials/` 下的纹理文件夹，与 QC 中相同。在您手动修改之前，会随 **$modelname** (`models/<folder>/<name>`) 自动同步。 | `models/hammerpro/<file name>` |
| **类型** | **prop_static**，或**物理道具** (`prop_physics`)。 | prop_static |
| **缩放** | 在单位转换之后应用的额外缩放倍数 (0.001 到 1000)。 | 1 |
| **转换单位** | 将文件中的米转换为 Source 单位 (英寸)：1 m = 39.37 单位。关闭时：文件中的 1 个单位即 1 个 Source 单位。 | 开启 |
| **向上轴** | **来自文件**、**Y** 或 **Z**。Y 轴向上的模型会被旋转为 Z 轴向上，且正面朝向保持不变。 | 来自文件 |
| **原点** - **位于底部中心** | 将模型原点置于其底部中心。 | 开启 |
| **表面属性** | 物理与声音材质：`default`、`concrete`、`metal`、`solidmetal`、`metal_box`、`metalpanel`、`wood`、`wood_crate`、`wood_furniture`、`plastic`、`plastic_barrel`、`glass`、`rock`、`dirt`、`grass`、`gravel`、`brick`、`tile`、`carpet`、`cardboard`、`paper`、`rubber`、`flesh`、`ice`、`porcelain`、`computer`、`pottery`。 | default |
| **碰撞** | **分块**：为模型的每个独立部分生成一个凸包。**单个凸包**：围绕整个模型生成一个凸包。**凸分解**：生成多个贴合模型形状的凸块 (VHACD 风格)，因此椅子、拱门或 L 形墙体都能获得贴合形状的碰撞体，而不会把孔洞填满。**包围盒**：模型的包围盒。**无**：不生成碰撞模型。使用凸包和凸分解时，**最大块数** (1 到 40，仅限凸分解) 和**每块最大顶点数** (8 到 128) 可确保每个碰撞块都在 vphysics 限制以内。**存在时使用模型自带碰撞**：文件中名为 `UCX_`、`UBX_`、`UCP_`、`USP_`、`*_col`、`*_phys`、`collision` 等的对象会作为物理模型 (每个对象作为一个凸块，数量超出时合并至“最大块数”) 且不会被渲染；若不存在此类对象，则使用所选的碰撞模式。这些设置都会被保存 (`lab.model_collision`、`lab.collision_max_pieces`、`lab.collision_max_hull_vertices`、`lab.model_own_collision`)。 | 分块，16 块，32 顶点，自带碰撞开启 |
| **质量** (仅限物理道具) | 0.1 到 50000 kg。 | 20 kg |
| **细节层次 (LOD)** | 游戏在远距离渲染的简化版模型。与 [Propper](propper.md) 共享设置并保存 (`[lab.model_lod]`)。 | 开启 |
| **层级数** | 完整模型之下的 LOD 层级数量，3 到 6 级 (大型模型会多一到两级)。 | 4 |
| **每级保留** | 每一级保留上一级三角形数量的比例，20 到 90 % (小型模型会以更平缓的比例缩减)。 | 50 % |
| **保留材质参数** | 在 VMT 中写入除基础颜色之外的更多参数：法线贴图、光泽、自发光、纹理平铺与偏移 (参见下文“材质参数”)。关闭时：仅保留颜色、Alpha 与双面属性，且平铺会被烘焙到 UV 中。随设置一同保存 (`lab.model_keep_params`，也可通过 MCP `set_setting` 修改)。 | 开启 |
| **放置在相机前方** | 导入完成后，在 3D 相机所观察的位置创建一个该模型的道具。 | 开启 |

没有碰撞体的物理道具会触发警告：它在游戏中无法移动。

<a id="collision-preview"></a>
### 碰撞预览

在选项下方，3D 预览会显示模型及叠加绘制的待编译碰撞体，每个凸块以不同颜色区分，并显示块数 (“16 个凸块”，或“文件中的碰撞：3 个凸块”)。取消勾选**显示碰撞**可关闭叠加显示。按住鼠标左键或右键拖动可旋转模型，滚轮可缩放。碰撞块在后台使用与正式导入相同的代码计算，因此您看到的结果就是 `.phy` 文件最终生成的内容。

**材质**会列出模型使用的所有材质及其纹理：文件名、“文件中的纹理”(嵌入式) 或“无纹理 (使用其颜色)”。

除路径、碰撞和 LOD 设置外，其余选项都会保留您上次的设置，直到关闭 Hammer Pro。当 **$modelname** 或 **$cdmaterials** 不是有效路径时，**导入**按钮会变灰。

<a id="what-is-written"></a>
## 写入的文件

模型会被写入已挂载内容的游戏目录中，其纹理位于相邻目录：

- `materials/<$cdmaterials>/` (默认为 `materials/models/hammerpro/<name>/`)：每个用到的材质对应一个带多级渐远纹理 (Mipmap) 的 VTF 和一个 `VertexLitGeneric` VMT。没有纹理 (或纹理无法读取) 的材质会生成一个纯色小纹理，并在控制台输出警告。双面材质会添加 `$nocull`；Alpha 会根据材质的 Alpha 模式 (或当文件未指定时根据纹理的 Alpha 通道) 转为 `$alphatest` 或 `$translucent`；带色调染色的纹理材质会获得 `$color2`，半透明纯色则会获得 `$alpha`。
- 启用**保留材质参数**时：还会生成下文“材质参数”中所述的额外文件与键值。
- `models/<$modelname>` (默认为 `models/hammerpro/<name>.mdl`) 及其 `.vvd`、`.dx90.vtx` 和 `.phy` (碰撞为**无**时不会生成 `.phy`)。同名的旧 `.dx80.vtx`、`.sw.vtx`、`.vtx` 和 `.ani` 文件会被删除。MDL 文件最后写入，因此游戏绝不会加载到写了一半的模型。

内置编译器生成的静态道具结构与 studiomdl 相同：一个骨骼、一个空闲序列、每个材质对应一个网格、细节层次 (LOD)，以及物理道具的阴影 LOD。顶点数超过 65536 的模型会被拆分为多个 Body Part (控制台会输出拆分数量)。碰撞凸包会像 studiomdl 一样按碰撞边距向内收缩；扁平的碰撞块会被加厚到 1 个单位。由多个块组成的碰撞体会像 studiomdl 的 `$concave` 一样标记为凹面碰撞；单个凸包则不会。

**构建并保存为内容**会将这些文件随地图一并打包 (参见[构建并保存为内容](build-content-release.md))。

<a id="material-parameters"></a>
## 材质参数

启用**保留材质参数** (默认开启) 时，每个材质还会获取其文件中除基础颜色之外的信息：

| 文件中的来源 | 写入 VMT 的内容 |
|---|---|
| 法线贴图：glTF `normalTexture` (绿色通道已翻转为 Source 惯例)、OBJ `norm`、FBX `NormalMap` | 写入 `$bumpmap` 及 `<material>_n.vtf` 法线贴图。OBJ 的 `map_Bump` 或 `bump` 以及 FBX 的 `Bump` 在图像偏蓝时视为法线贴图，否则视为高度图 (并转换为法线贴图)。 |
| glTF `metallicFactor`、`roughnessFactor` 与 `metallicRoughnessTexture` (其平均值乘以对应因子)、`KHR_materials_pbrSpecularGlossiness`；OBJ `Pr`、`Pm`；OBJ `Ks` 与 `Ns`；FBX `SpecularColor` 与 `ShininessExponent` | 写入 `$phong 1` 以及 `$phongexponent` (来自光泽度)、`$phongboost`、`$phongfresnelranges`，金属材质还会写入 `$phongalbedotint 1`。当文件没有法线贴图时会自动添加一个平面法线贴图，因为 Phong 需要 `$bumpmap`。暗哑材质 (粗糙度高于 0.8) 和弱高光材质 (OBJ `Ks` 低于 0.55 或 `Ns` 低于 50，可跳过大多数导出器的默认值) 不会启用 Phong。 |
| 光滑金属 (金属度 0.6 或更高且粗糙度低于 0.6) | 写入 `$envmap env_cubemap`，以及由金属度乘以光泽度计算得到的 `$envmaptint`。 |
| glTF `emissiveFactor`、`emissiveTexture` 与 `KHR_materials_emissive_strength`；OBJ `Ke`、`map_Ke`；FBX `EmissiveColor` | 写入 `$selfillum 1`、`$selfillummask` (`<material>_illum.vtf`，使用自发光纹理或纯白贴图) 以及用于颜色的 `$selfillumtint`。 |
| glTF `KHR_texture_transform` (缩放与偏移)、OBJ `map_Kd -s -o`、FBX 纹理的 `Scaling` 与 `Translation` | 写入 `$basetexturetransform`，存在法线贴图时同时写入 `$bumptransform`。glTF 中的旋转仍会烘焙到 UV 中。 |

控制台会为每个材质列出已转换和被忽略的项目 (例如环境光遮蔽纹理、高光或光泽度纹理、高度图、找不到的纹理文件，以及按名称列出的 `KHR_materials_clearcoat` 等 glTF 扩展)。纹理绝不会被混合或重新打包：仅会读取上述贴图。

<a id="after-the-import"></a>
## 导入之后

- 内容会重新挂载，并弹出提示消息：“*model* 已就绪 (N 个纹理，N 个碰撞块)：它已成为新道具的模型 (实体工具)”。控制台会列出各个细节层次及其三角形数量。
- 该模型将成为[实体工具](entity-tool.md)创建新道具时的默认模型，实体的类名为 `prop_static` 或 `prop_physics`。
- 启用**放置在相机前方**时，会在 3D 相机观察的位置创建一个道具：若命中表面则放置在该表面上 (其原点位于底部中心)，否则悬空放置在相机前方。该道具会成为当前选定项 (计为一步撤销操作)。
<a id="batch-import"></a>
## 批量导入

**文件 > 导入 > 批量导入模型...**（也可通过[模型浏览器](model-browser.md)中的 **++** 按钮，或在命令面板中运行 `import_models_batch` 打开）可在单次运行中批量转换多个文件，其处理管线与选项与单个模型导入完全相同。

1. **添加文件...** 用于选择一个或多个模型文件，**添加文件夹...** 用于选择文件夹。勾选**包含子文件夹**后将遍历子目录（最多 24 层），**格式**复选框（OBJ、FBX、glTF / GLB）会过滤从文件夹中读取的文件类型。只要文件扩展名受支持，手动挑选的文件无论格式复选框如何设置都会被保留。单次最多读取 5000 个文件，按字母顺序排列并自动去重。
2. **预览表格**会在后台读取每个文件，并列出其三角面数、以单位计的尺寸、将生成的模型名称以及警告信息（模型面数过高、尺寸过小或过大、无碰撞模型的物理道具，无法读取的文件会以红色标出）。名称显示为橙色表示同名模型已存在。更改缩放比例、单位或轴向后，点击**预览**可重新读取文件。
3. **名称模板**用于生成每个模型的名称：`{name}` 为清理后的文件名，`{folder}` 为其所在文件夹名称，`{index}` 为序号（001、002...）。**前缀**会添加到名称最前方。生成的名称会按照单个导入名称的规则进行清理（仅保留小写字母、数字和 `_`，最多 48 个字符）；若两个文件生成了相同名称，则会依次追加 `_2`、`_3`... 以避免相互覆盖。
4. 其余选项与单个导入一致：道具类型（`prop_static` 或带有质量的物理道具）、缩放比例、**转换单位**、朝上轴向、将原点置于底部中心、表面属性、碰撞设置（包括其限制参数与模型自带碰撞），以及已保存的**细节层次**和**保留材质参数**设置。
5. **替换已有模型**默认关闭：若目标文件夹（除非通过 MCP 或命令行参数 `folder` 指定，否则默认为 `models/hammerpro`）中已存在同名模型，则会跳过该模型并在报告中列出。**并行转换数**用于设置同时转换的文件数量（1 到 16；默认为处理器线程数的一半，且限制在 1 到 4 之间，因为纹理和网格会占用较多内存）。
6. **按网格为每个模型放置一个道具**会在 3D 相机前方为每个转换后的模型放置一个道具（`prop_static` 或 `prop_physics`）：网格从相机注视的位置开始排布，按设定的**列数**和单元格**间距**排列（每个单元格的大小以最大模型为准）。这些道具会贴合该位置所在的地面高度并保持选中状态，整个操作记为单个撤销步骤（“导入模型”）。
7. 点击**转换 N 个模型**即可开始运行。进度条会显示已完成的文件数量；点击**取消**会在当前正在转换的文件完成后停止（其余文件将报告为未运行）。**结果**列与控制台会列出每个文件的状态（成功、警告、错误或跳过）及原因，并在最后输出一行汇总信息：文件总数、成功数、警告数、错误数、跳过数、未运行数及耗时。

若某个文件无法读取或编译，仅该文件会记为错误，批量流程将继续执行。全部结束后会重新挂载游戏内容，以便新模型出现在模型浏览器中。

<a id="from-the-command-line"></a>
### 通过命令行使用

```text
hammerpro --import-models FILE_OR_DIR... --out DIR [options]
```

命令行模式无需打开窗口，也无需加载游戏：模型会输出到 `DIR/models/hammerpro/`，纹理会输出到 `DIR/materials/models/hammerpro/<name>/`，你可以直接将该文件夹复制到游戏目录中或进行打包。所有可用选项请参阅[命令行](../reference/command-line.md)。通过 MCP 调用时对应的工具为 `import_models_batch`（其 `collision`、`max_pieces`、`max_hull_vertices`、`own_collision` 和 `folder` 参数与上述选项对应）；`preview_collision` 可返回文件或笔刷转换后生成的碰撞块信息及示意图。

<a id="tips"></a>
## 实用技巧

- 如果摘要中的尺寸看起来放大或缩小了约 39 倍，请切换**转换单位**选项或调整**缩放**。
- 请将单个模型的材质数量控制在 32 个以内：游戏模型不支持超过此数量的材质，超出时导入会报错并中止。
- 若要检查导入结果，可在模型浏览器中选中该模型：**检查器**选项卡会列出其关联的文件与材质。
- 若要将地形模型（OBJ、FBX、glTF、GLB 或地图中已有的道具）转换为置换而非道具，请使用[网格转置换](displacement-tool.md#mesh-to-displacement)：它支持读取相同的文件格式，并提供相同的单位和朝上轴向选项，可用于生成由置换块组成的网格。

<a id="faq"></a>
## 常见问题

**提示“未加载游戏内容”怎么办？** 导入功能需要将文件写入已挂载内容所在的游戏文件夹。请在设置中配置游戏文件夹，并等待内容加载完成（请参阅[游戏设置](../getting-started/game-setup.md)）。

**提示“模型对游戏而言过大”。** 请在 3D 建模软件中降低模型细节后重新导入。

**我的 glTF 文件被拒绝导入。** 不支持读取经过 Draco 或 meshopt 压缩的网格：请在导出时关闭网格压缩。

**我可以导入动画或骨骼吗？** 不可以：目前仅支持读取静态几何体。

<a id="related-pages"></a>
## 相关页面

- [模型浏览器](model-browser.md)
- [Blender 联动](blender.md)
- [置换工具：网格转置换](displacement-tool.md#mesh-to-displacement)
- [Propper](propper.md)
- [实体工具](entity-tool.md)
- [构建并保存为内容](build-content-release.md)
- [自定义纹理文件夹](custom-texture-folders.md)
- [脚本命令](../reference/script-commands.md)

---
[返回文档目录](../README.md)
