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
timeout_secs = 30                 # 单次 invoke 无 progress 的静默超时，可调
```

**入口路径**：`entry` 是相对插件目录的 argv 数组，插件进程的工作目录固定为插件目录。宿主按平台解析可执行入口——Linux / macOS 直接用声明路径，Windows 自动尝试同名 `.exe`。需要解释器时把解释器一并写进 `entry`（如 `["python", "bin/hello.py", "--stdio"]`）。

## 2. 生命周期

```
discover（扫描插件目录）
  → validate（校验 manifest 与契约版本）
  → spawn（启动独立进程）
  → handshake（宿主发 `plugin.hello` 请求，插件以 JSON-RPC result 应答 `{contract_version}`）
  → ready
  → invoke（`tool.invoke` 请求 → JSON-RPC result / error，可多轮）
  → shutdown（宿主发 plugin.shutdown，宽限期后仍未退出则 SIGKILL）
```

- **崩溃处理**：进程非零退出 → 宿主记录错误、将该插件标记为 failed、UI 显示可读提示，**其他插件与宿主不受影响**。
- **空闲**：ready 状态空闲超时可由宿主回收进程，下次调用重新拉起（对用户透明）。

## 3. 消息契约

**换行分隔 JSON（NDJSON）over stdio，信封遵循 JSON-RPC 2.0**：请求带 `id`，响应复用同一个 `id`，通知不带 `id`。stdout 只允许输出协议消息，插件日志一律写 stderr。

请求 / 响应示例：

```json
{"jsonrpc":"2.0","id":1,"method":"plugin.hello","params":{"contract_version":"0.1","host_version":"0.1.0"}}
{"jsonrpc":"2.0","id":1,"result":{"contract_version":"0.1"}}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tool.invoke","params":{"invocation_id":"inv-1","input":{"text":"hi","output":"/abs/out.txt"}}}
{"jsonrpc":"2.0","method":"tool.progress","params":{"invocation_id":"inv-1","percent":50,"message":"处理中"}}
{"jsonrpc":"2.0","id":2,"result":{"outputs":[{"path":"/abs/out.txt","mime":"text/plain","label":"结果"}]}}
```

| 方向 | 方法 | 类型 | 载荷要点 |
|---|---|---|---|
| 宿主 → 插件 | `plugin.hello` | 请求 | `{contract_version, host_version}`；应答 `{contract_version}`（不兼容则宿主拒绝加载并给出原因） |
| 宿主 → 插件 | `tool.invoke` | 请求 | `{invocation_id, input}`；应答 `{outputs:[{path,mime,label}]}` |
| 插件 → 宿主 | `tool.progress` | 通知 | `{invocation_id, percent?, message}`——长任务必发，否则视为静默超时 |
| 宿主 → 插件 | `tool.cancel` | 通知 | `{invocation_id}`；插件应尽快以 `error.code = -32001` 结束该次 invoke |
| 宿主 → 插件 | `plugin.shutdown` | 通知 | `{}`；宽限期后仍未退出则 SIGKILL |

- **关联规则**：`tool.progress` / `tool.cancel` 里的 `invocation_id` 必须与 `tool.invoke.params.invocation_id` 一致；请求与响应靠 JSON-RPC `id` 配对。
- **stdout 纪律**：插件不得向 stdout 打印日志（会污染 NDJSON 流），日志走 stderr，由宿主转发到日志面板。
- **文件访问约定**：插件不自己猜测或遍历路径——输入输出的绝对路径全部由宿主在 `input` 中注入，且必须落在该插件 manifest 声明并被宿主授权的范围内。

## 4. 输入 / 输出声明

- `input` 用 JSON Schema（draft 2020-12 的子集）声明，宿主据此**校验入参并驱动 UI 渲染**（§5），非法入参根本不会发给插件。
- `ui/form.json` 是该 schema 的声明式投影，**v0.1 不单独维护第二份 JSON Schema**：宿主用同一份字段定义校验入参并渲染表单。结构为 `{title?, fields:[{key,type,label,default?,required?,options?,accept?}]}`，`fields[].key` 对应 `input` 的同名属性；file 类字段由宿主填入绝对路径（`file_multi` 为路径数组）。
- `outputs` 每项含 `path / mime / label`；返回后由**宿主**负责「打开所在文件夹 / 另存为 / 继续处理」，插件不操心结果去向。

## 5. UI 挂载

**v0.1 只支持 `host-form`**：插件提供一份声明式表单 schema，宿主统一渲染。字段类型首批限定：

`file_multi`（多选，可排序）、`file_in`、`file_out`、`number`、`enum`、`bool`、`text`。

这样设计的收益：状态全部留在宿主侧（**无状态污染**），插件作者**零前端门槛**。自定义 webview 插件 UI 列为 §10 决策点，不在 v0.1 承诺范围。

## 6. 权限边界（硬规则）

1. 插件**不得直接访问宿主内部状态**——除本契约定义的 stdio 消息外，无共享内存、无宿主文件句柄、无本地 socket。
2. 默认零权限；仅能访问 manifest 声明 **且** 宿主在本次调用中授权的路径。
3. `network = false` 的插件若尝试联网，视为违规行为，社区可直接提 issue 举报；`network = true` 的插件必须在 UI 上对用户显式标注。

> **v0.1 能力边界（必须如实告知插件作者）**：以上第 1–3 条在 v0.1 是**声明式 / 合作式约束**，不是强制沙箱。S1 的进程级隔离只保证：崩溃不拖垮宿主、路径由宿主注入、协议流不共享；它**不能阻止**恶意插件越权读写文件或自行联网。强制隔离（WASM 沙箱或 OS 级隔离：AppContainer / seccomp / landlock）列入 v1.0 决策点（§10）。在强制隔离就绪前，宿主 UI 必须提示「插件由第三方提供，请只安装可信来源」。

## 7. 错误码规范

错误作为 JSON-RPC `error` 返回；应用层错误码放在 `error.data.code`，用户可读文案放在 `error.message`：

```json
{"jsonrpc":"2.0","id":2,"error":{"code":-32000,"message":"文件被其他程序占用：报告.pdf","data":{"code":"E_FILE_LOCKED","hint":"关闭正在打开该文件的程序后重试","retryable":true}}}
```

- `error.message` 必须对**用户**可读（不是给开发者看的堆栈）；`error.data.hint` 给出下一步动作；`error.data.retryable` 表示宿主是否可直接重试。
- 应用层保留码段：`E_INPUT_*`（入参/源文件问题）、`E_OUTPUT_*`（写入问题）、`E_PERMISSION_*`、`E_TIMEOUT`、`E_CANCELLED`、`E_INTERNAL`。
- 协议层保留 JSON-RPC 码：`-32700` 解析错误、`-32601` 方法不存在、`-32000` 通用应用错误、`-32001` 已取消（响应 `tool.cancel` 时使用）。
- 「失败时有清晰错误提示」是 [TOOLS.md](docs/TOOLS.md) 中「日常可用」验收的一部分。

## 8. 版本兼容策略

- `contract_version` 语义化版本；**v1.0 起**宿主保证兼容当前 major 与前一 major（N-1）。0.x 阶段不承诺 N-1。
- v1.0 之前允许破坏性变更，但必须同步更新本文件并在 CHANGELOG 标注迁移说明；v1.0 之后 major 变更走 [GOVERNANCE §3](GOVERNANCE.md#3-破坏性变更的过审规则)。

## 9. 参考插件 Hello World（目标：照此一天跑通）

仓库提供可运行的完整参考实现 `examples/hello-world/`（本节目录即其内容）。它只做一件事：把用户输入的文字写入指定文件——足够小，但覆盖 manifest、form、握手、invoke、result、shutdown 全链路。

`plugin.toml`：

```toml
[plugin]
id = "hello-world"
name = "Hello World"
version = "0.1.0"
contract_version = "0.1"
description = "把输入文字写入一个文本文件"
entry = ["python3", "bin/hello.py", "--stdio"]   # Windows 改为 ["python", ...] 或打包为 hello.exe

