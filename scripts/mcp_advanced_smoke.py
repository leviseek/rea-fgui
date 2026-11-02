"""MCP 命令层闭环验收：fgui_set → fgui_undo（toggle 重做）→ fgui_publish。

前置：C:/Temp/fgui-baseline2 存在；脚本会复制一份到 C:/Temp/rea-mcp-adv。
"""
import hashlib
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mcp_smoke import Client  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target" / "release" / "fgui-mcp.exe"
SOURCE = Path(r"C:\Temp\fgui-baseline2")
PROJECT = Path(r"C:\Temp\rea-mcp-adv")
OUT = Path(r"C:\Temp\rea-mcp-adv-out")


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    if not EXE.exists():
        print(f"missing {EXE}")
        return 2
    if not SOURCE.is_dir():
        print(f"missing fixture {SOURCE}")
        return 2
    shutil.rmtree(PROJECT, ignore_errors=True)
    shutil.copytree(SOURCE, PROJECT)
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)

    c = Client(EXE)
    try:
        c.request(
            "initialize",
            {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "mcp-adv-smoke", "version": "0"},
            },
        )
        c.notify("notifications/initialized")

        comp = c.call(
            "fgui_read",
            {"project": str(PROJECT), "package": "Basic", "component": "Button.xml"},
        )
        target = next(e for e in comp["elements"] if e["kind"] == "text" and "text" in e["attrs"])
        elem = target["id"] or target["name"]
        file = Path(comp["file"])
        before = file.read_bytes()

        set_report = c.call(
            "fgui_set",
            {
                "project": str(PROJECT),
                "package": "Basic",
                "component": "Button.xml",
                "element": elem,
                "attrs": {"text": "MCP-undo-probe"},
            },
        )
        assert set_report["written"], set_report
        assert set_report["files"], set_report
        after = file.read_bytes()
        assert after != before, "set did not change file"

        undo = c.call("fgui_undo", {"project": str(PROJECT)})
        assert undo["undone"] and undo["report"]["written"], undo
        assert file.read_bytes() == before, "undo did not restore bytes"

        redo = c.call("fgui_undo", {"project": str(PROJECT)})
        assert redo["undone"] and redo["report"]["written"], redo
        assert file.read_bytes() == after, "second undo should redo the edit"

        out = OUT / "Basic_fui.bytes"
        pub = c.call(
            "fgui_publish",
            {
                "project": str(PROJECT),
                "package": "Basic",
                "out": str(out),
                "from_scratch": True,
            },
        )
        assert out.is_file(), pub
        official = SOURCE / "ui_dist" / "Basic_fui.bytes"
        assert out.stat().st_size == official.stat().st_size, (
            out.stat().st_size,
            official.stat().st_size,
        )
        assert sha(out) == sha(official), "published bytes differ from official"
        print(f"[undo] set -> undo -> redo ok; [publish] {pub['bytes']} B byte-identical")

        branch = ROOT / "crates" / "fgui-publish" / "tests" / "fixtures" / "branch"
        for name, extra in (
            ("merged", {"branch_mode": "merged", "branch": "dev"}),
            ("separate", {"branch_mode": "separate"}),
        ):
            bout = OUT / f"Branch_{name}.bytes"
            c.call(
                "fgui_publish",
                {
                    "project": str(branch / "project"),
                    "package": "Branch",
                    "out": str(bout),
                    "from_scratch": True,
                    **extra,
                },
            )
            assert bout.read_bytes() == (branch / "golden" / f"{name}.bytes").read_bytes(), (
                f"branch {name} bytes differ from official"
            )
        print("[branch] merged 469 B / separate 806 B byte-identical")
        return 0
    finally:
        c.close()


if __name__ == "__main__":
    sys.exit(main())