[文档](../README.md) > 开发 > 参与贡献 | [English](../../en/development/contributing.md) | [Français](../../fr/development/contributing.md) | [Русский](../../ru/development/contributing.md)

<a id="contributing"></a>
# 参与贡献

欢迎各种形式的贡献：代码、翻译、错误报告与文档。本页汇总了主要规则；完整参考请参阅仓库根目录下的 [CONTRIBUTING.md](../../../CONTRIBUTING.md)（英文）。

<a id="setup"></a>
## 环境配置

- 使用 `rustup` 安装稳定版 Rust 1.95 或更高版本。
- Garry's Mod 为可选项，但若已安装，许多集成测试会使用它。如果安装路径为自定义位置，请设置环境变量 `HAMMERPRO_GMOD_DIR`。
- `cargo run` 用于启动编辑器，`cargo run -- path/to/map.vmf` 用于打开指定地图。详见[从源码构建](building.md)。

<a id="before-opening-a-pull-request"></a>
## 提交 Pull Request 之前

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI 会在 Windows 和 Linux 上运行相同的命令。

<a id="code-guidelines"></a>
## 代码规范

| 规则 | 原因 |
|---|---|
| 请先阅读 [ARCHITECTURE.md](../../ARCHITECTURE.md)；保持各 crate 职责专注，并确保依赖关系单向流动。 | 详见[架构](architecture.md)。 |
| 库代码绝不能因无效输入而 panic，而应返回错误。 | 地图和游戏文件可能来自各种来源。 |
| 保持 UI 线程畅通：繁重任务在工作线程中运行，并通过通道（channel）回报结果。 | 编辑器必须在大型地图上保持流畅。 |
| 所有用户可见字符串都必须经过 `hp_app::i18n`，并在对应 crate 的 `TR` 表中提供英文和法文文本。crate 测试会自动检查缺失的翻译。 | 界面支持在运行时切换语言。 |
| 任何地方（代码、注释、UI 文本、文档）均不得出现全角破折号（em dash）或连接号（en dash）。CI 会直接拒绝包含这些字符的提交。 | 项目风格要求。 |
| 所有 UI 颜色均须取自 `hp_app::theme` 令牌。彩色仅用于内容区域（视图、缩略图、实体颜色）。 | 界面采用黑白极简配色。 |
| 所有面向用户的文本中均写作 "Hammer Pro"；crate、可执行文件、文件夹和文件名称则保持 `hammerpro`。 | 统一产品名称。 |
| 为新行为添加测试。需要游戏文件的测试在文件缺失时会自动跳过。 | CI 环境中未安装游戏。 |
| 操作和设置无需新增代码即可自动接入 MCP 服务器（`run_action`、`set_setting`）；若某项操作值得拥有独立的 MCP 工具，则为其新增工具并重新生成 MCP.md 中的工具列表。 | AI 应用可驱动整个编辑器（详见 [MCP.md](../../MCP.md) 及 [EXTENDING.md](../../EXTENDING.md) 中的 "MCP tools" 章节）。 |

新功能通过接入 `hp-app` 的注册表实现（包括操作、设置、菜单、设置页面、状态栏、叠加层、附属数据）：详见[扩展 Hammer Pro](extending.md) 与 [EXTENDING.md](../../EXTENDING.md)。

<a id="translations"></a>
## 翻译

每个 UI crate 都包含一个由 `(key, English, French)` 条目组成的 `TR` 表。要改进翻译，请直接编辑该表中的文本。要添加新语言，请在 `hp_app::i18n::Lang` 中新增一个枚举变体，并在各表中添加对应列。

<a id="reporting-bugs"></a>
## 报告错误

请提供 Hammer Pro 版本、你的显卡（GPU）型号，并在可能的情况下附上能够复现问题的 VMF 文件，以及崩溃报告和日志文件。详见[报告错误](../troubleshooting/reporting-bugs.md)。

<a id="license"></a>
## 许可证

Hammer Pro 基于 MIT 许可证发布（详见 [LICENSE](../../../LICENSE)）。

<a id="related-pages"></a>
## 相关页面

- [CONTRIBUTING.md](../../../CONTRIBUTING.md)
- [从源码构建](building.md)
- [架构](architecture.md)
- [扩展 Hammer Pro](extending.md)

---
[返回文档目录](../README.md)