[permissions]
fs_read = []
fs_write = ["${output}"]

[ui]
type = "host-form"
schema = "ui/form.json"

[limits]
timeout_secs = 10
```

`ui/form.json`：

```json
{
  "title": "Hello World",
  "fields": [
    {"key": "text", "type": "text", "label": "要写入的文字", "default": "Hello, TangramBox!", "required": true},
    {"key": "output", "type": "file_out", "label": "输出文件", "accept": [".txt"], "required": true}
  ]
}
```

`bin/hello.py`（参考实现；任意语言等价）：

```python
#!/usr/bin/env python3
import json, pathlib, sys

def send(obj):
    sys.stdout.write(json.dumps(obj, ensure_ascii=False) + "\n")
    sys.stdout.flush()

for line in sys.stdin:
    msg = json.loads(line)
    method, rid = msg.get("method"), msg.get("id")
    if method == "plugin.hello":
        send({"jsonrpc": "2.0", "id": rid, "result": {"contract_version": "0.1"}})
    elif method == "tool.invoke":
        p = msg["params"]["input"]
        pathlib.Path(p["output"]).write_text(p["text"], encoding="utf-8")
        send({"jsonrpc": "2.0", "id": rid, "result": {
            "outputs": [{"path": p["output"], "mime": "text/plain", "label": "结果"}]}})
    elif method == "plugin.shutdown":
        break
    else:
        send({"jsonrpc": "2.0", "id": rid,
              "error": {"code": -32601, "message": "Method not found"}})
