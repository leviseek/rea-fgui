#!/usr/bin/env python3
"""把 FairyGUI-Editor 的 IL2CPP 方法名映射到 GameAssembly.dll 里的代码地址。

用途：Ghidra 对 45MB IL2CPP 只能给出 `FUN_xxx`（方法名都在 global-metadata.dat），
要先按 IL2CPP 的 codegen 模块把「方法定义 → 函数指针」对上，才能反编译发布器。

做法（v29 元数据 + PE 解析，纯 stdlib）：
1. 解析 global-metadata.dat：strings / methods / typeDefinitions / images；
2. 在 DLL 里找到程序集名（如 Assembly-CSharp.dll）的字符串与指向它的指针
   （`Il2CppCodeGenModule.moduleName`），读 methodPointerCount / methodPointers；
3. 用 image 的 typeStart/typeCount 求该程序集的方法区间，逐方法输出
   `idx, ns, type, method, token, addr` 的 CSV。

用法：
  python scripts/il2cpp-map.py --editor "C:/dev/FairyGUI-Editor" \
      --assembly Assembly-CSharp.dll --out C:/Temp/as-csharp-methods.csv

边界：只对 metadata v29 验证过（FairyGUI-Editor 2026-07 版）；地址是 PE 的
preferred VA（image base + RVA），不是运行时重定位后的地址。
"""
import argparse
import csv
import json
import struct
from pathlib import Path

MAGIC = 0xFAB11BAF
TABLES = [
    "stringLiteral", "stringLiteralData", "string", "events", "properties",
    "methods", "parameterDefaultValues", "fieldDefaultValues",
    "fieldAndParameterDefaultValueData", "fieldMarshaledSizes", "parameters",
    "fields", "genericParameters", "genericParameterConstraints",
    "genericContainers", "nestedTypes", "interfaces", "vtableMethods",
    "interfaceOffsets", "typeDefinitions", "images", "assemblies", "fieldRefs",
    "referencedAssemblies", "attributeData", "attributeDataRange",
    "unresolvedVirtualCallParameterTypes", "unresolvedVirtualCallParameterRanges",
    "windowsRuntimeTypeNames", "windowsRuntimeStrings", "exportedTypeDefinitions",
]


def parse_pe(data):
    """返回 (image_base, sections[(name, vaddr, vsize, rawptr, rawsize)])。"""
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[e_lfanew:e_lfanew + 4] == b"PE\0\0"
    coff = e_lfanew + 4
    _machine, nsec, _ts, _psym, _nsym, opt_size, _chars = struct.unpack_from("<HHIIIHH", data, coff)
    opt = coff + 20
    magic = struct.unpack_from("<H", data, opt)[0]
    image_base = struct.unpack_from("<Q", data, opt + 24)[0] if magic == 0x20B else struct.unpack_from("<I", data, opt + 28)[0]
    sections = []
    sec_off = opt + opt_size
    for i in range(nsec):
        o = sec_off + i * 40
        name = data[o:o + 8].rstrip(b"\0").decode("ascii", "replace")
        vsize, vaddr, rawsize, rawptr = struct.unpack_from("<IIII", data, o + 8)
        sections.append((name, vaddr, vsize, rawptr, rawsize))
    return image_base, sections


def off_to_va(off, image_base, sections):
    for _name, va, _vs, rawptr, rawsize in sections:
        if rawptr <= off < rawptr + rawsize:
            return image_base + va + (off - rawptr)
    raise ValueError(f"file offset {off:#x} not in any section")


