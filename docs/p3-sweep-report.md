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
| 0.5% | 28 / 30 | **93.333%** |
| 1.0% | 28 / 30 | **93.333%** |

6 组件基准仍为 6/6（5 个 0.000% + MainView 0.051%）。30 个组件里 **12 个 0.000%**、
16 个在 (0, 0.5%]（ButtonPropsPanel2 0.005%、ImageEditDialog 0.027%、PublishGlobalSettings 0.044%、CurveGraph 0.102%、HierarchyView_item 0.140%、RelationPropsItem 0.155%、PublishPackageSettings 0.155%、ColorPickerPopup 0.190%、ColorPickerDialog 0.264%、StartScene 0.270%、PopupMenu_check 0.280%、AboutDialog 0.299%、PublishDialog 0.328%、ConsoleView_item 0.352%、PreferencesDialog 0.374%、ControllerEditDialog 0.387%）、
0 个在 0.5%–1%。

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
| Builder/CurveGraph.xml | 0.102% | PASS | 0 | text | pure-text | 1467 | 156 |
| Builder/HierarchyView_item.xml | 0.140% | PASS | 0 | unsupported | loader | 6 | 19 |
| Builder/RelationPropsItem.xml | 0.155% | PASS | 0 | unsupported | loader | 23 | 27 |
| Builder/PublishPackageSettings.xml | 0.155% | PASS | 0 | unsupported | list | 361 | 157 |
| Basic/ColorPickerPopup.xml | 0.190% | PASS | 0 | 9grid | nine-grid | 134 | 190 |
| Basic/ColorPickerDialog.xml | 0.264% | PASS | 0 | nested | nested | 398 | 205 |
| Builder/StartScene.xml | 0.270% | PASS | 0 | unsupported | richtext | 2592 | 154 |
| Basic/PopupMenu_check.xml | 0.280% | PASS | 0 | unsupported | nine-grid | 53 | 50 |
| Builder/AboutDialog.xml | 0.299% | PASS | 0 | unsupported | richtext | 518 | 228 |
| Builder/PublishDialog.xml | 0.328% | PASS | 0 | unsupported | nested | 1283 | 199 |
| Builder/ConsoleView_item.xml | 0.352% | PASS | 0 | unsupported | richtext | 31 | 30 |
| Builder/PreferencesDialog.xml | 0.374% | PASS | 0 | unsupported | list | 1021 | 150 |
| Builder/ControllerEditDialog.xml | 0.387% | PASS | 0 | unsupported | list | 1702 | 133 |
| Basic/TabCloseButton.xml | 4.250% | FAIL | 0 | controller | pure-image | 17 | 29 |
| Builder/RelationTypePopup.xml | 3.139% | FAIL | 0 | nested | nested | 3450 | 133 |

> `diff px` 小的组件（如 TabCloseButton 17px）差异率看起来高，是因为画布本身很小；
> 这些项要过 0.5% 需要几乎逐像素对齐，优先级低于「大面积语义错误」。

## 6. 剩余失败与归因

| 组件 | 差异率 | 像素 | 主要归因 |
| --- | --- | --- | --- |
| Builder/RelationTypePopup.xml | 3.139% | 3450 | 已实现兄弟 target 关系与组件根级 relation，但官方 TextField 宽度含 4px 额外量（「左右居中」textW=52 vs advance 48），`%` 与下划线仍偏左 4px；其余为 12px 字形 AA |
| Basic/TabCloseButton.xml | 4.250% | 17 | SVG 关闭图标抗锯齿：ref 描边约 80% 覆盖率，Chrome 光栅化后全不透明（画布仅 20×20，0.5% 预算只有 2px） |

归因汇总（`results.json.byLabel`）：`unsupported 15`、`controller 5`、`text 5`、`nested 3`、`nine-grid 2`。

共性根因：

1. **兄弟 target 关系 + 组件根级 relation**：`prepareChild` 目前只处理 `relation target=""`
   （相对父容器）。`RelationLabel` 的 `percent`/`image`/`graph` 用
   `target="n12_gj1q" sidePair="width-width"` 跟随标题宽度，而标题自身的宽度又来自
   `FlatTextButton_as` 根级 `<relation target="n0" sidePair="width-width"/>`（按文本宽度自动
   撑宽）—— 根级 relation 不在 `/api/component` 的 `root_attrs` 里（也不在 elements 里，
   因为 walk 只遍历 displayList），要拿只能让 fgui-model 增加字段并重启共享 fgui-http，
   或用 `/api/asset` 取原始 XML 在 viewer 里解析；因此本轮未动。
2. **位图光栅化差异**：TabCloseButton 的 SVG 在官方编辑器（Skia）里有覆盖率抗锯齿，
   在 Chrome 里被光栅化为全不透明，同像素差约 14 灰阶。

