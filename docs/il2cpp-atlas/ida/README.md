# IDA 定点反编译（2026-10-27）

本目录保存 **IDA Pro 8.3 / Hex-Rays** 对 `C:\dev\FairyGUI-Editor\GameAssembly.dll`
（sha256 `310d4cdb…`，IL2CPP x86-64）的定点函数反编译结果。

与上一级目录里的 Ghidra 版本相比，IDA 的伪代码更贴近 C# 结构；方法名由
`scripts/il2cpp-map.py` 从 `global-metadata.dat` 解析后映射到函数地址。

## 方法映射（关键项）

| 文件 | 地址 | 方法 |
| --- | --- | --- |
| `pack.c` | `0x1803a8020` | `MaxRectsPacker.Pack`（入口；按 padding 预膨胀 + 多页循环） |
| `pack_page.c` | `0x1803a75e0` | `MaxRectsPacker.PackPage`（尺寸方案搜索 + 页选择） |
| `pack_at_size.c` | `0x1803a71b0` | `MaxRectsPacker.PackAtSize`（遍历 `AllMethods`，fast/slow 两条路径） |
| `maxrects_pack.c` | `0x1803a9e50` | `MaxRects.Pack`（slow path：每步在所有剩余矩形中选最佳） |
| `maxrects_insert.c` | `0x1803a9c00` | `MaxRects.Insert`（fast path：按输入顺序逐个插入） |
| `best_area_fit.c` | `0x1803a8db0` | `FindPositionForNewNodeBestAreaFit`（method 2） |
| `best_short_side_fit.c` | `0x1803a91e0` | `FindPositionForNewNodeBestShortSideFit`（method 0） |
| `best_long_side_fit.c` | `0x1803a8fb0` | `FindPositionForNewNodeBestLongSideFit`（method 1） |
| `bottom_left.c` | `0x1803a9410` | `FindPositionForNewNodeBottomLeft`（method 3，未进 `AllMethods`） |
| `contact_point.c` | `0x1803a9570` | `FindPositionForNewNodeContactPoint`（method 4，未进 `AllMethods`） |
| `scorerect_ghidra.c` | `0x1803aa3a0` | `MaxRects.ScoreRect`（IDA 反编译失败，保留 Ghidra 版） |
| `split_free_node.c` | `0x1803aa730` | `MaxRects.SplitFreeNode` |
| `prune_free_list.c` | `0x1803aa1b0` | `MaxRects.PruneFreeList`（**无索引回退**，见下） |
| `is_contained_in.c` | `0x1803a9d00` | `MaxRects.IsContainedIn` |
| `place_rect.c` | `0x1803aa050` | `MaxRects.PlaceRect` |
| `get_result.c` | `0x1803a97e0` | `MaxRects.GetResult`（构造 `PackedPage`、算 occupancy） |
| `maxrects_cctor.c` | `0x1803aa930` | `MaxRects..cctor`（`AllMethods = {0,1,2}`） |
| `packer_cctor.c` | `0x1803a89c0` | `MaxRectsPacker..cctor` |
| `init_size_schemes.c` | `0x1803a6e80` | `MaxRectsPacker.InitSizeSchemes`（2^5..2^13 的尺寸方案） |
| `compare_page.c` | `0x1803a6de0` | `MaxRectsPacker.ComparePage` |
| `compare_node_rect.c` | `0x1803a6da0` | `CompareNodeRect`（按 max(w,h) 降序） |
| `compare_node_rect2.c` | `0x1803a6d80` | `CompareNodeRect2`（按 width 降序） |
| `packed_page_ctor.c` | `0x1803ac2c0` | `PackedPage..ctor` |
| `publish_create_bins.c` | `0x18055f3d0` | `PublishHandler.CreateBins`（发布器入口） |
| `publish_create_bins_move_next.c` | `0x180368c30` | `CreateBins` 状态机（构造 `NodeRect` 列表） |
| `publish_create_bins_lambda.c` | `0x18036fb20` | `CreateBins` 的 `b__0`：构造 `MaxRectsPacker` 并调用 `Pack` |
| `publish_create_bins_lambda1.c` | `0x18036fbc0` | `CreateBins` 的 `b__1` |
| `pack_settings_ctor.c` | `0x180395480` | `PackSettings..ctor`（默认值：padding=2、min=16、max=2048、fast=1） |
| `publish_pack_single_page.c` | `0x18056f2a0` | `PublishHandler.PackSinglePage` |

`MaxRectsPacker.GetBest`（`0x1803a6e40`）IDA 未识别为独立函数，暂缺；不影响
`PackAtSize` 的 `occupancy` 比较结论（`PackedPage.occupancy = Σ output area / (w*h)`）。

## 证据

- IDA 数据库：`D:\ai-work\rea\.agent-cache\targets\GameAssembly.dll.id0`（44 MB DLL 已分析，约 142k 函数）。
- 反编译入口：`ida-pro-mcp`（`127.0.0.1:13337`），用 `decompile_function` 定点取伪代码。
- 方法名↔地址：`scripts/il2cpp-map.py --editor C:/dev/FairyGUI-Editor --assembly Assembly-CSharp.dll`。
- 运行时对照：`tools/editor-oracle`（Lua 插件 + 反射）直接调用官方 `MaxRects.Insert`，导出 `freeRectangles`。
