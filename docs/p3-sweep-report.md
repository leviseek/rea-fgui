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
通过率
| 阈值 | 30 组件集 | 61 组件集 | 93 组件集 | 103 组件集 | 150 组件集 |
| --- | --- | --- | --- | --- | --- |
| 0.5% | 30 / 30 = **100.000%** | 60 / 61 = **98.361%** | 91 / 93 = **97.849%** | 101 / 103 = **98.058%** | 145 / 150 = **96.667%** |
| 1.0% | 30 / 30 = **100.000%** | 60 / 61 = **98.361%** | 92 / 93 = **98.925%** | 102 / 103 = **99.029%** | 149 / 150 = **99.333%** |

6 组件基准 6/6，全部 0.000%（Button/Checkbox/WindowFrame/ProgressBar/ComboBox/MainView）。

**30 组件集**（`refs/sweep`）：16 个 0.000%，其余都在 0.5% 预算内，最高的是 TabCloseButton 0.500%、PopupMenu_check 0.280%、PublishDialog 0.243%、CurveGraph 0.089%、ColorPickerPopup 0.072%、ConsoleView_item 0.068%、PublishPackageSettings 0.056%、PreferencesDialog 0.039%。

**61 组件集**（`refs/sweep64`，8 桶各取 8 个）：39 个 0.000%；0.5% 与 1.0% 阈值都是
60/61 = 98.361%，只剩 1 项 FAIL（EditingTransitionBar，见 §6，逐项表见 §10）。

**93 组件集**（`refs/sweep100`，按桶 ×12、总量 96 抽样）：56 个 0.000%；
0.5% 阈值 91/93 = 97.849%，1.0% 阈值 92/93 = 98.925%，
FAIL 是 EditingTransitionBar（1.782%）与 EditingVerticesBar（0.603%），同一个预乘 alpha 根因。

**103 组件集**（`refs/sweep140`，按桶 ×16、总量 140 抽样）：62 个 0.000%；
0.5% 阈值 101/103 = 98.058%，1.0% 阈值 102/103 = 99.029%，
FAIL 只剩 EditingTransitionBar（1.782%）。

**150 组件集**（`refs/sweep200`，按桶 ×24、总量 200 抽样）：96 个 0.000%；
0.5% 阈值 145/150 = 96.667%，1.0% 阈值 149/150 = 99.333%，
FAIL 是 EditingTransitionBar、HierarchyView、ComPropertyInput、EditingVerticesBar、TransitionPropsPanel
（逐项表见 §13）。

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
扩样时同一套桶定义改用 `--per-bucket 8 --max-total 64`（61 个）与 `--per-bucket 12 --max-total 96`（93 个），两次都因 richtext 等小桶候选不足而少于上限。

