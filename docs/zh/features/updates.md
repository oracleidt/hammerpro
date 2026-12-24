[文档](../README.md) > 功能 > 更新 | [English](../../en/features/updates.md) | [Français](../../fr/features/updates.md) | [Русский](../../ru/features/updates.md)

<a id="updates"></a>
# 更新

Hammer Pro 会在启动时检查 GitHub 上是否有新版本，告知你更新内容，并自动为你安装：它会下载发行版，关闭程序，在原安装位置替换 `hammerpro.exe`，然后重新启动。在你点击**更新**之前，不会下载任何内容。

<a id="what-happens-at-startup"></a>
## 启动时会发生什么

1. 窗口打开后，后台线程会立即向 Hammer Pro 项目的 GitHub Releases API（`oracleidt/hammerpro`，最新发布版）请求最新的标签，例如 `v1.0.3`。
2. 该标签会逐段按数字与你当前运行的版本进行比较（`1.0.10` 比 `1.0.9` 更新）。
3. 当发现有更新的版本时，会打开**有可用更新**窗口。否则不会显示任何内容。

检查过程从不阻塞编辑器，也从不弹出错误提示：在没有网络连接、处于防火墙后或 GitHub 响应较慢时，编辑器都会像往常一样正常启动。自动化运行（`--script`、`--screenshot`、`--bench-open`）从不进行更新检查。

<a id="the-update-available-window"></a>
## “有可用更新”窗口

| 部分 | 显示内容 |
| --- | --- |
| 标题行 | *Hammer Pro 1.0.3 已发布* 以及 *你正在使用版本 1.0.2。* |
| **更新内容** | 该发行版的说明（其在 GitHub 上的描述），支持滚动查看。标题、无序列表和普通段落均会进行排版。 |
| **更新** | 下载发行版压缩包并安装（见下文）。 |
| **忽略** | 关闭窗口。若勾选了**不再提示**，则会跳过此版本：之后启动时不会再为该版本弹出此窗口，直到下一个版本发布才会再次出现。 |
| **不再提示** | 将该版本记录在设置 `update.skipped_version` 中。手动检查（**检查更新...**）仍会显示该版本。 |

当某个发行版没有 Windows 压缩包时，窗口会提供**打开发布页面**按钮，而非**更新**按钮。

<a id="linux-and-macos"></a>
## Linux 和 macOS

Hammer Pro 的预编译构建仅面向 **Windows** 发布。在 Linux、macOS 或任何其他系统上，请针对你的发行版或 Mac 自行构建 Hammer Pro（请参阅[从源码构建](../development/building.md)）。

源码构建版本永远不会自行安装发行版，因为发行版压缩包中包含的是 Windows 程序。但它仍会检查新版本：当有新版本发布时，窗口会给出提示，并显示更新命令而非**更新**按钮。在你的克隆仓库目录中运行：

```bash
git pull
cargo build --release -p hammerpro
```

然后从 `target/release` 启动新构建的程序。如果你的本地副本较旧或做过修改，重新克隆一份新仓库也可以。通过 MCP 调用时，`get_update_status` 会返回 `self_install: false` 并附带这些命令，`apply_update` 也会拒绝执行并给出相同的建议。

<a id="installing"></a>
## 安装流程

1. 点击**更新**会将 `HammerPro-<version>-windows.zip` 下载到临时文件夹，并显示进度条和**取消**按钮。文件大小以十进制兆字节（1 MB = 1,000,000 字节）显示，与 GitHub 上显示压缩包大小的单位一致；在第一秒之后，进度条下方会显示下载速度和剩余时间（经过几秒平滑处理，避免数值剧烈跳动）。在关闭任何程序之前都会先校验下载文件：检查其大小、与 GitHub 随发行版公布的 SHA-256 校验和进行比对（当该发行版提供校验和时），并确认压缩包中必须包含 `hammerpro.exe`。校验不匹配的文件会被删除并拒绝安装。
2. 随后 Hammer Pro 会像执行**文件 > 退出**一样关闭：如果地图有未保存的更改，系统会先询问你是保存、放弃还是取消。点击**取消**会保持当前会话打开，并让已下载的更新处于待安装状态（窗口会提供**重启并安装**按钮）。正在进行编译时不会启动更新。
3. 一个小型辅助程序（从临时文件夹中无窗口运行的 `hammerpro.exe` 副本）会等待主程序退出。它会再次校验压缩包的校验和（从而拒绝下载后被篡改的文件），仅将新的 `hammerpro.exe` 解压到旧程序所在位置旁（无论压缩包中还包含什么其他名称的文件，都不会写入到其他任何地方），将旧程序重命名为 `hammerpro.exe.old`（作为备份保留），并将新程序放到原位（如果 Windows 仍锁定该文件则会重试），然后启动新的 `hammerpro.exe`。它绝不会关闭你的其他 Hammer Pro 窗口或 AI 应用使用的 `hammerpro.exe --mcp` 桥接进程：Windows 允许重命名正在运行的程序，因此这些进程会继续基于旧文件运行，直到你关闭它们。如果旧的 `hammerpro.exe.old` 仍在使用中，它会被暂存为 `hammerpro.exe.old-<number>`，并在之后的启动时清理。
4. 如果发生任何失败（文件持续被锁定、磁盘已满、压缩包损坏），旧程序会被恢复原位，弹出错误窗口说明原因，并重新启动旧版 Hammer Pro。你的设置不会被改动。