```

完整时序：

```text
宿主:  {"jsonrpc":"2.0","id":1,"method":"plugin.hello","params":{"contract_version":"0.1","host_version":"0.1.0"}}
插件:  {"jsonrpc":"2.0","id":1,"result":{"contract_version":"0.1"}}
宿主:  {"jsonrpc":"2.0","id":2,"method":"tool.invoke","params":{"invocation_id":"inv-1","input":{"text":"你好","output":"/abs/out.txt"}}}
插件:  {"jsonrpc":"2.0","id":2,"result":{"outputs":[{"path":"/abs/out.txt","mime":"text/plain","label":"结果"}]}}
宿主:  {"jsonrpc":"2.0","method":"plugin.shutdown"}
```

> 参考实现刻意不假设宿主内部结构；它只依赖本文件定义的消息。若照此仍跑不通，先改契约，不要改示例去迁就实现。

## 10. 未决问题（S1 决策点）

| 问题 | S1 默认 | 备选 / 后置 |
|---|---|---|
| 插件隔离方式 | **进程级**（最稳妥，先跑通） | WASM 沙箱（Tauri 生态尚在探索，成熟度是路线图项，不作为起步卡点） |
| 权限强制 | v0.1 仅**声明式**约束，宿主注入路径 + UI 可信来源提示 | WASM / OS 级隔离（AppContainer / seccomp / landlock），v1.0 前决定是否强制 |
| 业务逻辑位置 | 宿主侧编排用 TS；**内置插件是独立进程**，首批用 Rust 实现，Rust 核心只做 glue | 纯 TS 插件进程（需自带运行时）后置评估 |
| 插件发现 / 安装 | 开发期扫描仓库 `plugins/`；打包后扫描 OS 用户数据目录（S1 定具体路径） | 安装器注册 / 注册表 / 市场 |
| 取消与超时 | `tool.cancel` 通知 + 静默超时；宽限期后宿主杀进程 | 协作式中断协议（需插件显式实现） |
| UI 挂载形态 | `host-form` only | webview 自定义 UI（需先定义插件/宿主状态边界，防状态污染） |
| 插件分发 | 本地目录扫描 | 注册表 / 市场（协议经 ≥5 个真实第三方插件验证前不做，见 GOVERNANCE §5） |
