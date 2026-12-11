[文档](../README.md) > 编译器 > Worldspawn 与光照键值 | [English](../../en/compiler/worldspawn-keys.md) | [Français](../../fr/compiler/worldspawn-keys.md) | [Русский](../../ru/compiler/worldspawn-keys.md)

<a id="worldspawn-and-light-keys"></a>
# Worldspawn 与光照键值

编译器在构建地图与计算光照时会读取地图（worldspawn）及各实体的键值。worldspawn 键值可在 **地图 > 地图属性...** 中设置；其余键值属于实体本身，可在[实体属性面板](../features/entity-properties.md)中设置。

<a id="worldspawn-keys"></a>
## Worldspawn 键值

| 键名 | 读取阶段 | 作用 | 默认值 |
|---|---|---|---|
| `_lightsrad` | 光照 | 单张地图专用的纹理光照文件（Hammer++ 使用的键名）。可填写完整路径，或相对于游戏目录、地图所在目录或 Garry's Mod 目录的路径。在 `lights.rad` 和 `-lights` 之后（若与 `-lights` 为同一文件则仅读取一次）、`<map>.rad` 之前读取。 | 无 |
| `detailvbsp` | 几何 | 用于 `%detailtype` 材质的细节道具定义文件。 | `detail.vbsp` |
| `skyname` | 几何 | 天空材质名称，其纹理会被复制到立方体贴图占位符中（参见[立方体贴图](cubemaps.md)）。 | |

优先级始终为：命令行参数优先，其次是 worldspawn 键值，最后是当前质量预设的默认值。

<a id="lights"></a>
## 光源

编译器会像 VRAD 一样读取光源实体（`light`、`light_spot`、`light_environment`；`light_dynamic` 会被忽略）。

| 键名 | 适用实体 | 作用 |
|---|---|---|
| `_light` | 全部 | 颜色与亮度 `r g b brightness`（像 VRAD 一样转换为线性空间）。 |
| `_lightHDR` | 全部 | HDR 通道使用的颜色；负值表示“与 `_light` 相同”。 |
| `_lightscaleHDR` | 全部 | HDR 亮度的倍增系数。 |
| `style` | 全部 | 灯光样式（0 到 255）。若地图中未指定样式，命名光源会自动获得可开关样式。 |
| `_constant_attn`, `_linear_attn`, `_quadratic_attn` | `light`, `light_spot` | 衰减公式 `1 / (c + l d + q d^2)`，给定强度对应 100 单位处的亮度。全为 0 表示恒定亮度。 |
| `_fifty_percent_distance`, `_zero_percent_distance` | `light`, `light_spot` | 通过这两个距离定义的衰减曲线（设置了前者时，将替代上述三个衰减键值）。 |
| `_hardfalloff` | `light`, `light_spot` | 配合 50% 衰减距离使用：光照在 0% 衰减距离处完全截止（对游戏中的模型同样生效：该距离会成为世界光源的半径）。命名光源也遵循相同的衰减曲线。 |
| `_distance` | `light`, `light_spot` | 仅对游戏中的模型生效：超出该距离后，游戏不再使用此光源照亮模型。光照贴图则会像 VRAD 一样在超出距离后继续保留该光源的照明。 |
| `_inner_cone`, `_cone`, `_exponent` | `light_spot` | 聚光灯的内外锥角（单位为度；内锥角默认为 10，外锥角默认等于内锥角）以及两者之间的衰减指数。 |
| `angles`, `pitch`, `target` | `light_spot`, `light_environment` | 光照方向；指定 `target` 实体时会覆盖方向设置。 |
| `_castentityshadow` | 全部 | 标记该世界光源，使引擎根据它投射实体阴影。 |
| `_ambient`, `_ambientHDR`, `_AmbientScaleHDR` | `light_environment` | 天空环境光（未设置时默认为太阳光的一半）。 |
| `SunSpreadAngle` | `light_environment` | 太阳的角宽度（单位为度）：会在该角度范围内发射多条太阳光线，从而产生更柔和的阴影。只有第一个 `light_environment` 会照亮地图。 |

纹理光照来自 `lights.rad` 以及上文列出的其他光照文件，而非实体键值。

<a id="brush-entities"></a>
## 笔刷实体

| 键名 | 作用 |
|---|---|
| `vrad_brush_cast_shadows` | `1`：在光照计算中，该实体的笔刷会投射阴影（否则笔刷实体默认不投射阴影）。 |
| `_minlight` | 该实体各表面的最低亮度（比例值，在 VRAD 单位中会乘以 128）。 |

<a id="static-props"></a>
## 静态道具

| 键名 | 在光照中的作用 |
|---|---|
| `disableshadows` | 该道具不投射阴影。 |
| `disablevertexlighting` | 使用 `-StaticPropLighting` 时，不为此道具计算逐顶点光照。 |
| `disableselfshadowing` | 该道具不对自身投射阴影。 |
| `ignorenormals` | 以恒定余弦值计算该道具的光照。 |
| `lightingorigin` | 用于照亮该道具的位置参考实体（同样用于处于固体内部的顶点）。 |
| `fademindist`, `fademaxdist`, `screenspacefade` | 写入静态道具数据块（static prop lump）；编译统计信息会列出未设置淡出距离的道具。 |

<a id="other-entities-the-compiler-handles"></a>
## 编译器处理的其他实体

| 实体或键名 | 作用 |
|---|---|
| `func_detail` | 细节笔刷：不会切割可见性（除非使用 `-fulldetail`）。 |
| `func_viscluster` | 强制将其内部的可视叶合并为同一个可见性簇。 |
| `func_areaportal` | 分隔区域（参见[泄漏与点文件](../features/leaks-pointfiles.md)）。 |
| `func_occluder` | 其笔刷会转换为遮挡体多边形。 |
| `env_fog_controller` `farz` | 第一个此类实体会设置可见性半径（类似 `-radius_override`）。 |
| `env_cubemap` `cubemapsize`, `sides`, `parallaxobb` | 立方体贴图尺寸、分配到的表面，以及用于视差校正立方体贴图的 `parallax_obb` 笔刷。参见[立方体贴图](cubemaps.md)。 |
| `func_instance` | 在所有其他步骤之前合并进地图，包括嵌套实例。参见[实例](../features/instances.md)。 |
| `prop_detail`, `prop_detail_sprite`, `detail_prop` | 独立的细节对象，会与 `%detailtype` 生成的细节道具一并加入地图。 |
| `sky_camera` | 到达天空的天空光线会像 VRAD 一样从此处重新穿过 3D 天空盒进行追踪。 |
| `mindxlevel`, `maxdxlevel` | 使用 `-dxlevel` 时，超出该等级范围的实体会被丢弃。 |

<a id="faq"></a>
## 常见问题

**我的 Hammer++ 地图里使用了 `_lightsrad`，它能生效吗？** 可以，编译器会按照 Hammer++ 的预期方式读取该文件，日志中会显示 `Map light file (_lightsrad): ...`。

<a id="related-pages"></a>
## 相关页面
- [编译选项](compile-options.md)
- [光照](../guides/lighting.md)
- [实体属性](../features/entity-properties.md)
- [立方体贴图](cubemaps.md)

---
[返回文档索引](../README.md)
