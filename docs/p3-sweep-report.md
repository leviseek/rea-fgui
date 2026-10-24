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
| 0.5% | 23 / 30 | **76.667%** |
| 1.0% | 25 / 30 | **83.333%** |

6 组件基准仍为 6/6（5 个 0.000% + MainView 0.051%）。30 个组件里 **12 个 0.000%**、11 个在
(0, 0.5%]（ButtonPropsPanel2 0.005%、ImageEditDialog 0.027%、PublishGlobalSettings 0.044%、HierarchyView_item 0.140%、RelationPropsItem 0.155%、PublishPackageSettings 0.160%、ColorPickerPopup 0.190%、ColorPickerDialog 0.264%、PopupMenu_check 0.280%、ConsoleView_item 0.352%、ControllerEditDialog 0.387%）、
2 个在 0.5%–1%（CurveGraph 0.717%、PreferencesDialog 0.726%）。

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
| Basic/EditableTreeItem.xml | 0.000% | PASS | 0 | unsupported | nine-grid | 0 | 9 |
| Basic/FileTabButton.xml | 0.000% | PASS | 0 | unsupported | loader | 0 | 0 |
| Basic/ListItemInput.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 0 |
| Basic/ListItemInputCenter.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 0 |
| Basic/ProgressBar.xml | 0.000% | PASS | 0 | 9grid | pure-image | 0 | 4 |
| Basic/TextButton.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 6 |
| Basic/TreeItem.xml | 0.000% | PASS | 0 | unsupported | nine-grid | 0 | 7 |
| Basic/WindowCloseButton.xml | 0.000% | PASS | 0 | text | pure-image | 0 | 8 |
| Builder/BasicPropsInTransPanel.xml | 0.000% | PASS | 0 | unsupported | loader | 0 | 9 |
| Builder/CreateScrollBarDialog.xml | 0.000% | PASS | 0 | controller | controller | 0 | 9 |
| Builder/FrameValuePropsPanel.xml | 0.000% | PASS | 0 | controller | controller | 0 | 8 |
| Builder/Hotkey_item.xml | 0.000% | PASS | 0 | unsupported | richtext | 0 | 0 |
| Builder/ButtonPropsPanel2.xml | 0.005% | PASS | 0 | nested | nested | 2 | 14 |
| Builder/ImageEditDialog.xml | 0.027% | PASS | 0 | controller | controller | 107 | 132 |
| Builder/PublishGlobalSettings.xml | 0.044% | PASS | 0 | controller | controller | 102 | 108 |
| Builder/HierarchyView_item.xml | 0.140% | PASS | 0 | unsupported | loader | 6 | 19 |
| Builder/RelationPropsItem.xml | 0.155% | PASS | 0 | unsupported | loader | 23 | 27 |
| Builder/PublishPackageSettings.xml | 0.160% | PASS | 0 | unsupported | list | 372 | 157 |
| Basic/ColorPickerPopup.xml | 0.190% | PASS | 0 | 9grid | nine-grid | 134 | 190 |
| Basic/ColorPickerDialog.xml | 0.264% | PASS | 0 | nested | nested | 398 | 205 |
| Basic/PopupMenu_check.xml | 0.280% | PASS | 0 | unsupported | nine-grid | 53 | 50 |
| Builder/ConsoleView_item.xml | 0.352% | PASS | 0 | unsupported | richtext | 31 | 30 |
| Builder/ControllerEditDialog.xml | 0.387% | PASS | 0 | unsupported | list | 1702 | 133 |
| Builder/CurveGraph.xml | 0.717% | PASS@1% | 0 | text | pure-text | 10321 | 189 |
| Builder/PreferencesDialog.xml | 0.726% | PASS@1% | 0 | unsupported | list | 1982 | 193 |
| Builder/PublishDialog.xml | 1.158% | FAIL | 0 | unsupported | nested | 4526 | 199 |
| Builder/StartScene.xml | 1.196% | FAIL | 0 | unsupported | richtext | 11477 | 164 |
| Builder/AboutDialog.xml | 1.626% | FAIL | 0 | unsupported | richtext | 2820 | 228 |
| Basic/TabCloseButton.xml | 4.250% | FAIL | 0 | controller | pure-image | 17 | 29 |
| Builder/RelationTypePopup.xml | 4.268% | FAIL | 0 | nested | nested | 4690 | 133 |

> `diff px` 小的组件（如 TabCloseButton 17px、ConsoleView_item 146px）差异率看起来高，是因为画布本身很小；
> 这些项要过 0.5% 需要几乎逐像素对齐，优先级低于「大面积语义错误」。

## 6. 剩余失败与归因