程序会在你当前运行的位置**原地替换**，因此无论安装在哪里（桌面、`D:\Tools\HammerPro` 等），都会在原地完成更新。如果该文件夹需要管理员权限（例如 `C:\Program Files`），更新会安全失败并给出提示；请从你有写入权限的文件夹运行 Hammer Pro。

<a id="settings--updates"></a>
## 设置 > 更新

**工具 > 选项...**（`Ctrl+,`），**更新**页面：

| 选项 | 作用 | 默认值 |
| --- | --- | --- |
| **启动时检查更新** | 开启或关闭启动时的后台更新检查。设置键 `update.check_on_startup`。 | 开启 |
| **有新版本时显示更新窗口** | 更新窗口的总开关。重新开启它会撤销**不再提示**的设置，无论你之前隐藏了哪个版本：它也会一并清除被跳过的版本号。设置键 `update.show_dialog`。 | 开启 |
| **立即检查更新** | 立即检查更新，如果存在更新的发行版则打开更新窗口（或告知你已是最新版本）。 | |
| **显示更新** | 重新打开已发现更新的窗口。 | |
| 状态行 | 显示 *Hammer Pro 已是最新版本（最新发布版：1.0.2）*、*版本 1.0.3 已发布。*，或上次检查失败的原因。 | |
| **已跳过的版本** 与 **停止跳过** | 当你勾选过**不再提示**后显示。设置键 `update.skipped_version`。 | 空 |

**帮助 > 检查更新...**（以及命令面板）与**立即检查更新**执行相同的操作。

<a id="for-testing-the-hp_update-variables"></a>
## 用于测试：HP_UPDATE 变量

两个环境变量可以让你在不发布真实发行版的情况下测试整个更新流程：

| 变量 | 作用 |
| --- | --- |
| `HP_UPDATE_API_URL` | 替换 GitHub 地址。将其指向一个本地 HTTP 服务器，该服务器返回发行版的 JSON 数据（`tag_name`、`body`、包含 `name`、`browser_download_url` 和 `size` 的 `assets`）。此后将允许从同一服务器下载更新包。更新页面会提示该地址已被替换。自动化运行仅在设置了该变量时才执行检查。 |
| `HP_UPDATE_CURRENT_VERSION` | 假定当前已安装的版本为此版本号（例如 `1.0.0`），从而使任意发行版看起来都比当前版本更新。 |

未设置 `HP_UPDATE_API_URL` 时，检查和下载仅通过 HTTPS 与 `github.com`、`api.github.com` 以及 GitHub 下载主机（`*.githubusercontent.com`）通信。重定向会逐级跟踪（最多 5 次），且每个新地址都必须属于上述主机之一，因此重定向到其他服务器或纯 HTTP 的请求都会被拒绝。设置 `HP_UPDATE_API_URL` 时，仅对本地测试服务器（`localhost` 或 `127.0.0.1`）允许纯 HTTP；任何其他替换地址都必须使用 HTTPS。无论返回内容包含什么，**打开发布页面**按钮都只会打开 GitHub 页面（或本地测试服务器）。大于 1 GB 的压缩包会被拒绝。

<a id="faq"></a>
## 常见问题

**除了检查请求之外，还会向 GitHub 发送任何数据吗？** 不会。这只是一次获取最新发行版的匿名请求，其 `User-Agent` 为 `HammerPro/<version>`。不会发送任何关于你或你的地图的信息。

**下载的文件保存在哪里？** 保存在 `%TEMP%\HammerPro-update-<process>-<tag>`。旧文件夹会在之后的启动时自动删除。

**如何回退版本？** 关闭 Hammer Pro，删除 `hammerpro.exe`，并将 `hammerpro.exe.old` 重命名为 `hammerpro.exe`。勾选**不再提示**跳过该版本，以免再次收到该版本的更新提示。

**我不希望看到任何更新提示。** 取消勾选**启动时检查更新**即可。你仍然可以随时手动检查。

**更新失败了。** 请阅读错误提示；辅助程序的日志位于临时文件夹 `%TEMP%\HammerPro-updater-<process>` 中的 `update.log`。最常见的原因是杀毒软件占用了文件，或所在文件夹没有写入权限。

<a id="mcp"></a>
## MCP

AI 助手可以通过 `get_update_status` 读取更新状态（已安装版本、状态、最新版本及其更新说明和对应压缩包公布的 SHA-256 校验和、进度、错误、偏好设置），通过 `check_for_updates` 请求检查更新，通过 `apply_update` 执行安装（需要 `confirm: true`、已发现更新且当前没有正在进行的编译；由于会关闭 Hammer Pro，因此仅应在用户要求时调用），并通过 `set_setting` 修改 `update.check_on_startup`、`update.show_dialog` 和 `update.skipped_version`。`run_action` 的 `install_update` 操作同样需要 `confirm`。请参阅 [MCP 工具参考](../../MCP.md)。

<a id="related-pages"></a>
## 相关页面

- [设置窗口](settings-dialog.md)
- [设置参考](../reference/settings.md)
- [命令行](../reference/command-line.md)
- [文件与文件夹](../reference/files-and-folders.md)

---
[返回文档索引](../README.md)
