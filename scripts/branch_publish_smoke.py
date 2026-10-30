"""分支发布验收：merged / separate 与官方 PublishHandler 产物逐字节一致，图集 PNG 逐像素一致。

官方基准由官方编辑器（FairyGUI-Editor + PublishHandler，fixture Branch / 分支 dev）生成，
已固化在 crates/fgui-publish/tests/fixtures/branch/golden/ 与 Rust 测试同名。

    python scripts/branch_publish_smoke.py
"""
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PUBLISH = ROOT / "target" / "release" / "publish-encode.exe"
IMGDIFF = ROOT / "target" / "release" / "imgdiff.exe"
FIXTURE = ROOT / "crates" / "fgui-publish" / "tests" / "fixtures" / "branch"
PROJECT = FIXTURE / "project"
GOLDEN = FIXTURE / "golden"
WORK = Path(r"C:\Temp\rea-branch-smoke")


def run(cmd, ok_codes=(0,)):
    r = subprocess.run(cmd, text=True, encoding="utf-8", errors="replace", capture_output=True)
    if r.returncode not in ok_codes:
        raise SystemExit(f"FAIL {' '.join(map(str, cmd))}\n{r.stdout}\n{r.stderr}")
    return r.stdout


def publish(mode: str, extra: list[str]) -> Path:
    out_dir = WORK / mode
    out_dir.mkdir(parents=True, exist_ok=True)
    out = out_dir / "Branch_fui.bytes"
    run(
        [
            str(PUBLISH),
            "from-xml",
            "--project",
            str(PROJECT),
            "--package",
            "Branch",
            "--from-scratch",
            "--branch-mode",
            mode,
            *extra,
            "--atlas-auto",
            "--atlas-png",
            str(out_dir / "Branch_atlas0.png"),
            "--out",
            str(out),
        ]
    )
    return out


def compare_bytes(got: Path, want: Path, label: str) -> None:
    if got.read_bytes() != want.read_bytes():
        raise SystemExit(f"{label} 字节与官方不一致：{got} vs {want}")


def compare_png(got: Path, want: Path, label: str) -> None:
    out = run([str(IMGDIFF), "--a", str(want), "--b", str(got), "--bg", "202020", "--alpha-model", "premult"])
    if '"diff_pixels": 0' not in out:
        raise SystemExit(f"{label} PNG 像素不一致：\n{out}")


def main() -> int:
    if not PUBLISH.exists() or not IMGDIFF.exists():
        print("请先 cargo build --release")
        return 2
    shutil.rmtree(WORK, ignore_errors=True)

    merged = publish("merged", ["--branch", "dev"])
    compare_bytes(merged, GOLDEN / "merged.bytes", "merged")
    compare_png(WORK / "merged" / "Branch_atlas0.png", GOLDEN / "merged_atlas0.png", "merged atlas")
    print(f"PASS merged: {merged.stat().st_size} B 逐字节一致，atlas PNG 0 差异")

    separate = publish("separate", [])
    compare_bytes(separate, GOLDEN / "separate.bytes", "separate")
    compare_png(
        WORK / "separate" / "Branch_atlas0.png", GOLDEN / "separate_atlas0.png", "separate atlas0"
    )
    compare_png(
        WORK / "separate" / "Branch_atlas0_dev.png",
        GOLDEN / "separate_atlas0_dev.png",
        "separate atlas0_dev",
    )
    print(f"PASS separate: {separate.stat().st_size} B 逐字节一致，双 atlas PNG 0 差异")
    return 0


if __name__ == "__main__":
    sys.exit(main())