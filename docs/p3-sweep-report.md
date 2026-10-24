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
| 0.5% | 30 / 30 | **100.000%** |
| 1.0% | 30 / 30 | **100.000%** |

6 组件基准 6/6，全部 0.000%（Button/Checkbox/WindowFrame/ProgressBar/ComboBox/MainView）。30 个样本里 15 个 **0.000%**、15 个在 (0, 0.5%]（PreferencesDialog 0.374%、ConsoleView_item 0.352%、PublishDialog 0.308%、ControllerEditDialog 0.297%、PopupMenu_check 0.280%、ColorPickerDialog 0.227%、ColorPickerPopup 0.190%、RelationPropsItem 0.155%、PublishPackageSettings 0.150%、HierarchyView_item 0.140%、CurveGraph 0.104%、PublishGlobalSettings 0.039%、ImageEditDialog 0.036%、AboutDialog 0.015%、StartScene 0.009%），0 个在 0.5%–1%。

扩展到 **61 个组件**（`refs/sweep64`，8 桶各取 8 个）后：0.5% 与 1.0% 阈值都是 **60/61 = 98.361%**，
其中 37 个 0.000%；只剩 1 项 FAIL（EditingTransitionBar，见 §6，逐项表见 §10）。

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
| 组件 | 差异率 | 判定 | unsupported | label | 备注 | diff px | maxΔ |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Basic/EditableTreeItem.xml | 0.000% | PASS | 0 | unsupported | 九宫格 | 0 | 9 |
| Basic/FileTabButton.xml | 0.000% | PASS | 0 | unsupported | 含 loader | 0 | 0 |
| Basic/ListItemInput.xml | 0.000% | PASS | 0 | text | 纯文本 | 0 | 0 |
| Basic/ListItemInputCenter.xml | 0.000% | PASS | 0 | text | 纯文本 | 0 | 0 |
| Basic/ProgressBar.xml | 0.000% | PASS | 0 | 9grid | 纯图 | 0 | 4 |
| Basic/TabCloseButton.xml | 0.000% | PASS | 0 | controller | 纯图 | 0 | 10 |
| Basic/TextButton.xml | 0.000% | PASS | 0 | text | 纯文本 | 0 | 6 |
| Basic/TreeItem.xml | 0.000% | PASS | 0 | unsupported | 九宫格 | 0 | 8 |
| Basic/WindowCloseButton.xml | 0.000% | PASS | 0 | text | 纯图 | 0 | 8 |
| Builder/BasicPropsInTransPanel.xml | 0.000% | PASS | 0 | unsupported | 含 loader | 0 | 9 |
| Builder/ButtonPropsPanel2.xml | 0.000% | PASS | 0 | nested | 嵌套深度>=3 | 0 | 10 |
| Builder/CreateScrollBarDialog.xml | 0.000% | PASS | 0 | controller | controllers>1 | 0 | 9 |
| Builder/FrameValuePropsPanel.xml | 0.000% | PASS | 0 | controller | controllers>1 | 0 | 8 |
| Builder/Hotkey_item.xml | 0.000% | PASS | 0 | unsupported | 含 richtext | 0 | 0 |
| Builder/RelationTypePopup.xml | 0.000% | PASS | 0 | nested | 嵌套深度>=3 | 0 | 7 |
| Builder/StartScene.xml | 0.009% | PASS | 0 | unsupported | 含 richtext | 82 | 134 |
| Builder/AboutDialog.xml | 0.015% | PASS | 0 | unsupported | 含 richtext | 26 | 34 |
| Builder/ImageEditDialog.xml | 0.036% | PASS | 0 | controller | controllers>1 | 145 | 132 |
| Builder/PublishGlobalSettings.xml | 0.039% | PASS | 0 | controller | controllers>1 | 90 | 108 |
| Builder/CurveGraph.xml | 0.102% | PASS | 0 | text | 纯文本 | 1467 | 156 |
| Builder/HierarchyView_item.xml | 0.140% | PASS | 0 | unsupported | 含 loader | 6 | 19 |
| Builder/PublishPackageSettings.xml | 0.150% | PASS | 0 | unsupported | 含 list | 349 | 157 |
| Builder/RelationPropsItem.xml | 0.155% | PASS | 0 | unsupported | 含 loader | 23 | 27 |
| Basic/ColorPickerPopup.xml | 0.190% | PASS | 0 | 9grid | 九宫格 | 134 | 190 |
| Builder/ControllerEditDialog.xml | 0.217% | PASS | 0 | unsupported | 含 list | 955 | 85 |
| Basic/ColorPickerDialog.xml | 0.264% | PASS | 0 | nested | 嵌套深度>=3 | 398 | 205 |
| Basic/PopupMenu_check.xml | 0.280% | PASS | 0 | unsupported | 九宫格 | 53 | 50 |
| Builder/PublishDialog.xml | 0.308% | PASS | 0 | unsupported | 嵌套深度>=3 | 1202 | 199 |
| Builder/ConsoleView_item.xml | 0.352% | PASS | 0 | unsupported | 含 richtext | 31 | 30 |
| Builder/PreferencesDialog.xml | 0.374% | PASS | 0 | unsupported | 含 list | 1021 | 150 |
## 6. 剩余失败与归因
30 个样本内部没有 FAIL；**61 个组件的扩展集只剩 1 项**：

