"""检测官方参考图里是否残留编辑器虚线导引（12px 周期：2–5px 实 / 5–9px 空）。"""
import sys
from collections import Counter
from pathlib import Path

from png_stats import read_png


def is_dash_line(vals, tol=3):
    # 背景色要从全部像素统计（含透明）：透明主体上的虚线如果只统计不透明像素，
    # 虚线本身会被当成背景色，反而检不出来。
    color = Counter(v[0] for v in vals).most_common(1)
    if not color:
        return False
    base = color[0][0]
    marks = [1 if abs(v[0] - base) > tol and v[1] > 8 else 0 for v in vals]
    runs, cur, n = [], marks[0], 1
    for m in marks[1:]:
        if m == cur:
            n += 1
        else:
            runs.append((cur, n))
            cur, n = m, 1
    runs.append((cur, n))
    ons = [n for f, n in runs if f == 1]
    offs = [n for f, n in runs if f == 0]
    if len(ons) < 4:
        return False
    # 只认贯穿整张图的导引线；工具栏图标/分隔线只在图片局部有像素，
    # 否则会把 MainView 顶部按钮的竖笔误报成虚线。
    marked = [i for i, m in enumerate(marks) if m]
    if not marked or marked[-1] - marked[0] < len(vals) * 0.5:
        return False
    # 工具栏图标/底部文字可能一上一下，跨度过半但只是稀疏两点；
    # 真正的导引线必须在整段里持续交替出现。
    if len(marked) < len(vals) * 0.12:
        return False
    good_on = sum(1 for n in ons if 2 <= n <= 5) / len(ons)
    good_off = sum(1 for n in offs if 5 <= n <= 9) / max(1, len(offs))
    if not (good_on >= 0.7 and good_off >= 0.6):
        return False
    # 导引线是 1px 宽的编辑器 overlay：on 段颜色与 alpha 恒定。
    # 文字字形列（如 CreateScrollBarDialog 的 10px 帮助文本，lineH=12）
    # 的笔画会随抗锯齿变化，颜色/alpha 散布很大，不能当成导引线。
    marked_vals = [vals[i] for i in marked]
    med_c = sorted(v[0] for v in marked_vals)[len(marked_vals) // 2]
    med_a = sorted(v[1] for v in marked_vals)[len(marked_vals) // 2]
    close_c = sum(1 for v in marked_vals if abs(v[0] - med_c) <= 6) / len(marked_vals)
    close_a = sum(1 for v in marked_vals if abs(v[1] - med_a) <= 12) / len(marked_vals)
    return close_c >= 0.9 and close_a >= 0.9


def main(root):
    bad = 0
    paths = sorted(Path(root).rglob("*.png"))
    for p in paths:
        w, h, px = read_png(p)
        rows = [
            y
            for y in range(h)
            if is_dash_line([(px[(y * w + x) * 4], px[(y * w + x) * 4 + 3]) for x in range(w)])
        ]
        cols = [
            x
            for x in range(w)
            if is_dash_line([(px[(y * w + x) * 4], px[(y * w + x) * 4 + 3]) for y in range(h)])
        ]
        if rows or cols:
            bad += 1
            print(f"GUIDE {p.name}: rows={rows[:6]} cols={cols[:6]}")
    print(f"checked {len(paths)} png, {bad} with guide lines")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "refs/official"))
