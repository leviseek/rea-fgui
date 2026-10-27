# IDA 定点反编译结论（2026-10-27）

> 目标：`C:\dev\FairyGUI-Editor\GameAssembly.dll`（sha256 `310d4cdb…`）
> 工具：IDA Pro 8.3 + Hex-Rays，`ida-pro-mcp`，方法名由 `scripts/il2cpp-map.py` 映射。
> 只做静态分析与编辑器进程内 API 对照，不修改官方二进制。

## 1. 算法归属：libGDX `MaxRectsPacker` 的 C# 移植

`FairyEditor.BinPack` 的类型/字段（`NodeRect.x/y/width/height/rotated/index/subIndex/score1/score2/duplicatePadding/rotationForbiden`、
`PackedPage.outputRects/remainingRects/occupancy/width/height`、`MaxRects` 的
`Init/Insert/Pack/GetResult`、`BinarySearch`、`AllMethods`）与 libGDX
`com.badlogic.gdx.tools.texturepacker.MaxRectsPacker` 一一对应。

关键差异（都已由 IDA/运行时证实）：

- `MaxRects..cctor` 构造的 `AllMethods` 只有 **3 项**：`{BestShortSideFit=0, BestLongSideFit=1, BestAreaFit=2}`；
  BottomLeft(3)、ContactPoint(4) 虽存在，但不参与默认打包。
- `MaxRectsPacker.PackAtSize` 对每个尺寸方案遍历 `AllMethods`；`settings.fast` 为真时走
  `MaxRects.Insert`（按输入顺序），否则走 `MaxRects.Pack`（每步在所有剩余矩形中选最佳）。
- `PackedPage.occupancy = 已放矩形面积和 / (page.width * page.height)`；`GetBest` 选
  `occupancy` 更大的页（相等时取后一个，取决于实现）。
- `Pack` 会按 `padding` 预膨胀 sprite（条件：`maxWidth - width > padding || duplicatePadding`，
  高度同理），`PackPage` 用 2^5..2^13 的尺寸方案 + 二分/取整搜索，最终 `outputRects` 写回时
  减去 padding 并加 1px 边距。

## 2. 真正的“最后一层”：`PruneFreeList` 不移回索引

`MaxRects.PruneFreeList`（`0x1803aa1b0`）的伪代码是：

```c
i = 0;
while (i < count) {
    j = i + 1;
    while (j < count) {
        if (IsContainedIn(free[i], free[j])) { free.RemoveAt(i); --count; break; }
        if (IsContainedIn(free[j], free[i])) { free.RemoveAt(j); --count; /* 没有 --j */ }
        ++j;
    }
    ++i;
}
```

注意第二处 `RemoveAt(j)` 之后 **没有把 `j` 回退**，循环的 `++j` 会跳过被前移的那一项。
第一处 `RemoveAt(i)` 之后直接 `break`，外层 `++i` 同样会跳过前移项。这不是标准
MaxRects 的 prune，而是一个“漏删”的实现；它导致官方 free list 比经典实现更“胖”，
也解释了之前所有启发式都只有 3–9/87 的原因。

用**官方放置序列**做离线回放，按上述“不移回索引”的 prune 重放分片，87 步的
`freeRectangles` 与编辑器运行时逐项一致（0 处差异）。这是本轮最关键的定点结论。

## 3. 运行时 oracle：直接问官方编辑器

`tools/editor-oracle` 是一个 Lua 插件，在官方编辑器进程内：

1. 用 `CS.System.Type.GetType("System.Collections.Generic.List`1[FairyEditor.BinPack.NodeRect]")`
   + `Activator.CreateInstance` 构造 `List<NodeRect>`（Lua API 的 `MaxRects.New()` 未注册，
   必须走反射）；
2. `MaxRects.Insert(rect, 2)` 按输入顺序插入；
3. 反射读取私有字段 `freeRectangles`，逐步导出 `PLACE`/`FREE`。

产物（本次）确认了：

- 以 `sprites.txt` 输出表顺序喂入时，第 0–20 步放置与官方 `Basic` 图集逐项一致；
  第 21 项起分叉，原因见 §4（输入顺序/padding），不是 MaxRects 核心算法；
- 第 4 步后 free list 同时保留 `(479,258,543,252)` 与 `(479,303,543,207)`，
  证明 prune 不会删除后者（经典实现会删除）；
- 第 5 步用 `(479,303,543,207)` 放 `(479,303,218,136)`，与官方 `(480,304,216,134)` 吻合。

注意：这里的“官方放置序列”指 oracle 通过 `MaxRects.Insert` 记录的序列；用它回放
free list 可以逐项对上，说明 MaxRects 核心（切分 + prune）已经闭合。

`scripts/maxrects_probe2.py` 把上述规则固化成可重复探针（method 2 + 无索引回退
prune + 内部尺寸）。它使用 `docs/il2cpp-atlas/ida/basic-sprites.json`（官方发布顺序 +
trimmed 尺寸），当前 **87/87**；详见 §4。

## 4. 已闭合（87/87）：实际输入列表与 PackSettings

用 `PublishHandler` 在官方编辑器里实跑（`tools/editor-oracle` 的发布路径），
拿到 Basic 的真实设置与输入列表：

- `PackSettings`：`pot=true, mof=true, padding=2, rotation=true, min=16x16,
  max=2048x2048, square=false, fast=true, edgePadding=false, duplicatePadding=false,
  multiPage=true`。