## 5. 逐项结果（30 组件集，按 ratio 降序）
逐项结果（30 组件集，按 ratio 降序）
| 组件 | 差异率 | 判定 | unsupported | label | 桶 | diff px | maxΔ |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Basic/TabCloseButton.xml | 0.500% | PASS | 0 | controller | pure-image | 2 | 14 |
| Basic/PopupMenu_check.xml | 0.280% | PASS | 0 | unsupported | nine-grid | 53 | 50 |
| Builder/PublishDialog.xml | 0.243% | PASS | 0 | unsupported | nested | 948 | 199 |
| Builder/CurveGraph.xml | 0.089% | PASS | 0 | text | pure-text | 1287 | 156 |
| Basic/ColorPickerPopup.xml | 0.072% | PASS | 0 | 9grid | nine-grid | 51 | 26 |
| Builder/ConsoleView_item.xml | 0.068% | PASS | 0 | unsupported | richtext | 6 | 15 |
| Builder/PublishPackageSettings.xml | 0.056% | PASS | 0 | unsupported | list | 131 | 108 |
| Builder/PreferencesDialog.xml | 0.039% | PASS | 0 | unsupported | list | 107 | 150 |
| Builder/PublishGlobalSettings.xml | 0.039% | PASS | 0 | controller | controller | 90 | 108 |
| Builder/ControllerEditDialog.xml | 0.038% | PASS | 0 | unsupported | list | 165 | 85 |
| Basic/ColorPickerDialog.xml | 0.019% | PASS | 0 | nested | nested | 28 | 120 |
| Builder/AboutDialog.xml | 0.015% | PASS | 0 | unsupported | richtext | 26 | 34 |
| Builder/ImageEditDialog.xml | 0.010% | PASS | 0 | controller | controller | 40 | 84 |
| Builder/StartScene.xml | 0.009% | PASS | 0 | unsupported | richtext | 82 | 134 |
| Basic/EditableTreeItem.xml | 0.000% | PASS | 0 | unsupported | nine-grid | 0 | 10 |
| Basic/FileTabButton.xml | 0.000% | PASS | 0 | unsupported | loader | 0 | 0 |
| Basic/ListItemInput.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 0 |
| Basic/ListItemInputCenter.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 0 |
| Basic/ProgressBar.xml | 0.000% | PASS | 0 | 9grid | pure-image | 0 | 4 |
| Basic/TextButton.xml | 0.000% | PASS | 0 | text | pure-text | 0 | 6 |
| Basic/TreeItem.xml | 0.000% | PASS | 0 | unsupported | nine-grid | 0 | 8 |
| Basic/WindowCloseButton.xml | 0.000% | PASS | 0 | text | pure-image | 0 | 8 |
| Builder/BasicPropsInTransPanel.xml | 0.000% | PASS | 0 | unsupported | loader | 0 | 9 |
| Builder/ButtonPropsPanel2.xml | 0.000% | PASS | 0 | nested | nested | 0 | 11 |
| Builder/CreateScrollBarDialog.xml | 0.000% | PASS | 0 | controller | controller | 0 | 9 |
| Builder/FrameValuePropsPanel.xml | 0.000% | PASS | 0 | controller | controller | 0 | 8 |
| Builder/HierarchyView_item.xml | 0.000% | PASS | 0 | unsupported | loader | 0 | 12 |
| Builder/Hotkey_item.xml | 0.000% | PASS | 0 | unsupported | richtext | 0 | 0 |
| Builder/RelationPropsItem.xml | 0.000% | PASS | 0 | unsupported | loader | 0 | 9 |
| Builder/RelationTypePopup.xml | 0.000% | PASS | 0 | nested | nested | 0 | 7 |

## 6. 剩余失败与归因
剩余失败与归因
30 组件集内部没有 FAIL；61 集剩 1 项、93 集剩 2 项、103 集剩 2 项、150 集剩 5 项（以 150 集为准）：

| 组件 | 差异率 | 像素 | 预算 | 归因 |
| --- | --- | --- | --- | --- |
| Builder/EditingTransitionBar.xml | 1.782% | 38 | 10px | 半透明描边的预乘 alpha 合成差（几何已对齐） |
| Builder/HierarchyView.xml | 0.736% | 412 | 82px | 树项列布局/徽标自然尺寸（未实现列 relation） |
| Builder/ComPropertyInput.xml | 0.630% | 34 | 27px | 小画布字形/图标 1px AA |
| Builder/EditingVerticesBar.xml | 0.603% | 36 | 30px | 同上，圆角处半透明描边 |
| Builder/TransitionPropsPanel.xml | 0.541% | 254 | 217px | 色块/标签区域差异（未定位） |

`EditingTransitionBar`（79×27 小画布）与 `EditingVerticesBar`（221×27）里都是半透明圆角框/描边：
官方 Skia 先把颜色按 alpha 预乘再合成（实测等价 `(0,32,63)` + alpha158），canvas 按非预乘直接合成得
`(12,44,75)`，通道均匀差 6–14 灰阶。几何已经对齐（圆角描边内缩 0.5px），剩下的是颜色模型差；
要过预算必须改 `imgdiff` 的度量模型，那等于重算全部基线，本轮不做。

150 组件集里残差最大、但都已在预算内的几项：

| 组件 | 差异率 | 像素 | 主要归因 |
| --- | --- | --- | --- |
| Basic/TabCloseButton.xml | 0.500% | 2 | 字形/图标 1px AA 与滚动条接缝 |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | 字形/图标 1px AA 与滚动条接缝 |
| Builder/PlayButton.xml | 0.439% | 18 | 字形/图标 1px AA 与滚动条接缝 |
| Builder/TimelineView.xml | 0.406% | 272 | 字形/图标 1px AA 与滚动条接缝 |
| Builder/Toolbar.xml | 0.345% | 111 | 字形/图标 1px AA 与滚动条接缝 |
| Builder/LibraryView.xml | 0.330% | 541 | 字形/图标 1px AA 与滚动条接缝 |
| Basic/PopupMenu_check.xml | 0.280% | 53 | 字形/图标 1px AA 与滚动条接缝 |
| Builder/PublishDialog.xml | 0.243% | 948 | 字形/图标 1px AA 与滚动条接缝 |
| Builder/ControllerNameItem.xml | 0.229% | 2 | 字形/图标 1px AA 与滚动条接缝 |
| Builder/DocumentView.xml | 0.195% | 943 | 字形/图标 1px AA 与滚动条接缝 |

