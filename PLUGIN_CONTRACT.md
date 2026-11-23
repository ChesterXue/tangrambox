# 插件契约 PLUGIN_CONTRACT v0.1（草案）

> **状态：草案，未经 PoC 验证。** S1 的 PoC 用它来暴露问题；v1.0 发布后按语义化版本管理，破坏性变更走 [GOVERNANCE §3](GOVERNANCE.md#3-破坏性变更的过审规则)。
> 这是本项目**最核心的设计资产**，不是附属文档。S1 门禁：一个完全不懂宿主内部的人，照本文件一周内能写出 Hello World 插件——做不到就回来迭代本文件，不要急着加第二个工具。

## 0. 设计目标

| 目标 | 含义 |
|---|---|
| 贡献门槛低 | 只读本文件就能写插件，不需要理解宿主代码 |
| 崩溃隔离 | 插件崩溃不拖垮宿主 |
| 权限边界清晰 | 插件默认零权限，按 manifest 声明、由宿主裁决 |
| 语言无关 | 插件可用任意语言实现，只要能读写约定的 stdin/stdout 协议 |

**这份契约就是「万物皆插件」的落地物**：内置插件、社区插件、你自己写的小工具，在宿主眼里没有任何区别——都要过 manifest 校验、走同一条 stdio 消息、渲染同一个 host-form。思路延续自 harness 一脉的组织实践，v0.1 的一切取舍（进程隔离、零默认权限、声明式 UI）都在为「人人可插」让路。

## 1. 插件 = 独立进程 + manifest

每个插件是一个自带目录的独立进程：

```
plugins/
└── pdf-merge/
    ├── plugin.toml        # manifest
    ├── ui/form.json       # 声明式 UI（见 §5）
    └── bin/…              # 可执行入口（任意语言）
```

`plugin.toml` 示例：

```toml
[plugin]
id = "pdf-merge"                 # kebab-case，全局唯一
name = "PDF 合并"
version = "0.1.0"                 # 插件自身版本（semver）
contract_version = "0.1"          # 所遵循的契约版本
description = "把多个 PDF 合并为一个"
entry = ["bin/pdf-merge", "--stdio"]   # 相对插件目录的启动命令

[permissions]
fs_read = ["${input}"]            # 变量由宿主在每次调用时注入实际路径
fs_write = ["${output}"]
network = false                   # 默认 false；true 需在 UI 上对用户显式标注「在线工具」

[ui]
type = "host-form"                # v0.1 唯一支持的 UI 形态
schema = "ui/form.json"

[limits]
timeout_secs = 30                 # 无 progress 的静默超时，可调
```

## 2. 生命周期

```
discover（扫描插件目录）
  → validate（校验 manifest 与契约版本）
  → spawn（启动独立进程）
  → handshake（plugin.hello / hello.ok，协商协议版本）
  → ready
  → invoke（tool.invoke … tool.result / tool.error，可多轮）
  → shutdown（宿主发 plugin.shutdown，宽限期后仍未退出则 SIGKILL）
```

- **崩溃处理**：进程非零退出 → 宿主记录错误、将该插件标记为 failed、UI 显示可读提示，**其他插件与宿主不受影响**。
- **空闲**：ready 状态空闲超时可由宿主回收进程，下次调用重新拉起（对用户透明）。

## 3. 消息契约

JSON-RPC 2.0，**换行分隔 JSON（NDJSON）over stdio**。

| 方向 | 方法 | 载荷要点 |
|---|---|---|
| 宿主 → 插件 | `plugin.hello` | `{contract_version, host_version}` |
| 插件 → 宿主 | `hello.ok` | `{contract_version}`（不兼容则宿主拒绝加载并给出原因） |
| 宿主 → 插件 | `tool.invoke` | `{invocation_id, params}` |
| 插件 → 宿主 | `tool.progress` | `{invocation_id, percent?, message}` —— 长任务必发，否则视为静默超时 |
| 插件 → 宿主 | `tool.result` | `{invocation_id, outputs: [{path, mime, label}]}` |
| 插件 → 宿主 | `tool.error` | `{invocation_id, error}`（结构见 §7） |
| 宿主 → 插件 | `plugin.shutdown` | `{}` |

**文件访问约定**：插件不自己猜测或遍历路径——输入输出的绝对路径全部由宿主在 `params` 中注入，且必须落在该插件 manifest 声明并被宿主授权的范围内。

## 4. 输入 / 输出声明

- `params` 用 JSON Schema（draft 2020-12 的子集）声明，宿主据此**校验入参并驱动 UI 渲染**（§5），非法入参根本不会发给插件。
- `outputs` 每项含 `path / mime / label`；返回后由**宿主**负责「打开所在文件夹 / 另存为 / 继续处理」，插件不操心结果去向。

## 5. UI 挂载

**v0.1 只支持 `host-form`**：插件提供一份声明式表单 schema，宿主统一渲染。字段类型首批限定：

`file_multi`（多选，可排序）、`file_in`、`file_out`、`number`、`enum`、`bool`、`text`。

这样设计的收益：状态全部留在宿主侧（**无状态污染**），插件作者**零前端门槛**。自定义 webview 插件 UI 列为 §8 决策点，不在 v0.1 承诺范围。

## 6. 权限边界（硬规则）

1. 插件**不得直接访问宿主内部状态**——除本契约定义的 stdio 消息外，无共享内存、无宿主文件句柄、无本地 socket（该规则先在契约层面写死，进程级隔离在 S1 落地实现）。
2. 默认零权限；仅能访问 manifest 声明 **且** 宿主在本次调用中授权的路径。
3. `network = false` 的插件若尝试联网，视为违规行为，社区可直接提 issue 举报；`network = true` 的插件必须在 UI 上对用户显式标注。

## 7. 错误码规范

```json
{
  "code": "E_FILE_LOCKED",
  "message": "文件被其他程序占用：报告.pdf",
  "hint": "关闭正在打开该文件的程序后重试",
  "retryable": true
}
```

- `message` 必须对**用户**可读（不是给开发者看的堆栈）；`hint` 给出下一步动作。
- 保留码段：`E_INPUT_*`（入参/源文件问题）、`E_OUTPUT_*`（写入问题）、`E_PERMISSION_*`、`E_TIMEOUT`、`E_INTERNAL`。
- 「失败时有清晰错误提示」是 [TOOLS.md](docs/TOOLS.md) 中「日常可用」验收的一部分。

## 8. 版本兼容策略

- `contract_version` 语义化版本；宿主保证兼容**当前 major 与前一 major（N-1）**。
- v1.0 之前允许破坏性变更，但必须同步更新本文件并在 CHANGELOG 标注迁移说明；v1.0 之后 major 变更走 [GOVERNANCE §3](GOVERNANCE.md#3-破坏性变更的过审规则)。

## 9. Hello World（目标：照此一天跑通）

```toml
[plugin]
id = "hello-world"
name = "Hello"
version = "0.1.0"
contract_version = "0.1"
entry = ["bin/hello", "--stdio"]
[permissions]
fs_read = []
fs_write = ["${output}"]
[ui]
type = "host-form"
schema = "ui/form.json"
```

时序：

```
宿主:  plugin.hello {contract_version:"0.1"}
插件:  hello.ok    {contract_version:"0.1"}
宿主:  tool.invoke {invocation_id:"1", params:{...按 form schema 校验后...}}
插件:  tool.result {invocation_id:"1", outputs:[{path:"/…/out.txt", mime:"text/plain", label:"结果"}]}
宿主:  plugin.shutdown
```

## 10. 未决问题（S1 决策点）

| 问题 | S1 默认 | 备选 / 后置 |
|---|---|---|
| 插件隔离方式 | **进程级**（最稳妥，先跑通） | WASM 沙箱（Tauri 生态尚在探索，成熟度是路线图项，不作为起步卡点） |
| 业务逻辑位置 | Rust 核心保持薄（只做系统 glue），编排逻辑放前端 TS，降低插件作者语言门槛 | — |
| UI 挂载形态 | `host-form` only | webview 自定义 UI（需先定义插件/宿主状态边界，防状态污染） |
| 插件分发 | 本地目录扫描 | 注册表 / 市场（协议经 ≥5 个真实第三方插件验证前不做，见 GOVERNANCE §5） |
