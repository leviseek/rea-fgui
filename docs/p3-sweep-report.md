# P3 扩样对照：30 个真实组件的像素通过率与归因

> 生成时间：2026-10-24 · 工程：`C:/Temp/fgui-baseline2`（源 `D:/git-clone/future_lab/fgui_lab` 的副本，762 文件 sha256 同源）
> 脚本：`scripts/pick_components.mjs` · 结果：`refs/sweep/results.json`、`refs/sweep/manifest.json`
> 参考图：`refs/sweep/ref/`（官方编辑器抓图）· 我方：`refs/sweep/ours/`

## 1. 为什么要扩样

原有的 6 组件基准（Button/Checkbox/WindowFrame/ProgressBar/ComboBox/MainView）只能证明
「基线里这几条路径对了」，不能回答**结构覆盖面**：

- 纯图、纯文本、九宫格只覆盖了最简单的渲染路径；
- 工程里真正的难点在 `list` / `loader` / `richtext` / `movieclip` / 多控制器 / 嵌套 ≥3 层的组件；
- 用户要求「把样本量扩到 20–30 个组件」，并给出**两档通过率**与**失败归因**，而不是继续磨 6 个基准。

## 2. 抽样方法

`scripts/pick_components.mjs`（零依赖 Node）分四步，产物可复现：

1. **scan**：递归读 `assets/**/*.xml` 与 `package.xml`，统计每组件元素类型、controller 数、
   `src`/`ui://` 引用、九宫资源；按组件资源 id 表递归求嵌套深度（memo）。
2. **select**：8 个结构桶各抽 4 个（seed `2026-10-24`），去重、跳过抓不到图的组件，共 **30 个**。
3. **capture-official**：把 `Pkg/Comp.xml` 清单写入 `C:/Temp/rea-capture-targets.txt`，
   由 `tools/editor-capture/main.lua` 在官方编辑器里串行抓 `doc.content`（抓前隐藏空 graph、
   设计态描边 Shape、`visible=false` 对象），输出 `refs/sweep/ref/<Pkg>__<Comp>.png`。
4. **capture-ours + diff**：`scripts/capture_stage.mjs` 对
   `http://127.0.0.1:7879/?project=…&package=…&component=…&flat=1&scale=1&bg=202020`
   抓 `refs/sweep/ours/`，再用 `imgdiff --capture-straight --bg 202020` 对照。

判定两档：`PASS@0.5%`（`ratio ≤ 0.005`）与 `PASS@1.0%`（`ratio ≤ 0.01`）。
失败标签按优先级 `unsupported > 9grid > nested > controller > text`，其中 `unsupported`
是 viewer 抓图时 canvas `dataset.unsupported`（未实现的 list/loader/richtext/movieclip/items 等计数）。

## 3. 通过率

| 阈值 | 通过 | 通过率 |
| --- | --- | --- |
| 0.5% | 7 / 30 | **23.333%** |
| 1.0% | 10 / 30 | **33.333%** |

6 组件基准仍为 6/6（5 个 0.000% + MainView 0.040%）。30 个组件里 5 个 0.000%、2 个 <0.01%
（ButtonPropsPanel2 0.005%）、另有 3 个落在 0.5%–1% 之间（是 PASS@1% 的主要来源）。

## 4. 结构桶覆盖（`manifest.bucketReport`）

| 桶 | 候选 | 抽样 | 说明 |
| --- | --- | --- | --- |
| 纯图 pure-image | 9 | 4 | 无 text、无嵌套（或只有图片） |
| 纯文本 pure-text | 16 | 4 | 无 image/component，只有 text/graph |
| 九宫格 nine-grid | 37 | 4 | package.xml 中 `scale9grid` 资源被引用 |
| 含 list | 52 | 4 | displayList 里有 `<list>` |
| 含 loader | 38 | 4 | displayList 里有 `<loader>` |
| 含 richtext | 5 | 4 | 候选不足，全取 |
| controllers>1 | 48 | 4 | 组件 controller 数 > 1 |
| 嵌套 ≥3 | 13 | 4 | 递归嵌套深度 ≥ 3 |

扫描总组件 291 个，抽样 30 个；所有桶 `enough=true`（richtext 桶候选刚好 4 个）。

## 5. 逐项结果（按 ratio 升序）