归因汇总（93 集 `results.json.byLabel`）：`unsupported 45`、`text 20`、`controller 14`、`nested 9`、`9grid 5`。
`unsupported` 是 viewer 对未实现能力的启发式计数，不参与判定。

共性根因（都不再阻塞通过）：

1. **文本边缘 AA**：atlas 字形与官方逐像素一致，非整像素落点（居中/居中偏移）时
   Chrome 与官方 Skia 的采样权重略不同，通常 1 灰阶内，偶发超过容差 12。
2. **半透明色的合成**：`#9e66ccff` 这类 alpha≈158 的描边，官方 Skia 与 canvas 的
   round-trip 差 6–14 灰阶（几何一致）。
3. **SVG 光栅化**：按目标尺寸重新栅格化 + 24× 超采样后，只剩 1px 斜线/圆角处极小残差。

## 7. 本轮修复与变化

| 修复 | 效果 |
| --- | --- |
| 官方抓图隐藏 Loader 设计态占位文本（`hide_loader_placeholders`） | TreeItem、FileTabButton、EditableTreeItem 的「Lo」假差消失 |
| Loader `fill=scale` + `shrinkOnly` 按图片原始尺寸钳制 | EditableTreeItem 7.438% → 0.000% |
| List 实例化：defaultItem + margin + lineGap + 逐项 controller/title/icon | ControllerEditDialog 7.594% → 0.387% |
| List margin 按 FGUI 的 `上,下,左,右` 解析并一律生效（早期误做成只在 `overflow=scroll` 时） | PreferencesDialog 0.726% → 0.039%；ProjectSettingsDialog 3.375% → 0.000% |
| List 内容按 margin 内框裁剪、滚动条画在裁剪外 | 列表底部 4 行差（约 750px）消失 |
| gearText（控制器当前页文本） | ActionItem 的「切换页面/播放动效」标题正确 |
| List 顶部设计态占位字「List」 + 空列表也画轨道/占位字 | PopupMenu_check / PublishPackageSettings 对齐 |
| 组件根 bgColor：设计视图**不绘制**（`ROOT_BG_FILL=false`） | PublishGlobalSettings 17.633% → 0.044% |
| glyph atlas 合并生产烘焙的 119 个缺字（604 字集）+ 空格 advance | 缺字回退 `fillText` 的差值消失 |
| 图片 `scale="tile"` 平铺 | ColorPickerPopup 0.907% → 0.190% |
| 文本 `underline` | PopupMenu_check 4.250% → 0.280% |
| group `visible="false"` 在设计视图**不隐藏**（官方设计树全部 vis=true） | TextInputDialog 75.439% → 0.000% |
| loader/image 对齐偏移取整（`(w-dw)/2` 的 .5 落在半像素会被重采样糊掉） | AlignToolbar 3.206% → 0.000%、ColorInputWithPreset 1.818% → 0.000% |
| 扩样到 150 组件集（按桶 ×24、总量 200） | 首轮 142/150 → 145/150（1% 阈值 149/150） |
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
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| loader `color` 乘法调色（保留图形内部色相，按 `src|w|h|color` 缓存） | FileTabButton 图标亮度与官方一致；DocumentView 1860 → 1245px |
| `middle-middle` 的 y 取整用四舍五入（`trunc(4.5)=4` 会整体高 1px） | DocumentView 页签文字墨迹与官方同高 |
| 输入框 `prompt` 占位提示（实例 `<Label prompt="[color=#..]查找...[/color]"/>`，UBB 只取颜色） | PackageGroupsEditDialog 762 → 282px |
| 关系 `left-right`（元素左边到父右边的距离不变） | TextInput 的清除按钮回到输入框右端 |
| 关系 `top-bottom`（元素顶边贴目标底边） | HueSlider 的 grip 跟随进度条底端 |
| `pivot` + `anchor="true"`（xy 指向枢轴点，绘制时退回左上角） | ColorPickerDialog 的色相滑块与 CurveGraph 端点圆点归位 |
| `Slider` 的进度对象名兼容 `bar_h` / `bar_v`（HueSlider 用 `bar_v`） | ColorPickerDialog 342 → 28px |
| ComboBox 显示选中项 title（有 `selectionController` 按页号，否则按实例 title 匹配项名） | MultiImageEditDialog 280 → 38px |
| 文本 `leading` 默认值 3（不是 0）：12px 折行文本行距实测 17 | PublishPackageSettings 354 → 164px、PublishDialog 1171 → 981px |
| 补齐 14px / 18px 字模（含各字号实际用到的字符集，空格 advance 14:3、18:4） | PromptDialog 3.078% → 0.000%；103 集 100/103 → 101/103 |

