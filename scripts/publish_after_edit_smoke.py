"""编辑后重发布融合回归：改 XML → 从零发布 → 改回 → 与官方字节一致。

这不是官方编辑器的重新发布对照（那一步仍需编辑器）；它证明本项目的
「编辑 → 发布」链路确实把改动带进产物，并且改回后能回到官方字节。
"""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = Path(r"C:\Temp\fgui-baseline2")
PROJECT = Path(r"C:\Temp\rea-publish-edit")
EXE = ROOT / "target" / "release" / "publish-encode.exe"
DUMP = ROOT / "target" / "release" / "publish-dump.exe"
OFFICIAL = SRC / "ui_dist" / "Basic_fui.bytes"


def run(cmd):
    r = subprocess.run(cmd, cwd=ROOT, text=True, encoding="utf-8", capture_output=True)
    if r.returncode != 0:
        raise SystemExit(f"FAIL {' '.join(map(str, cmd))}\n{r.stdout}\n{r.stderr}")
    return r.stdout


def main() -> int:
    if not EXE.exists() or not DUMP.exists():
        print("请先 cargo build --release")
        return 2
    if not OFFICIAL.is_file():
        print(f"missing fixture {OFFICIAL}")
        return 2
    shutil.rmtree(PROJECT, ignore_errors=True)
    shutil.copytree(SRC, PROJECT)

    button = PROJECT / "assets" / "Basic" / "Button" / "Checkbox_as.xml"
    original = button.read_bytes()
    text = original.decode("utf-8")
    edited, n = re.subn(r'text="Title"', 'text="PublishAfterEdit"', text, count=1)
    assert n == 1, "Checkbox_as.xml 没有 text=\"Title\""
    button.write_text(edited, encoding="utf-8")

    out_edit = PROJECT / "Basic_edit.bytes"
    run([str(EXE), "from-xml", "--project", str(PROJECT), "--package", "Basic",
         "--from-scratch", "--atlas-auto", "--out", str(out_edit)])
    dump = json.loads(run([str(DUMP), "--json", str(out_edit)]))
    assert "PublishAfterEdit" in dump["strings"], "编辑后的文本没有进入发布字符串表"
    assert out_edit.read_bytes() != OFFICIAL.read_bytes(), "编辑后产物不应与官方一致"

    button.write_bytes(original)
    out_restored = PROJECT / "Basic_restored.bytes"
    run([str(EXE), "from-xml", "--project", str(PROJECT), "--package", "Basic",
         "--from-scratch", "--atlas-auto", "--out", str(out_restored)])
    assert out_restored.read_bytes() == OFFICIAL.read_bytes(), "改回后发布未回到官方字节"

    print(f"[publish-after-edit] edited strings ok；改回后 {out_restored.stat().st_size} B 与官方一致")
    return 0


if __name__ == "__main__":
    sys.exit(main())