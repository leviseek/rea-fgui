"""逐像素探针：对比两张同尺寸 PNG 在指定行/列的取值。"""
import sys

from png_stats import read_png


def main():
    a, b = sys.argv[1], sys.argv[2]
    mode = sys.argv[3] if len(sys.argv) > 3 else "row"
    idx = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    span = int(sys.argv[5]) if len(sys.argv) > 5 else 8

    wa, ha, pa = read_png(a)
    wb, hb, pb = read_png(b)
    assert (wa, ha) == (wb, hb), f"size mismatch {wa}x{ha} vs {wb}x{hb}"

    def px(buf, w, x, y):
        i = (y * w + x) * 4
        return tuple(buf[i : i + 4])

    print(f"{'idx':>4} {a.split('/')[-1]:>24} {b.split('/')[-1]:>24}")
    for k in range(span):
        if mode == "row":
            x, y = k, idx
        else:
            x, y = idx, k
        print(f"{k:>4} {str(px(pa, wa, x, y)):>24} {str(px(pb, wb, x, y)):>24}")


if __name__ == "__main__":
    main()