| 组件 | 差异率 | 像素 | 预算 | 主要归因 |
| --- | --- | --- | --- | --- |
| Builder/EditingTransitionBar.xml | 1.782% | 38 | 10px | 79×27 小画布（2133px）；半透明圆角框的官方 Skia 预乘合成与 canvas 直合差 6–14 灰阶。几何已对齐到圆角描边内缩 0.5px，剩余差异是颜色模型而非形状，38px 无法压到 10px 预算内 |

61 集里残差最大的几项（都已在预算内）：

| 组件 | 差异率 | 像素 | 主要归因 |
| --- | --- | --- | --- |
| Builder/GearPropsItem.xml | 0.420% | 34 | 控制器组合框文字 1px AA |
| Builder/LibraryView.xml | 0.417% | 685 | 树项滚动条 grip 高度、图标 1px 偏移 |
| Builder/GearPropsItem2.xml | 0.395% | 32 | 同上（组合框文字 AA） |
| Builder/PreferencesDialog.xml | 0.374% | 1021 | 左侧页签文字 1px 行距、右侧表单标签描边 |
| Builder/TimelineView.xml | 0.373% | 250 | 10px 刻度数字与 11px「Transition」字形 AA、playhead 标签 1px |
| Builder/ConsoleView_item.xml | 0.352% | 31 | 12px 字形边缘 AA（单行小文本） |
| Builder/PublishDialog.xml | 0.308% | 1202 | 左 nav 文本、右缘滚动条接缝、底部按钮文字 |
| Builder/ControllerEditDialog.xml | 0.297% | 1305 | 列表项文字/图标 1px 偏移、toolbar 16px 图标 SVG 边缘 AA |
| Basic/PopupMenu_check.xml | 0.280% | 53 | 「List」占位字形与菜单项下划线端点 |
| Builder/TextPropsPanel.xml | 0.267% | 184 | 颜色预览白底块的 1px 黑边与 tile 底部 |

归因汇总（61 集 `results.json.byLabel`）：`unsupported 28`、`text 14`、`controller 9`、`nested 6`、`nine-grid 4`。
`unsupported` 仍是 viewer 对未实现能力的启发式计数，不参与判定。

共性根因（都不再阻塞通过）：

1. **12px 文本边缘 AA**：atlas 字形与官方逐像素一致，非整像素落点（居中/居中偏移）时
   Chrome 与官方 Skia 的采样权重略不同，通常 1 灰阶内，偶发超过容差 12。
2. **半透明色的合成**：`#9e66ccff` 这类 alpha≈158 的描边，官方 Skia 与 canvas 的
   round-trip 差 6–14 灰阶（几何一致）。
3. **SVG 光栅化**：8× 超采样后只剩 1px 斜线/圆角处极小残差。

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
| 字号 30px atlas + 空格 advance=7（按官方字距反推） | AboutDialog 1.626% → 0.015% |
| 字号 13/24/36px atlas（StartScene 子集，逐格判不透明底） | StartScene 1.196% → 0.009% |
| `glyph_bake.py` 覆盖率高估修复（大字号 Grid 逐格判底色） | 20/24/30/32px 不再烘出整格脏字模 |
| 文本按固定宽度自动折行（FGUI wordWrap 语义） | PublishDialog 的「排除资源」说明从单行溢出改为两行 |
| 组件根 `overflow=scroll` 的滚动条（轨道 + 按内容高度缩放的 grip、内容裁剪） | PublishDialog 1.158% → 0.328%，通过 |
| 组件根级 relation + 元素兄弟 target relation（按原始 XML 求自然尺寸） | RelationTypePopup 4.268% → 0.000% |
| 空格 advance 按官方实测（12:3、13:3、16:4、24:5、30:7、36:8）+ 测量律 `textW = Σadvance + 4` | RelationTypePopup 3.139% → 0.000% |
| 实例扩展与组件自带扩展合并（外层 `<Button title>` 覆盖组件默认 title） | RelationTypePopup 2.659% → 0.000% |
| SVG 8× 超采样 + 盒式（预乘 alpha）降采样，逼近 Skia 覆盖率抗锯齿 | TabCloseButton 4.250% → 0.000%（画布 20×20，预算仅 2px） |
| 图片 `flip="hz"`（水平翻转） | HueSlider_grip 0.458% → 0.000% |
| richtext 与 text 的下划线语义拆分（richtext 用行高，普通文本框用 size 高度） | RecentItem 0.911% → 0.000% |
| 圆角 graph 描边内缩 0.5px（`roundRect(x+.5, y+.5, w-1, h-1)`） | EditingTransitionBar 302 → 206px |
| 关系 sidePair 的百分比后缀（`width-width%`） | GearPropsItem 1.556% → 0.420%；GearPropsItem2 0.770% → 0.395% |
| 实例扩展 title 只作用于标题对象（不再广播给全部文本/loader） | GroupPropsPanel XYInput 的 X/W 标签不再被数值覆盖 |
| GTree 语义：`indent` 列宽按层级、展开/叶子箭头、列表项宽度扣除滚动条 | LibraryView 6.704% → 0.465% |
| `pick_components` 一律带 `--canvas-data` 截画布（高画布不被页面底色截断） | 大画布组件的对照不再出现假差异 |
| Graph 形状默认样式：写了 `type` 但没写 `fillColor`/`lineColor` 时补白底 + 1px 黑边；填充画在描边内圈；`alpha="0"` 整块不可见 | TextPropsPanel 0.964% → 0.267%；ControllerEdit_ActionItem 面板边框归位 |
| `list layout="row"` 横向排布、`scroll="both"` 的项拉到可视宽度 | TimelineView 16.922% → 8.7%（首轮） |
| `list margin` 按 FGUI 的 `上,下,左,右` 解析（不是 CSS 顺序） | TimelineView 的帧列表顶部不再下移 3px |
| `list` 内容区扣除滚动条占位（纵向 12px、横向 12px） | TimelineView 帧格右上与底部轨道归位 |
| `scroll="both"` 列表的横向滚动条轨道（位置/宽度按 `scrollBarMargin`，12px 高） | TimelineView 帧轨道由无到有 |
| 组件根 `overflow=scroll` 只画纵向条（`scroll="horizontal"` 或 `scrollBar="hidden"` 不画） | TimelineView 右缘多出的 grip 消失 |
| 补齐 10/11px 字模（刻度数字与「Transition」标签，空格 advance=3） | TimelineView 2423 → 827px |
| `Slider` 扩展：`bar` 宽度 = 组件宽 × `value/max`（设计态默认 0），grip 按 relation 跟随 | TimelineView 827 → 250px（滑块不再偏右 112px） |


