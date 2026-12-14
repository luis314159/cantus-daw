"""Tiny Penpot MCP client: reads the URL (with the owner's token) from ~/.claude.json,
never prints it. Usage: python penpot.py list | python penpot.py call <tool> '<json args>' | python penpot.py code <file.js>
For a session whose Penpot MCP server did not connect (Penpot started after it)."""
import json, os, sys, urllib.request

cfg = json.load(open(os.path.expanduser("~/.claude.json"), encoding="utf-8"))
URL = cfg["mcpServers"]["penpot"]["url"]


def post(body, sid=None):
    req = urllib.request.Request(URL, data=json.dumps(body).encode(), method="POST")
    req.add_header("Content-Type", "application/json")
    req.add_header("Accept", "application/json, text/event-stream")
    req.add_header("MCP-Protocol-Version", "2025-06-18")
    if sid:
        req.add_header("Mcp-Session-Id", sid)
    with urllib.request.urlopen(req, timeout=300) as r:
        sid2 = r.headers.get("Mcp-Session-Id") or sid
        raw = r.read().decode("utf-8", "replace")
    msgs = []
    if raw.lstrip().startswith("{"):
        msgs.append(json.loads(raw))
    else:
        for line in raw.splitlines():
            if line.startswith("data:"):
                d = line[5:].strip()
                if d:
                    msgs.append(json.loads(d))
    return sid2, msgs


def session():
    sid, _ = post({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                   "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                              "clientInfo": {"name": "cantus-integrator", "version": "1"}}})
    post({"jsonrpc": "2.0", "method": "notifications/initialized"}, sid)
    return sid


def main():
    sid = session()
    if sys.argv[1] == "list":
        _, m = post({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}, sid)
        for t in m[-1]["result"]["tools"]:
            print("==", t["name"]); print(t.get("description", "")[:1500]); print(json.dumps(t.get("inputSchema"))[:800])
        return
    if sys.argv[1] == "code":
        name, args = "execute_code", {"code": open(sys.argv[2], encoding="utf-8").read()}
    else:
        name, args = sys.argv[2], json.loads(sys.argv[3]) if len(sys.argv) > 3 else {}
    _, m = post({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
                 "params": {"name": name, "arguments": args}}, sid)
    res = m[-1].get("result") or m[-1]
    for c in res.get("content", [res]) if isinstance(res, dict) else [res]:
        if isinstance(c, dict) and c.get("type") == "text":
            print(c["text"])
        elif isinstance(c, dict) and c.get("type") == "image":
            out = sys.argv[-1] if sys.argv[-1].endswith(".png") else "pp_export.png"
            import base64; open(out, "wb").write(base64.b64decode(c["data"])); print("image ->", out)
        else:
            print(json.dumps(c)[:3000])


main()
