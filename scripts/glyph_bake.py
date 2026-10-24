"""官方 glyph atlas 烘焙：从编辑器抓图生成 atlas + advance/bearing 度量。

单字/双字模式：
  node scripts/glyph_fixture.mjs --out C:/Temp/fgui-glyph-probe --chars H,g --size 12
  用 FairyGUI-Editor 打开 glyph.fairy，等待 rea-capture 抓图到 C:/Temp/fgui-official
  python scripts/glyph_bake.py --captures C:/Temp/fgui-official \
      --chars H,g --size 12 --text Hg --out refs/glyph-atlas

字符网格模式（多字号）：
  node scripts/glyph_fixture.mjs --grid --out C:/Temp/fgui-glyph-grid \
      --chars "H,g,确,定" --sizes 10,12,16,20,32 --text Hg
  python scripts/glyph_bake.py --grid C:/Temp/fgui-glyph-grid/grid-manifest.json \
      --captures C:/Temp/fgui-official --metrics C:/Temp/fgui-text-metrics.log \
      --out refs/glyph-atlas
"""
import argparse
import json
import re
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from png_stats import read_png  # noqa: E402

BG = 32.0
GUTTER = 2


def coverage(path: Path) -> np.ndarray:
    """从官方抓图还原字模覆盖率 coverage ∈ [0,1]。

    官方 CaptureCamera 的抓图是 sRGB 空间 straight-alpha 合成的结果：每次合成
    rgb 被乘一次覆盖率，alpha 通道也被乘一次 coverage，因此
    - 透明底抓图（格子 text 直接画在透明背景上）：rgb = color*coverage，
      alpha = coverage²  →  coverage = sqrt(alpha)；
    - 不透明底抓图（底下有 #202020 的 bg graph）：rgb = BG + (color-BG)*coverage，
      alpha = 1-coverage+coverage²（同样的 alpha 平方痕迹），
      →  coverage = (rgb.min-BG)/(255-BG)。
    背景是否透明用「是否真的存在全透明像素」判断，不能用 alpha.min()：不透明底的
    文字抗锯齿像素 alpha 也可能低到 0.4，会被误判成透明抓图（atlas-16 曾被这样烘坏）。
    注意：20px 以上的 Grid 抓图整张画布带透明留白（网格组件比画布小），全图判断会
    误走 sqrt 分支、把不透明底的整格都算成 ink；所以 bake_grid 按 cell 逐格用
    coverage_rgba() 判断（见 opaque 参数）。
    """
    w, h, px = read_png(str(path))
    arr = np.frombuffer(px, dtype=np.uint8).reshape(h, w, 4).astype(np.float32)
    return coverage_rgba(arr)


def coverage_rgba(arr: np.ndarray, opaque: bool | None = None) -> np.ndarray:
    """arr 为 HxWx4 uint8/float；opaque=None 时按全图透明像素比例判断。"""
    alpha = arr[:, :, 3] / 255.0
    if opaque is None:
        opaque = float((alpha < 0.004).mean()) <= 0.01
    if not opaque:
        return np.sqrt(alpha)
    rgb = arr[:, :, :3]
    return np.clip((rgb.min(axis=2) - BG) / (255.0 - BG), 0.0, 1.0)


def ink_bbox(cov: np.ndarray, threshold: float = 0.1):
    ys, xs = np.where(cov > threshold)
    if len(xs) == 0:
        return None
    return int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1


def find_all(template: np.ndarray, target: np.ndarray, threshold: float = 0.02):
    th, tw = template.shape
    hh, ww = target.shape
    hits = []
    for y in range(0, hh - th + 1):
        for x in range(0, ww - tw + 1):
            d = np.abs(target[y : y + th, x : x + tw] - template)
            if float(d.mean()) < threshold:
                hits.append((x, y, float(d.mean())))
    uniq = []
    for x, y, m in sorted(hits, key=lambda v: (v[0], v[1])):
        if any(abs(x - ux) <= 1 and abs(y - uy) <= 1 for ux, uy, _ in uniq):
            continue
        uniq.append((x, y, m))
    return uniq


