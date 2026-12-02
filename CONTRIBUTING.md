# 贡献指南（CONTRIBUTING）

感谢你愿意参与。**先选路径，再动手**——插件贡献和核心贡献是两条不同的路，走错会浪费你的时间。

## 路径 A：插件贡献（推荐的起步方式）

你只需要理解[插件契约](PLUGIN_CONTRACT.md)，**不需要读懂宿主代码库**。这是刻意设计：插件贡献门槛越低，贡献者池子越大。万物皆插件——你按契约打包的**自己的小工具**，与内置工具完全平权、是一等公民；开个 issue 对齐方向、走路径 A，就能装进箱子。

1. 先开一个 issue 说你要做什么插件（**先讨论，再 PR**——避免你花一周写一个方向不对的插件）。
2. 用 `plugin-template` 脚手架生成骨架（S2 提供；S2 之前直接复制契约 §9 的参考插件 `examples/hello-world/` 起步）。
3. 本地跑通：`tauri dev` 里能看到你的插件、能完成一次真实文件操作。
4. 提 PR，附：功能截图或 60 秒内录屏、勾选 PR 检查清单。

**验收标准（对你的 PR）**：失败路径有可读错误提示；不引入白名单外的依赖；不含任何来自 OfficeBox 的内容（见 [GOVERNANCE §4](GOVERNANCE.md#4-合规硬规则clean-room-纪律)）。

## 路径 B：核心贡献（宿主、插件协议、治理）

涉及 Rust 核心、IPC、`PLUGIN_CONTRACT.md` 的改动，**必须先开 issue 讨论设计**再写代码。协议破坏性变更走 [GOVERNANCE §3](GOVERNANCE.md#3-破坏性变更的过审规则) 流程。

## 开发环境

前置：

- Rust（stable）
- Node 20+ 与 pnpm
- Tauri 2 系统依赖（[官方清单](https://v2.tauri.app/start/prerequisites/)）：Ubuntu 需 `libwebkit2gtk-4.1-dev`、`libgtk-3-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev`、`libxdo-dev`、`libssl-dev` 等；Windows 需 WebView2 运行时（Win11 自带，Win10 部分镜像缺，装一下即可）；macOS 需 Xcode CLT

**目标适配平台：Windows 10 / 11 与 Ubuntu 22.04+（x64）**——PR 作者至少要在其中一个平台跑通并在 PR 中注明；**工具功能是否「完成」以两个门禁平台都通过为准**，缺的平台由维护者在合并前补验。平台差异与验收口径见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#平台适配首轮范围windows-1011ubuntu) 的「平台适配」一节。

常用命令（仓库根目录）：

```bash
pnpm install
pnpm tauri dev                              # 启动宿主
pnpm build && pnpm lint                     # 前端构建 / 类型检查
cargo test -p host                          # Rust 核心测试
cargo fmt --all -- --check
cargo clippy -p host -- -D warnings
```

开发期把插件目录放进仓库根 `plugins/`；`examples/` 下的参考插件也会被自动发现。打包后宿主只扫描 OS 用户数据目录。

## PR 规范

- **小步提交**，一个 PR 只做一件事；附动机与验收结果。
- **先讨论后 PR**：新插件、协议改动、新功能域，一律先 issue。
- 检查清单（PR 模板会内置）：
  - [ ] `cargo fmt` / `clippy -D warnings` / 前端 lint 通过
  - [ ] 有测试或至少一条端到端冒烟路径
  - [ ] 文档同步（契约、README、工具清单如有变化）
  - [ ] 合规：不含 OfficeBox 任何代码/素材；依赖在许可证白名单内
  - [ ] UI 变更附截图或短录屏
  - [ ] 注明已跑通的平台（Windows 10/11 或 Ubuntu 22.04+）；工具类 PR 由维护者补齐另一平台
- Commit message 用简洁祈使句（`add pdf-split plugin`、`fix file-lock error message`）。

## Issue 规范

- **good first issue** 必须包含四要素：期望行为、当前行为、涉及文件、验收标准。不接受「优化性能」这类模糊 issue。
- Bug 报告请附：操作系统、版本、复现步骤、期望 vs 实际。

## 行为准则

就事论事、尊重他人、对新人宽容。前 10 个贡献者会被逐个感谢、逐个跟进——这是冷启动阶段杠杆最高的动作，也意味着你的第一个 PR 大概率会得到认真的回应。
