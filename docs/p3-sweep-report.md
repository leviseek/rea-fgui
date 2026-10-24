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
| 0.5% | 16 / 30 | **53.333%** |
| 1.0% | 20 / 30 | **66.667%** |

6 组件基准仍为 6/6（5 个 0.000% + MainView 0.040%）。30 个组件里 **10 个 0.000%**、6 个在
(0, 0.5%]（ButtonPropsPanel2 0.005%、PublishGlobalSettings 0.044%、HierarchyView_item 0.140%、
ImageEditDialog 0.149%、RelationPropsItem 0.155%、ControllerEditDialog 0.387%）、4 个在
0.5%–1%（PublishPackageSettings 0.640%、CurveGraph 0.717%、ColorPickerPopup 0.907%、
PopupMenu_check 0.934%）。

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
| Builder/FrameValuePropsPanel.xml | 0.000% | PASS | 0 | controller | controller | 0 | 8 |
| Builder/Hotkey_item.xml | 0.000% | PASS | 1 | unsupported | richtext | 0 | 0 |
| Builder/ButtonPropsPanel2.xml | 0.005% | PASS | 0 | nested | nested | 2 | 14 |
| Builder/PublishGlobalSettings.xml | 0.044% | PASS | 0 | controller | controller | 102 | 108 |
| Builder/HierarchyView_item.xml | 0.140% | PASS | 0 | unsupported | loader | 6 | 19 |
| Builder/ImageEditDialog.xml | 0.149% | PASS | 0 | controller | controller | 594 | 132 |
| Builder/RelationPropsItem.xml | 0.155% | PASS | 0 | unsupported | loader | 23 | 27 |
| Builder/ControllerEditDialog.xml | 0.387% | PASS | 0 | unsupported | list | 1702 | 133 |
| Builder/PublishPackageSettings.xml | 0.640% | PASS@1% | 0 | unsupported | list | 1492 | 157 |
| Builder/CurveGraph.xml | 0.717% | PASS@1% | 0 | text | pure-text | 10321 | 189 |
| Basic/ColorPickerPopup.xml | 0.907% | PASS@1% | 0 | 9grid | nine-grid | 641 | 190 |
| Basic/PopupMenu_check.xml | 0.934% | PASS@1% | 0 | unsupported | nine-grid | 177 | 153 |
| Builder/PublishDialog.xml | 1.137% | FAIL | 0 | unsupported | nested | 4442 | 205 |
| Builder/PreferencesDialog.xml | 1.371% | FAIL | 0 | unsupported | list | 3743 | 192 |
| Builder/ConsoleView_item.xml | 1.659% | FAIL | 1 | unsupported | richtext | 146 | 157 |
| Builder/AboutDialog.xml | 1.735% | FAIL | 2 | unsupported | richtext | 3008 | 228 |
| Builder/StartScene.xml | 1.781% | FAIL | 7 | unsupported | richtext | 17095 | 164 |
| Basic/ColorPickerDialog.xml | 1.861% | FAIL | 0 | nested | nested | 2801 | 255 |
| Builder/CreateScrollBarDialog.xml | 2.673% | FAIL | 0 | controller | controller | 6745 | 133 |
| Builder/BasicPropsInTransPanel.xml | 3.777% | FAIL | 0 | unsupported | loader | 2152 | 177 |
| Basic/TabCloseButton.xml | 4.250% | FAIL | 0 | controller | pure-image | 17 | 29 |
| Builder/RelationTypePopup.xml | 5.028% | FAIL | 0 | nested | nested | 5525 | 133 |

> `diff px` 小的组件（如 TabCloseButton 17px、ConsoleView_item 146px）差异率看起来高，是因为画布本身很小；
> 这些项要过 0.5% 需要几乎逐像素对齐，优先级低于「大面积语义错误」。

## 6. 剩余失败与归因