| 组件 | 差异率 | 判定 | unsupported | 标签 | 桶 | diff px | maxΔ |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Basic/ListItemInput.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 0 |
| Basic/ListItemInputCenter.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 0 |
| Basic/ProgressBar.xml | 0.000% | PASS | 0 | 9grid | pure-image | 0 | 4 |
| Basic/TextButton.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 12 |
| Basic/WindowCloseButton.xml | 0.000% | PASS | 0 | text | pure-image | 0 | 8 |
| Builder/Hotkey_item.xml | 0.000% | PASS | 1 | unsupported | richtext | 0 | 0 |
| Builder/ButtonPropsPanel2.xml | 0.005% | PASS | 0 | nested | nested | 2 | 14 |
| Builder/CurveGraph.xml | 0.717% | PASS@1% | 0 | text | pure-text | 10321 | 189 |
| Builder/ImageEditDialog.xml | 0.828% | PASS@1% | 0 | controller | controller | 3293 | 255 |
| Builder/HierarchyView_item.xml | 0.907% | PASS@1% | 0 | unsupported | loader | 39 | 32 |
| Basic/ColorPickerPopup.xml | 1.099% | FAIL | 0 | 9grid | nine-grid | 777 | 190 |
| Builder/PublishPackageSettings.xml | 1.389% | FAIL | 0 | unsupported | list | 3236 | 157 |
| Builder/PreferencesDialog.xml | 1.459% | FAIL | 1 | unsupported | list | 3983 | 255 |
| Builder/StartScene.xml | 1.632% | FAIL | 4 | unsupported | richtext | 15669 | 164 |
| Builder/PublishGlobalSettings.xml | 1.648% | FAIL | 0 | controller | controller | 3838 | 157 |
| Basic/TreeItem.xml | 1.705% | FAIL | 0 | unsupported | nine-grid | 33 | 32 |
| Builder/FrameValuePropsPanel.xml | 1.743% | FAIL | 0 | controller | controller | 687 | 157 |
| Builder/AboutDialog.xml | 1.805% | FAIL | 2 | unsupported | richtext | 3130 | 255 |
| Builder/ConsoleView_item.xml | 1.920% | FAIL | 1 | unsupported | richtext | 169 | 186 |
| Builder/PublishDialog.xml | 2.072% | FAIL | 1 | unsupported | nested | 8096 | 255 |
| Basic/FileTabButton.xml | 2.208% | FAIL | 0 | unsupported | loader | 34 | 48 |
| Basic/ColorPickerDialog.xml | 2.251% | FAIL | 0 | nested | nested | 3388 | 255 |
| Builder/CreateScrollBarDialog.xml | 3.364% | FAIL | 0 | controller | controller | 8487 | 255 |
| Builder/BasicPropsInTransPanel.xml | 3.835% | FAIL | 0 | unsupported | loader | 2185 | 177 |
| Basic/PopupMenu_check.xml | 4.146% | FAIL | 0 | unsupported | nine-grid | 786 | 153 |
| Basic/TabCloseButton.xml | 4.250% | FAIL | 0 | controller | pure-image | 17 | 29 |
| Builder/RelationPropsItem.xml | 4.579% | FAIL | 0 | unsupported | loader | 680 | 179 |
| Builder/RelationTypePopup.xml | 5.418% | FAIL | 0 | nested | nested | 5954 | 133 |
| Basic/EditableTreeItem.xml | 7.438% | FAIL | 0 | unsupported | nine-grid | 144 | 189 |
| Builder/ControllerEditDialog.xml | 7.594% | FAIL | 2 | unsupported | list | 33413 | 255 |

> `diff px` 小的组件（如 TabCloseButton 17px、EditableTreeItem 144px、TreeItem 33px）差异率看起来高，
> 是因为画布本身很小；这些是最接近修好的项，优先按像素数/位置排查。

## 6. 最差 10 与归因

| 组件 | 差异率 | 像素 | 主要归因 |
| --- | --- | --- | --- |
| Builder/ControllerEditDialog | 7.594% | 33413 | `list` 2 个 + 13 个 item；列表 item 模板与滚动条容器未实现，整块区域缺失 |
| Basic/EditableTreeItem | 7.438% | 144 | 3 张九宫图 + 2 个 loader + 4 控制器；loader 图标（展开箭头）与图标着色错位 |
| Builder/RelationTypePopup | 5.418% | 5954 | 50 个嵌套 RelationLabel；`relation target="n12_gj1q"` 兄弟目标关系未实现，百分比按钮位置错 |
| Builder/RelationPropsItem | 4.579% | 680 | 1 个 loader + 2 控制器；图标/标题布局 |
| Basic/TabCloseButton | 4.250% | 17 | 3 张图 + 2 控制器；关闭图标 1px 级偏移/颜色 |
| Basic/PopupMenu_check | 4.146% | 786 | list（1）+ 九宫图；菜单项勾选图标与列表布局 |
| Builder/BasicPropsInTransPanel | 3.835% | 2185 | 27 个 component + 1 loader；属性面板行/输入框布局 |
| Builder/CreateScrollBarDialog | 3.364% | 8487 | 左侧滚动条示意图的子组件（图片/图形）缺失；多行说明文本已能渲染 |
| Basic/ColorPickerDialog | 2.251% | 3388 | 20 个嵌套组件；颜色面板/滑块子组件与控制器组合 |
| Basic/FileTabButton | 2.208% | 34 | loader 图标（文件页签）与 9grid 边框 |