- 输入顺序 = 官方 `PublishHandler._sprites`（**已发布 sprite 表顺序**；不是 `_items`
  的名称顺序，也不是 `package.xml` 的 image 顺序）。
- 输入尺寸 = `SpriteInfo.width/height`（**trimmed**）+ 2；`NodeRect.duplicatePadding`
  来自 `ImageAsset.duplicatePadding`（Basic 全 true），`rotationForbiden=false`。
- 内部 bin = **1024x512**（不是 1022x510；之前底部差 2px 的根因是高度）。
- 输出坐标 = 内部 +1；输出尺寸 = 内部 -2。
- `MaxRectsPacker.Pack` 实跑：**87/87**，`occupancy=0.67977333068848`，
  `page=1024x512`。
- 纯 Python `scripts/maxrects_probe2.py`：**87/87**（`basic-sprites.json`，
  method 2 + 无索引回退 prune）。

之前的 35–39/87 差异是三个因素叠加：输入顺序用了输出表而非 `_sprites`、尺寸没有用
`trimmed`、内部 bin 用了 1022x510。三者修正后闭合。

### 4.1 发布器入口

- `MaxRectsPacker.Pack` 的唯一代码 xref 是 `sub_18036FB20`，IL2CPP 映射为
  `<>c__DisplayClass55_0.<CreateBins>b__0`；它从 display class 取 `a1[3]`（`NodeRect` 列表）
  与 `a1[5]`（`PackSettings`），构造 `MaxRectsPacker` 并调用 `Pack`。
- 其所属方法是 `PublishHandler.CreateBins`（`0x18055f3d0`，状态机 `0x180368c30`）。
- 状态机在 `0x180369616`/`0x180369767` 两处 `new NodeRect`，并写：
  - `+0x24` = index，递增；
  - `+0x18/+0x1c` = 资源宽/高（`int(asset+84/88)`）；
  - `+0x34` = `duplicatePadding`（来自 asset+112，对应 `ImageAsset.duplicatePadding`）；
  - `+0x35 = 1` = `rotationForbiden`（由 `a58`/`a59` 与 asset+72 的条件决定）。
- `PackSettings..ctor`（`0x180395480`）默认值：`pot=1, mof=1, padding=2, rotation=0,
  min=16x16, max=2048x2048, fast=1, edgePadding=0, duplicatePadding=0, multiPage=0`；
  发布器随后按 `GlobalPublishSettings.AtlasSetting` 覆盖 `rotation/maxSize/paging/square`。
- `PublishHandler._sprites` 的 `SpriteInfo` 可直接给出 trimmed `width/height`、`rotated`、
  `offset`、`originalSize`；这是重建 `NodeRect` 列表的最短路径。
- Rust 移植：`crates/fgui-publish/src/atlas.rs`（`MaxRects`/`pack_page`/`trim_png`/
  `build_layout`）；`cargo test -p fgui-publish --test atlas` 与 `--test atlas_trim`
  均断言 **87/87**。
- PNG trim 已接（alpha 包围盒；9-grid/`disableTrim` 不裁）；SVG 已用 `resvg`
  按目标尺寸 4x 超采样后 trim（Basic 的 `i4.svg` 三角形边界与官方一致）。
  `AtlasSource.trim_override` 仅保留给当前无法解码的格式。
- `xmlpkg::Options` 已接入 `atlas_auto/atlas_page/atlas_order/atlas_png`：
  `publish-encode from-xml --atlas-auto --atlas-png ...` 自动搜索页尺寸，
  Basic/Builder 均**逐字节一致**；atlas0 与 6 个独立图集 PNG 全 **0 像素差**（libvips）。
  FairyGUI Editor 的 SVG 光栅器是 libvips（`vips_svgload`）；`fgui-publish`
  通过 `libloading` 动态加载 `libvips-42.dll`。非等比 SVG 用 cover 加载 +
  `vips_resize`（kernel=NEAREST）精调；`.jta` JPEG 帧用 libvips 解码。
  找不到 DLL 时回退 resvg（约 903 差）。PNG 文件用本项目 canonical 编码
  （RGBA8/NoFilter/固定压缩/无 ancillary chunk），像素一致、文件字节可复现。
  `--atlas-auto` 现已复刻官方 `.NET List.Sort` introsort（按 trimmed max side
  降序、非稳定 tie），Basic/Builder 都无需 baseline sprite 顺序。
- `--from-scratch` 已从 XML 生成 component/movieclip rawData + 包字符串表 +
  `s_indices`；movieclip `.jta` 按官方 `_encodeMovieClipFrames` 生成。Basic 与
  Builder 的 rawData/字符串表/图集布局均与官方逐项一致，**不再借 baseline 的
  rawData/字符串/布局/sprite 顺序**；Basic/Builder 均已从 XML 完全生成。

## 5. 已排除的假设

- 不是 Ghidra 的“分片/剪枝读错”——IDA 与运行时 free list 一致；
- 不是 `ContactPoint`/`BottomLeft` 在默认打包中生效——`AllMethods` 只有 3 项；
- 不是“free list 全量打分取最大”——`Insert` 走的是逐 sprite 的 `FindPositionForNewNodeBestAreaFit`；
- 不是“prune 是标准经典实现”——标准实现会删掉第 4 步的 `(479,303,543,207)`，与官方不符。
