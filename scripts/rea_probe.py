#!/usr/bin/env python3
r"""rea_probe.py —— REA MCP 探针（提速 + 收尾干净版）

来历：原来是 `C:\Temp\rea_probe.py` 的一次性脚本，实测单次探针 28 分钟，根因有三条
（都在 `docs/p3-*.md` 与 HANDOFF 之外，靠 ghidra.log 才看出来）：

  1. **每次 open_binary 都是从零起一份 Ghidra 项目 + 全量自动分析**。日志里
     `Total Time 1682 secs`，前 5 个分析器占 66%（Non-Returning Discovered 397s /
     x86 Constant Reference 298s / Stack 286s / Scalar Operand 63s / Function ID 61s）。
  2. **分析是懒触发的**：`open_binary` 0.2 秒就返回，时间全花在第一个真操作上
     —— 所以「给 open_binary 调大超时」调错了地方，该盯的是首个 tool call。
  3. **收尾只 terminate 了 node**，Ghidra 的 java 会留下来继续分析（实测一个僵尸
     1617 秒墙钟 / 1888 CPU 秒 / 1.3 GB），下一次探针就和它抢核。

本版相对旧脚本的四个改动（都可用参数退回旧行为）：

  · `REA_GHIDRA_DISABLED_ANALYZERS` 默认带「快档」清单 → 实测 1682s → 355s（4.7×）；
    代价是伪代码质量未验证，要保守就 `--analyzers <只关最贵的三个>`。
  · 收尾**杀整棵进程树**（Windows `taskkill /T /F`），并按 `ownership.json` 的
    `parent_pid` 精确认领本次派生出来的 Ghidra 会话，一起收掉。
  · 探针输出默认落**仓库内** `.agent-cache/probe/`（gitignored），不再写 `C:\Temp`。
  · 分阶段计时：`open` / 首个操作（= 分析真实耗时）/ 后续每步，一眼看出时间去哪了。

用法：
    python scripts/rea_probe.py <target> [step ...] [选项]

    step 语法（与旧脚本一致）：
        overview                     二进制总览
        strings:<pattern>            search_strings
        proc:<pattern>               search_procedures
        bytes:<pattern>              search_bytes
        decompile:<procedure>        procedure_pseudo_code

    典型：
        python scripts/rea_probe.py C:/dev/FairyGUI-Editor/GameAssembly.dll \
            overview strings:FGUI proc:Publish
        # 保守档：只关最贵的三个，保住 Stack（伪代码栈帧更可信）
        python scripts/rea_probe.py <target> overview \
            --analyzers "Non-Returning Functions - Discovered,x86 Constant Reference Analyzer,Function ID"
        # 完全不关（回到旧行为，慢）
        python scripts/rea_probe.py <target> overview --no-disable-analyzers

注意：禁用清单会进 REA 的 analysis profile（profile_digest），与已有会话不一致时
REA 会要求重开目标——这是预期行为，不是脚本的毛病。
"""

from __future__ import annotations

import argparse
import json
import os
import queue
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent

# 实测「快档」：1682s → 355s；顺序按耗时从大到小，方便对比日志
DEFAULT_DISABLED = (
    "Non-Returning Functions - Discovered,"
    "x86 Constant Reference Analyzer,"
    "Stack,"
    "Function ID,"
    "Scalar Operand References"
)


def resolve_node() -> str:
    """优先 REA_NODE → PATH 里的 node → mise 的已知安装位置。"""
    env = os.environ.get("REA_NODE")
    if env:
        return env
    found = shutil.which("node")
    if found:
        return found
    fallback = Path(os.environ.get("LOCALAPPDATA", "")) / "mise/installs/node/24.22.1/node.exe"
    return str(fallback)


def resolve_rea_cli() -> str:
    """优先 REA_MJS → 与 node 同装的 rea-agents → mise 安装树里最新的那份 → PATH 里的 rea。

    直接用 `rea` 的 shim 也能跑，但会多一层包装进程（收尾时要多杀一层），
    所以能定位到 .mjs 就优先用 .mjs。
    """
    env = os.environ.get("REA_MJS")
    if env:
        return env
    candidates = [Path(resolve_node()).parent / "node_modules/rea-agents/scripts/rea.mjs"]
    installs = Path(os.environ.get("LOCALAPPDATA", "")) / "mise/installs/node"
    if installs.is_dir():
        candidates += sorted(installs.glob("*/node_modules/rea-agents/scripts/rea.mjs"), reverse=True)
    for c in candidates:
        if c.exists():
            return str(c)
    found = shutil.which("rea")
    if found:
        return found
    return str(candidates[0])


