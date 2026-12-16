[文档](../README.md) > 功能 > func_detail | [English](../../en/features/func-detail.md) | [Français](../../fr/features/func-detail.md) | [Русский](../../ru/features/func-detail.md)

<a id="func_detail"></a>
# func_detail

`func_detail` 笔刷仍然会阻挡玩家、子弹和光线，但 VBSP 不会使用它们来将地图切分为可视叶（Visleaf）。将装饰性笔刷（台阶、装饰条、立柱、碎石、窗框、圆柱体等）转为 `func_detail` 可以保持可见性结构简洁：VVIS 运行更快，每个可视叶看到的内容也更少。只有将地图与虚空隔绝的外部封闭壳体才必须保留为世界笔刷。

Hammer Pro 让这一操作只需一键即可完成：选中笔刷，按下 `Ctrl+Alt+D`，即可完成。它还可以自动为您查找适合设为细节笔刷的笔刷，并在视图中为其着色，让您一目了然地分辨哪些是细节笔刷。

<a id="make-func_detail"></a>
## 转为 func_detail

| 位置 | 操作方式 |
|---|---|
| 快捷键 | `Ctrl+Alt+D`（可在 **设置 > 键盘** 中修改） |
| 菜单 | **工具 > 笔刷操作 > 转为 func_detail** |
| 工具栏 | **移动所选** 分组中的 **转为 func_detail**，位于 **移回世界** 与 **绑定为实体** 旁边 |
| 右键菜单 | 2D 与 3D 视图上下文菜单中的 **转为 func_detail** |
| 命令面板 | 按下 `Ctrl+Shift+P`，输入 `func_detail` |

该操作会在**单个撤销步骤**内将选中的世界笔刷转换为 `func_detail`：

- **每次选择创建一个 func_detail**（默认）会将所有选中笔刷放入同一个实体中。**每个簇创建一个**（设置项 **设置 > 笔刷 > func_detail > “转为 func_detail”创建方式**，`brush.detail.split = "cluster"`）则会为每组相互接触的笔刷分别创建一个实体，当您一次性选中整条街道的装饰条时非常实用。
- **保留编组结构**：属于不同编组的笔刷始终会被分配到不同的 `func_detail`，每个新实体都会加入其所属笔刷的编组。**可见组（Visgroup）**和**纹理**均会原样保留。
- 如果当前选择中已经包含一个 `func_detail`，新的笔刷会被直接添加到该实体中，而不会另外创建新实体。
- 已经位于 `func_detail` 中的笔刷会保持不变。属于其他笔刷实体（如门或 `func_brush`）的笔刷以及置换表面会被跳过；提示信息会说明跳过的数量与原因（如需转换笔刷实体，请先使用 **移回世界**；置换本来就不会切分可视叶）。
- 转换后会自动选中新生成的实体。

<a id="sealing-check"></a>
### 封闭性检查

`func_detail` 不会封闭地图。在转换之前，Hammer Pro 会运行与 **地图 > 检查泄漏** 及优化建议工具相同的泄漏泛洪检测：先将所选笔刷从封闭壳体中移除，然后检查可游玩空间是否会通向虚空。

- 位于地图内部的笔刷（最常见的情况）会立即完成转换。如果实时泄漏检查已经缓存了当前封闭壳体，则完全无需重新计算。
- 当部分所选笔刷承担封闭地图的作用时，系统会弹出提示窗口说明情况：**所选 {total} 个笔刷中有 {n} 个用于封闭地图**，因为它们属于外部封闭壳体的一部分。您可以选择 **仅转换其余 {k} 个**（安全选项）、**仍然全部转换**（地图将处于泄漏状态，直到您通过其他方式重新封闭壳体）、**选中封闭地图的笔刷** 以进行查看，或者 **取消**。
- 如果地图本身已经存在泄漏，则无法运行该检查：笔刷会被直接转换，同时弹出警告提示您修复泄漏（参见 [泄漏与点文件](leaks-pointfiles.md)）。

可通过 **设置 > 笔刷 > func_detail > 将封闭地图的笔刷保留在世界中**（`brush.detail.check_sealing`，默认开启）关闭此检查。

<a id="move-to-world"></a>
## 移回世界

