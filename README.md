# TangramBox（七巧盒）

> **[English](README.en.md)** | 中文（当前）
>
> 开源、**离线优先**的办公小工具百宝箱 —— Tauri 2 + Rust，**万物皆插件**。
> 面向中文办公场景，全部工具本地离线运行，**内网 / 涉密环境可用**，绿色便携。
> 目标平台：**Windows 10 / 11** 与 **Ubuntu 22.04+（x64）**；macOS 次优先——欢迎贡献，不作门禁承诺。

**名字的来历**：七巧板七块基本形可拼出万物——正如一个宿主（harness）加一套插件契约，就能拼出任何人想要的工具箱；你自己写的小工具按契约打包，也是其中一块。仓库名取 `tangrambox`（2026-11-23 经 GitHub Search API 检索，精确同名仓库 0 个；避开被阿里/地图引擎等占用的 Tangram 本名，也避开「万彩 / OfficeBox / 办公大师」及变体）。商标与域名复核仍是 S0 收尾待办，见 [docs/POSITIONING.md](docs/POSITIONING.md#命名与商标s0-收尾待办)。

## 设计思想：万物皆插件

宿主只是一个薄薄的 harness——提供底板、插件契约、权限边界与生命周期，除此之外一无所有。每一个工具，无论是内置的 PDF 合并、社区贡献的插件，还是你自己随手写的小工具，都是**平权的插件**：同一份 manifest、同一条 IPC 消息、同一个表单协议，没有后门，没有特权通道。这一思路延续自 harness 一脉的组织实践——harness 只负责调度与契约，内容由所有人生长。

## 为什么存在

- 万彩办公大师（OfficeBox）已于 **2026-05-26 停服下架**，官方不再维护，离线包成为绝版。
- 现有开源工具箱（Stirling PDF、toolknit-desktop、jt-doc-tools 等）没有一个主打「完全离线 + 内网可用 + 中文办公」这个组合，留出了真空。
- 本项目要做的，是把那个被验证过的「工具箱」产品形态，用**干净房间（clean-room）方式**重新实现一遍，交给社区共同维护。

## 合规声明

本项目是独立的 clean-room 实现，**与广州万彩信息技术有限公司及其 OfficeBox 产品无任何关联**，不包含其任何代码、图标、文案或素材；「万彩办公大师」「OfficeBox」等名称仅在介绍历史背景时以文字形式提及。红线与合法路径见 [docs/POSITIONING.md](docs/POSITIONING.md)，硬约束写入 [GOVERNANCE.md](GOVERNANCE.md)。

## 当前状态

**S1 骨架与插件发现已跑通**——Tauri 2 + React/Vite 宿主已落盘：`greet` / `host_info` / `list_plugins` 三个 command、前端 `pnpm build` / `pnpm lint`、Rust `cargo test` / `clippy` / `fmt` 均通过，`tauri dev` 已成功创建窗口并在界面中枚举到 `examples/hello-world`。治理文件、插件契约 v0.1（含可运行参考插件）、首批工具清单与合规边界此前已完成。S0 余项（商标/域名复核、`MAINTAINERS.md` 发起者用户名）并行收尾；业务工具尚未开始。进度见 [docs/PLAN.md](docs/PLAN.md#s0-收尾清单阻塞-s1-的事项) 与 [ROADMAP.md](ROADMAP.md)。

## 文档索引

| 文档 | 内容 |
|---|---|
| [ROADMAP.md](ROADMAP.md) | S0–S4 五阶段总览、周期、门禁 |
| [docs/PLAN.md](docs/PLAN.md) | 完整分阶段计划（交付物、任务表、调整说明） |
| [GOVERNANCE.md](GOVERNANCE.md) | 角色分层、决策流程、破坏性变更、合规硬规则 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 两条贡献路径（插件 / 核心）、PR 规范 |
| [MAINTAINERS.md](MAINTAINERS.md) | 谁负责什么 |
| [PLUGIN_CONTRACT.md](PLUGIN_CONTRACT.md) | **插件契约 v0.1 草案（项目核心资产）** |
| [examples/hello-world/](examples/hello-world/README.md) | 契约的可运行参考插件（照此一天跑通） |
| [docs/POSITIONING.md](docs/POSITIONING.md) | 目标用户、竞品对比、差异化、合规边界 |
| [docs/TOOLS.md](docs/TOOLS.md) | 首批 4 个核心工具 + OCR 可选，及各自的「最小可用定义」 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Tauri 2 分层、插件隔离、S1 任务与决策点 |

## License

[Apache-2.0](LICENSE) —— 含明确专利授权，对个人与商业使用均宽松，避免 AGPL 在网络分发条款上的不确定性。
