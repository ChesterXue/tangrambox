# Hello World 参考插件

这是 [PLUGIN_CONTRACT §9](../../PLUGIN_CONTRACT.md#9-参考插件-hello-world目标照此一天跑通) 的可运行版本，用来验证插件契约本身是否可被外人照做。

## 运行

```bash
# Linux / macOS：需要一个输出路径
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"plugin.hello","params":{"contract_version":"0.1","host_version":"0.1.0"}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tool.invoke","params":{"invocation_id":"inv-1","input":{"text":"你好","output":"/tmp/out.txt"}}}' \
  '{"jsonrpc":"2.0","method":"plugin.shutdown"}' | python3 bin/hello.py --stdio
cat /tmp/out.txt
```

Windows 下把 `python3` 换成 `python`，输出路径改为 `C:\Temp\out.txt`。插件不依赖宿主内部结构，只依赖契约 §3 的 NDJSON / JSON-RPC 消息。