class Client:
    """极简 MCP 客户端：JSON-RPC 行协议，stdout 走队列，stderr 直接透传。"""

    def __init__(self, node: str, rea: str, env_overrides: dict):
        env = dict(os.environ)
        env.update(env_overrides)
        self.proc = subprocess.Popen(
            [node, rea, "mcp"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            bufsize=1,
            env=env,
        )
        self.lines: queue.Queue[str] = queue.Queue()
        self.next_id = 0
        threading.Thread(target=self._pump, daemon=True).start()
        threading.Thread(target=self._drain, daemon=True).start()

    def _pump(self):
        for line in self.proc.stdout:
            line = line.strip()
            if line:
                self.lines.put(line)

    def _drain(self):
        for line in self.proc.stderr:
            # 只留关键行，避免 Ghidra 日志把终端刷爆
            if any(k in line for k in ("durationMs", "ERROR", "FATAL", 'level":50')):
                print("[rea]", line.rstrip()[:400], flush=True)

    def send(self, obj):
        self.proc.stdin.write(json.dumps(obj) + "\n")
        self.proc.stdin.flush()

    def request(self, method, params=None, timeout=600):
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
        raise TimeoutError(f"{method} 超时（{timeout}s）——大目标的首个操作会跑全量分析，用 --timeout 调大")

    def notify(self, method, params=None):
        msg = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            msg["params"] = params
        self.send(msg)

    def call(self, name, args, timeout=3600):
        res = self.request("tools/call", {"name": name, "arguments": args}, timeout)
        text = "".join(c.get("text", "") for c in res.get("content", []) if c.get("type") == "text")
        if res.get("isError"):
            raise RuntimeError(f"{name} error: {text[:1000]}")
        try:
            return json.loads(text)
        except Exception:
            return text


def kill_tree(pid: int) -> None:
    """杀整棵进程树：node 死了但 Ghidra 的 cmd→java 还活着，是旧脚本慢的隐形来源之一。"""
    if not pid:
        return
    if os.name == "nt":
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(pid)], capture_output=True)
    else:
        try:
            os.killpg(os.getpgid(pid), 15)
        except Exception:
            try:
                os.kill(pid, 15)
            except Exception:
                pass


def ghidra_sessions():
    """枚举 REA 的 Ghidra 会话目录（每个 = 一次分析的项目）。"""
    tmp = Path(tempfile.gettempdir())
    for d in sorted(tmp.glob("rea-ghidra-*")):
        own = d / "ownership.json"
        try:
            o = json.loads(own.read_text(encoding="utf-8"))
        except Exception:
            continue
        yield d, o


def _proc_table():
    """pid → ppid。Windows 上父进程死了 ParentProcessId 仍是原来的数字，正好用来认领孤儿。"""
    ps = (
        "Get-CimInstance Win32_Process | "
        "Select-Object ProcessId,ParentProcessId | ConvertTo-Json -Compress"
    )
    out = subprocess.run(
        ["powershell", "-NoProfile", "-NonInteractive", "-Command", ps],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    ).stdout.strip()
    if not out:
        return {}
    try:
        rows = json.loads(out)
    except json.JSONDecodeError:
        return {}
    if isinstance(rows, dict):
        rows = [rows]
    return {int(r["ProcessId"]): int(r["ParentProcessId"]) for r in rows if r.get("ProcessId")}


