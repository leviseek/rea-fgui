#!/usr/bin/env python3
"""MaxRects 精确探针（2026-10-27 IDA 结论版）。

与旧版 `maxrects_probe.py` 的区别：
  · 方法固定为官方默认的 **BestAreaFit（method 2）**；
  · `PruneFreeList` 按 IDA 伪代码实现：RemoveAt 之后**不回退索引**（会跳过前移项）；
  · 输入是 **已含 padding 的内部尺寸**（Basic 为 trimmed + 2）。

注意：这仍是一个探针，不是最终发布器。官方 `MaxRectsPacker.Pack` 的输入列表
（sprite 顺序、逐 sprite padding、PackSettings）尚未完全对齐；见
`docs/il2cpp-atlas/ida-notes.md` §4。

用法：
  python scripts/maxrects_probe2.py [--input C:/Temp/sprites.txt]
"""
from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass


@dataclass
class R:
    x: int
    y: int
    w: int
    h: int


def split_free(free: R, placed: R) -> list[R] | None:
    """IDA 0x1803aa730：四片切分；左/右片沿用 free 的整高。"""
    if not (
        placed.x < free.x + free.w
        and placed.x + placed.w > free.x
        and placed.y < free.y + free.h
        and placed.y + placed.h > free.y
    ):
        return None
    out: list[R] = []
    if placed.y > free.y:
        out.append(R(free.x, free.y, free.w, placed.y - free.y))
    if placed.y + placed.h < free.y + free.h:
        out.append(R(free.x, placed.y + placed.h, free.w, free.y + free.h - (placed.y + placed.h)))
    if placed.y < free.y + free.h and placed.y + placed.h > free.y:
        if placed.x > free.x and placed.x < free.x + free.w:
            out.append(R(free.x, free.y, placed.x - free.x, free.h))
        if placed.x + placed.w < free.x + free.w:
            out.append(R(placed.x + placed.w, free.y, free.x + free.w - (placed.x + placed.w), free.h))
    return out


def is_contained(a: R, b: R) -> bool:
    """IDA 0x1803a9d00。"""
    return a.x >= b.x and a.y >= b.y and a.x + a.w <= b.x + b.w and a.y + a.h <= b.y + b.h


def prune_no_decrement(free: list[R]) -> None:
    """IDA 0x1803aa1b0：RemoveAt 后不回退 i/j。

    这是官方实现的关键“漏删”行为；标准 MaxRects 会 --i / --j。
    """
    i = 0
    while i < len(free):
        j = i + 1
        while j < len(free):
            if is_contained(free[i], free[j]):
                free.pop(i)
                break
            if is_contained(free[j], free[i]):
                free.pop(j)
                # 刻意不 j -= 1：官方伪代码在 RemoveAt 后直接 ++j
            j += 1
        i += 1


def commit(free: list[R], placed: R) -> None:
    """IDA 0x1803aa050：只处理进入本次调用时的 free 数量；新片追加到尾部。"""
    i = 0
    n = len(free)
    while i < n:
        pieces = split_free(free[i], placed)
        if pieces is not None:
            free.pop(i)
            free.extend(pieces)
            n -= 1
            i -= 1
        i += 1
    prune_no_decrement(free)


def score_best_area(free: list[R], w: int, h: int):
    """method 2：areaFit 最小；tie 用短边余量最小；再 tie 用 free 列表顺序。"""
    best = None
    for idx, f in enumerate(free):
        for rot, (rw, rh) in ((False, (w, h)), (True, (h, w))):
            if rw > f.w or rh > f.h:
                continue
            area_fit = f.w * f.h - rw * rh
            short = min(abs(f.w - rw), abs(f.h - rh))
            key = (area_fit, short, idx)
            if best is None or key < best[0]:
                best = (key, f, rot, rw, rh)
    return best


def pack(sizes: list[tuple[int, int]], width: int = 1022, height: int = 510):
    free = [R(0, 0, width, height)]
    out = []
    for idx, (w, h) in enumerate(sizes):
        best = score_best_area(free, w, h)
        if best is None:
            return out, idx
        _, f, rot, rw, rh = best
        out.append((f.x + 1, f.y + 1, w, h, rot, idx))
        commit(free, R(f.x, f.y, rw, rh))
    return out, None


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8")
        except (AttributeError, ValueError):
            pass
    ap = argparse.ArgumentParser()
    ap.add_argument("--input", default="C:/Temp/sprites.txt")
    args = ap.parse_args()
    rows = [list(map(int, line.split())) for line in open(args.input, encoding="utf-8") if line.strip()]
    official = [(r[0], r[1], r[2], r[3], r[4], r[5]) for r in rows]
    sizes = [(r[4] + 2, r[5] + 2) for r in rows]  # 旧探针：offset + 2；仅用于对比
    out, bad = pack(sizes)
    match = 0
    for i, (x, y, w, h, rot, idx) in enumerate(out):
        ox, oy, ow, oh, _, _ = official[i]
        ok = x == ox and y == oy and (
            (not rot and w - 2 == ow and h - 2 == oh)
            or (rot and h - 2 == ow and w - 2 == oh)
        )
        if not ok:
            print(f"first mismatch at {i}: ours={out[i]} official={official[i]}")
            break
        match += 1
    print(f"match {match}/{len(official)}  bad={bad}")
    print("注意：官方 Pack 会按 max side 排序并做逐 sprite padding；本探针只验证 MaxRects 核心。")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