> 30 个组件：**30/30（100%）**，其中 15 个逐像素 0 差异，其余 15 个都在 0.5% 预算内；
> 6 个基准全部 0.000%。
> 61 个组件：**60/61（98.361%）**，37 个逐像素 0 差异；唯一 FAIL 是 EditingTransitionBar
> （38px / 1.782%，预算 10px，半透明色的 Skia 与 canvas 合成差）。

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
- 通过率只代表**两次抽样**（30 个与 61 个）的结果，不是全工程 291 个组件的比例；`unsupported`
  是启发式计数，只用于归因，不参与判定。
- `refs/sweep/ref`、`refs/sweep64/ref` 依赖 `C:/Temp/fgui-baseline2`；工程重置/重抓后需整体刷新。
- 后续优先级（按收益）：
  1. EditingTransitionBar：半透明圆角描边的预乘 alpha 合成差。官方 Skia 先按 alpha 预乘再合成
     （输入 `#9e66ccff` 时底边实测 (0,32,63)+alpha158），canvas 直接按非预乘合成得 (12,44,75)。
     要过预算（10px）必须改**度量模型**（按预乘重算期望值），而 imgdiff 的容差与 30/61 集基线
     都建立在当前模型上，动它等于重算全部基线，暂不做。
  2. 继续扩样（61 → 100+）：目前只有 2 次抽样、且集中在 Basic/Builder 两个包。
  3. 发布产物侧：rawData 仍靠 `--fill-raw` 借基线，长期要补齐真实 raw deflate。

`guide_check` 对 `refs/sweep/ref`（30 张）、`refs/sweep64/ref`（61 张）与 `refs/official`（28 张）均 0 条导引。

## 10. 61 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/StartScene.xml | 0.009% | 82 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ListPropsPanel.xml | 0.019% | 18 | PASS |
| Builder/ListItemsEditDialog.xml | 0.025% | 86 | PASS |
| Builder/FontEditDialog.xml | 0.033% | 112 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/CurveGraph.xml | 0.104% | 1492 | PASS |
| Builder/HierarchyView_item.xml | 0.140% | 6 | PASS |
| Builder/PublishPackageSettings.xml | 0.150% | 349 | PASS |
| Builder/RelationPropsItem.xml | 0.155% | 23 | PASS |
| Basic/ColorPickerPopup.xml | 0.190% | 134 | PASS |
| Basic/ColorPickerDialog.xml | 0.227% | 342 | PASS |
| Builder/TextPropsPanel.xml | 0.267% | 184 | PASS |
| Basic/PopupMenu_check.xml | 0.280% | 53 | PASS |
| Builder/ControllerEditDialog.xml | 0.297% | 1305 | PASS |
| Builder/PublishDialog.xml | 0.308% | 1202 | PASS |
| Builder/ConsoleView_item.xml | 0.352% | 31 | PASS |
| Builder/TimelineView.xml | 0.373% | 250 | PASS |
| Builder/PreferencesDialog.xml | 0.374% | 1021 | PASS |
| Builder/GearPropsItem2.xml | 0.395% | 32 | PASS |
| Builder/LibraryView.xml | 0.417% | 685 | PASS |
| Builder/GearPropsItem.xml | 0.420% | 34 | PASS |
| Builder/EditingTransitionBar.xml | 1.782% | 38 | FAIL |

其余 37 个组件均为 0.000%（逐像素一致）。