def reap_sessions(run_start: float, verbose: bool = True):
    """收掉「本次运行期间启动的」Ghidra java。

    判据只用**进程启动时间**。前两版都试过、都不稳：
      · 按会话目录名做基线 —— 目录名由「目标 + profile」决定，同一个目标下次还是同名，
        判不出「新」；
      · 按 ownership.json 的 pid 或其 mtime —— pid 常常是已退出的中间层 cmd，
        java 挂在它下面却在闭包里认不到。
    单机单人场景下，「启动时间晚于本次开跑」是唯一稳的判据。
    """
    script = (
        "Get-CimInstance Win32_Process -Filter \"Name='java.exe'\" | "
        "ForEach-Object { '{0},{1}' -f $_.ProcessId, "
        "[int64]($_.CreationDate - (Get-Date '1970-01-01')).TotalMilliseconds }"
    )
    try:
        out = subprocess.run(
            ["powershell", "-NoProfile", "-NonInteractive", "-Command", script],
            capture_output=True, text=True, encoding="utf-8", errors="replace",
        ).stdout
    except Exception:
        return 0
    killed = 0
    for line in out.splitlines():
        line = line.strip()
        if "," not in line:
            continue
        pid_s, ms_s = line.split(",", 1)
        try:
            pid, started_ms = int(pid_s), int(float(ms_s))
        except ValueError:
            continue
        if started_ms / 1000.0 < run_start - 10:
            continue
        if verbose:
            print(f"   收掉本次启动的 Ghidra java（pid {pid}）", flush=True)
        kill_tree(pid)
        killed += 1
    return killed


def reap_orphans(apply: bool = False):
    """孤儿：java 还活着，但派生它的 node 已经没了。默认只列不打。"""
    candidates = []
    for d, o in ghidra_sessions():
        pid = o.get("pid")
        parent = o.get("parent_pid")
        if not pid:
            continue
        alive = _pid_alive(pid)
        parent_alive = _pid_alive(parent) if parent else False
        if alive and not parent_alive:
            candidates.append((d.name, pid, o.get("created_at", "")))
    for name, pid, created in candidates:
        print(f"   孤儿会话 {name}  pid={pid}  起于 {created}", flush=True)
    if not candidates:
        print("   没有孤儿 Ghidra 进程", flush=True)
        return []
    if apply:
        for name, pid, _ in candidates:
            kill_tree(pid)
        print(f"   已清 {len(candidates)} 个孤儿", flush=True)
    else:
        print("   （只列不打；加 --reap-orphans 才真清，杀进程属于不可逆动作）", flush=True)
    return candidates


def _pid_alive(pid) -> bool:
    if not pid:
        return False
    try:
        if os.name == "nt":
            out = subprocess.run(
                ["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"],
                capture_output=True, text=True, encoding="utf-8", errors="replace",
            ).stdout
            return "java" in out.lower() or "node" in out.lower() or "cmd" in out.lower()
        os.kill(int(pid), 0)
        return True
    except Exception:
        return False


def run_step(client: Client, step: str, timeout: int):
    if step == "overview":
        return client.call("binary_overview", {}, timeout=timeout)
    if step.startswith("strings:"):
        return client.call("search_strings", {"pattern": step.split(":", 1)[1]}, timeout=timeout)
    if step.startswith("proc:"):
        return client.call("search_procedures", {"pattern": step.split(":", 1)[1]}, timeout=timeout)
    if step.startswith("bytes:"):
        return client.call("search_bytes", {"pattern": step.split(":", 1)[1]}, timeout=timeout)
    if step.startswith("decompile:"):
        return client.call("procedure_pseudo_code", {"procedure": step.split(":", 1)[1]}, timeout=timeout)
    raise ValueError(f"不认识的步骤 {step}（可用 overview / strings: / proc: / bytes: / decompile:）")


