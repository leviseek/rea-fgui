"""把新烘焙的字模并入已有 atlas 页（按竖向拼接，避免重排已有字形坐标）。

用法：
    python scripts/atlas_merge.py --dst apps/viewer/public/glyph-atlas --src C:/Temp/glyph-atlas-m13 --size 13
"""

import argparse
import json
import os

from PIL import Image


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--dst', required=True)
    ap.add_argument('--src', required=True)
    ap.add_argument('--size', required=True)
    args = ap.parse_args()

    dst_json = os.path.join(args.dst, f'atlas-{args.size}.json')
    dst_png = os.path.join(args.dst, f'atlas-{args.size}.png')
    src_json = os.path.join(args.src, f'atlas-{args.size}.json')
    src_png = os.path.join(args.src, f'atlas-{args.size}.png')

    d = json.load(open(dst_json, encoding='utf-8'))
    s = json.load(open(src_json, encoding='utf-8'))
    dimg = Image.open(dst_png).convert('RGBA')
    simg = Image.open(src_png).convert('RGBA')

    w = max(dimg.width, simg.width)
    h = dimg.height + simg.height
    out = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    out.paste(dimg, (0, 0))
    out.paste(simg, (0, dimg.height))

    added = 0
    for ch, g in s['glyphs'].items():
        if ch in d['glyphs']:
            continue
        ng = dict(g)
        if ng['w'] > 0 and ng['h'] > 0:
            ng['y'] = ng['y'] + dimg.height
        d['glyphs'][ch] = ng
        added += 1

    out.save(dst_png)
    json.dump(d, open(dst_json, 'w', encoding='utf-8'), ensure_ascii=False)
    print(f'size {args.size}: +{added} glyphs, sheet {w}x{h}, total {len(d["glyphs"])}')


if __name__ == '__main__':
    main()