def va_to_off(va, image_base, sections):
    rva = va - image_base
    for _name, sva, vsize, rawptr, rawsize in sections:
        if sva <= rva < sva + max(vsize, rawsize):
            return rawptr + (rva - sva)
    raise ValueError(f"VA {va:#x} not in any section")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--editor", default=r"C:/dev/FairyGUI-Editor")
    ap.add_argument("--metadata", default=None)
    ap.add_argument("--dll", default=None)
    ap.add_argument("--assembly", default="Assembly-CSharp.dll")
    ap.add_argument("--out", default="C:/Temp/il2cpp-methods.csv")
    args = ap.parse_args()

    root = Path(args.editor)
    meta_path = Path(args.metadata or root / "FairyGUI-Editor_Data/il2cpp_data/Metadata/global-metadata.dat")
    dll_path = Path(args.dll or root / "GameAssembly.dll")
    meta = meta_path.read_bytes()
    dll = dll_path.read_bytes()

    magic, version = struct.unpack_from("<Ii", meta, 0)
    if magic != MAGIC or version != 29:
        raise SystemExit(f"只验证过 metadata v29，实际 magic={magic:#x} version={version}")
    table = {}
    off = 8
    for name in TABLES:
        o, s = struct.unpack_from("<Ii", meta, off)
        off += 8
        table[name] = (o, s)

    so, ss = table["string"]
    strings = meta[so:so + ss]

    def s_at(i):
        if i < 0 or i >= len(strings):
            return ""
        j = strings.find(b"\0", i)
        return strings[i:j].decode("utf-8", "replace")

    mo, ms = table["methods"]
    to, ts = table["typeDefinitions"]
    io, isz = table["images"]
    n_methods, n_types, n_images = ms // 32, ts // 88, isz // 40

    types = []
    for i in range(n_types):
        o = to + i * 88
        name_i, ns_i = struct.unpack_from("<2i", meta, o)
        method_start = struct.unpack_from("<i", meta, o + 36)[0]
        method_count = struct.unpack_from("<H", meta, o + 64)[0]
        types.append(dict(i=i, ns=s_at(ns_i), name=s_at(name_i), method_start=method_start, method_count=method_count))

    methods = []
    for i in range(n_methods):
        o = mo + i * 32
        name_i, decl, _ret, _param, _gc, token = struct.unpack_from("<5Ii", meta, o)
        methods.append(dict(i=i, name=s_at(name_i), decl=decl, token=token))

    images = []
    for i in range(n_images):
        o = io + i * 40
        name_i, _asm, type_start, type_count = struct.unpack_from("<4i", meta, o)
        images.append((s_at(name_i), type_start, type_count))

    img = next((x for x in images if x[0] == args.assembly), None)
    if not img:
        raise SystemExit(f"metadata 里没有 {args.assembly}；可选：{[x[0] for x in images]}")
    _, type_start, type_count = img
    starts = [types[i]["method_start"] for i in range(type_start, type_start + type_count) if types[i]["method_start"] >= 0]
    method_start = min(starts)
    method_count = sum(types[i]["method_count"] for i in range(type_start, type_start + type_count))

    # 在 DLL 里找程序集名字符串 → Il2CppCodeGenModule
    name_bytes = args.assembly.encode()
    str_off = dll.find(name_bytes)
    if str_off < 0:
        raise SystemExit(f"DLL 里找不到程序集名字符串 {args.assembly}")
    image_base, sections = parse_pe(dll)
    name_va = off_to_va(str_off, image_base, sections)
    ptr_hits = []
    pat = struct.pack("<Q", name_va)
    pos = 0
    while True:
        i = dll.find(pat, pos)
        if i < 0:
            break
        ptr_hits.append(i)
        pos = i + 1
    if len(ptr_hits) != 1:
        raise SystemExit(f"程序集名指针命中 {len(ptr_hits)} 处，无法唯一定位 codegen 模块")
    mod_off = ptr_hits[0]
    ptr_count = struct.unpack_from("<I", dll, mod_off + 8)[0]
    ptrs_va = struct.unpack_from("<Q", dll, mod_off + 16)[0]
    if ptr_count != method_count:
        raise SystemExit(f"codegen 方法数 {ptr_count} != metadata 方法数 {method_count}，映射不可信")
    ptrs_off = va_to_off(ptrs_va, image_base, sections)
    addrs = [struct.unpack_from("<Q", dll, ptrs_off + i * 8)[0] for i in range(method_count)]

    owner = [None] * n_methods
    for t in types:
        for mi in range(t["method_start"], t["method_start"] + t["method_count"]):
            if 0 <= mi < n_methods:
                owner[mi] = t["i"]

    rows = []
    for gi in range(method_start, method_start + method_count):
        me = methods[gi]
        t = types[owner[gi]]
        rows.append((gi, t["ns"], t["name"], me["name"], f"0x{me['token']:08x}", f"0x{addrs[gi - method_start]:x}"))
    with open(args.out, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["idx", "ns", "type", "method", "token", "addr"])
        w.writerows(rows)
    print(f"{args.assembly}: image_base={image_base:#x} module_va={off_to_va(mod_off, image_base, sections):#x} "
          f"methods={method_count} -> {args.out}")
    print(json.dumps({"module_va": f"{off_to_va(mod_off, image_base, sections):#x}", "method_pointers": f"{ptrs_va:#x}"}))


if __name__ == "__main__":
    main()