"""官方编辑器改后重发布对照（fgui_lab / CocosCreator fork）：改 XML → 官方 PublishHandler → 我方从零发布 → 对比。

注意：本脚本用 `--rotated-wh`，对应 lab（Cocos）当前重发布的 rect 口径；编辑器自身 UI
（`D:/ai-work/fgui-agent/FairyGUI-Editor/ui`，Unity）用默认口径，见
`scripts/editor_ui_publish_smoke.py`。

需要：C:/dev/FairyGUI-Editor 可用、C:/Temp/fgui-baseline2 存在、target/release 已构建。
官方发布走进程内 Lua 插件（tools/editor-publish），不依赖 batch 付费功能。
"""
import json
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = Path(r"C:\Temp\fgui-baseline2")
WORK = Path(r"C:\Temp\rea-official-republish")
EDITOR = Path(r"C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe")
OFFICIAL_OUT = Path(r"C:\Temp\rea-official-publish")
TARGETS = Path(r"C:\Temp\rea-publish-targets.txt")
PUBLISH = ROOT / "target" / "release" / "publish-encode.exe"
DUMP = ROOT / "target" / "release" / "publish-dump.exe"


def run(cmd, timeout=180, ok_codes=(0,)):
    r = subprocess.run(cmd, cwd=ROOT, text=True, encoding="utf-8", errors="replace",
                       capture_output=True, timeout=timeout)
    if r.returncode not in ok_codes:
        raise SystemExit(f"FAIL {' '.join(map(str, cmd))}\n{r.stdout}\n{r.stderr}")
    return r.stdout


def main() -> int:
    if not PUBLISH.exists() or not DUMP.exists():
        print("请先 cargo build --release")
        return 2
    if not EDITOR.is_file() or not SOURCE.is_dir():
        print("缺少官方编辑器或基线工程")
        return 2

    shutil.rmtree(WORK, ignore_errors=True)
    shutil.copytree(SOURCE, WORK)
    plugin = WORK / "plugins" / "editor-publish"
    plugin.mkdir(parents=True, exist_ok=True)
    for name in ("main.lua", "package.json"):
        shutil.copy2(ROOT / "tools" / "editor-publish" / name, plugin / name)
    TARGETS.write_text("Basic\n", encoding="utf-8")

    checkbox = WORK / "assets" / "Basic" / "Button" / "Checkbox_as.xml"
    original = checkbox.read_text(encoding="utf-8")
    edited, n = re.subn(r'text="Title"', 'text="PublishAfterEdit"', original, count=1)
    assert n == 1, "Checkbox_as.xml 没有 text=\"Title\""
    checkbox.write_text(edited, encoding="utf-8")

    shutil.rmtree(OFFICIAL_OUT, ignore_errors=True)
    log = Path(r"C:\Temp\fgui-publish.log")
    if log.exists():
        log.unlink()
    fairy = next(WORK.glob("*.fairy"))
    subprocess.run([str(EDITOR), str(fairy)], timeout=180)
    deadline = time.time() + 15
    official = OFFICIAL_OUT / "Basic.bytes"
    while time.time() < deadline and not official.is_file():
        time.sleep(0.5)
    assert official.is_file(), "官方发布没有产出 Basic.bytes"
    time.sleep(1)

    ours = OFFICIAL_OUT / "Basic_ours.bytes"
    run([str(PUBLISH), "from-xml", "--project", str(WORK), "--package", "Basic",
         "--from-scratch", "--atlas-auto", "--rotated-wh", "--out", str(ours)])
    diff = run([str(PUBLISH), "compare", "--in", str(official), "--actual", str(ours)],
               ok_codes=(0, 1))
    m = re.search(r"([0-9.]+)%", diff)
    assert m, diff
    rate = float(m.group(1))
    assert official.stat().st_size == ours.stat().st_size, (official.stat().st_size, ours.stat().st_size)
    assert rate == 100.0, f"当前编辑器 rotated-wh 口径下应逐字节一致，实际 {rate}%"

    dump = json.loads(run([str(DUMP), "--json", str(official)]))
    assert "PublishAfterEdit" in dump["strings"], "官方产物没有带上编辑后的文本"
    print(f"[official-republish] edited text ok；官方/我方同 {official.stat().st_size} B，一致率 {rate:.3f}%")
    if rate < 100:
        print("  差异段：")
        for line in diff.splitlines():
            if "sprites[" in line:
                print("  " + line)
    return 0


if __name__ == "__main__":
    sys.exit(main())