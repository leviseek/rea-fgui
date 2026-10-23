"""跨实现语义校验：Rust fgui-xml ↔ Python ElementTree。"""
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

SEP = chr(92)


def conv(e):
    kids = []
    if e.text and e.text.strip():
        kids.append({"#text": e.text})
    for c in list(e):
        kids.append(conv(c))
    return {"name": e.tag, "attrs": [[k, v] for k, v in e.attrib.items()], "children": kids}


def main(dump_path: str) -> int:
    data = json.load(open(dump_path, encoding="utf-8"))
    sem = data["semantics"]
    ok = mism = 0
    bad = []
    for path, rust in sem.items():
        p = Path(path.replace(SEP, "/"))
        try:
            root = ET.parse(p).getroot()
        except Exception as ex:  # noqa: BLE001
            mism += 1
            bad.append((str(p), f"parse error: {ex}"))
            continue
        if conv(root) == rust:
            ok += 1
        else:
            mism += 1
            bad.append((str(p), "semantic mismatch"))
    print(f"python oracle: ok={ok} mismatch={mism} total={ok + mism}")
    for p, r in bad[:10]:
        print(" ", r, p)
    return 0 if mism == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "p0-roundtrip.json"))
