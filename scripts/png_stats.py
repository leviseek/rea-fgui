"""极简 PNG 统计：不依赖 PIL，只用 zlib 解 RGBA/RGB 8-bit 图。"""
import struct
import sys
import zlib


def read_png(path):
    data = open(path, "rb").read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    pos = 8
    width = height = bitdepth = colortype = None
    idat = b""
    while pos < len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        ctype = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            width, height, bitdepth, colortype = struct.unpack(">IIBB", chunk[:10])
        elif ctype == b"IDAT":
            idat += chunk
        elif ctype == b"IEND":
            break
    assert bitdepth == 8, f"unsupported bitdepth {bitdepth}"
    channels = {0: 1, 2: 3, 4: 2, 6: 4}[colortype]
    raw = zlib.decompress(idat)
    stride = width * channels
    out = bytearray(width * height * 4)
    prev = bytearray(stride)
    p = 0
    for y in range(height):
        f = raw[p]
        p += 1
        line = bytearray(raw[p : p + stride])
        p += stride
        for x in range(stride):
            a = line[x - channels] if x >= channels else 0
            b = prev[x]
            c = prev[x - channels] if x >= channels else 0
            if f == 1:
                line[x] = (line[x] + a) & 0xFF
            elif f == 2:
                line[x] = (line[x] + b) & 0xFF
            elif f == 3:
                line[x] = (line[x] + ((a + b) >> 1)) & 0xFF
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 0xFF
        prev = line
        o = y * width * 4
        for x in range(width):
            s = x * channels
            if channels == 4:
                out[o + x * 4 : o + x * 4 + 4] = line[s : s + 4]
            elif channels == 3:
                out[o + x * 4 : o + x * 4 + 3] = line[s : s + 3]
                out[o + x * 4 + 3] = 255
            else:
                v = line[s]
                out[o + x * 4 : o + x * 4 + 4] = bytes((v, v, v, 255))
    return width, height, out


def stats(path):
    w, h, px = read_png(path)
    x0, y0, x1, y1 = w, h, -1, -1
    opaque = 0
    colors = {}
    for y in range(h):
        for x in range(w):
            i = (y * w + x) * 4
            r, g, b, a = px[i], px[i + 1], px[i + 2], px[i + 3]
            if a > 8:
                opaque += 1
                x0, y0 = min(x0, x), min(y0, y)
                x1, y1 = max(x1, x), max(y1, y)
                key = (r >> 4, g >> 4, b >> 4, a >> 6)
                colors[key] = colors.get(key, 0) + 1
    top = sorted(colors.items(), key=lambda kv: -kv[1])[:5]
    return {
        "path": path,
        "size": [w, h],
        "opaque_px": opaque,
        "bbox": [x0, y0, x1, y1] if opaque else None,
        "top_colors": [(([c * 16 for c in k[:3]], k[3] * 64), n) for k, n in top],
    }


if __name__ == "__main__":
    for p in sys.argv[1:]:
        s = stats(p)
        print(f"{p}: {s['size'][0]}x{s['size'][1]} opaque={s['opaque_px']} bbox={s['bbox']}")
        for color, n in s["top_colors"]:
            print(f"    rgba≈{color} x{n}")
