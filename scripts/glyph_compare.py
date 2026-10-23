"""字形级对照：官方截图 vs Canvas 渲染（可选 FreeType/PIL 候选字模）。

用法：
  python scripts/glyph_compare.py
  python scripts/glyph_compare.py --freetype

只比较字形覆盖（coverage），忽略绝对坐标：两边按 ink bbox 裁切，允许 ±1px 对齐。
--freetype 需要 Pillow；字体默认取 Windows 的 msyh/arial/segoeui，可用 --font 覆盖。
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from png_stats import read_png  # noqa: E402

BG = 32.0  # #202020
DEFAULT_FONTS = {
    "msyh": r"C:/Windows/Fonts/msyh.ttc",
    "arial": r"C:/Windows/Fonts/arial.ttf",
    "segoeui": r"C:/Windows/Fonts/segoeui.ttf",
}


def coverage(path: Path) -> np.ndarray:
    w, h, px = read_png(str(path))
    arr = np.frombuffer(px, dtype=np.uint8).reshape(h, w, 4).astype(np.float32)
    rgb = arr[:, :, :3]
    alpha = arr[:, :, 3:4] / 255.0
    # 取 min 通道：绿色 graph 边框 (r=0,g=255) 会被压成 0，不干扰白字
    return np.clip((rgb.min(axis=2) - BG) / (255.0 - BG), 0.0, 1.0) * alpha[:, :, 0]


def ink_bbox(cov: np.ndarray, threshold: float = 0.15):
    ys, xs = np.where(cov > threshold)
    if len(xs) == 0:
        return None
    return int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1


def crop(cov: np.ndarray, box, pad: int = 2) -> np.ndarray:
    x0, y0, x1, y1 = box
    h, w = cov.shape
    return cov[max(0, y0 - pad) : min(h, y1 + pad), max(0, x0 - pad) : min(w, x1 + pad)]


def best_shift(a: np.ndarray, b: np.ndarray):
    """在 ±1px 内对齐两张 glyph 裁切图，返回 (mae, gt12_ratio, dx, dy)。"""
    h = min(a.shape[0], b.shape[0])
    w = min(a.shape[1], b.shape[1])
    if h < 3 or w < 3:
        return None
    best = None
    for dy in range(-1, 2):
        for dx in range(-1, 2):
            aa = a[1 : h - 1, 1 : w - 1]
            bb = b[1 + dy : h - 1 + dy, 1 + dx : w - 1 + dx]
            d = np.abs(aa - bb)
            item = (float(d.mean()), float((d > 12 / 255).mean()), dx, dy)
            if best is None or item[0] < best[0]:
                best = item
    return best


def freetype_mask(path: str, size: int, text: str = "Hg") -> np.ndarray:
    from PIL import Image, ImageDraw, ImageFont

    font = ImageFont.truetype(path, size)
    b = font.getbbox(text)
    w = max(1, b[2] - b[0] + 8)
    h = max(1, b[3] - b[1] + 8)
    im = Image.new("RGBA", (w, h), (32, 32, 32, 255))
    ImageDraw.Draw(im).text((4 - b[0], 4 - b[1]), text, font=font, fill=(255, 255, 255, 255))
    return coverage_from_array(np.asarray(im).astype(np.float32))


def coverage_from_array(arr: np.ndarray) -> np.ndarray:
    rgb = arr[:, :, :3]
    alpha = arr[:, :, 3:4] / 255.0
    return np.clip((rgb.min(axis=2) - BG) / (255.0 - BG), 0.0, 1.0) * alpha[:, :, 0]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--official", default="refs/official")
    ap.add_argument("--ours", default="refs/text-ours")
    ap.add_argument("--freetype", action="store_true", help="同时渲染 PIL/FreeType 候选字模")
    ap.add_argument("--font", action="append", default=[], help="label=path，可重复")
    args = ap.parse_args()

    fonts = dict(DEFAULT_FONTS)
    for item in args.font:
        label, _, path = item.partition("=")
        if label and path:
            fonts[label] = path

    official = Path(args.official)
    ours = Path(args.ours)
    names = sorted(p.name for p in official.glob("Probe__S*.png") if "L" in p.stem)
    if not names:
        raise SystemExit(f"no Probe__S*L.png in {official}")

    header = f"{'variant':<14}{'official bbox':>22}{'ours bbox':>22}{'mae':>8}{'gt12':>8}{'shift':>8}"
    if args.freetype:
        header += f"{'free':>8}{'free mae':>10}{'free gt12':>11}"
    print(header)
    for name in names:
        off = coverage(official / name)
        cur = coverage(ours / name)
        ob, cb = ink_bbox(off), ink_bbox(cur)
        if ob is None or cb is None:
            print(f"{name:<14} no-ink")
            continue
        a = crop(off, ob)
        b = crop(cur, cb)
        best = best_shift(a, b)
        mae, gt, dx, dy = best if best else (float("nan"), float("nan"), 0, 0)
        row = (
            f"{name[7:-4]:<14}{str(ob):>22}{str(cb):>22}"
            f"{mae:>8.3f}{gt * 100:>7.1f}%{f'{dx:+d},{dy:+d}':>8}"
        )
        if args.freetype:
            size = int(name[8:10])
            best_font = None
            for label, path in fonts.items():
                if not Path(path).exists():
                    continue
                fm = freetype_mask(path, size)
                fb = ink_bbox(fm)
                if fb is None:
                    continue
                score = best_shift(a, crop(fm, fb))
                if score and (best_font is None or score[0] < best_font[1][0]):
                    best_font = (label, score)
            if best_font:
                row += f"{best_font[0]:>8}{best_font[1][0]:>10.3f}{best_font[1][1] * 100:>10.1f}%"
            else:
                row += f"{'-':>8}{'-':>10}{'-':>11}"
        print(row)


if __name__ == "__main__":
    main()