归因汇总（`results.json.byLabel`）：`unsupported 15`、`controller 5`、`text 5`、`nested 3`、`9grid 2`。
这些标签是**首要嫌疑**，一个组件可能同时命中多个原因。

共性根因：

1. **组件能力缺口**：`list`/`loader`/`richtext`/`movieclip` 及 items 的模板实例化未完整实现（15 项失败的首要标签）；
2. **关系系统只支持父容器**：`prepareChild` 只处理 `relation target=""`；兄弟目标关系
   （`target="nXX" sidePair="width-width"`）会导致按兄弟尺寸联动的元素位置/宽度错误（RelationTypePopup 的主要残差，也影响 RelationLabel 系列）；
3. **文本**：10/20/32px 无 glyph atlas 时回退 `fillText`（Probe S10/S20/S32 分别约 1.9%/2.6%/3.4%），
   部分旧工程缺 `autoSize` 属性已按编辑器规则自动适配（本轮修好 TextButton），多行 `\n` 已按 `lineH` 分行绘制；
4. **九宫细节**：`tileGridIndice`/九宫切片在少数边缘上仍有 1px 级差；
5. **编辑器设计态对象**：空 graph、描边 Shape、隐藏对象已在官方抓图侧过滤；`guide_check`
   的「12px 虚线」误报已修（见 §7）。

## 7. 本轮修复与变化

| 修复 | 效果 |
| --- | --- |
| `group` 可见性按 `name/id/attrs.id` 匹配 + 嵌套组不动点传播 | FrameValuePropsPanel 18.404% → 1.743%，多个 Builder 对话框同步下降 |
| 根层统一走 `prepareChild`（扩展属性/控制器/关系） | NumericInput/Checkbox 的扩展 `title` 正确显示，多个面板下降 |
| 缺 `autoSize` 的文本框按编辑器自动适配（`textW×textH`） | **TextButton 22.865% → 0.000%**（pen 5→4），全工程 65 个非空旧文本框受益 |
| 实例扩展覆盖嵌套组件默认扩展（`name=title/icon` 优先外层） | **RelationTypePopup 9.453% → 5.418%**（标题文字恢复，剩余为兄弟关系） |
| 多行文本按 `lineH` 分行绘制 | CreateScrollBarDialog 的 6 行说明文字正确显示（整体 3.447%→3.364%，左侧示意图仍缺） |
| `guide_check` 要求虚线 on 段颜色/alpha 恒定 | 误报消除：`refs/official` 28 张、`refs/sweep/ref` 30 张均 0 条导引 |

> 注意：本轮通过数未变（7/30、10/30）。修复打在「已经接近阈值」的组件上（TextButton、RelationTypePopup、
> FrameValuePropsPanel 等），剩余大项都是 list/loader/richtext 等能力缺口，不是排版微调能解决的。

## 8. 复现

```powershell
cd D:\ai-work\rea
pnpm -C apps/viewer build                       # viewer dist 供 fgui-http 静态服务

# 官方参考图（需要 FairyGUI-Editor；插件见 tools/editor-capture）
node scripts/pick_components.mjs --select       # 生成 refs/sweep/manifest.json 与 targets
node scripts/pick_components.mjs --capture-official

# 我方抓图 + 对照（fgui-http 需在 127.0.0.1:7879 运行）
node scripts/pick_components.mjs --capture-ours
node scripts/pick_components.mjs --diff
python scripts/guide_check.py refs/sweep/ref
```

## 9. 限制与后续

- 通过率只代表**本次 8 桶 × 4 的抽样**，不是全工程 291 个组件的比例；`unsupported` 是启发式计数，
  只用于归因，不参与判定。
- `refs/sweep/ref` 依赖 `C:/Temp/fgui-baseline2`；工程重置/重抓后需整体刷新。
- 后续优先级（按收益）：
  1. `list`/`loader`/`richtext`/`movieclip` 与 items 模板（15 项失败的首要原因）；
  2. 兄弟 target 关系（RelationTypePopup/RelationLabel 系列，约 5 个组件）；
  3. 10/20/32 glyph atlas 重烘（`docs/p3-atlas-production.md` 的 W1–W3）；
  4. 九宫细节与 1px 级图标偏移（TabCloseButton/EditableTreeItem/TreeItem）。