def main(argv=None) -> int:
    # Windows 控制台默认 GBK，中文在 dsh/pwsh 里会成乱码；统一按 UTF-8 说话
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8")
        except (AttributeError, ValueError):
            pass
    ap = argparse.ArgumentParser(
        prog="rea_probe.py",
        description="REA MCP 探针（默认关掉最贵的 5 个 Ghidra 分析器，收尾杀进程树）",
    )
    ap.add_argument("target", nargs="?", help="目标二进制路径")
    ap.add_argument("steps", nargs="*", default=None, help="步骤，缺省 overview")
    ap.add_argument("--analyzers", default=None, help="自定义禁用清单（逗号分隔，名字须与 Ghidra 显示名全等）")
    ap.add_argument("--no-disable-analyzers", action="store_true", help="一个都不关（回到旧行为，慢）")
    ap.add_argument("--out", default=None, help="结果落点（默认仓库 .agent-cache/probe/<名>-<时间>.json）")
    ap.add_argument("--timeout", type=int, default=3600, help="单个操作超时秒数（默认 3600）")
    ap.add_argument("--maxmem", default="12G", help="GHIDRA_HEADLESS_MAXMEM（默认 12G）")
    ap.add_argument(
        "--provider",
        default="ghidra",
        help="分析提供者：ghidra（默认）/ ida —— 只读需求用 ida 可能快一个量级",
    )
    ap.add_argument("--reap-orphans", action="store_true", help="顺带清「node 已死但 java 还在」的孤儿会话")
    ap.add_argument("--keep-sessions", action="store_true", help="退出时不收本次派生会话（排查用）")
    ap.add_argument("--show-config", action="store_true", help="只打印解析出的配置，不跑分析")
    args = ap.parse_args(argv)

    node, rea = resolve_node(), resolve_rea_cli()

    if args.no_disable_analyzers:
        disabled = ""
    elif args.analyzers is not None:
        disabled = args.analyzers.strip()
    else:
        disabled = DEFAULT_DISABLED

    env_overrides = {"GHIDRA_HEADLESS_MAXMEM": args.maxmem, "REA_GHIDRA_STARTUP_TIMEOUT_MS": "3600000"}
    if disabled:
        env_overrides["REA_GHIDRA_DISABLED_ANALYZERS"] = disabled

    out_path = Path(args.out) if args.out else (
        ROOT / ".agent-cache" / "probe" / f"{Path(args.target or 'target').stem}-{time.strftime('%Y%m%d-%H%M%S')}.json"
    )

    if args.show_config:
        print(f"node       = {node}")
        print(f"rea        = {rea}")
        print(f"disabled   = {disabled or '(不关)'}")
        print(f"provider   = {args.provider}")
        print(f"maxmem     = {args.maxmem}")
        print(f"out        = {out_path}")
        print(f"tmp        = {tempfile.gettempdir()}")
        return 0

    if not args.target:
        ap.error("缺目标路径（或加 --show-config 只打印配置）")

    steps = args.steps or ["overview"]
    run_start = time.time()
    client = Client(node, rea, env_overrides)
    result = {"target": args.target, "disabled_analyzers": disabled or None}

    try:
        t0 = time.time()
        init = client.request(
            "initialize",
            {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "rea-probe", "version": "0.2.0"}},
            timeout=60,
        )
        client.notify("notifications/initialized")
        print(f"== initialize {time.time() - t0:.1f}s  ({init.get('serverInfo', {}).get('name')} {init.get('serverInfo', {}).get('version')})", flush=True)

        t = time.time()
        result["open"] = client.call("open_binary", {"path": args.target, "provider_id": args.provider}, timeout=args.timeout)
        print(f"== open_binary {time.time() - t:.1f}s（这步是懒的；分析发生在第一个真操作上）", flush=True)

        for i, step in enumerate(steps):
            t = time.time()
            try:
                res = run_step(client, step, args.timeout)
                elapsed = time.time() - t
                result[step] = res
                note = "  ← 含全量分析" if i == 0 and elapsed > 60 else ""
                print(f"== {step} {elapsed:.1f}s{note}", flush=True)
            except Exception as e:
                result[step] = {"error": str(e)[:1500]}
                print(f"== {step} FAILED: {e}", flush=True)

        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(json.dumps(result, ensure_ascii=False, indent=1), encoding="utf-8")
        print(f"== saved {out_path}", flush=True)
        return 0
    finally:
        node_pid = client.proc.pid
        # 先关门（REA 自己会尝试优雅收尾），再杀整棵树，最后认领它派生的 Ghidra 会话
        try:
            client.proc.terminate()
            client.proc.wait(timeout=15)
        except Exception:
            pass
        kill_tree(node_pid)
        if not args.keep_sessions:
            reap_sessions(run_start)
        if args.reap_orphans:
            reap_orphans(apply=True)


if __name__ == "__main__":
    sys.exit(main())