| 组件 | 差异率 | 像素 | 主要归因 |
| --- | --- | --- | --- |
| Builder/RelationTypePopup.xml | 4.268% | 4690 | 兄弟 target 关系与组件根级 relation 未实现：% 按钮随标题宽度联动错位 |
| Basic/TabCloseButton.xml | 4.250% | 17 | 20×20 画布；tab_cross.svg 在 Chrome 中按不透明像素光栅化，官方编辑器带 80% 覆盖率抗锯齿 |
| Builder/AboutDialog.xml | 1.626% | 2820 | logo128.png 128→80 缩放的插值差 + 24px 标题走 fillText |
| Builder/StartScene.xml | 1.196% | 11477 | 实际字号 13/36px 无 atlas（`atlasMissingKey=13,36`）、logo 图形与路径文本 |
| Builder/PublishDialog.xml | 1.158% | 4526 | 嵌套组件 + list + 右缘滚动条 + 底部按钮行综合 |
| Builder/PreferencesDialog.xml | 0.726% | 1982 | 左侧页签 List 条目整体低 1px（margin 原点语义未定）且字形更细（ubb） |
| Builder/CurveGraph.xml | 0.717% | 10321 | 数值文本 12px 命中 atlas，差异来自曲线/坐标细节与抗锯齿 |

归因汇总（`results.json.byLabel`，全部 30 项按检测到的特性打标签）：`unsupported 15`、`text 5`、`controller 5`、`nested 3`、`9grid 2`（同一组件可命中多个标签，合计大于 30）。

共性根因：

1. **关系语义**：`prepareChild` 只处理 `relation target=""`；`target="n12_gj1q" sidePair="width-width"` 这类兄弟联动与组件根级 relation 都未实现 —— RelationTypePopup 的最大残差。
2. **字形尺寸覆盖**：12px atlas 已覆盖 604 字集，13/24/36px 等实际字号仍回退 `fillText`（StartScene 的 13/36、AboutDialog 的 24px 标题）——属于 `docs/p3-atlas-production.md` 的 W2 范围。
3. **引擎级渲染差异**：TabCloseButton 的 SVG 抗锯齿、AboutDialog 的位图缩放插值、PreferencesDialog 的字形粗细 —— 与抓图/光栅化实现相关，低成本修复空间小。
4. **List 原点语义**：PreferencesDialog 页签首项 ref 蓝底从 list y=24 起，我方按 margin top=1 从 25 起；但 ControllerEditDialog actionList 又确实应用了 margin，语义需进一步定论。

## 7. 本轮修复与变化

| 修复 | 效果 |
| --- | --- |
| 官方抓图隐藏 Loader 设计态占位文本（`hide_loader_placeholders`） | TreeItem、FileTabButton、EditableTreeItem 的「Lo」假差消失，全部 **0.000%** |
| Loader `fill=scale` + `shrinkOnly` 按图片原始尺寸钳制 | EditableTreeItem 图标不再被拉伸（7.438% → 0.000%） |
| List 实例化：defaultItem + margin + lineGap + 逐项 controller/title/icon | ControllerEditDialog **7.594% → 0.387%** |
| List 内容按 margin 内框裁剪、滚动条画在裁剪外 | 列表底部 4 行差（约 750px）消失 |
| gearText（控制器当前页文本） | ActionItem 的「切换页面/播放动效」标题正确 |
| List 顶部设计态占位字「List」 + 空列表也画轨道/占位字 | PopupMenu_check / PublishPackageSettings 对齐 |
| 组件根 bgColor：设计视图**不绘制**（`ROOT_BG_FILL=false`） | **PublishGlobalSettings 17.633% → 0.044%** |
| 12px glyph atlas 合并生产烘焙的 119 个缺字（604 字集）+ 空格 advance=5 | 缺字回退 `fillText` 的差值消失 |
| 图片 `scale="tile"` 平铺（ColorPickerPopup 的透明色块） | ColorPickerPopup 0.907% → **0.190%** |
| 文本 `underline`（LinkButton 菜单项） | PopupMenu_check 4.250% → 0.280% |
| richtext（`ubb` 标签剥离后按文本渲染） | ConsoleView_item 1.659% → **0.000%** |
| List `selectionController` 选中态 | PreferencesDialog 1.371% → 0.726% |
| 多行文本 `leading` 行距（lineStep = lineH + leading − 1） | CreateScrollBarDialog 2.673% → **0.000%** |
| Graph 默认 1px 黑边：仅有 `fillColor`、无 `lineColor/lineSize` 时补描边 | ColorPickerDialog 1.317% → **0.264%**（PASS） |
| 实例布尔控制器属性（`grayed="true"` 等）→ 子组件同名控制器切页 | **BasicPropsInTransPanel 3.693% → 0.000%**，整体 21/30 → 23/30 |

> 本轮通过数从 7/30、10/30 提升到 **23/30（76.667%）、25/30（83.333%）**；6 个基准仍全过（5×0.000% + MainView 0.051%）。
> 剩余 7 个失败项以兄弟关系、13/24/36px 字形、SVG/位图抗锯齿为主，不再是整块区域缺失。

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
  1. 关系语义：兄弟 target 关系 + 组件根级 relation（RelationTypePopup 4.268%，当前最大单一残差）；
  2. 按实际字号重烘 glyph atlas（先量 `atlasMissingKey`：StartScene 缺 13/36px，AboutDialog 缺 24px；
     不要按组件名猜字号 —— 20/24/32px 试验已证明工程实际不用这三档）；
  3. PreferencesDialog 的 List 原点语义（margin 是否作用于首项）与 ubb 字形；
  4. 引擎级细节：AboutDialog logo 位图缩放插值、TabCloseButton 的 SVG 抗锯齿（低成本空间小）。