反向操作同样快捷：使用 **工具 > 移回世界**（`Ctrl+Shift+W`）、工具栏的 **移回世界** 按钮或右键菜单，即可在单个撤销步骤内将所选笔刷实体（包括 `func_detail`）中的笔刷移回世界。参见 [笔刷操作](brush-operations.md#move-to-world)。

<a id="select-func_detail-candidates"></a>
## 选择 func_detail 候选项

**工具 > 笔刷操作 > 选择 func_detail 候选项...** 会打开一个小窗口，根据 **地图 > 优化** 建议工具的规则筛选并选中应当设为 `func_detail` 的世界笔刷：

| 选项 | 默认值 | 效果 |
|---|---|---|
| **最大尺寸** | 1024 单位 | 任意轴向长度超过此值的笔刷将被排除 |
| **台阶与楼梯** | 开启 | 低矮且较长的笔刷（高度不超过 32，深度不超过 64） |
| **装饰条与门窗框** | 开启 | 较薄且较长的笔刷（厚度不超过 16） |
| **立柱与柱子** | 开启 | 较窄且较高的笔刷（宽度不超过 64） |
| **小型构件与碎块** | 开启 | 各个轴向尺寸均不超过 64 单位的笔刷 |
| **复杂形状（圆柱、拱门）** | 开启 | 面数超过 6 个或包含斜面的笔刷，尺寸不超过 256 单位 |
| **仅在当前选择内** | 关闭 | 仅检查当前选中的笔刷（可先选中整栋建筑，再进一步筛选） |

**选择候选项** 会在后台运行：所有候选项都会经过泄漏泛洪验证，因此即使将它们全部转换也不会导致地图敞开泄漏，用于封闭地图的笔刷会被自动排除（结果中会报告排除了多少个）。地图本身不会发生任何改动：您可以先检查选中结果，取消选择希望保留为世界笔刷的部分，然后再点击 **转为 func_detail**（一旦有笔刷被选中，窗口中就会出现该按钮，也可直接使用 `Ctrl+Alt+D`）。这些选项会被保存（`brush.detail.max_size`、`steps`、`trims`、`pillars`、`small`、`complex`、`in_selection`）。

系统仅考虑所有面均具备封闭能力的可见世界笔刷（不含工具纹理、天空纹理或置换表面）。

在 **地图 > 优化** 窗口中，`func_detail` 建议项的 **定位到** 旁边有一个 **选中这些笔刷** 按钮：点击它可以直接选中建议的笔刷而不会移动视口视角。优化建议工具本身始终不会修改地图。

<a id="create-brushes-as-func_detail"></a>
## 直接创建为 func_detail 笔刷

[方块工具](block-tool.md)、[多边形工具](polygon-tool.md)、[曲线工具](curve-tool.md) 和 [道路工具](road-tool.md) 在其 **创建为** 选择器旁边都设有一个 **细节（Detail）** 开关：开启后，新建的笔刷会直接创建为 `func_detail`（单个撤销步骤）；再次点击即可切回世界笔刷。其效果与在选择器中选择 `func_detail` 相同。

<a id="tint-func_detail-brushes"></a>
## 为 func_detail 笔刷着色

**视图 > 为 func_detail 笔刷着色**（也可在 **设置 > 笔刷 > func_detail > 在视图中为 func_detail 笔刷着色** 中设置，`brush.detail.tint`，默认关闭）会为 3D 视图中的 `func_detail` 笔刷添加蓝色着色，并在 2D 视图中为其绘制蓝色轮廓。若通过 [显示颜色](display-colors.md) 或可见组颜色指定了其他颜色，轮廓线仍会优先使用所选颜色。

<a id="settings"></a>
## 设置

以下设置均位于 `settings.toml` 的 `[brush.detail]` 表以及 **设置 > 笔刷** 中：

| 设置项 | 默认值 | 含义 |
|---|---|---|
| `split` | `"selection"` | `"selection"`：每次选择创建一个 `func_detail`；`"cluster"`：每组相互接触的笔刷创建一个 |
| `check_sealing` | `true` | 转换前运行封闭性检查 |
| `tint` | `false` | 在 2D 和 3D 视图中为 `func_detail` 笔刷着色 |
| `max_size`, `steps`, `trims`, `pillars`, `small`, `complex`, `in_selection` | 1024，开启，开启，开启，开启，开启，关闭 | **选择 func_detail 候选项** 的过滤条件 |

<a id="mcp"></a>
## MCP

供 AI 助手调用：

- `make_func_detail`：`ids` / `solid_ids`（默认：当前选择）、`split`（`selection` 或 `cluster`）、`sealing`（`skip` 会转换其余笔刷并报告封闭地图的笔刷，`refuse` 会在存在封闭笔刷时不执行任何转换，`allow` 会跳过检查）。返回生成的 `func_detail` ID、已转换及被拒绝的固体、被跳过的对象以及是否经过检查验证。
- `select_detail_candidates`：`max_size`、`kinds`（`step`、`trim`、`pillar`、`small`、`complex`）、`within`、`within_selection`、`select`（默认 true）、`limit`。仅执行选择操作。
- 使用 `run_action` 配合 `convert_to_detail`、`select_detail_candidates`（打开窗口）或 `toggle_detail_tint`；使用 `set_setting` 修改 `brush.detail.*` 路径；使用 `set_tool_options` 将创建工具的 `create_as` 设为 `func_detail`。

参见 [MCP 工具参考](../../MCP.md)。

<a id="tips"></a>
## 实用技巧

- 先搭建封闭壳体（地面、墙壁、天花板、天空盒），然后使用 **选择 func_detail 候选项** 和 `Ctrl+Alt+D` 将其余所有装饰性结构转为细节笔刷。
- 装饰房间时保持 **细节（Detail）** 开关开启：这样每一个新建的装饰条和台阶从一开始就会是细节笔刷。
- 编译前开启着色显示，检查是否有大面墙体被误转为了细节笔刷。

<a id="faq"></a>
## 常见问题

**为什么有些笔刷留在了世界中？** 它们承担着封闭地图的作用，将可游玩空间与虚空隔开。如果将它们转为 `func_detail`，地图就会发生泄漏，因此 Hammer Pro 会将其保留（或弹出询问）。点击 **选中封闭地图的笔刷** 即可查看它们。

**func_detail 可以接触虚空吗？** 可以，只要它背后仍有世界笔刷将地图封闭即可。检查只会拒绝那些作为最后一道屏障的笔刷。

**func_detail 会影响光照或碰撞吗？** 不会。细节笔刷会像世界笔刷一样投射阴影并阻挡玩家。它们只是不再切分可视叶，也不再阻挡视线可见性。

**为什么置换会被跳过？** 置换本来就不会切分可视叶，因此将它们转为细节笔刷没有任何效果。

<a id="related-pages"></a>
## 相关页面

- [笔刷操作](brush-operations.md)
- [检查问题](check-problems.md)
- [泄漏与点文件](leaks-pointfiles.md)
- [优化地图](../guides/optimizing-a-map.md)
- [方块工具](block-tool.md)
- [渲染模式与显示](render-modes-display.md)
- [操作与快捷键](../reference/actions-shortcuts.md)

---
[返回文档索引](../README.md)
