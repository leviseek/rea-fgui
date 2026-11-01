#!/usr/bin/env python
"""编辑器 UI 闭环：官方编辑器发布它自己的 `ui/` 工程 → 我方从零发布 → 字节对照。

官方编辑器（fairygui/FairyGUI-Editor）的界面就是 `ui/` 这个 FGUI 工程（Unity 项目）生成的；
本项目之前的 Basic/Builder 对照用的是 `fgui_lab`（同一套 UI 的 CocosCreator fork，CRLF）。
本脚本走**canonical UI**：

  1. 复制 `D:/ai-work/fgui-agent/FairyGUI-Editor/ui` 到 C:/Temp（只读源工程）；
  2. 装入 tools/editor-publish，官方编辑器跑 PublishHandler，输出到
     C:/Temp/rea-official-publish；
  3. 我方 `publish-encode from-xml --from-scratch --atlas-auto`（**默认**旋转矩形口径，
     不带 --rotated-wh）发布同一工程；
  4. 逐字节对照：Basic 52,516 B / Builder 337,744 B，期望 100.0000%。

背景：canonical UI 是 LF；`fgui_lab` 是 CRLF。Basic 不含裸换行，两个项目都是 52,516 B；
Builder 有 11 个 XML 属性里的裸换行，LF 版 337,744 B、CRLF 版 337,755 B（多 11 个 CR），
不是格式/语义差异。`fgui_lab` 的 ui_dist 是 CRLF 版，故 gate 的 Builder 是 337,755 B。

需要：官方编辑器、`D:/ai-work/fgui-agent/FairyGUI-Editor/ui`、target/release 已构建。
"""
from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = Path("D:/ai-work/fgui-agent/FairyGUI-Editor/ui")
WORK = Path("C:/Temp/rea-editor-ui")
OUT = Path("C:/Temp/rea-official-publish")
TARGETS = Path("C:/Temp/rea-publish-targets.txt")
EDITOR = Path("C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe")
PUBLISH = ROOT / "target/release/publish-encode.exe"
PLUGIN = ROOT / "tools/editor-publish"
EXPECT = {"Basic": (52516, "100.0000%"), "Builder": (337744, "100.0000%")}


def run(cmd, timeout=300, ok_codes=(0,)):
    r = subprocess.run(
        [str(c) for c in cmd],
        cwd=ROOT,
        text=True,
        encoding="utf-8",
        errors="replace",
        capture_output=True,
        timeout=timeout,
    )
    if r.returncode not in ok_codes:
        raise SystemExit(f"FAIL {' '.join(map(str, cmd))}\n{r.stdout}\n{r.stderr}")
    return r.stdout


def main() -> int:
    for p in (PUBLISH, EDITOR):
        if not p.exists():
            print(f"缺少 {p}")
            return 2
    if not SOURCE.is_dir():
        print(f"缺少编辑器 UI 工程：{SOURCE}")
        return 2

    shutil.rmtree(WORK, ignore_errors=True)
    shutil.copytree(SOURCE, WORK)
    plugin = WORK / "plugins/editor-publish"
    plugin.mkdir(parents=True, exist_ok=True)
    for name in ("main.lua", "package.json"):
        shutil.copy2(PLUGIN / name, plugin / name)
    TARGETS.write_text("Basic\nBuilder\n", encoding="utf-8")
    shutil.rmtree(OUT, ignore_errors=True)
    log = Path("C:/Temp/fgui-publish.log")
    if log.exists():
        log.unlink()

    fairy = next(WORK.glob("*.fairy"))
    print(f"[editor-ui] 官方编辑器发布 {fairy.name} …")
    subprocess.run([str(EDITOR), str(fairy)], timeout=300)
    for pkg, (size, rate) in EXPECT.items():
        official = OUT / f"{pkg}_fui.bytes"
        if not official.exists():
            print(f"FAIL：官方发布没有产出 {official}")
            return 1
        if official.stat().st_size != size:
            print(f"FAIL：{pkg} 官方大小 {official.stat().st_size} B ≠ 期望 {size} B")
            return 1
        ours = OUT / f"{pkg}_ours.bytes"
        run(
            [
                PUBLISH,
                "from-xml",
                "--project",
                WORK,
                "--package",
                pkg,
                "--from-scratch",
                "--atlas-auto",
                "--out",
                ours,
            ]
        )
        diff = run(
            [PUBLISH, "compare", "--in", official, "--actual", ours],
            ok_codes=(0, 1),
        )
        m = re.search(r"([0-9.]+)%", diff)
        if not m or m.group(1) != rate.strip("%"):
            print(f"FAIL：{pkg} 一致率不是 {rate}\n{diff[-800:]}")
            return 1
        if ours.stat().st_size != size:
            print(f"FAIL：{pkg} 我方大小 {ours.stat().st_size} B ≠ {size} B")
            return 1
        print(f"[editor-ui] {pkg} 官方/我方同 {size} B，一致率 {m.group(1)}%")

    # 额外读一下 CRLF 版的差异，避免有人把 11 B 当成格式问题。
    lab = Path("D:/git-clone/future_lab/fgui_lab/ui_dist/Builder_fui.bytes")
    if lab.exists():
        print(f"[note] fgui_lab(CRLF) Builder={lab.stat().st_size} B；canonical(LF)=337744 B，差 11 个 CR")
    print("PASS：编辑器 UI 闭环（官方发布自身 UI / 我方从零发布逐字节一致）")
    return 0


if __name__ == "__main__":
    sys.exit(main())