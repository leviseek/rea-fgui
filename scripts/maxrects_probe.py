#!/usr/bin/env python3
"""MaxRects 探针：用官方 Basic sprite 表比较装箱启发式。

前置：先用 fgui-publish 的 atlas 示例导出 C:/Temp/sprites.txt
      每行：官方 rect x,y,w,h, 原始 width,height
模型（实测）：bin=(W-2)x(H-2)，每项按 (w+2,h+2) 装箱，落点 +1（1px 页边距 + 2px 间距）。

本版本用「矩形差集」更新 free list（保证互不重叠），再比较 BSSF/BAF/BLSF。
"""
from dataclasses import dataclass


@dataclass
class R:
    x: int
    y: int
    w: int
    h: int


def subtract(free: list[R], used: R) -> list[R]:
    """从所有 free 矩形里扣掉 used，返回互不重叠的剩余矩形。"""
    out: list[R] = []
    for o in free:
        # 不相交：整块保留
        if used.x >= o.x + o.w or used.x + used.w <= o.x or used.y >= o.y + o.h or used.y + used.h <= o.y:
            out.append(o)
            continue
        # top / bottom 横跨整宽
        if o.y < used.y:
            out.append(R(o.x, o.y, o.w, used.y - o.y))
        if used.y + used.h < o.y + o.h:
            out.append(R(o.x, used.y + used.h, o.w, o.y + o.h - (used.y + used.h)))
        # left / right 只覆盖相交高度
        oy = max(o.y, used.y)
        oh = min(o.y + o.h, used.y + used.h) - oy
        if o.x < used.x:
            out.append(R(o.x, oy, used.x - o.x, oh))
        if used.x + used.w < o.x + o.w:
            out.append(R(used.x + used.w, oy, o.x + o.w - (used.x + used.w), oh))
    return out


def pack(sizes, heur, W=1024, H=512, pad=2):
    bin_w, bin_h = W - 2 * (pad // 2), H - 2 * (pad // 2)  # pad=2 → 1022x510
    border = pad // 2
    free = [R(0, 0, bin_w, bin_h)]
    out = []
    for (w, h) in sizes:
        pw, ph = w + pad, h + pad
        best = None
        for f in free:
            for rot, (rw, rh) in ((False, (pw, ph)), (True, (ph, pw))):
                if rw <= f.w and rh <= f.h:
                    lw, lh = f.w - rw, f.h - rh
                    if heur == "bssf":
                        sc = (min(lw, lh), max(lw, lh))
                    elif heur == "baf":
                        sc = (f.w * f.h - rw * rh, min(lw, lh))
                    elif heur == "blsf":
                        sc = (max(lw, lh), min(lw, lh))
                    else:
                        raise ValueError(heur)
                    if best is None or sc < best[0]:
                        best = (sc, f, rot, rw, rh)
        if best is None:
            out.append(None)
            continue
        _, f, rot, rw, rh = best
        out.append((f.x + border, f.y + border, w, h, rot))
        free = subtract(free, R(f.x, f.y, rw, rh))
    return out


def placed_rect(p):
    x, y, w, h, rot = p
    return R(x, y, h if rot else w, w if rot else h)


def check_no_overlap(out, upto=87):
    rs = [placed_rect(p) for p in out[:upto] if p]
    for i in range(len(rs)):
        for j in range(i + 1, len(rs)):
            a, b = rs[i], rs[j]
            if a.x < b.x + b.w and b.x < a.x + a.w and a.y < b.y + b.h and b.y < a.y + a.h:
                return (i, j)
    return None


def match(out, official):
    m = 0
    for i, o in enumerate(out):
        if o is None:
            break
        x, y, w, h, rot = o
        ox, oy, ow, oh, _, _ = official[i]
        ok = x == ox and y == oy and ((not rot and w == ow and h == oh) or (rot and h == ow and w == oh))
        if not ok:
            return m, i, (o, (ox, oy, ow, oh))
        m += 1
    return m, None, None


def pack_sorted(sizes, W=1024, H=512, pad=2):
    """官方风格：free 按 max(w,h) 降序，取首个可放；两个方向都试（rotated 优先）。"""
    bin_w, bin_h = W - pad, H - pad
    border = pad // 2
    free = [R(0, 0, bin_w, bin_h)]
    out = []
    for (w, h) in sizes:
        pw, ph = w + pad, h + pad
        cands = []
        for f in free:
            for rot, (rw, rh) in ((False, (pw, ph)), (True, (ph, pw))):
                if rw <= f.w and rh <= f.h:
                    cands.append((f, rot, rw, rh))
        if not cands:
            out.append(None)
            continue
        def key(c):
            f, rot, rw, rh = c
            return (-max(f.w, f.h), -f.w, -f.h, 0 if rot else 1)
        f, rot, rw, rh = min(cands, key=key)
        out.append((f.x + border, f.y + border, w, h, rot))
        free = subtract(free, R(f.x, f.y, rw, rh))
    return out


def main():
    rows = [list(map(int, l.split())) for l in open("C:/Temp/sprites.txt", encoding="utf-8") if l.strip()]
    official = [(r[0], r[1], r[2], r[3], r[4], r[5]) for r in rows]
    sizes = [(r[4], r[5]) for r in rows]
    for h in ["bssf", "baf", "blsf"]:
        out = pack(sizes, h)
        ov = check_no_overlap(out)
        m, i, info = match(out, official)
        print(f"{h}: match {m}/{len(out)} first_bad={i} overlap={ov}")
    out = pack_sorted(sizes)
    ov = check_no_overlap(out)
    m, i, info = match(out, official)
    print(f"sorted(max,rotfirst): match {m}/{len(out)} first_bad={i} overlap={ov}")


if __name__ == "__main__":
    main()