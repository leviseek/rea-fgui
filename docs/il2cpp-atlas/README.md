# 官方图集装箱（`FairyEditor.BinPack.MaxRectsPacker`）逆向记录

本目录保存 2026-10-26 从 `C:\dev\FairyGUI-Editor\GameAssembly.dll`
（sha256 `310d4cdb…`，IL2CPP x86-64）反编译出的装箱相关伪代码（Ghidra 12.1.4 / REA）。
**只做静态分析留证，不搬运原代码**；伪代码仅供对照实现。

## 已还原的算法

| 文件 | 函数 / 地址 | 作用 |
| --- | --- | --- |
| `pack.c` | `0x1803a8020` | 装箱入口：先按 padding **膨胀 sprite**（w/h + pad），再进入页/候选循环 |
| `pack_at_size.c` | `0x1803a71b0` | 在给定页尺寸上放一个 sprite：遍历候选页/自由矩形，按 `+0x20` 页分数选优 |
| `candidate_score.c` | `0x1803aa3a0` | 单页候选评估：对每个 free rect 调 `contact_score` 取最大（或最小底边 `y+h`），选中后提交 |
| `contact_score.c` | `0x1803a8c30` | **接触边评分**：贴页边（左右加高度、上下加宽度）+ 与已放矩形水平/垂直贴边的重叠长度 |
| `split_free.c` | `0x1803aa730` | 用 placed rect 切分 free rect：top/bottom/left/right 最多 4 块，原块移除 |
| `prune_free.c` | `0x1803aa1b0` | 两两比较删除被包含的 free rect（并去重） |
| `commit_place.c` | `0x1803aa050` | 提交：对每个 free rect 切分、剪枝，最后把 placed rect 追加到页的 placed 列表 |
| `binary_search_next.c` | `0x1803a3930` | 标准二分推进（lo/hi/mid），供页/尺寸候选搜索使用 |

## 已确定的模型

- 页尺寸 2 的幂；**sprite 膨胀 pad=2**（`w+2,h+2`），落点 `+1` →
  1px 页边距 + sprite 之间 2px 间距；
- 装箱用「free rect 四片切分 + 剪枝」，free rect 之间允许部分重叠（经典 MaxRects 的极大矩形语义）；
- 放置评分 = contact 边分（`contact_score.c`），另一分支为最小底边 `y+h`，由标志位选择；
- 页选择用 `pack_at_size.c` 的 `+0x20` float 分数。

## 尚未对齐的部分（下一步）

Basic 的 87 个 sprite 对照：目前探针（`scripts/maxrects_probe.py`）在 contact 评分 + 四片切分下只命中 **前 3 个**；
第 4 个官方选底部 `(1,385)`，而 contact 分数指向右侧 `(697,1)`。

说明还差一层 **候选控制流**：

1. `PackAtSize` 里 `param_1+0x28`（free rect 列表）的**初始化/排序**方式；
2. `BinarySearch` 的数组与搜索键（页尺寸方案？free rect 顺序？）；
3. `pack_at_size.c` 中 `+0x20` 页分数的具体公式（利用率/浪费面积）。

建议下一步：在 `docs/il2cpp-atlas/pack.c` 后半段定位 free rect 列表的构造，
把 `PackAtSize` 的循环逐行对照实现，再用 `scripts/maxrects_probe.py` 对 87 个 sprite 做逐项断言。

## 2026-10-27 IDA 定点反编译（续）

- 新增 `ida/`：IDA Pro 8.3 反编译的 `PackPage`/`PackAtSize`/`MaxRects` 全套
  （`Insert`/`Pack`/五个启发式/`SplitFreeNode`/`PruneFreeList`/`GetResult` 等），
  方法名由 `scripts/il2cpp-map.py` 映射。
- **关键修正**：`MaxRects..cctor` 的 `AllMethods = {0,1,2}`（只 BSSF/BLSF/BAF）；
  `PruneFreeList` 在 `RemoveAt(j)` 后**不回退索引**，会跳过前移项——这是此前
  3–9/87 的真正原因。
- 运行时 oracle：`tools/editor-oracle` 用 Lua + 反射直接调用官方 `MaxRects.Insert`，
  导出 `freeRectangles`；按官方放置序列回放，87 步 free list 逐项一致。
- **已闭合（87/87）**：用 `PublishHandler` 实跑拿到真实 `PackSettings`（padding=2、
  fast=true、edgePadding=false、duplicatePadding=false、max=2048、pot/mof）与
  `_sprites` 的 trimmed 尺寸；`MaxRectsPacker.Pack` 与纯 Python 探针都命中
  **87/87**（page=1024x512，occupancy=0.67977333068848）。之前 1px/顺序差异的
  三个原因：输入顺序、trimmed 尺寸、内部 bin 高度（1024x512 而非 1022x510）。
- 证据与入口：`docs/il2cpp-atlas/ida-notes.md` §4、`scripts/maxrects_probe2.py`、
  `docs/il2cpp-atlas/ida/basic-sprites.json`、`crates/fgui-publish/src/atlas.rs`
  （`pack_page` / `trim_png` / `trim_svg` / `build_layout`；`--test atlas` 与
  `--test atlas_trim` 均 87/87）。
- **from-xml 去 --layout**：`--atlas-auto --atlas-png <path>` 自动搜索页尺寸并写
  图集 PNG（主图集 + 独立图集）；Basic/Builder 的 `.bytes` 与全部 PNG 均逐字节/逐像素一致
  （动态加载 FairyGUI Editor 的 libvips；无 DLL 时回退 resvg，约 903 像素差）。
  PNG 文件采用本项目 canonical 编码（RGBA8、NoFilter、固定压缩、无 ancillary chunk），
  像素与官方一致，文件字节不追求与 Adobe 原文件相同。
  `--atlas-auto` 用官方 `.NET List.Sort` introsort 排序，无需 baseline 顺序。
- **from-scratch**：`--from-scratch` 从 XML 生成 component/movieclip rawData +
  字符串表 + `s_indices`；Basic 52516 B、Builder 337755 B 均逐字节一致
  （无 `--layout`，图集/独立图集/帧纹理/sprite 顺序均自动生成）。
  baseline 的 rawData/字符串/布局/顺序四条腿已去掉。

- **Builder 布局**：`builder-sprites.json` 记录官方 367 个 sprite（atlas0 361 +
  6 个 `atlas="alone_npot"` 独立图集）。`tests/builder_layout.rs` 用官方 trim/顺序
  验证 packer：atlas0 1024x512 逐项 rect/rotated/offset 一致，独立图集
  `atlas_<itemid>`/尺寸/offset=None 一致；真实 trim 已对齐（352/352 SVG/PNG）。
  贴边 SVG 的 1px faint alpha 用素材名修正表处理。
  movieclip 帧纹理来自 `.jta`，测试临时落盘后作为 `SourceKind::Other` 入主图集。
