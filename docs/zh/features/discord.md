[文档](../README.md) > 功能 > Discord Rich Presence | [English](../../en/features/discord.md) | [Français](../../fr/features/discord.md) | [Русский](../../ru/features/discord.md)

<a id="discord-rich-presence"></a>
# Discord Rich Presence

与 Hammer++ 类似，Hammer Pro 可以在你的 Discord 个人资料中显示你当前正在制作的内容：地图、当前激活的工具、游戏以及在地图上花费的时间。

<a id="opening-it"></a>
## 打开方式

**设置 > Discord**（**工具 > 选项...**，`Ctrl+,`），**Discord Rich Presence** 部分。设置以 `[discord]` 节的形式保存在 settings.toml 中。

<a id="options"></a>
## 选项

| 选项 | 作用 | 默认值 |
| --- | --- | --- |
| **在 Discord 上显示活动状态** | 开启活动状态显示。关闭后会立即清除活动状态。配置键 `enabled`。 | 开启 |
| **显示地图名称** | 显示 *Editing gm_city.vmf*；关闭时显示 *Editing a map*。配置键 `show_map`。 | 开启 |
| **显示已用时间** | 显示在当前地图上花费的时间。配置键 `show_elapsed`。 | 开启 |
| **显示当前工具** | 显示你正在使用的工具。关闭时改为显示目标游戏（编译期间显示 *Compiling...*）。配置键 `show_tool`。 | 开启 |
| **Discord 应用程序 ID** | 可选：你自己的 Discord 应用程序 ID，用于替换 Hammer Pro 自带的应用程序（位于 **Discord 应用程序** 部分）。留空则使用 Hammer Pro 自带的应用程序。配置键 `application_id`。 | 空（Hammer Pro 自带应用程序） |
| **“获取 Hammer Pro”按钮链接** | 可选网页链接（`https://...`），将在活动状态下方显示为 **Get Hammer Pro** 按钮；留空则不显示按钮。配置键 `project_url`。 | 空 |

<a id="what-discord-shows"></a>
## Discord 显示内容

| 行 | 内容 |
| --- | --- |
| Details（详情） | *Editing map.vmf*、*Editing a map*（隐藏地图名称时）或 *No map open*。 |
| State（状态） | 当前激活的工具、编译期间的 *Compiling...*，或游戏名称。 |
| Time（时间） | 自打开地图以来的时间（当开启 **显示已用时间** 时）。 |
| Large image（大图） | Hammer Pro 徽标（图片键 `hammerpro`），附带“Hammer Pro”及版本号。 |
| Small image（小图） | 地图所属游戏的图标及其名称。 |

<a id="the-application"></a>
## 应用程序

Hammer Pro 自带名为“Hammer Pro”的 Discord 应用程序，徽标位于图片键 `hammerpro` 下：无需任何设置。**Discord 应用程序 ID** 字段为空时会显示 *Hammer Pro (built in)*。

如果想以其他名称或其他图片显示活动状态，请在 Discord Developer Portal 上创建你自己的应用程序，在 **Rich Presence > Art Assets** 下上传图片（大图使用键 `hammerpro`；游戏图标使用键 `gmod`、`hl2`、`hls`、`hl2dm`、`tf2`、`css`、`dods`、`portal`、`portal2`、`l4d`、`l4d2`、`csgo`，其他游戏使用各自的游戏 ID），然后将 **Application ID**（General Information 页面）粘贴到该字段中。该 ID 为 17 到 20 位数字；任何其他格式都会被拒绝并给出提示。清空该字段即可恢复使用 Hammer Pro 的应用程序。

<a id="status"></a>
## 状态

选项下方的 **状态：** 一栏会显示活动状态的当前情况，并在 1 秒内更新：

| 状态 | 含义 |
| --- | --- |
| *已连接：你的活动状态已显示在 Discord 上* | Hammer Pro 已与 Discord 应用建立通信并发送了活动状态。 |
| *正在连接到 Discord...* | 首次连接，或某项设置刚刚发生更改。 |
| *Discord 未运行（正在后台重试）* | 此计算机上没有 Discord 桌面应用响应。Hammer Pro 会在 5 秒后重试，之后降低频率（最多每 20 秒一次）：启动 Discord 后活动状态会自动显示。 |
| *Discord 拒绝了连接（原因）* | Discord 已响应但拒绝了该应用程序，例如自定义 ID 错误时返回 *Invalid Client ID (4000)*。 |
| *活动状态已关闭* | **在 Discord 上显示活动状态** 处于关闭状态。 |
| *无效的应用程序 ID：活动状态已禁用* | 字段中填写的内容不是有效的应用程序 ID。 |
| *无应用程序 ID：活动状态已禁用* | 没有可用的 ID（仅出现在不包含内置应用程序的构建版本中）。 |
| *自动化运行中已关闭* | `--script`、测试：活动状态永远不会启动。 |

<a id="requirements"></a>
## 运行要求

Discord 桌面应用必须在同一台计算机上运行，且在 Discord 的 **活动隐私**（Activity Privacy）设置中开启 **分享你检测到的活动**（Share your detected activities）。Hammer Pro 通过本地 Discord 连接在后台线程中直接与其通信：当 Discord 未运行时，它会在后台静默重试，编辑器绝不会因此等待。自动化运行（`--script`、测试）永远不会连接到你的 Discord。

<a id="tips"></a>
## 实用技巧

- 当你制作保密项目时，请关闭 **显示地图名称**；此时活动状态只会显示 *Editing a map*。
- 使用按钮链接分享地图的创意工坊页面或你的社区链接。

<a id="faq"></a>
## 常见问题

**Discord 上什么都没有显示。** 请查看 **设置 > Discord** 中的 **状态：** 一栏，检查 Discord 桌面应用是否正在运行以及是否开启了活动状态分享。请参阅 [Discord 活动状态未显示](../troubleshooting/discord-presence.md)。

**活动状态会拖慢编辑器吗？** 不会，它在自己的独立线程中运行，且更新频率受到节流控制。

**它支持 Discord 网页版吗？** 不支持，该功能需要同一台计算机上运行的桌面应用。

**我需要自己创建 Discord 应用程序吗？** 不需要，Hammer Pro 有自己的应用程序。只有在你想显示其他名称或其他图片时才需要自定义 ID。

<a id="mcp"></a>
## MCP

AI 助手可以使用 `get_discord_status` 读取当前状态（状态、状态文本、正在使用的应用程序 ID、发送的详情行和状态行），并通过 `set_setting` 修改 `discord.*` 键上的选项。请参阅 [MCP 工具参考](../../MCP.md)。

<a id="related-pages"></a>
## 相关页面

- [Discord 活动状态未显示](../troubleshooting/discord-presence.md)
- [设置窗口](settings-dialog.md)
- [设置参考](../reference/settings.md)

---
[返回文档索引](../README.md)
