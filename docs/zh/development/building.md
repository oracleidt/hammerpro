[文档](../README.md) > 开发 > 从源码构建 | [English](../../en/development/building.md) | [Français](../../fr/development/building.md) | [Русский](../../ru/development/building.md)

<a id="building-from-source"></a>
# 从源码构建

Hammer Pro 是一个由多个小型 crate 组成的 Rust 工作区。本页介绍如何构建编辑器、运行编辑器以及运行测试。

<a id="requirements"></a>
## 环境要求

- **Rust 1.95 或更高版本**（stable），通过 `rustup` 安装。该工作区使用 2024 edition。
- 在 Windows 上，需要 MSVC 工具链（`rustup` 在 Windows 上的默认配置）。构建过程会自动嵌入应用程序图标，无需额外的资源编译器。
- Garry's Mod 为可选项：许多集成测试会在检测到其已安装时使用它，否则会自动跳过。

地图编译器已包含在工作区中：无论是构建 Hammer Pro 还是编译地图，都不需要 Valve 的官方工具。

<a id="building-the-editor"></a>
## 构建编辑器

```bash
git clone <repository URL>
cd HammerPro
cargo build --release -p hammerpro
```

生成的可执行文件位于 `target/release/hammerpro.exe`（Linux 上为 `target/release/hammerpro`）。`hammerpro` 是工作区的默认成员，因此直接运行 `cargo build --release` 会得到相同的结果。

从源码直接运行：

```bash
cargo run                       # 启动编辑器（dev 配置）
cargo run -- path/to/map.vmf    # 打开地图
cargo run --release             # 以 release 速度运行
```

构建过程会记录构建日期；如果位于 git 检出目录中，还会记录提交（commit）哈希，两者均会显示在**帮助 > 关于 Hammer Pro** 中。构建同样支持 `SOURCE_DATE_EPOCH`，以实现可复现构建。

<a id="profiles"></a>
## 构建配置

| 配置 | 命令 | 用途 | 设置 |
|---|---|---|---|
| `dev` | `cargo build`、`cargo run`、`cargo test` | 日常开发。项目自身代码使用 `opt-level = 1`，所有依赖项使用 `opt-level = 3`，以保持编辑器流畅可用。仅保留行号表（足以生成回溯栈），关闭增量缓存。 | `opt-level = 1`, `debug = "line-tables-only"`, `incremental = false` |
| `release` | `cargo build --release` | 用于对外发布的构建。 | `lto = "thin"`, `codegen-units = 1`, 无调试信息 |
| `fast` | `cargo build --profile fast`、`cargo test --profile fast` | 迭代开发构建：运行时具有 release 级别速度，但构建速度比 `release` 快得多且更轻量。输出位于 `target/fast/`。 | 继承 `release`, `lto = false`, `codegen-units = 16`, `incremental = true` |

<a id="tests"></a>
## 测试

```bash
cargo test --workspace
```

- 使用真实游戏数据的测试会查找 Garry's Mod，如果未安装则自动跳过。当 Garry's Mod 不在测试预期的位置时，请将 `HAMMERPRO_GMOD_DIR` 设置为 Garry's Mod 目录（包含 `garrysmod` 和 `bin` 的文件夹）。GMA 测试会从 `HAMMERPRO_WORKSHOP_DIR` 读取创意工坊物品。
- 每个 crate 的测试都会检查其翻译表是否存在缺失的翻译项。
- 在提交 Pull Request 之前，请运行与 CI 相同的检查：

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

<a id="build-folders"></a>
## 构建目录

完整的构建目录会占用数 GB 空间。如需将其放置到其他磁盘，请设置 `CARGO_TARGET_DIR`：

```bat
set CARGO_TARGET_DIR=E:\builds\hammerpro
cargo build --release -p hammerpro
```

此时可执行文件会生成在 `E:\builds\hammerpro\release\` 中。不同的构建配置会使用各自独立的子目录（`debug`、`release`、`fast`），因此在它们之间切换不会导致全部重新编译。

<a id="patched-dependency"></a>
## 补丁依赖

`vendor/wgpu-hal` 是经过一处修改的 wgpu-hal 30.0.1，通过工作区 `Cargo.toml` 中的 `[patch.crates-io]` 引入：在 Windows 的 Vulkan 后端下，等待交换链图像从屏幕返回的超时时间从 1 秒延长至最长 30 秒，因为此前较长的等待会被视为设备丢失（显卡繁忙、其他程序占用或单帧耗时过长都会导致编辑器关闭）。升级 wgpu 时，请检查新版本是否仍会将该超时判定为设备丢失；如果不再如此，请移除该目录及对应补丁配置。

<a id="linux-and-macos"></a>
## Linux 与 macOS

官方仅发布 Windows 平台的预编译版本。在 Linux 和 macOS 上，你可以使用上述命令自行构建 Hammer Pro，更新方式也相同：执行 `git pull`，然后重新构建。当有新版本发布时，更新窗口也会给出相应提示，而不是提供自动安装选项。

该工作区同样支持在 Linux 上构建（CI 会在 Windows 和 Linux 上运行检查）。窗口系统同时支持 Wayland 和 X11。相关路径遵循系统常规目录规范：设置位于 `~/.config/HammerPro`，日志与自动保存位于 `~/.local/share/HammerPro`，缓存位于 `~/.cache/HammerPro`。

<a id="faq"></a>
## 常见问题

**要构建编辑器应该编译哪个 crate？** `hammerpro`（`crates/hammerpro`），它也是工作区的默认成员。

**构建速度很慢。** 日常迭代时请使用 `fast` 配置，仅在需要分享构建产物时使用 `--release`。

**测试耗时很长，或因缺少游戏文件而失败。** 需要游戏文件的测试在找不到文件时会自动跳过；如需运行这些测试，请将 `HAMMERPRO_GMOD_DIR` 指向你的游戏安装目录。

<a id="related-pages"></a>
## 相关页面

- [架构](architecture.md)
- [参与贡献](contributing.md)
- [扩展 Hammer Pro](extending.md)
- [安装](../getting-started/installation.md)

---
[返回文档索引](../README.md)
