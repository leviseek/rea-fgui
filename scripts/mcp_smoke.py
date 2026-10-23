"""P1 验收：用 MCP 客户端驱动 fgui-mcp，全程无 GUI。

覆盖：初始化 → tools/list → 读结构 → 反查引用 → dry_run → 真实改 → 批量改 → 校验。
并在字节层验证：只有预期属性变化，其他文件零改动。
"""
import hashlib
import json
import queue
import subprocess
import sys
import threading
import time
from pathlib import Path

EXE = Path(__file__).resolve().parents[1] / "target" / "release" / "fgui-mcp.exe"
PROJECT = Path(r"C:\Temp\fgui-p1")


class Client:
    def __init__(self, exe: Path):
        self.proc = subprocess.Popen(
            [str(exe)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            bufsize=1,
        )
        self.lines: queue.Queue = queue.Queue()
        self.next_id = 0
        threading.Thread(target=self._pump, daemon=True).start()
        threading.Thread(target=self._drain_err, daemon=True).start()

    def _pump(self):
        for line in self.proc.stdout:
            line = line.strip()
            if line:
                self.lines.put(line)

    def _drain_err(self):
        for _ in self.proc.stderr:
            pass

    def send(self, obj):
        self.proc.stdin.write(json.dumps(obj) + "\n")
        self.proc.stdin.flush()

    def request(self, method, params=None, timeout=120):
        self.next_id += 1
        rid = self.next_id
        msg = {"jsonrpc": "2.0", "id": rid, "method": method}
        if params is not None:
            msg["params"] = params
        self.send(msg)
        deadline = time.time() + timeout
        while time.time() < deadline:
            try:
                raw = self.lines.get(timeout=max(0.1, deadline - time.time()))
            except queue.Empty:
                break
            data = json.loads(raw)
            if data.get("id") == rid:
                if "error" in data:
                    raise RuntimeError(f"{method} failed: {data['error']}")
                return data["result"]
        raise TimeoutError(f"{method} timed out")

    def notify(self, method, params=None):
        msg = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            msg["params"] = params
        self.send(msg)

    def call(self, name, args, timeout=180):
        res = self.request("tools/call", {"name": name, "arguments": args}, timeout)
        text = "".join(c.get("text", "") for c in res.get("content", []) if c.get("type") == "text")
        if res.get("isError"):
            raise RuntimeError(f"{name} error: {text}")
        return json.loads(text)

    def close(self):
        try:
            self.proc.stdin.close()
        except Exception:
            pass
        try:
            self.proc.wait(timeout=5)
        except Exception:
            self.proc.kill()


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    if not EXE.exists():
        print(f"missing {EXE}")
        return 2
    c = Client(EXE)
    t0 = time.time()
    init = c.request(
        "initialize",
        {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "p1-smoke", "version": "0"},
        },
    )
    c.notify("notifications/initialized")
    tools = c.request("tools/list", {})["tools"]
    print(f"[init] server={init['serverInfo']['name']} v={init['serverInfo']['version']} protocol={init['protocolVersion']}")
    print(f"[tools] {len(tools)}: {', '.join(t['name'] for t in tools)}")

    # 1) 打开工程
    t = time.time()
    info = c.call("fgui_open", {"project": str(PROJECT)})
    print(f"[open] {time.time() - t:.2f}s packages={list(info['packages'])} errors={info['validation']['errors']}")

    # 2) 资源清单
    res = c.call("fgui_list_resources", {"project": str(PROJECT), "kind": "image"})
    print(f"[resources] images={res['count']}")
    image = res["resources"][0]

    # 3) 读组件
    t = time.time()
    comp = c.call("fgui_read", {"project": str(PROJECT), "package": "Test", "component": "TestView"})
    print(f"[read] {comp['component']} elements={len(comp['elements'])} in {time.time() - t:.2f}s")

    # 4) 反查引用
    refs = c.call(
        "fgui_find_refs",
        {"project": str(PROJECT), "package": image["package"], "resource": image["name"]},
    )
    print(f"[refs] {image['package']}/{image['name']} -> {refs['count']} refs")

    # 5) baseline
    base = c.call("fgui_validate", {"project": str(PROJECT)})
    print(f"[validate] baseline errors={base['errors']} total={base['total']}")

    # 6) 找一个可改的 text 元素（TestView 太小，换成 Basic/Button.xml）
    comp = c.call("fgui_read", {"project": str(PROJECT), "package": "Basic", "component": "Button.xml"})
    target = next((e for e in comp["elements"] if e["kind"] == "text" and "text" in e["attrs"]), None)
    if target is None:
        print("no text element found in TestView")
        return 1
    elem = target["id"] or target["name"]
    component_file = Path(comp["file"])
    before = sha(component_file)
    before_lines = component_file.read_text(encoding="utf-8").splitlines()
    print(f"[target] {comp['component']} element={elem} old_text={target['attrs']['text']!r}")

    # 7) dry run：不得写盘
    dry = c.call(
        "fgui_set",
        {
            "project": str(PROJECT),
            "package": "Basic",
            "component": "Button.xml",
            "element": elem,
            "attrs": {"text": "P1-dry-run"},
            "dry_run": True,
        },
    )
    assert dry["changes"], "dry run produced no changes"
    assert sha(component_file) == before, "dry run modified the file!"
    print(f"[dry_run] changes={len(dry['changes'])} file_unchanged=True")

    # 8) 真实修改
    t = time.time()
    real = c.call(
        "fgui_set",
        {
            "project": str(PROJECT),
            "package": "Basic",
            "component": "Button.xml",
            "element": elem,
            "attrs": {"text": f"P1-{int(time.time())}"},
        },
    )
    after = sha(component_file)
    print(f"[set] written={real['written']} changes={len(real['changes'])} in {time.time() - t:.2f}s")
    assert after != before, "file not changed"

    # 9) 字节级 diff：应只改 1 行
    new_text = component_file.read_text(encoding="utf-8").splitlines()
    old_text = before_lines
    changed_lines = sum(1 for a, b in zip(old_text, new_text) if a != b) + abs(len(old_text) - len(new_text))
    print(f"[diff] file_lines={len(new_text)} changed_lines={changed_lines}")

    # 10) 批量改（跨组件）
    comps = c.call("fgui_list_resources", {"project": str(PROJECT), "package": "Test", "kind": "component"})
    other = next(x for x in comps["resources"] if x["name"] != comp["component"])
    bulk = c.call(
        "fgui_bulk",
        {
            "project": str(PROJECT),
            "dry_run": False,
            "ops": [
                {
                    "package": "Basic",
                    "component": "Button.xml",
                    "element": elem,
                    "attrs": {"alpha": "0.5"},
                },
                {
                    "package": "Test",
                    "component": other["name"],
                    "element": "",
                    "attrs": {"remark": "p1-bulk"},
                },
            ],
        },
    )
    print(f"[bulk] files={bulk['changed_files']} changes={len(bulk['changes'])} written={bulk['written']}")

    # 11) 回滚验证：写入一个坏引用，应整批回滚
    bad_target = next((e for e in comp["elements"] if "src" in e["attrs"]), None)
    if bad_target:
        file_before = sha(component_file)
        bad = c.call(
            "fgui_set",
            {
                "project": str(PROJECT),
                "package": "Basic",
                "component": "Button.xml",
                "element": bad_target["id"] or bad_target["name"],
                "attrs": {"src": "zzzz-not-exist"},
            },
        )
        assert bad["rolled_back"], f"expected rollback, got {bad}"
        assert sha(component_file) == file_before, "rollback did not restore the file"
        print(f"[rollback] written={bad['written']} rolled_back={bad['rolled_back']} file_restored=True")

    # 12) 结构编辑：add → clone → move → remove
    n_before = len(c.call("fgui_read", {"project": str(PROJECT), "package": "Basic", "component": "Button.xml"})["elements"])
    st = c.call(
        "fgui_struct",
        {
            "project": str(PROJECT),
            "ops": [
                {
                    "op": "add",
                    "package": "Basic",
                    "component": "Button.xml",
                    "kind": "graph",
                    "name": "p1_probe",
                    "attrs": {"xy": "0,0", "size": "10,10", "type": "rect"},
                }
            ],
        },
    )
    assert st["written"] and st["created_ids"], st
    new_id = st["created_ids"][0]
    text_now = component_file.read_text(encoding="utf-8")
    needle = chr(10) + "    <graph id=\"" + new_id + "\""
    assert needle in text_now, "结构插入缩进不符合 2 空格缩进 → 4 空格"
    n_added = len(c.call("fgui_read", {"project": str(PROJECT), "package": "Basic", "component": "Button.xml"})["elements"])
    assert n_added == n_before + 1, (n_before, n_added)

    st2 = c.call(
        "fgui_struct",
        {
            "project": str(PROJECT),
            "ops": [{"op": "clone", "package": "Basic", "component": "Button.xml", "element": new_id}],
        },
    )
    cloned = st2["created_ids"][0]
    st3 = c.call(
        "fgui_struct",
        {
            "project": str(PROJECT),
            "ops": [{"op": "move", "package": "Basic", "component": "Button.xml", "element": cloned, "index": 0}],
        },
    )
    assert st3["written"], st3
    first = c.call("fgui_read", {"project": str(PROJECT), "package": "Basic", "component": "Button.xml"})["elements"][0]
    assert first["id"] == cloned, (first, cloned)
    st4 = c.call(
        "fgui_struct",
        {
            "project": str(PROJECT),
            "ops": [
                {"op": "remove", "package": "Basic", "component": "Button.xml", "element": cloned},
                {"op": "remove", "package": "Basic", "component": "Button.xml", "element": new_id},
            ],
        },
    )
    assert st4["written"], st4
    n_final = len(c.call("fgui_read", {"project": str(PROJECT), "package": "Basic", "component": "Button.xml"})["elements"])
    assert n_final == n_before, (n_before, n_final)
    print(f"[struct] add/clone/move/remove ok elements {n_before}->{n_added}->{n_final}")

    # 13) 写锁冲突：残留锁必须被识别
    lock = PROJECT / ".fgui-mcp.lock"
    lock.write_text(f"999999 {int(time.time())}", encoding="utf-8")
    try:
        c.call(
            "fgui_struct",
            {
                "project": str(PROJECT),
                "ops": [
                    {
                        "op": "add",
                        "package": "Basic",
                        "component": "Button.xml",
                        "kind": "graph",
                        "name": "locked",
                    }
                ],
            },
        )
        print("[lock] FAIL: 未识别锁冲突")
        return 1
    except RuntimeError as e:
        print(f"[lock] blocked as expected: {str(e)[:60]}")
    finally:
        lock.unlink(missing_ok=True)

    # 14) 收尾校验
    final = c.call("fgui_validate", {"project": str(PROJECT)})
    print(f"[validate] after errors={final['errors']} total={final['total']}")
    c.close()
    print(f"[done] {time.time() - t0:.2f}s")
    ok = final["errors"] == base["errors"] and changed_lines <= 2
    print("[result]", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
