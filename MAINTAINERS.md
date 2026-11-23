# 维护者（MAINTAINERS）

> 「谁负责什么」公开可见，即使初期只有一个人。角色定义与权限见 [GOVERNANCE.md §1](GOVERNANCE.md#1-角色分层)。

| 范围 | 维护者 | 状态 |
|---|---|---|
| 核心协议 + 宿主（`PLUGIN_CONTRACT.md`、Rust 核心、IPC） | 发起者（GitHub 用户名待补） | 进行中 |
| 插件：`pdf-merge` / `pdf-split` | 招募中 | — |
| 插件：`image-convert` | 招募中 | — |
| 插件：`md-convert` | 招募中 | — |
| 插件：`ocr`（重量级） | 招募中 | — |
| 文档 / README / 中文社区 | 招募中 | — |

> S0 收尾：发起者补上 GitHub 用户名后删掉「待补」；在此之前，治理文件视为未完全闭环。

## 晋升路径

- 对某个插件提交 ≥3 个已合并 PR 并持续响应相关 issue → 可被邀请为该插件的 Plugin Maintainer，本表新增一行。
- 非发起者 PR 连续 4 周超过总数 50% → 按 [GOVERNANCE §5](GOVERNANCE.md#5-治理升级触发条件预先写死避免届时变成权力博弈) 启动 Maintainer 增补。

## 退出

连续 90 天无活动的范围，维护者标记为 `emeritus`，范围回到发起者代管或重新招募（[GOVERNANCE §6](GOVERNANCE.md#6-角色退出)）。