def compose(glyphs, text: str, width: int, height: int):
    out = np.zeros((height, width), dtype=np.float32)
    pen = GUTTER
    for ch in text:
        g = glyphs[ch]
        mask = g["mask"]
        x = pen + g["bearingX"]
        y = GUTTER + g["bearingY"]
        if mask.size:
            mh = min(mask.shape[0], out.shape[0] - y)
            mw = min(mask.shape[1], out.shape[1] - x)
            if mh > 0 and mw > 0:
                out[y : y + mh, x : x + mw] = mask[:mh, :mw]
        pen += g["advance"]
    return out


def save_atlas(out_dir: Path, size: int, glyphs, bold: bool = False):
    from PIL import Image

    pad = 1
    total_w = sum(max(1, g["mask"].shape[1]) + pad * 2 for g in glyphs.values())
    max_h = max(max(1, g["mask"].shape[0]) + pad * 2 for g in glyphs.values())
    atlas = np.zeros((max_h, total_w, 4), dtype=np.uint8)
    x = 0
    packed = {}
    for ch, g in glyphs.items():
        mask = g["mask"]
        h, w = mask.shape if mask.size else (0, 0)
        if h and w:
            atlas[pad : pad + h, x + pad : x + pad + w, :3] = 255
            atlas[pad : pad + h, x + pad : x + pad + w, 3] = np.clip(mask * 255.0, 0, 255).astype(np.uint8)
        packed[ch] = {
            "x": x + pad if w else 0,
            "y": pad if h else 0,
            "w": w,
            "h": h,
            "bearingX": g["bearingX"],
            "bearingY": g["bearingY"],
            "advance": g["advance"],
        }
        x += max(1, w) + pad * 2
    out_dir.mkdir(parents=True, exist_ok=True)
    suffix = "-bold" if bold else ""
    image_name = f"atlas-{size}{suffix}.png"
    Image.fromarray(atlas, "RGBA").save(out_dir / image_name)
    data = {
        "fontSize": size,
        "bold": bold,
        "lineHeight": round(1.25 * size),
        "image": image_name,
        "glyphs": packed,
    }
    (out_dir / f"atlas-{size}{suffix}.json").write_text(
        json.dumps(data, indent=2, ensure_ascii=False), encoding="utf-8"
    )
    return data


def parse_metrics(path: Path):
    """解析 rea-capture 的度量日志。

    textW 含左右 gutter；单行 advance 取 line[0].w。没有 line 信息时回退 textW-4。
    """
    if not path.exists():
        raise SystemExit(f"metrics not found: {path}")
    result = {}
    cur = None
    info = {}

    def flush():
        nonlocal cur
        if cur is None:
            return
        if "lineW" in info:
            result[cur] = info["lineW"]
        elif "textW" in info:
            result[cur] = max(0.0, info["textW"] - 2 * GUTTER)
        cur = None
        info.clear()

    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        m = re.match(r"TEXT\s+(\S+)/(\S+)\s+.*\btext=(.*)$", line)
        if m:
            flush()
            cur = (m.group(2), m.group(3))
            continue
        if cur:
            mw = re.search(r"textW=([0-9.]+)", line)
            if mw:
                info["textW"] = float(mw.group(1))
            ml = re.search(r"line\[0\].*?\bw=([0-9.]+)", line)
            if ml:
                info["lineW"] = float(ml.group(1))
    flush()
    return result


