#!/usr/bin/env python3
"""MaxRects 精确探针（2026-10-27 官方发布器对齐版）。

已用官方 FairyGUI Editor 的 `PublishHandler` + `MaxRectsPacker` 运行时 oracle
对齐，Basic 包 87/87：

- PackSettings: pot=true, mof=true, padding=2, rotation=true,
  minWidth=16, minHeight=16, maxWidth=2048, maxHeight=2048,
  square=false, fast=true, edgePadding=false, duplicatePadding=false, multiPage=true。
- 输入顺序 = 官方 `PublishHandler._sprites` / 已发布 sprite 表顺序。
- 输入尺寸 = `SpriteInfo.width/height`（trimmed）+ 2（padding）。
- 内部 bin = 1024x512（不是 1022x510；此前底部差 2px 的根因）。
- 方法 = BestAreaFit（method 2）；`PruneFreeList` 按 IDA 伪代码**不回退索引**。

输入 JSON 为 `docs/il2cpp-atlas/ida/basic-sprites.json`（官方 Basic 的
sprite 表：rect + rotated，按发布顺序）。

用法：
  python scripts/maxrects_probe2.py [--input .../basic-sprites.json]
"""
from __future__ import annotations

import argparse
import json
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


def pack(sizes: list[tuple[int, int]], width: int = 1024, height: int = 512):
    free = [R(0, 0, width, height)]
    out = []
    for idx, (w, h) in enumerate(sizes):
        best = score_best_area(free, w, h)
        if best is None:
            return out, idx
        _, f, rot, rw, rh = best
        # 输出坐标 = 内部 + 1；尺寸 = 内部 - padding(=2)
        out.append((f.x + 1, f.y + 1, w - 2, h - 2, rot, idx))
        commit(free, R(f.x, f.y, rw, rh))
    return out, None


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8")
        except (AttributeError, ValueError):
            pass
    ap = argparse.ArgumentParser()
    ap.add_argument("--input", default="docs/il2cpp-atlas/ida/basic-sprites.json")
    ap.add_argument("--width", type=int, default=1024)
    ap.add_argument("--height", type=int, default=512)
    args = ap.parse_args()

    entries = json.load(open(args.input, encoding="utf-8"))
    sizes = []
    for e in entries:
        _x, _y, w, h = e["rect"]
        if e["rotated"]:
            w, h = h, w
        sizes.append((w + 2, h + 2))

    out, bad = pack(sizes, args.width, args.height)
    if bad is not None:
        print(f"page overflow at {bad}")
        return 1
    match = 0
    for i, (x, y, uw, uh, rot, idx) in enumerate(out):
        e = entries[idx]
        got = (x, y, uh if rot else uw, uw if rot else uh, rot)
        want = (e["rect"][0], e["rect"][1], e["rect"][2], e["rect"][3], e["rotated"])
        if got != want:
            print(f"first mismatch at {i}: ours={got} official={want}")
            return 1
        match += 1
    print(f"match {match}/{len(entries)}  page={args.width}x{args.height}")
    print("= 官方 PublishHandler/MaxRectsPacker 运行时对齐（Basic 87/87）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
