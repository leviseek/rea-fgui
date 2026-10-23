"""文字度量对照：量官方与 Canvas 渲染的字形包围盒（白字 on 深底）。"""
import sys
from pathlib import Path

from png_stats import read_png


def glyph_bbox(path):
    w, h, px = read_png(path)
    xs, ys = [], []
    for y in range(h):
        for x in range(w):
            i = (y * w + x) * 4
            r, g, b, a = px[i], px[i + 1], px[i + 2], px[i + 3]
            if a > 0 and r > 200 and g > 200 and b > 200:
                xs.append(x)
                ys.append(y)
    if not xs:
        return None
    return (min(xs), min(ys), max(xs) + 1, max(ys) + 1)


def main():
    official = Path(sys.argv[1] if len(sys.argv) > 1 else "refs/official")
    ours = Path(sys.argv[2] if len(sys.argv) > 2 else "refs/text-ours")
    # 默认只量当前夹具（Probe__S*）；旧 Probe__Text* 截图保留作历史参考
    pattern = sys.argv[3] if len(sys.argv) > 3 else "Probe__S*.png"
    names = sorted(p.name for p in official.glob(pattern))
    print(f"{'component':<22}{'official bbox':>22}{'ours bbox':>22}   dy  h_off h_our")
    for n in names:
        a = glyph_bbox(official / n)
        b = glyph_bbox(ours / n)
        if not a or not b:
            print(f"{n:<22}{str(a):>22}{str(b):>22}")
            continue
        ha = a[3] - a[1]
        hb = b[3] - b[1]
        print(
            f"{n:<22}{str(a):>22}{str(b):>22}  {b[1]-a[1]:>3}  {ha:>4} {hb:>4}"
        )


if __name__ == "__main__":
    main()