def bake_grid(manifest_path: Path, captures: Path, metrics_path: Path, out_dir: Path):
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    metrics = parse_metrics(metrics_path)
    index = {}
    for entry in manifest["sizes"]:
        fs = entry["fontSize"]
        comp = f"GridB{fs}" if entry.get("bold") else f"Grid{fs}"
        # 逐格判断底色：大字号 Grid 抓图整张画布带透明留白，全图判断会把
        # 不透明底误当透明底（sqrt(alpha) 把整格都算成 ink，atlas-20/24/30/32
        # 就是这样烘坏的）。字形在格子左上，右下角像素必为背景。
        gw, gh, gpx = read_png(str(captures / entry["capture"]))
        grid_arr = np.frombuffer(gpx, dtype=np.uint8).reshape(gh, gw, 4).astype(np.float32)
        glyphs = {}
        for cell in entry["cells"]:
            ch = cell["ch"]
            x, y = cell["x"], cell["y"]
            cell_arr = grid_arr[y : y + entry["cell"], x : x + entry["cell"]]
            opaque_cell = bool(cell_arr.size) and float(cell_arr[-1, -1, 3]) > 128
            region = coverage_rgba(cell_arr, opaque=opaque_cell)
            box = ink_bbox(region, 0.02)
            tw = metrics.get((comp, ch))
            if tw is None:
                raise SystemExit(f"no textW for {comp}/{ch!r} in {metrics_path}")
            if box is None:
                glyphs[ch] = {"mask": np.zeros((0, 0), dtype=np.float32), "bearingX": 0, "bearingY": 0, "advance": int(round(tw))}
                continue
            x0, y0, x1, y1 = box
            glyphs[ch] = {
                "mask": region[y0:y1, x0:x1],
                "bearingX": x0 - GUTTER,
                "bearingY": y0 - GUTTER,
                "advance": int(round(tw)),
            }
        data = save_atlas(out_dir, fs, glyphs, bool(entry.get("bold")))
        label = f"{fs}px" + (" bold" if entry.get("bold") else "")
        print(f"{label}: {len(glyphs)} glyphs -> {data['image']}")
        for label in ("validation", "cjk", "sample"):
            val = entry.get(label)
            capture = captures / val["capture"] if val else None
            if capture and capture.exists() and all(ch in glyphs for ch in val["text"]):
                target = coverage(capture)
                out = compose(glyphs, val["text"], target.shape[1], target.shape[0])
                d = np.abs(out - target)
                print(f"  {label} {val['text']}: mae={d.mean():.4f} gt12={(d > 12 / 255).mean() * 100:.2f}%")
        key = f"{fs}|bold" if entry.get("bold") else str(fs)
        index[key] = data["image"].replace(".png", ".json")
    (out_dir / "index.json").write_text(
        json.dumps({"sizes": index}, indent=2, ensure_ascii=False), encoding="utf-8"
    )
    print(f"index: {out_dir / 'index.json'}")


