#!/usr/bin/env python
"""干净 oracle（TestView / 运行时对象）的采集与对照。

为什么要有这一套：`tools/editor-capture` 抓的是**设计视图**（doc.content），必须手动
隐藏空 graph、设计态描边、loader 占位、visible=false 对象，且控制器页/root bgColor
等语义与运行时不完全一致。这里改抓官方编辑器的 **TestView + Test Camera**：
组件是真正的 `UIPackage` 运行时对象，背景/文字/gear/裁剪都走运行时路径。

做法（一个编辑器进程只测一个组件——实测 TestView 第二次 Start/Reload 会让编辑器退出）：
  1. 写 `C:/Temp/fgui-runtime-target.txt`，启动编辑器，`tools/editor-runtime-oracle` 插件
     输出 `C:/Temp/fgui-runtime/full-<Pkg>__<Comp>.png`（透明 alpha）+ JSON（内容中心/相机矩形）；
  2. 用 `capture_stage.mjs` 抓查看器同一组件的 `flat=1&scale=1&bg=<背景>`；
  3. 从运行时全画面裁出组件设计尺寸（背景按 TestView 实际垫的底色：有 root bgColor 用 bgColor，
     否则用插件实测到的预览底色（无则 #999999）；alpha bbox 不等于设计尺寸时在期望位置附近
     ±N 搜索最佳对齐）；
  4. 运行时裁剪按预乘 alpha 合成到背景，与查看器图逐像素比较（tolerance 12）。

前置：
  - `C:/Temp/rea-oracle2` 是 baseline_project 建的干净副本，里面装了
    `tools/editor-runtime-oracle`（并把 rea-capture 改名/移走）；
  - `fgui-http` 在 `--base` 上跑着（默认 7879），静态目录是当前 `apps/viewer/dist`。

用法：
  python scripts/runtime_oracle.py                     # 默认 runtime6 + 采集 + 对照
  python scripts/runtime_oracle.py --skip-editor       # 复用 C:/Temp/fgui-runtime 里已有的全画面
  python scripts/runtime_oracle.py --keys scripts/sets/runtime6.txt --max-items 2
  python scripts/runtime_oracle.py --keys scripts/sets/runtime-trans.txt
      # 过渡定格：key 写 `Pkg/Comp.xml@trans=<name>@t=<秒>`；官方 PlayTransition 播到该时刻，
      # 查看器用 ?trans=&at= 定格，逐像素对照（见 scripts/sets/runtime-trans.txt）
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import time
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_KEYS = ROOT / "scripts/sets/runtime6.txt"
DEFAULT_PROJECT = Path("C:/Temp/rea-oracle2")
DEFAULT_EDITOR = Path("C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe")
RUNTIME_DIR = Path("C:/Temp/fgui-runtime")
TARGET_FILE = Path("C:/Temp/fgui-runtime-target.txt")
RUNTIME_LOG = Path("C:/Temp/fgui-runtime.log")
# TestView 在运行时对象底下垫了一张**恰好等于内容尺寸**的不透明底色：组件有 root bgColor 时用它，
# 没有时用编辑器默认的 0.6 灰。实测（tools/editor-runtime-probe 进程内读 GGraph.color，2026-10-30）：
# WindowFrame 353x142 / ProgressBar 145x14 → rgba(0.600,0.600,0.600,1)=#999999；
# StartScene 1200x800（bgColorEnabled bgColor=#383838）→ rgba(0.220,0.220,0.220,1)=#383838。
# 对照背景必须跟它一致：组件边缘的半透明像素在官方画面里是合成到这块底色上的。
BG_DEFAULT = (153, 153, 153)
TOLERANCE = 12


def parse_key(
    spec: str,
) -> tuple[str, str | None, float | None, str | None, float | None, str | None, int | None]:
    """把 `Pkg/Comp.xml@trans=t0@t=0.25[@pre=show@preT=0.7]` 拆成
    (组件 key, 过渡名, 秒, 前置过渡名, 前置秒)。

    不写 @ 就是原来的默认页抓图。过渡定格靠官方 `GTransition.Play(1,0,t,t)` 与
    查看器 `?trans=<name>&at=<秒>` 对齐同一时刻。
    """
    base, _, rest = spec.partition("@")
    trans = None
    at = None
    pre = None
    pre_t = None
    mc = None
    frame = None
    for part in rest.split("@"):
        part = part.strip()
        if not part:
            continue
        k, _, v = part.partition("=")
        if k == "trans":
            trans = v.strip() or None
        elif k == "t":
            try:
                at = float(v)
            except ValueError:
                at = None
        elif k == "pre":
            pre = v.strip() or None
        elif k == "preT":
            try:
                pre_t = float(v)
            except ValueError:
                pre_t = None
        elif k == "mc":
            mc = v.strip() or None
        elif k == "frame":
            try:
                frame = int(v)
            except ValueError:
                frame = None
    return base.strip(), trans, at, pre, pre_t, mc, frame


def _safe(name: str) -> str:
    return "".join(ch if ch.isalnum() or ch in "_.-" else "_" for ch in name)


def slug_of(
    base: str,
    trans: str | None = None,
    at: float | None = None,
    pre: str | None = None,
    pre_t: float | None = None,
    mc: str | None = None,
    frame: int | None = None,
) -> str:
    slug = base.replace("/", "__").replace(".xml", "")
    if trans:
        slug += f"__{_safe(trans)}"
        if at is not None:
            slug += "_t%04dms" % round(at * 1000)
        if pre:
            slug += f"__pre_{_safe(pre)}"
            if pre_t is not None:
                slug += "_p%04dms" % round(pre_t * 1000)
    if mc:
        slug += f"__mc_{_safe(mc)}"
        if frame is not None:
            slug += f"_f{frame}"
    return slug


def read_keys(path: Path) -> list[str]:
    out = []
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        out.append(line)
    return out


def api_component(base: str, project: Path, key: str) -> dict:
    pkg, comp = key.split("/", 1)
    q = urllib.parse.urlencode({"project": str(project), "package": pkg, "component": comp})
    with urllib.request.urlopen(f"{base}/api/component?{q}", timeout=30) as r:
        return json.loads(r.read().decode("utf-8"))


def api_health(base: str) -> bool:
    try:
        with urllib.request.urlopen(f"{base}/api/health", timeout=5) as r:
            return json.loads(r.read().decode("utf-8")).get("ok") is True
    except Exception:
        return False


def hex_rgb(s: str | None) -> tuple[int, int, int] | None:
    if not s:
        return None
    s = s.strip().lstrip("#")
    if len(s) == 3:
        s = "".join(ch * 2 for ch in s)
    if len(s) != 6:
        return None
    try:
        return tuple(int(s[i : i + 2], 16) for i in (0, 2, 4))  # type: ignore[return-value]
    except ValueError:
        return None


def capture_runtime(
    project: Path, editor: Path, spec: str, slug: str, timeout: int = 120
) -> tuple[bool, int, str]:
    """启动一次编辑器抓 full PNG。返回 (ok, exit_code, log_tail)。"""
    full = RUNTIME_DIR / f"full-{slug}.png"
    meta = RUNTIME_DIR / f"{slug}.json"
    for p in (full, meta):
        p.unlink(missing_ok=True)
    TARGET_FILE.parent.mkdir(parents=True, exist_ok=True)
    TARGET_FILE.write_text(spec + "\n", encoding="utf-8")
    fairy = next(iter(sorted(project.glob("*.fairy"))), None)
    if fairy is None:
        return False, -1, f"missing project .fairy: {project}"
    code = -1
    try:
        r = subprocess.run(
            [str(editor), str(fairy)],
            cwd=str(project),
            timeout=timeout,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        code = r.returncode
    except subprocess.TimeoutExpired:
        return False, -1, f"editor timeout after {timeout}s"
    # 已知：个别组件 TestView 退出时会 segfault（139），但 PNG 已落盘；只要产物在就继续。
    ok = full.exists() and meta.exists()
    tail = ""
    if RUNTIME_LOG.exists():
        tail = "\n".join(RUNTIME_LOG.read_text(encoding="utf-8", errors="replace").splitlines()[-12:])
    return ok, code, tail


def capture_ours(
    base: str,
    project: Path,
    key: str,
    bg: tuple[int, int, int],
    out: Path,
    renderer: str = "",
    trans: str | None = None,
    at: float | None = None,
    pre: str | None = None,
    pre_t: float | None = None,
    mc: str | None = None,
    frame: int | None = None,
) -> bool:
    pkg, comp = key.split("/", 1)
    params = {
        "project": str(project),
        "package": pkg,
        "component": comp,
        "flat": "1",
        "scale": "1",
        "runtime": "1",
        "bg": "%02x%02x%02x" % bg,
        **({"renderer": renderer} if renderer else {}),
    }
    if trans:
        params["trans"] = trans
    if at is not None:
        params["at"] = repr(at)
    if pre:
        params["pre"] = pre
    if pre_t is not None:
        params["preT"] = repr(pre_t)
    if mc:
        params["mc"] = f"{mc}:{frame}" if frame is not None else mc
    q = urllib.parse.urlencode(params)
    url = f"{base}/?{q}"
    out.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        "node",
        str(ROOT / "scripts/capture_stage.mjs"),
        "--out",
        str(out),
        "--url",
        url,
        "--canvas-data",
        "--selector",
        ".pixi-canvas" if renderer == "pixi" else "canvas",
        "--key",
        key,
    ]
    if trans:
        # 过渡目标组件（如 MainView 的 newVersionPrompt）首次可见时要加载嵌套资源，
        # 1.4s 的默认 settle 不够，画面会停在冻结前的帧上。
        cmd += ["--wait", "15000"]
    r = subprocess.run(
        cmd,
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=180,
    )
    if r.returncode != 0 or not out.exists():
        print(r.stdout[-800:])
        print(r.stderr[-800:])
        return False
    return True


def touches_edge(rgba: np.ndarray, bg: tuple[int, int, int], tol: int = 5) -> bool:
    """内容是否贴到组件四边；贴边意味着预览/截图可能把它裁掉。"""
    d = np.abs(rgba[..., :3].astype(np.int16) - np.asarray(bg, dtype=np.int16)).max(axis=2)
    m = d > tol
    return bool(m[0].any() or m[-1].any() or m[:, 0].any() or m[:, -1].any())


def composite_premult(rgba: np.ndarray, bg: tuple[int, int, int]) -> np.ndarray:
    """运行时 RT 是预乘 alpha：显示色 = rgb + bg×(1−alpha)。"""
    a = rgba[..., 3:4].astype(np.float64) / 255.0
    rgb = rgba[..., :3].astype(np.float64)
    out = rgb + np.asarray(bg, dtype=np.float64) * (1.0 - a)
    return np.clip(out, 0, 255).round().astype(np.uint8)


def diff_stats(a: np.ndarray, b: np.ndarray, tol: int = TOLERANCE) -> dict:
    d = np.abs(a.astype(np.int16) - b.astype(np.int16)).max(axis=2)
    mask = d > tol
    n = int(d.size)
    px = int(mask.sum())
    bbox = None
    if px:
        ys, xs = np.where(mask)
        bbox = [int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())]
    return {
        "diffPixels": px,
        "ratio": px / n if n else 1.0,
        "maxDelta": int(d.max()) if n else 0,
        "bbox": bbox,
    }


def choose_crop(
    full: Image.Image,
    w: int,
    h: int,
    expected: tuple[int, int],
    ours: np.ndarray,
    bg: tuple[int, int, int],
    search: int,
) -> tuple[Image.Image, dict, tuple[int, int], int]:
    """返回 (最佳裁剪, 差异统计, 偏移, 搜索半径)。alpha bbox 正好是设计尺寸时以 bbox 为准。"""
    alpha_bbox = full.getchannel("A").getbbox()
    if alpha_bbox is None:
        raise RuntimeError("runtime full image is fully transparent")
    bw, bh = alpha_bbox[2] - alpha_bbox[0], alpha_bbox[3] - alpha_bbox[1]
    if (bw, bh) == (w, h):
        base = (alpha_bbox[0], alpha_bbox[1])
        radius = min(search, 2)
    else:
        base = expected
        radius = search

    best = None
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            x0, y0 = base[0] + dx, base[1] + dy
            if x0 < 0 or y0 < 0 or x0 + w > full.width or y0 + h > full.height:
                continue
            crop = full.crop((x0, y0, x0 + w, y0 + h))
            arr = composite_premult(np.asarray(crop), bg)
            stat = diff_stats(arr, ours)
            score = (stat["diffPixels"], abs(dx) + abs(dy), dx, dy)
            if best is None or score < best[0]:
                best = (score, crop, stat, (dx, dy))
    if best is None:
        raise RuntimeError("no valid crop position")
    _, crop, stat, off = best
    return crop, stat, off, radius


def git_fingerprint() -> dict | None:
    try:
        out = subprocess.check_output(
            [
                "node",
                "-e",
                "import('./scripts/lib/fingerprint.mjs').then(m=>console.log(JSON.stringify(m.fingerprint())))",
            ],
            cwd=str(ROOT),
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=60,
        )
        return json.loads(out)
    except Exception:
        return None


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--keys", default=str(DEFAULT_KEYS))
    ap.add_argument("--project", default=str(DEFAULT_PROJECT))
    ap.add_argument("--editor", default=str(DEFAULT_EDITOR))
    ap.add_argument("--base", default="http://127.0.0.1:7879")
    ap.add_argument("--outdir", default=str(ROOT / "refs/runtime"))
    ap.add_argument("--skip-editor", action="store_true", help="复用 C:/Temp/fgui-runtime 里已有的 full PNG")
    ap.add_argument("--max-items", type=int, default=0)
    ap.add_argument("--search", type=int, default=6, help="非整尺寸 alpha bbox 时的对齐搜索半径")
    ap.add_argument("--tolerance", type=int, default=TOLERANCE)
    ap.add_argument(
        "--renderer",
        default="",
        help="viewer 渲染后端：pixi 时抓 .pixi-canvas（默认 canvas）",
    )
    args = ap.parse_args()

    keys_path = Path(args.keys)
    keys = read_keys(keys_path)
    if args.max_items > 0:
        keys = keys[: args.max_items]
    project = Path(args.project)
    editor = Path(args.editor)
    outdir = Path(args.outdir)
    base = args.base.rstrip("/")

    if not api_health(base):
        print(f"FAIL: fgui-http not reachable at {base}（先起 --static apps/viewer/dist）")
        return 2
    if not args.skip_editor and not (project / "plugins/rea-runtime-oracle/main.lua").exists():
        print(f"FAIL: {project}/plugins/rea-runtime-oracle 未安装；先复制 tools/editor-runtime-oracle")
        return 2

    (outdir / "ref").mkdir(parents=True, exist_ok=True)
    (outdir / "ours").mkdir(parents=True, exist_ok=True)
    (outdir / "logs").mkdir(parents=True, exist_ok=True)
    (outdir / "meta").mkdir(parents=True, exist_ok=True)
    (outdir / "targets.txt").write_text("\n".join(keys) + "\n", encoding="utf-8")

    rows = []
    selected = []
    started = time.time()
    for i, spec in enumerate(keys, 1):
        key, trans, at, pre, pre_t, mc, frame = parse_key(spec)
        pkg, comp = key.split("/", 1)
        slug = slug_of(key, trans, at, pre, pre_t, mc, frame)
        extra = f" (trans={trans}, t={at}s)" if trans else ""
        if mc:
            extra += f" (mc={mc}, frame={frame})"
        print(f"[{i}/{len(keys)}] {spec}{extra}")
        try:
            meta_api = api_component(base, project, key)
            size = meta_api.get("size") or "0,0"
            w, h = (int(round(float(x))) for x in size.split(",")[:2])
            ra = meta_api.get("root_attrs") or {}
            bg_hex = ra.get("bgColor") if str(ra.get("bgColorEnabled", "")).lower() == "true" else None
            bg = hex_rgb(bg_hex) or BG_DEFAULT
            bg_source = "rootBgColor" if bg_hex else "default"

            entry = {
                "key": spec,
                "baseKey": key,
                "trans": trans,
                "at": at,
                "pre": pre,
                "preT": pre_t,
                "mc": mc,
                "frame": frame,
                "slug": slug,
                "package": pkg,
                "component": comp,
                "size": [w, h],
                "bg": "#%02x%02x%02x" % bg,
                "capture": {},
            }

            if not args.skip_editor:
                ok, code, tail = False, -1, ""
                for attempt in range(3):
                    ok, code, tail = capture_runtime(project, editor, spec, slug)
                    if ok:
                        # 编辑器有时会把 inspector 弹窗（270x255）当成 docContainer 的第一个子节点；
                        # 插件已按设计尺寸选对象，这里再校一次，尺寸不对就重抓。
                        try:
                            m = json.loads((RUNTIME_DIR / f"{slug}.json").read_text(encoding="utf-8"))
                            if (m.get("width"), m.get("height")) != (w, h):
                                ok = False
                                tail += chr(10) + "size mismatch %sx%s != %sx%s" % (m.get('width'), m.get('height'), w, h)
                        except Exception as e:
                            ok = False
                            tail += chr(10) + "meta unreadable: %s" % e
                    if ok:
                        break
                    print(f"  retry editor capture ({attempt + 1}/3) exit={code}")
                    time.sleep(1.2)
                entry["capture"] = {"ok": ok, "exit": code, "tail": tail, "attempts": attempt + 1}
                if not ok:
                    raise RuntimeError(f"编辑器抓图失败 exit={code}：{tail[-400:]}")
                if code not in (0, 139):
                    entry["capture"]["warning"] = f"editor exit={code}"
            full_path = RUNTIME_DIR / f"full-{slug}.png"
            meta_path = RUNTIME_DIR / f"{slug}.json"
            if not full_path.exists() or not meta_path.exists():
                raise RuntimeError(f"缺运行时产物 {full_path} / {meta_path}")
            meta = json.loads(meta_path.read_text(encoding="utf-8"))
            if (meta.get("width"), meta.get("height")) != (w, h):
                entry["capture"]["sizeMismatch"] = [meta.get("width"), meta.get("height")]
            # 官方 PlayTransition 的实际起点比名义 t 晚 1 帧左右（GTween 延迟回调）。
            # 插件把实测 elapsed 写进 meta，查看器用它定格到同一时刻；名义 t 只用于 slug。
            if trans and meta.get("transitionElapsed") is not None:
                entry["atNominal"] = at
                at = round(float(meta["transitionElapsed"]), 4)
                entry["at"] = at
            # 没有 root bgColor 时，以插件实测到的 TestView 底色为准（旧插件不报就用 BG_DEFAULT）。
            if not bg_hex:
                bd = hex_rgb(meta.get("backdrop"))
                if bd:
                    bg = bd
                    bg_source = "testViewBackdrop"
                entry["bg"] = "#%02x%02x%02x" % bg
            entry["bgSource"] = bg_source

            ours_path = outdir / "ours" / f"{slug}.png"
            if not capture_ours(base, project, key, bg, ours_path, args.renderer, trans, at, pre, pre_t, mc, frame):
                raise RuntimeError("查看器抓图失败")
            ours = np.asarray(Image.open(ours_path).convert("RGB"))
            if ours.shape[0] != h or ours.shape[1] != w:
                raise RuntimeError(f"查看器尺寸 {ours.shape[1]}x{ours.shape[0]} ≠ 组件 {w}x{h}")

            full = Image.open(full_path).convert("RGBA")
            expected = meta.get("expectedTopLeft")
            if not expected:
                # 兼容旧版插件 JSON（只有 center + crop）：按中心/设计尺寸反推。
                cx, cy = meta.get("center") or (0, 0)
                expected = [round(cx - w / 2), round(cy - h / 2)]
            expected = tuple(int(v) for v in expected)
            crop, stat, off, radius = choose_crop(full, w, h, expected, ours, bg, args.search)
            ref_path = outdir / "ref" / f"{slug}.png"
            Image.fromarray(composite_premult(np.asarray(crop), bg)).save(ref_path)

            row = {
                **entry,
                "ref": f"ref/{slug}.png",
                "ours": f"ours/{slug}.png",
                "width": w,
                "height": h,
                "offset": list(off),
                "searchRadius": radius,
                "expectedTopLeft": list(expected),
                **stat,
            }
            row["pass05"] = (not row.get("error")) and row["ratio"] <= 0.005
            row["pass1"] = (not row.get("error")) and row["ratio"] <= 0.01
            row["touchesEdge"] = touches_edge(ours, bg)
            rows.append(row)
            selected.append(row)
            status = "PASS" if row["pass05"] else ("WARN" if row["pass1"] else "FAIL")
            print(
                f"  {status} {row['diffPixels']}px / {row['ratio'] * 100:.3f}% "
                f"offset={off} radius={radius} bg={row['bg']}"
            )
            if row["touchesEdge"]:
                print("    WARN 内容贴到组件边缘；预览/截图可能只保留组件区域，考虑加大组件或 align/vAlign")
            if not args.skip_editor and RUNTIME_LOG.exists():
                shutil.copyfile(RUNTIME_LOG, outdir / "logs" / f"{slug}.log")
            shutil.copyfile(meta_path, outdir / "meta" / f"{slug}.json")
        except Exception as e:
            rows.append(
                {
                    "key": spec,
                    "baseKey": key,
                    "trans": trans,
                    "at": at,
                    "pre": pre,
                    "preT": pre_t,
                    "mc": mc,
                    "frame": frame,
                    "slug": slug,
                    "package": pkg,
                    "component": comp,
                    "error": str(e),
                    "ratio": 1.0,
                    "diffPixels": -1,
                    "maxDelta": -1,
                    "bbox": None,
                    "pass05": False,
                    "pass1": False,
                }
            )
            print(f"  ERROR {e}")

    total = len(rows)
    good = [r for r in rows if not r.get("error")]
    p05 = sum(1 for r in good if r["pass05"])
    p1 = sum(1 for r in good if r["pass1"])
    summary = {
        "generatedAt": datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z"),
        "project": str(project),
        "keysFile": str(keys_path),
        "selectMode": "fixed",
        "alphaModel": "premult",
        "oracle": "testview-runtime",
        "startedAt": datetime.fromtimestamp(started, tz=timezone.utc)
        .isoformat(timespec="milliseconds")
        .replace("+00:00", "Z"),
        "fingerprint": git_fingerprint(),
        "total": total,
        "captured": len(good),
        "pass05": p05,
        "pass1": p1,
        "passRate05": p05 / total if total else 0.0,
        "passRate1": p1 / total if total else 0.0,
        "rows": rows,
    }
    (outdir / "results.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    manifest = {
        "generatedAt": summary["generatedAt"],
        "project": str(project),
        "oracle": "testview-runtime",
        "selected": selected,
    }
    (outdir / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    print()
    print(f"pass@0.5%: {p05}/{total} = {summary['passRate05'] * 100:.3f}%")
    print(f"pass@1.0%: {p1}/{total} = {summary['passRate1'] * 100:.3f}%")
    for r in rows:
        if r.get("error"):
            print(f"ERR  {r['key']}: {r['error']}")
        else:
            print(f"{'PASS' if r['pass05'] else ('WARN' if r['pass1'] else 'FAIL')} {r['key']:<28} {r['ratio'] * 100:7.3f}% {r['diffPixels']:>7}px")
    print(f"results: {outdir / 'results.json'}")
    return 0 if all(not r.get("error") for r in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