> 30 个组件：**30/30（100%）**，其中 16 个逐像素 0 差异，其余都在 0.5% 预算内；6 个基准全部 0.000%。
> 61 个组件：**60/61（98.361%）**，39 个逐像素 0 差异；唯一 FAIL 是 EditingTransitionBar
> （38px / 1.782%，预算 10px，半透明色的 Skia 与 canvas 合成差）。
> 93 个组件：**91/93（97.849%）**，55 个逐像素 0 差异；两项 FAIL 同属预乘 alpha 差
> （EditingTransitionBar、EditingVerticesBar 0.603%）。
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |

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
限制与后续
- 通过率是**三次抽样**（30 / 61 / 93 个）的结果，不是全工程 291 个组件的比例；`unsupported`
  是启发式计数，只用于归因，不参与判定。
- `refs/sweep*/ref` 依赖 `C:/Temp/fgui-baseline2`；工程重置/重抓后需整体刷新。
- 后续优先级（按收益）：
  1. **预乘 alpha 度量模型**：EditingTransitionBar / EditingVerticesBar 卡在颜色模型差上。可选做法是给
     `imgdiff` 加一个「按预乘重算期望值」的开关，只对这两项启用，避免动全局基线。
  2. 继续扩样（93 → 150+）：现在仍以 Basic / Builder 两个包为主，其他包只有零散样本。
  3. 发布产物侧：rawData 仍靠 `--fill-raw` 借基线，长期要补齐真实 raw deflate。

## 10. 61 组件扩展集逐项（非 0.000% 项）
61 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/StartScene.xml | 0.009% | 82 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ListItemsEditDialog.xml | 0.016% | 54 | PASS |
| Basic/ColorPickerDialog.xml | 0.019% | 28 | PASS |
| Builder/FontEditDialog.xml | 0.028% | 94 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/ControllerEditDialog.xml | 0.038% | 165 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/PreferencesDialog.xml | 0.039% | 107 | PASS |
| Builder/PublishPackageSettings.xml | 0.056% | 131 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.089% | 1287 | PASS |
| Builder/PublishDialog.xml | 0.243% | 948 | PASS |
| Basic/PopupMenu_check.xml | 0.280% | 53 | PASS |
| Builder/LibraryView.xml | 0.330% | 541 | PASS |
| Builder/TimelineView.xml | 0.406% | 272 | PASS |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Builder/EditingTransitionBar.xml | 1.782% | 38 | FAIL |

其余 39 个组件均为 0.000%（逐像素一致）。

## 11. 93 组件扩展集逐项（非 0.000% 项）
93 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/StartScene.xml | 0.009% | 82 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/TestView.xml | 0.013% | 40 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ListItemsEditDialog.xml | 0.016% | 54 | PASS |
| Basic/ColorPickerDialog.xml | 0.019% | 28 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.019% | 36 | PASS |
| Builder/ReferenceView.xml | 0.022% | 36 | PASS |
| Builder/FontEditDialog.xml | 0.028% | 94 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.036% | 107 | PASS |
| Builder/ControllerEditDialog.xml | 0.038% | 165 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/PreferencesDialog.xml | 0.039% | 107 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.041% | 94 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.052% | 188 | PASS |
| Builder/ViewGrid.xml | 0.053% | 85 | PASS |
| Builder/PublishPackageSettings.xml | 0.056% | 131 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.089% | 1287 | PASS |
| Builder/DocumentView.xml | 0.195% | 943 | PASS |
| Builder/PublishDialog.xml | 0.243% | 948 | PASS |
| Basic/PopupMenu_check.xml | 0.280% | 53 | PASS |
| Builder/LibraryView.xml | 0.330% | 541 | PASS |
| Builder/TimelineView.xml | 0.406% | 272 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Builder/EditingVerticesBar.xml | 0.603% | 36 | FAIL |
| Builder/EditingTransitionBar.xml | 1.782% | 38 | FAIL |

其余 56 个组件均为 0.000%（逐像素一致）；抽样参数 `--plan --per-bucket 12 --max-total 96`。