def report_charset(out_dir: Path, charset_path: Path):
    """按工程字符集报告每套 atlas 的缺字情况（不参与烘焙，只做校验）。

    字符集文件由 scripts/collect_charset.mjs 生成（纯字符、按码点排序）。
    viewer 只要有一个字符缺字模就整串回退 fillText，所以这里按「元素级」口径
    报缺口；空格必须显式列出（glyph_fixture 的网格会过滤空格）。
    """
    if not charset_path.exists():
        raise SystemExit(f"charset not found: {charset_path}")
    seen = set()
    chars = []
    for ch in charset_path.read_text(encoding="utf-8", errors="replace"):
        if ord(ch) < 0x20 or ch == "\x7f" or ch in seen:
            continue
        seen.add(ch)
        chars.append(ch)
    atlases = []
    for p in sorted(out_dir.glob("atlas-*.json")):
        data = json.loads(p.read_text(encoding="utf-8"))
        glyphs = data.get("glyphs", {})
        missing = [ch for ch in chars if ch not in glyphs]
        key = f"{data.get('fontSize')}|bold" if data.get("bold") else str(data.get("fontSize"))
        atlases.append(
            {
                "key": key,
                "file": p.name,
                "glyphs": len(glyphs),
                "charsetCount": len(chars),
                "missing": missing,
                "missingCount": len(missing),
                "coverage": (len(chars) - len(missing)) / len(chars) * 100 if chars else 0.0,
            }
        )
        sample = "".join("(space)" if ch == " " else ch for ch in missing[:20])
        print(
            f"charset {key}: {len(chars) - len(missing)}/{len(chars)} = "
            f"{(len(chars) - len(missing)) / len(chars) * 100 if chars else 0:.2f}%"
            + (f", missing {len(missing)}: {sample}" if missing else ", no missing")
        )
    if not atlases:
        print(f"charset report skipped: no atlas-*.json in {out_dir}")
        return
    report = {"charset": str(charset_path), "charsetCount": len(chars), "atlases": atlases}
    (out_dir / "charset-report.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8"
    )
    bad = [a for a in atlases if a["missingCount"]]
    if bad:
        print("warning: atlas 缺字形，viewer 会整串回退 fillText（见 charset-report.json）")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--captures", default="C:/Temp/fgui-official")
    ap.add_argument("--chars", default="H,g")
    ap.add_argument("--size", type=int, default=12)
    ap.add_argument("--text", default="")
    ap.add_argument("--out", default="refs/glyph-atlas")
    ap.add_argument("--grid", default="", help="字符网格 manifest.json")
    ap.add_argument("--metrics", default="C:/Temp/fgui-text-metrics.log")
    ap.add_argument("--charset", default="", help="工程字符集文件（collect_charset.mjs 产物）")
    ap.add_argument(
        "--report-only",
        action="store_true",
        help="只对现有 atlas 做字符集覆盖校验，不重新烘焙（需配合 --out/--charset）",
    )
    args = ap.parse_args()

    if args.report_only:
        if not args.charset:
            raise SystemExit("--report-only requires --charset")
        report_charset(Path(args.out), Path(args.charset))
        return

    if args.grid:
        bake_grid(Path(args.grid), Path(args.captures), Path(args.metrics), Path(args.out))
        if args.charset:
            report_charset(Path(args.out), Path(args.charset))
        return

    captures = Path(args.captures)
    chars = [c for c in args.chars.split(",") if c]
    glyphs = {}
    for ch in chars:
        single = captures / f"Glyph__{ch}{args.size}.png"
        pair = captures / f"Glyph__{ch}{ch}{args.size}.png"
        if not single.exists() or not pair.exists():
            raise SystemExit(f"missing capture: {single} / {pair}")
        cov = coverage(single)
        box = ink_bbox(cov)
        if box is None:
            raise SystemExit(f"no ink in {single}")
        x0, y0, x1, y1 = box
        mask = cov[y0:y1, x0:x1]
        hits = find_all(mask, coverage(pair))
        if len(hits) < 2:
            raise SystemExit(f"need two matches in {pair}, got {hits}")
        advance = hits[1][0] - hits[0][0]
        glyphs[ch] = {
            "mask": mask,
            "bearingX": x0 - GUTTER,
            "bearingY": y0 - GUTTER,
            "advance": advance,
        }
        print(f"{ch}: bbox={box} advance={advance} bearing=({x0 - GUTTER},{y0 - GUTTER})")

    data = save_atlas(Path(args.out), args.size, glyphs)
    print(f"atlas: {Path(args.out) / data['image']} ({len(glyphs)} glyphs)")

    if args.text:
        target_path = captures / f"Glyph__{args.text}{args.size}.png"
        if target_path.exists() and all(ch in glyphs for ch in args.text):
            target = coverage(target_path)
            out = compose(glyphs, args.text, target.shape[1], target.shape[0])
            d = np.abs(out - target)
            print(f"validate {args.text}: mae={d.mean():.4f} gt12={(d > 12 / 255).mean() * 100:.2f}%")
        else:
            print(f"validate skipped: {target_path}")

    if args.charset:
        report_charset(Path(args.out), Path(args.charset))


if __name__ == "__main__":
    main()