| 组件 | 差异率 | 像素 | 主要归因 |
| --- | --- | --- | --- |
| Builder/RelationTypePopup.xml | 5.028% | 5525 | 兄弟 target 关系未实现：% 按钮位置随标题宽度联动错误 |
| Basic/TabCloseButton.xml | 4.250% | 17 | 3 图 + 2 控制器；关闭图标 17px 级差异（画布仅 20×20，容差极小） |
| Builder/BasicPropsInTransPanel.xml | 3.777% | 2152 | loader 图标 + 属性行布局；图标资源缺口 |
| Builder/CreateScrollBarDialog.xml | 2.673% | 6745 | 多行说明文本已渲染；左侧滚动条示意图的箭头/子组件仍有差 |
| Basic/ColorPickerDialog.xml | 1.861% | 2801 | 色彩面板/色带子组件与控制器组合；渐变区大块不一致 |
| Builder/StartScene.xml | 1.781% | 17095 | richtext/多图装饰与文本；大面积背景装饰 |
| Builder/AboutDialog.xml | 1.735% | 3008 | richtext/加载图与 logo；标题与图片区 |
| Builder/ConsoleView_item.xml | 1.659% | 146 | richtext 文本 + 图标；小画布 |
| Builder/PreferencesDialog.xml | 1.371% | 3743 | 左侧导航 list 未实例化；section 标题 |
| Builder/PublishDialog.xml | 1.137% | 4442 | 嵌套组件 + list；页面切换与内边距 |

归因汇总（`results.json.byLabel`）：`unsupported 15`、`controller 5`、`text 5`、`nested 3`、`9grid 2`。
标签是**首要嫌疑**，一个组件可能同时命中多个原因。

共性根因：

1. **兄弟 target 关系**：`prepareChild` 仍只处理 `relation target=""`。`target="n12_gj1q"
   sidePair="width-width"` 这类「按兄弟尺寸联动」未实现，RelationTypePopup 的百分号按钮
   （RelationLabel 内 n14/n15）位置随标题宽度变化而错位 —— 这是当前最大单一残差。
2. **list/loader/richtext 的深层能力**：List 已能实例化 items（含 margin/lineGap/滚动条/
   gearText/占位字），但 PreferencesDialog 等仍未走通（list 项为空/嵌套结构不同）；
   richtext（AboutDialog/StartScene/ConsoleView_item）仍按普通文本近似。
3. **图片与九宫细节**：ColorPickerDialog 的色彩面板/色带依赖位图与渐变；PopupMenu_check
   的勾选图标、BasicPropsInTransPanel 的 loader 图标仍有 1px 级形状/位置差。
4. **文本**：12px 字模已合并 604 字集（10 个组件 0.000%），但 20/32px 仍无 atlas（探针
   1.9%/3.4%）；部分 richtext/富文本颜色/描边属性未实现。

## 7. 本轮修复与变化

| 修复 | 效果 |
| --- | --- |
| 官方抓图隐藏 Loader 设计态占位文本（`hide_loader_placeholders`） | TreeItem、FileTabButton、EditableTreeItem 的「Lo」假差消失，全部 **0.000%** |
| Loader `fill=scale` + `shrinkOnly` 按图片原始尺寸钳制 | EditableTreeItem 图标不再被拉伸（7.438% → 0.000%） |
| List 实例化：defaultItem + margin + lineGap + 逐项 controller/title/icon | ControllerEditDialog **7.594% → 0.387%**（列表 3+6 项、行分隔线、滚动条全部对齐） |
| List 内容按 margin 内框裁剪、滚动条画在裁剪外 | 列表底部 4 行差（约 750px）消失 |
| gearText（控制器当前页文本） | ActionItem 的「切换页面/播放动效」标题正确 |
| List 顶部设计态占位字「List」 | PopupMenu_check / ControllerEditDialog 的占位字对齐 |
| 组件根 bgColor：设计视图**不绘制**（`ROOT_BG_FILL=false`） | **PublishGlobalSettings 17.633% → 0.044%**、PublishPackageSettings 15.082% → 0.640% |
| 12px glyph atlas 合并生产烘焙的 119 个缺字（604 字集） | 缺字回退 `fillText` 的差值消失；ControllerEditDialog/AboutDialog 等文字对齐 |
| `graph` lineSize 默认 1、`corner` 圆角、文本默认黑色 | 面板边框/圆角/标题色与官方一致 |

> 本轮通过数从 7/30、10/30 提升到 **16/30、20/30**；6 个基准仍全过。剩余 10 个失败项以
> 兄弟关系、richtext、图片细节为主，不再是整块区域缺失。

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
  1. 兄弟 target 关系（RelationTypePopup 5.028%、RelationPropsItem 已 0.155%）；
  2. PreferencesDialog 等 list 未实例化/richtext 近似（AboutDialog、StartScene、ConsoleView_item）；
  3. ColorPickerDialog 的位图色板/色带与 PopupMenu_check 勾选图标；
  4. 20/32px glyph atlas 重烘（`docs/p3-atlas-production.md` 的 W1–W3）。