## 7. 本轮修复与变化

| 修复 | 效果 |
| --- | --- |
| 官方抓图隐藏 Loader 设计态占位文本（`hide_loader_placeholders`） | TreeItem、FileTabButton、EditableTreeItem 的「Lo」假差消失 |
| Loader `fill=scale` + `shrinkOnly` 按图片原始尺寸钳制 | EditableTreeItem 7.438% → 0.000% |
| List 实例化：defaultItem + margin + lineGap + 逐项 controller/title/icon | ControllerEditDialog 7.594% → 0.387% |
| List margin 只在 `overflow=scroll` 时生效（滚动内容内边距） | PreferencesDialog 0.726% → 0.374% |
| List 内容按 margin 内框裁剪、滚动条画在裁剪外 | 列表底部 4 行差（约 750px）消失 |
| gearText（控制器当前页文本） | ActionItem 的「切换页面/播放动效」标题正确 |
| List 顶部设计态占位字「List」 + 空列表也画轨道/占位字 | PopupMenu_check / PublishPackageSettings 对齐 |
| 组件根 bgColor：设计视图**不绘制**（`ROOT_BG_FILL=false`） | PublishGlobalSettings 17.633% → 0.044% |
| glyph atlas 合并生产烘焙的 119 个缺字（604 字集）+ 空格 advance | 缺字回退 `fillText` 的差值消失 |
| 图片 `scale="tile"` 平铺 | ColorPickerPopup 0.907% → 0.190% |
| 文本 `underline` | PopupMenu_check 4.250% → 0.280% |
| richtext（`ubb` 标签剥离后按文本渲染） | ConsoleView_item 1.659% → 0.000% |
| List `selectionController` 选中态 | PreferencesDialog 1.371% → 0.374% |
| 多行文本 `leading` 行距（lineStep = lineH + leading − 1） | CreateScrollBarDialog 2.673% → 0.000% |
| Graph `polygon`（points 路径填充） | CurveGraph 0.717% → 0.102% |
| Graph 默认 1px 黑边（仅当只写了 fillColor） | ColorPickerDialog 1.317% → 0.264% |
| 实例布尔属性 `grayed="true"` → 子组件控制器 `grayed=1` | BasicPropsInTransPanel 3.777% → 0.000% |
| 字号 30px atlas + 空格 advance=7（按官方字距反推） | AboutDialog 1.626% → 0.299% |
| 字号 13/24/36px atlas（StartScene 子集，逐格判不透明底） | StartScene 1.196% → 0.270% |
| `glyph_bake.py` 覆盖率高估修复（大字号 Grid 逐格判底色） | 20/24/30/32px 不再烘出整格脏字模 |
| 文本按固定宽度自动折行（FGUI wordWrap 语义） | PublishDialog 的「排除资源」说明从单行溢出改为两行 |
| 组件根 `overflow=scroll` 的滚动条（轨道 + 按内容高度缩放的 grip、内容裁剪） | PublishDialog 1.158% → 0.328%，通过 |
| 组件根级 relation + 元素兄弟 target relation（按原始 XML 求自然尺寸） | RelationTypePopup 4.268% → 3.139% |

> 本轮通过数从 21/30、23/30 提升到 **28/30（93.3%）、28/30（93.3%）**；6 个基准仍全过
> （5×0.000% + MainView 0.051%）。剩余 2 个失败项为关系语义与 SVG 光栅化。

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
  1. 关系语义：兄弟 target 关系 + 组件根级 relation 已实现（RelationTypePopup 4.268%→3.139%）；残留是官方 TextField 宽度的 4px 额外量与 12px 字形 AA。
     根级 relation 不在 `/api/component` 的 `root_attrs` 里，需要 fgui-model 增字段并重启共享
     fgui-http，或由 viewer 用 `/api/asset` 取原始 XML 解析；本轮未动。
  2. 引擎级细节：TabCloseButton 的 SVG 抗锯齿（17px，画布 20×20，0.5% 预算只有 2px）。

PublishDialog 已在本轮通过：文本按固定宽度折行（wordWrap）让「排除资源」说明变成两行，
组件根 `overflow=scroll` 的滚动条（轨道 + grip + 内容裁剪）补齐右侧滚动条。

字号 atlas 已按实测 `atlasMissingKey` 扩到 13/16/24/30/36（空格 advance 用官方字距反推），
AboutDialog 与 StartScene 均已 PASS；List margin、Graph polygon/默认边框、`grayed` 布尔映射
等语义也已补齐。`guide_check` 对 `refs/sweep/ref`（30 张）与 `refs/official`（28 张）均 0 条导引。