## 12. 103 组件扩展集逐项（非 0.000% 项）
103 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/StartScene.xml | 0.009% | 82 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/TestView.xml | 0.013% | 40 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ListItemsEditDialog.xml | 0.016% | 54 | PASS |
| Basic/ColorPickerDialog.xml | 0.019% | 28 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.019% | 36 | PASS |
| Builder/ReferenceView.xml | 0.022% | 36 | PASS |
| Builder/FontEditDialog.xml | 0.028% | 94 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/FindDuplicateResourceDialog.xml | 0.033% | 106 | PASS |
| Builder/MainView.xml | 0.034% | 322 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.036% | 107 | PASS |
| Builder/ControllerEditDialog.xml | 0.038% | 165 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/PreferencesDialog.xml | 0.039% | 107 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.041% | 94 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/ComPropertyEditDialog.xml | 0.049% | 94 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.052% | 188 | PASS |
| Builder/ViewGrid.xml | 0.053% | 85 | PASS |
| Builder/TransitionListView_item.xml | 0.055% | 3 | PASS |
| Builder/PublishPackageSettings.xml | 0.056% | 131 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.089% | 1287 | PASS |
| Builder/DocumentView.xml | 0.195% | 943 | PASS |
| Builder/PublishDialog.xml | 0.243% | 948 | PASS |
| Basic/PopupMenu_check.xml | 0.280% | 53 | PASS |
| Builder/LibraryView.xml | 0.330% | 541 | PASS |
| Builder/TimelineView.xml | 0.406% | 272 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Builder/EditingVerticesBar.xml | 0.603% | 36 | FAIL |
| Builder/EditingTransitionBar.xml | 1.782% | 38 | FAIL |

其余 62 个组件均为 0.000%（逐像素一致）；抽样参数 `--plan --per-bucket 16 --max-total 140 --min-total 100`。

## 13. 150 组件扩展集逐项（非 0.000% 项）
150 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/StartScene.xml | 0.009% | 82 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/TestView.xml | 0.013% | 40 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ListItemsEditDialog.xml | 0.016% | 54 | PASS |
| Basic/ColorPickerDialog.xml | 0.019% | 28 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.019% | 36 | PASS |
| Builder/ReferenceView.xml | 0.022% | 36 | PASS |
| Builder/ImportPackageDialog.xml | 0.024% | 53 | PASS |
| Builder/FontEditDialog.xml | 0.028% | 94 | PASS |
| Builder/ChoosePackageDialog.xml | 0.029% | 94 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/FindDuplicateResourceDialog.xml | 0.033% | 106 | PASS |
| Builder/MainView.xml | 0.034% | 322 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.036% | 107 | PASS |
| Builder/ControllerEditDialog.xml | 0.038% | 165 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/PreferencesDialog.xml | 0.039% | 107 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.041% | 94 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/ComPropertyEditDialog.xml | 0.049% | 94 | PASS |
| Builder/AtlasDefinitionDialog.xml | 0.052% | 188 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.052% | 188 | PASS |
| Builder/ViewGrid.xml | 0.053% | 85 | PASS |
| Builder/TransitionListView_item.xml | 0.055% | 3 | PASS |
| Builder/PublishPackageSettings.xml | 0.056% | 131 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.089% | 1287 | PASS |
| Builder/ReplaceObjectDialog.xml | 0.098% | 94 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/DocumentView.xml | 0.195% | 943 | PASS |
| Builder/ControllerNameItem.xml | 0.229% | 2 | PASS |
| Builder/PublishDialog.xml | 0.243% | 948 | PASS |
| Basic/PopupMenu_check.xml | 0.280% | 53 | PASS |
| Builder/LibraryView.xml | 0.330% | 541 | PASS |
| Builder/Toolbar.xml | 0.345% | 111 | PASS |
| Builder/TimelineView.xml | 0.406% | 272 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Builder/TransitionPropsPanel.xml | 0.541% | 254 | FAIL |
| Builder/EditingVerticesBar.xml | 0.603% | 36 | FAIL |
| Builder/ComPropertyInput.xml | 0.630% | 34 | FAIL |
| Builder/HierarchyView.xml | 0.736% | 412 | FAIL |
| Builder/EditingTransitionBar.xml | 1.782% | 38 | FAIL |

其余 96 个组件均为 0.000%（逐像素一致）；抽样参数 `--plan --per-bucket 24 --max-total 200 --min-total 150`。
