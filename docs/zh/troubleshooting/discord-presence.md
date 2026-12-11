[文档](../README.md) > 故障排除 > Discord 状态未显示 | [English](../../en/troubleshooting/discord-presence.md) | [Français](../../fr/troubleshooting/discord-presence.md) | [Русский](../../ru/troubleshooting/discord-presence.md)

<a id="discord-presence-not-showing"></a>
# Discord 状态未显示

Hammer Pro 可以像 Hammer++ 一样，在你的 Discord 个人资料中显示你正在编辑的地图内容（包括地图名称、当前使用的工具、目标游戏以及在地图上花费的时间）。如果页面中没有任何显示，请逐项检查下方列表。该功能本身的详细介绍请参阅 [Discord Rich Presence](../features/discord.md)。

<a id="checklist"></a>
## 排查清单

1. **查看状态。** **设置 > Discord** 会显示一行 **状态：** 信息：*已连接*、*正在连接 Discord...*、*Discord 未运行*、*Discord 拒绝连接*、*状态已关闭*、*无效的应用程序 ID*。各项状态的具体含义请参阅 [Discord Rich Presence](../features/discord.md#status)。AI 助手可通过 MCP 工具 `get_discord_status` 读取相同状态。
2. **开启“在 Discord 上显示活动”**（**设置 > Discord**，默认开启）。关闭此选项会立即清除活动状态。
3. **应用程序 ID。** 将 **Discord 应用程序 ID** 留空：Hammer Pro 会使用自带的 Discord 应用程序。自定义 ID 必须是从你的应用程序 **General Information** 页面复制的 17 到 20 位数字；如果填写错误，状态会显示 *Discord 拒绝连接 (Invalid Client ID (4000))*。
4. **此电脑上正在运行 Discord 桌面端应用。** 网页版 Discord 无法接收活动状态：Hammer Pro 是通过本地 IPC 管道（Windows 上为 `\\.\pipe\discord-ipc-0` 至 `discord-ipc-9`）与本地 Discord 客户端通信的。
5. **已在 Discord 中允许分享活动。** 在 Discord 的设置中，前往 **活动隐私**（Activity Privacy），开启 **分享已检测到的活动**（Share your detected activities）。
6. **稍等片刻。** 状态更新最多每 15 秒发送一次（打开新地图时会立即显示）。当 Discord 未运行时，Hammer Pro 会在后台静默重试，首次间隔 5 秒，随后逐渐延长间隔（最多每 20 秒一次）：先启动 Hammer Pro 再启动 Discord 也能正常工作，最多需要等待 20 秒。

自动化运行（`--script`、测试）永远不会与 Discord 通信（状态为 *自动化运行中已关闭*）。

<a id="using-your-own-discord-application"></a>
## 使用你自己的 Discord 应用程序

仅当你希望显示与 Hammer Pro 默认不同的名称或图片时才需要配置：

1. 打开 Discord Developer Portal 并创建一个应用程序（其名称将显示在你的个人资料中）。
2. 在 **Rich Presence > Art Assets** 下，上传一张大尺寸图片，并将 key 设为 `hammerpro`（缺少该资源时，活动状态不会显示图片）。
3. 在 **General Information** 页面中，复制 **Application ID**。
4. 在 Hammer Pro 中打开 **工具 > 选项...**（`Ctrl+,`），切换到 **Discord** 页面，将其粘贴到 **Discord 应用程序 ID** 中。清空该字段即可恢复使用 Hammer Pro 自带的应用程序。

<a id="the-discord-settings-page"></a>
## Discord 设置页面

| 选项 | 功能说明 | 默认值 |
|---|---|---|
| **在 Discord 上显示活动** | 开启或关闭状态显示。 | 开启 |
| **Discord 应用程序 ID** | 留空：使用 Hammer Pro 自带的应用程序。否则使用你自己的应用程序 ID。 | 留空 |
| **显示地图名称** | 关闭时：显示“正在编辑地图”而不是具体地图名。 | 开启 |
| **显示当前工具** | 关闭时：改为显示目标游戏（编译期间显示“正在编译...”）。 | 开启 |
| **显示已用时间** | 显示在当前地图上花费的时间。 | 开启 |
| **“获取 Hammer Pro”按钮链接** | 可选网页链接（`https://...`），将在活动状态下方显示为一个按钮；留空则不显示按钮。 | 留空 |

这些选项保存在 `settings.toml` 的 `[discord]` 表中（`enabled`、`application_id`、`show_map`、`show_tool`、`show_elapsed`、`project_url`）。

<a id="faq"></a>
## 常见问题

**活动状态显示了，但没有图标。** 如果使用的是 Hammer Pro 自带的应用程序，请等待几分钟：Discord 下发图片有时较慢。如果使用的是你自己的应用程序，美术资源的 key 必须严格为 `hammerpro`。

**其他人看不到地图名称。** 请检查 **显示地图名称** 选项。关闭该选项时，Discord 会显示“正在编辑地图”。

**之前一直正常，但重启 Discord 后停止显示了。** Hammer Pro 会在 20 秒内自动重新连接；在此期间状态会显示为 *Discord 未运行*。

<a id="related-pages"></a>
## 相关页面

- [Discord Rich Presence](../features/discord.md)
- [设置窗口](../features/settings-dialog.md)
- [设置参考](../reference/settings.md)
- [常见问题](faq.md)

---
[返回文档索引](../README.md)
