"""官方 glyph atlas 烘焙：从编辑器抓图的单字/双字组件生成 atlas + 度量。

前置：
  node scripts/glyph_fixture.mjs --out C:/Temp/fgui-glyph-probe --chars H,g --size 12
  用 FairyGUI-Editor 打开 glyph.fairy，等待 rea-capture 抓图到 C:/Temp/fgui-official

用法：
  python scripts/glyph_bake.py --captures C:/Temp/fgui-official \
      --chars H,g --size 12 --text Hg --out refs/glyph-atlas
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from png_stats import read_png  # noqa: E402

BG = 32.0
GUTTER = 2


def coverage(path: Path) -> np.ndarray:
    w, h, px = read_png(str(path))
    arr = np.frombuffer(px, dtype=np.uint8).reshape(h, w, 4).astype(np.float32)
    rgb = arr[:, :, :3]
    alpha = arr[:, :, 3:4] / 255.0
    return np.clip((rgb.min(axis=2) - BG) / (255.0 - BG), 0.0, 1.0) * alpha[:, :, 0]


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
        out[y : y + mask.shape[0], x : x + mask.shape[1]] = mask
        pen += g["advance"]
    return out


def save_atlas(out_dir: Path, size: int, glyphs):
    from PIL import Image

    pad = 1
    total_w = sum(g["mask"].shape[1] + pad * 2 for g in glyphs.values())
    max_h = max(g["mask"].shape[0] + pad * 2 for g in glyphs.values())
    atlas = np.zeros((max_h, total_w, 4), dtype=np.uint8)
    x = 0
    packed = {}
    for ch, g in glyphs.items():
        h, w = g["mask"].shape
        atlas[pad : pad + h, x + pad : x + pad + w, :3] = 255
        atlas[pad : pad + h, x + pad : x + pad + w, 3] = np.clip(g["mask"] * 255.0, 0, 255).astype(np.uint8)
        packed[ch] = {
            "x": x + pad,
            "y": pad,
            "w": w,
            "h": h,
            "bearingX": g["bearingX"],
            "bearingY": g["bearingY"],
            "advance": g["advance"],
        }
        x += w + pad * 2
    out_dir.mkdir(parents=True, exist_ok=True)
    image_name = f"atlas-{size}.png"
    Image.fromarray(atlas, "RGBA").save(out_dir / image_name)
    data = {
        "fontSize": size,
        "lineHeight": round(1.25 * size),
        "image": image_name,
        "glyphs": packed,
    }
    (out_dir / f"atlas-{size}.json").write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf-8")
    return data


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--captures", default="C:/Temp/fgui-official")
    ap.add_argument("--chars", default="H,g")
    ap.add_argument("--size", type=int, default=12)
    ap.add_argument("--text", default="")
    ap.add_argument("--out", default="refs/glyph-atlas")
    args = ap.parse_args()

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


if __name__ == "__main__":
    main()
