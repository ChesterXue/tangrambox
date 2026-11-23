#!/usr/bin/env python3
import json
import pathlib
import sys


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
        send({
            "jsonrpc": "2.0",
            "id": rid,
            "result": {
                "outputs": [{"path": p["output"], "mime": "text/plain", "label": "结果"}]
            },
        })
    elif method == "plugin.shutdown":
        break
    else:
        send({
            "jsonrpc": "2.0",
            "id": rid,
            "error": {"code": -32601, "message": "Method not found"},
        })
