# P3 扩样对照：从 30 个到 218 个真实组件的像素通过率与归因

> 更新：2026-10-25 · 工程：`C:/Temp/fgui-baseline2`（源 `D:/git-clone/future_lab/fgui_lab` 的副本，762 文件 sha256 同源）
> 脚本：`scripts/pick_components.mjs` · 结果：各套 `refs/sweep*/results.json`、`refs/sweep*/manifest.json`
> 参考图：`refs/sweep*/ref/`（官方编辑器抓图）· 我方：`refs/sweep*/ours/`
> 抽样阶梯：30 / 61 / 93 / 103 / 150 / 200（结构桶分层） + 218（全集，不做抽样）


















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
| 阈值 | 30 组件集 | 61 组件集 | 93 组件集 | 103 组件集 | 150 组件集 | 200 组件集 | 218 组件集 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.5% | 30 / 30 = **100.000%** | 61 / 61 = **100.000%** | 93 / 93 = **100.000%** | 103 / 103 = **100.000%** | 150 / 150 = **100.000%** | 199 / 200 = **99.500%** | 212 / 218 = **97.248%** |
| 1.0% | 30 / 30 = **100.000%** | 61 / 61 = **100.000%** | 93 / 93 = **100.000%** | 103 / 103 = **100.000%** | 150 / 150 = **100.000%** | 199 / 200 = **99.500%** | 213 / 218 = **97.706%** |

6 组件基准 6/6，全部 0.000%（Button/Checkbox/WindowFrame/ProgressBar/ComboBox/MainView）。

**30 组件集（`refs/sweep`）**：16 个 0.000%；0.5% 阈值 30/30 = 100.000%，1.0% 阈值 30/30 = 100.000%；FAIL：无。

**61 组件集（`refs/sweep64`）**：39 个 0.000%；0.5% 与 1.0% 两档都是 61/61 = 100.000%；FAIL：无。

**93 组件集（`refs/sweep100`）**：56 个 0.000%；两档都是 93/93 = 100.000%；FAIL：无。

**103 组件集（`refs/sweep140`）**：62 个 0.000%；两档都是 103/103 = 100.000%；FAIL：无。

**150 组件集（`refs/sweep200`）**：98 个 0.000%；两档都是 150/150 = 100.000%；FAIL：无。

**200 组件集（`refs/sweep300`）**：134 个 0.000%；两档都是 199/200 = 99.500%；FAIL：addOtherButton（1.143% / 8px）。

**218 全集（`refs/sweep218`）**：136 个 0.000%；0.5% 阈值 212/218 = 97.248%，1.0% 阈值 213/218 = 97.706%；FAIL：GroupPathBar（11.199% / 297px）、InspectorView（4.198% / 8956px）、GearPropsPanel（3.036% / 959px）、RelationPropsPanel（1.320% / 481px）、addOtherButton（1.143% / 8px）；1.0% 档另有 ComboBoxPopup（0.884% / 81px）。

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
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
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

61 / 93 / 103 / 150 四集已经**零失败**（两档 100%）；200 集剩 1 项，218 全集另多 4 项（全集独有项见本节末尾）。

| 组件 | 差异率 | 像素 | 预算 | 归因 |
| --- | --- | --- | --- | --- |
| Builder/addOtherButton.xml | 1.143% | 8 | 3px | 加号图标的位图被 Chrome 栅格成 128×128、而 package.xml 声明 16×16，9 宫格坐标不是位图坐标：改按**资源声明尺寸**重新栅格化后再切片（见 §7），18 → 8px；剩余 8px 落在加号端点（参考图覆盖率 0.42、我方 0.5 上下），属 AA 度量模型差 |

`UserInfo` 已经修过去了：100px → 30px → **0px（0.000%）**——`graph type="eclipse"` 是 GDI+ 的 1px 笔触，外沿落在 r=11.9 而不是 12，且颜色回采样原先取「块内 alpha 最大点」会让环的内沿整圈变粗一格；改成 `ELLIPSE_INSET = 0.1` 收内沿 + 椭圆 16× 超采样（步长 0.0625）+ 取**最靠近块中心**的超采样点后，24×24 环的 366 个已知像素零误差。

`EditingTransitionBar` 也已经修过去了：38px → 11px → 9px → **7px（0.328%，PASS）**。
前两步是「graph 不做抗锯齿」（官方参考图里那个 `#9e66ccff` 圆角框只有 0 与 158 两档 alpha、没有任何半覆盖像素）+「矩形边框拆四条独立边条」，最后一步是**圆角几何模型**：

- 官方外沿是「圆心 = 角点 +（corner + 0.5）、半径 = corner + 0.5」的圆，与盒子左右/上下边**相切**；
- 1px 描边于是给出「外沿 corner + 0.5、内沿 corner - 0.5」的**同心圆环**；
- 用 corner=5 的 78×26 圆角框验证：参考图四角阶梯逐行起点 4 / 2 / 1 / 0，只有 center=(5.5, 6.5)、r=5.5 这个模型全中（r=5 给 3，r=6 给 3/3）。
- 代码落点：填充 `roundRect(x+ls, y+ls, iw, ih, r+0.5-ls)`、描边路径 `roundRect(x+0.5, y+0.5, w-1, h-1, r)`（原来分别是 `r-ls` 与 `r-0.5`）。

本轮由这两条改动带出**四套抽样同时归零**（61 / 93 / 103 / 150 两档 100%），`EditingVerticesBar` 也从 36 → 9px → **7px（0.117%）**。

218 全集里另有 4 项（200 集里没有、或从未修过）：

| 组件 | 差异率 | 像素 | 现状 |
| --- | --- | --- | --- |
| Builder/GroupPathBar.xml | 11.199% | 297 | 小画布 + 多个圆角 graph 累加（画布 43×62，预算只有 13px），圆角与椭圆修正后 326 → 301 → 297px |
| Builder/InspectorView.xml | 4.198% | 8956 | 画布极大（约 21 万像素），整屏可滚区域，差异分散在多处 |
| Builder/GearPropsPanel.xml | 3.036% | 959 | 主体是列表的设计态占位字「List」：该面板 list 宽 270，字居中在 x=124..145（`(270-21)/2 = 124.5`），我方笔画比参考粗 1px 且多一段竖笔。进一步的归因是 Latin 字模的**烘焙相位**（`L` 竖笔在分数亚像素相位下覆盖率只有 0.85，二值化后整笔变实心），要根治得按整数 pen 重烘 Latin 字模。原先记的「DropdownButton 边框画成纯黑」作废 |
| Builder/RelationPropsPanel.xml | 1.320% | 481 | 同上（占位字） |
| Basic/ComboBoxPopup.xml | 0.884% | 81 | `unsupported` 材质项（0.5% 档超预算，1.0% 档已过） |

历史几项（本轮之前修的，留在本节备查）：ConsoleView 1369 → **85px（0.052%）**、HierarchyView 412 → **72px（0.129%）**、TransitionPropsPanel 254 → **0px**、FramePropsPanel 100%（退化画布，官方 270×65 vs 我方 270×164）→ **0px**、PopupMenu 110 → **43px（0.358%）**、EditingVerticesBar 36 → **7px（0.117%）**。

- `FramePropsPanel`：根级 `<relation target="n73" sidePair="bottomext-bottom"/>` 的目标组在首页被 `gearXY` 挪到 y=-25，官方编辑器里的组件对象因此只有 65 高；画布尺寸得按同一条关系算（见 §7）。
- `PopupMenu`：列表的设计态占位字「List」是编辑器 UI 自己画的，走无抗锯齿单色栅格（官方图里笔画是纯黑 1px 硬边），而我们按覆盖率字模画、又用 trunc 居中少 1px；改成居中用 round + 字模按 0.5 阈值二值化即可（阈值定在 0.5 是因为 0.8 会把 `t` 的细竖笔抹掉、显示成「Lis:」）。

200 组件集里残差最大、但都已在预算内的几项：

| 组件 | 差异率 | 像素 | 主要归因 |
| --- | --- | --- | --- |
| Basic/TabCloseButton.xml | 0.500% | 2 | 图标 1px AA 与滚动条接缝 |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | 图标 1px AA 与滚动条接缝 |
| Builder/PlayButton.xml | 0.439% | 18 | 圆形按钮的图片边缘 AA |
| Builder/EditingTransitionBar.xml | 0.422% | 9 | 圆角内沿在四个角各差 1–2px（外沿已对齐） |
| Basic/PopupMenu_check.xml | 0.364% | 69 | 占位字 + 勾选图标的 1px AA |
| Basic/PopupMenu.xml | 0.358% | 43 | 设计态占位字「List」的笔画粗细差 |
| Builder/Toolbar.xml | 0.345% | 111 | 同上 |
| Builder/LibraryView.xml | 0.294% | 482 | 树形列表的行文本 1px AA |
| Builder/TimelineView.xml | 0.251% | 168 | 大量文本与图标的 1px AA 累积 |
| Builder/ControllerNameItem.xml | 0.229% | 2 | 图标 1px AA |

归因汇总（218 集 `results.json.byLabel`）：`unsupported` 计数是 viewer 对未实现能力的启发式判断，不参与判定。

共性根因（都不再阻塞通过）：

1. **文本边缘 AA**：atlas 字形与官方逐像素一致，非整像素落点（居中/居中偏移）时 Chrome 与官方 Skia 的采样权重略不同，通常 1 灰阶内，偶发超过容差 12。
2. **半透明色的合成**：`#9e66ccff` 这类 alpha≈158 的描边，官方 Skia 与 canvas 的 round-trip 差 6–14 灰阶；graph 形状改成硬光栅之后这一类只剩「几何差」。
3. **SVG 光栅化**：按目标尺寸重新栅格化 + 24× 超采样后，只剩 1px 斜线/圆角处极小残差。
4. **椭圆/圆环的内沿**：硬光栅已经对齐外沿，内沿的 ±1px 只能靠逐个尺寸拟合（UserInfo 30px 就是这一项），不值得为单个组件写特例。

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
| 九宫格/平铺的 image 跳过 SVG 高分辨率重栅格化 | 这两条路径本来就按目标尺寸切片/平铺，先 `ensureSvgHi` 只会拿到一张 128×128 的位图再去切片 | 九宫格背景不再被重栅格化的位图尺寸带偏 |
| 扩样期间**冻结代码与构建** | `--capture-ours` 跑动中改 `apps/viewer/src/Stage.vue` 并 rebuild，会让 `ours/` 里混着多个构建，通过率完全不可信（本轮出现过某套从 9x% 突降到 4x% 的假结果） | 每轮 sweep 的数字可复现 |
| 根级 relation 决定组件**自身**的画布尺寸 | 根 `<relation target="X" sidePair="bottomext-bottom"/>` 的目标在首页被 `gearXY`/`gearSize` 改动过时，官方编辑器里组件对象本身也变了尺寸（FramePropsPanel 声明 270x164，组 n73 在首页挪到 y=-25，组底 147 → 48，组件因此只有 65 高，抓图也按 65 抓）。画布尺寸改为按 `delta = 声明尺寸 - 设计期目标盒` 重算：`newH = (y1+h1) + delta` | FramePropsPanel 画布 270x164 → 270x65，100% → **0px** |
| 设计态占位字（List 的「List」）按无抗锯齿单色栅格画 | 这类字是编辑器 UI 自己画的，不吃文本渲染链路：官方图里笔画是纯黑 1px 硬边，而字模按覆盖率烘（满覆盖也只有 0.85 alpha）；另外官方居中用 round（`(196-21)/2 = 87.5` 落 88），trunc 会整体左移 1px | PopupMenu 110 → **34px**，进了预算 |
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

> 30 个组件：**30/30（100%）**，其中 16 个逐像素 0 差异；6 个基准全部 0.000%。
> 61 / 93 / 103 / 150 个组件：两档阈值均已 **100%**（零失败）。
> 200 个组件：**199/200（99.500%）**，只剩 addOtherButton 一项。
> 218 全集：**212/218（97.248%）**，1.0% 档 213/218（97.706%）。
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| `gearColor` 支持 `image`（按乘法调色） | ComPropertyInput 0.630% → 0.000%（下拉箭头 #bdbdbd×#a7a7a7） |
| `middle-middle` / `center-center` relation 按**元素自身高度**定位（文本用 `fontSize*1.25+4`） | DocumentView 页签文字不再低 1px；2833 → 1954px 通过 |
| `list layout="flow_hz"` 逐项解析 `<item url>` 的组件（每项用自己组件的尺寸） | ControllerPanel 5 项全出、DocumentView toolbar 归位 |
| 横向列表项按目标组件的**自然宽度**排布（含根级 relation 撑宽） | FileTabButton 76 → 77，页签不再互相压 1px |
| `list` 的 `margin` 一律生效（不再只在 `overflow=scroll` 时） | ProjectSettingsDialog 3.375% → 0.000% |
| 横向间距用 `colGap`（纵向仍用 `lineGap`） | 页签/工具栏项间距与官方一致 |
| 内容宽高预扫后再决定滚动条：`scrollBar="auto"` 只在内容超出时画轨道与 grip | list 不再无条件画 12px 横轨；DocumentView 5.749% → 0.412% |
| SVG 按目标尺寸重新栅格化（改写根 `<svg>` 的 width/height 后重新 decode）+ 24× 超采样 | RefreshButton 6.198% → 0.000%、ButtonWithIcon 1.806% → 0.452% |
| SVG 缓存键区分「高分辨率重栅格化」与「位图拉伸」两条路径 | ButtonWithIcon 不再在 7px / 8px 之间抖动 |
| 文本 `vars="true"` 的模板变量（`{count=4}` 取默认值） | ReferenceView 1347px → 40px（0.024%） |
| `<image>` 未写 `size`、靠父容器 `width-width,height-height` relation 撑开时，用图片固有尺寸做基准（`stretchSet` 限定作用域） | NewVersionPrompt 按钮底板按 32×32 撑开、标题按 62×25 布局：5364px → 1936px |
| `sidePair` 支持省略目标边的简写 `width,height`（等价 `width-width,height-height`） | Button_light 的子元素按父容器增量伸缩 |
| 文本 `ubb="true"` 的 `[color=...]` 标签剥除并按行上色 | RegisterNoticeDialog 8492px（8.197%）→ 0px |
| 固定宽文本先按 \n 拆段再逐段折行（原实现直接跳过含换行的文本） | 多行 + 折行的公告正文行数与行宽与官方一致 |
| 组件根级 relation 链 | 列表项/实例的自然尺寸改为按组件根级关系（`width-width` 跟标题文本、`rightext-right` 跟标题右缘、`height-height` / `bottomext-bottom` 跟行高）递归求解，替换原先「按文本猜宽」「子对象超出行高兜底」两处启发式 | ConsoleView 1369 → 59px（0.036%）、DocumentView 与 TimelineView 不回退 |
| `<group>` 的 relation 带给成员 | 组本身不绘制，但它的 relation 位移要平移到 `group=` 指向的成员上 | HierarchyView 412 → 145px（0.259%，PASS） |
| 兄弟 relation `left-right` / `leftext-right`（**延后平移**） | 元素左（文本左）边与目标右边保持原间距。树形列表的缩进是在关系循环**之后**才叠加的，当场按宽度增量平移会把行内容留在原位（LibraryView 541 → 5047px），所以循环里只登记 `(el, targetId, tx0, t0w)`，等所有元素最终位置算完后按「目标右缘实际位移 = `(t.x - tx0) + (t.w - t0w)`」平移 | TransitionPropsPanel 254 → 0px（InfoButton 对齐到 168）、LibraryView 保持 541px、ConsoleView 保持 59px |
| 9 宫格：**位图远大于资源声明尺寸时整张贴** | `scale9grid` 的坐标是按 package.xml 里资源的声明尺寸给的，而 SVG 会被 Chrome 栅格成 128×128（声明 16×16）。**不要**把切片坐标按 `位图/资源` 缩放——普通 PNG 的 3×3 源矩形会越界，`ctx.drawImage` 抛错会让**整帧渲染中断**（Basic/WindowFrame 0 → 48781px，200 集一度掉到 87/200）。最终只保留一条旁路：`iw/resW > 1.5 && ih/resH > 1.5` 时整张贴，其余仍走原切片逻辑 | `addOtherButton` 44 → 18px（2.571%）；WindowFrame 保持 0.000% |
| atlas 缺字时逐字回退 `fillText`（原实现整行回退，13px 中文改用 Chrome 光栅会比官方粗一档） | NewVersionPrompt 标题整句变粗；1936px → 1230px |
| 补烘 13px 缺字字模（`scripts/atlas_merge.py` 往已有字号竖向追加 10 个字，atlas-13 1059×17 → 1059×33） | NewVersionPrompt 1230px → 338px |
| Button/Label 扩展的 `titleColor` / `titleFontSize` 作用到标题文本（gearColor 优先） | NewVersionPrompt「立即更新」由黑变红棕；338px → 0px |
| `gearSize` 按控制器页改尺寸（值 `宽,高,scaleX,scaleY`） | ComPropertyInput 背景 graph 在 propertyId=1 页长到 270×30 |
| 自动高度组件：满宽子对象 `gearSize` 变高时组件跟着长高（API 不下发根级 `height-height` relation，按此特征识别） | ListItemPropsPanel 三项行高 20/30/20；3997px（5.364%）→ 97px |
| ProgressBar 的满格宽度随实例缩放（`barMaxWidth × 实例宽/声明宽 × value/max`，仅实例显式写 `value` 时收窄） | DownloadDialog 进度条短 14px；763px → 26px；裸 `Basic/ProgressBar` 仍画满格 |
| `center-center` relation 四舍五入（与 `middle-middle` 一致），不再 trunc | DownloadDialog 提示文本整行左移 1px；594px → 26px |
| graph 圆角矩形/椭圆按**无抗锯齿栅格化**（4× 超采样 + 块内多数表决点采样，`drawHardShape`） | 官方参考图里圆角框/椭圆环只有「全有/全无」两档 alpha（EditingTransitionBar 是 0 与 158，UserInfo 两档），说明编辑器是 1 采样每像素、没有 AA；canvas 画路径必定带 AA，永远差一圈半覆盖像素。多边形不做（CurveGraph 参考图有 64 档 alpha，说明它本来带 AA） | EditingVerticesBar 36 → 11px（PASS）、EditingTransitionBar 38 → 11px、UserInfo 100 → 30px |
| 圆角半径取**官方外沿模型**：圆心 = 角点 +（corner + 0.5）、半径 = corner + 0.5（与盒子边相切），1px 描边即给出外沿 corner+0.5 / 内沿 corner-0.5 的同心圆环 | 用 corner=5 的 78×26 框验证：参考图四角阶梯逐行起点 4/2/1/0，只有 center=(5.5,6.5)、r=5.5 全中（r=5 给 3，r=6 给 3/3）；填充 `roundRect(x+ls, y+ls, iw, ih, r+0.5-ls)`、描边 `roundRect(x+0.5, y+0.5, w-1, h-1, r)` | EditingTransitionBar 11 → **9px（0.422%，PASS）**，并让 61/93/103/150 四套抽样两档全部 100% |
| 矩形（`corner=0`）的边框拆成**四条独立边条**（左右两条整高），不再用 `strokeRect` | 1px 宽的分隔线左右两条边落在同一列上、alpha 叠加成 0.856；官方参考图分隔线端点行比中间行亮一档（`60c2f4` vs `57b3e3`），`strokeRect` 复现不出叠加 | EditingTransitionBar 分隔线 2px → 0 |
| 椭圆边框画在**内沿**（先填边框色外椭圆，再用填充色盖住 `r-ls` 的内椭圆） | 沿路径居中描边会外扩半个线宽，顶行会多出 4 个像素；官方顶行从 x=13 起、宽 6（r=12 点采样模型给 13..18，完全吻合） | UserInfo 84 → 30px |
| 椭圆外半径再收 `ELLIPSE_INSET = 0.1`（24×24 环解出 外 11.9 / 内 10.9），`drawHardShape` 的超采样倍率做成参数（椭圆 16×，量化步长 0.0625） | 官方这套环是 GDI+ 的 1px 笔触，半像素偏置让外沿落在 11.9 而不是 12；4× 超采样的步长是 0.25px，分不出这 0.1px。用 366 个已知像素反解，只有 center=(12,12)、r=11.9/10.9 这一组零误差 | UserInfo 30 → **0px（0.000%）** |
| `drawHardShape` 的颜色回采样取**最靠近块中心的超采样点**（原取块内 alpha 最大的那个） | 块内 alpha 全是 255 时「最大」会挑到先画的点（椭圆是先填边框色再盖填充色），环的内沿因此整圈变粗一格 | UserInfo 的环从 2px 粗回到 1px；EditingVerticesBar 9 → 7px、EditingTransitionBar 9 → 7px |
| 9 宫格按**资源声明尺寸**重新栅格化后再切片：`drawNineSlice` 改吃 `CanvasImageSource`（尺寸取 `naturalWidth \|\| width`），image case 里对 SVG 九宫格先 `ensureSvgHi(url, nine.resW, nine.resH)` 再交给九宫格切片 | SVG 的 `scale9grid` 坐标是 package.xml 里**资源的声明尺寸**（add.svg 声明 16×16），而 Chrome 把位图栅格成 128×128 —— 按位图切会切出 116px 的边角把图形挤出画布，原先的「整张贴」旁路又丢掉了九宫格的边角缩放。改成按声明尺寸重新栅格化后照常切片；**不要**对普通 PNG 做同样的缩放（源矩形越界会让 `drawImage` 抛错、整帧渲染中断） | addOtherButton 18 → **8px（1.143%）**，且九宫格相关的 0.000% 组件无回归 |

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

- 通过率是**结构抽样**（30 / 61 / 93 / 103 / 150 / 200）+ **全集 218** 的结果；`unsupported`
  是启发式计数，只用于归因，不参与判定。
- `refs/sweep*/ref` 依赖 `C:/Temp/fgui-baseline2`；工程重置/重抓后需整体刷新。
- 后续优先级（按收益）：
  1. **圆角阶梯**：`EditingTransitionBar` 只差 1 个像素过 0.5% 线，全部残差在 4 个对角格上。官方的圆角
     带半像素舍入（比数学圆更收），需要把「0.75 覆盖门槛」换成按半径查表或 GDI+ 的整数舍入公式。
     一旦复现，61 / 93 / 103 / 150 四套的 0.5% 档会全部到 100%。
  2. **218 全集里从未修的 5 项**：`GroupPathBar`（同圆角根因）、`GearPropsPanel` / `RelationPropsPanel`
     （list 里的 DropdownButton 边框色画成纯黑，单独渲染却是对的）、`InspectorView`（超大画布分散差）、
     `ComboBoxPopup`（unsupported 材质）。
  3. 继续扩样（218 → 291 全工程，补 movieclip、嵌套 ≥4、richtext 富样式）。
  4. 发布产物侧：rawData 仍靠 `--fill-raw` 借基线，长期要补齐真实 raw deflate。

## 10. 61 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Builder/EditingTransitionBar.xml | 0.422% | 9 | PASS |
| Basic/PopupMenu_check.xml | 0.364% | 69 | PASS |
| Builder/LibraryView.xml | 0.294% | 482 | PASS |
| Builder/TimelineView.xml | 0.251% | 168 | PASS |
| Builder/PublishDialog.xml | 0.222% | 869 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.084% | 1209 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Builder/PublishPackageSettings.xml | 0.067% | 157 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/ControllerEditDialog.xml | 0.028% | 122 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/ListItemsEditDialog.xml | 0.020% | 69 | PASS |
| Builder/PreferencesDialog.xml | 0.015% | 42 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/StartScene.xml | 0.011% | 105 | PASS |
| Builder/FontEditDialog.xml | 0.011% | 36 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |

其余 39 个组件均为 0.000%（逐像素一致）；抽样 61 个，0.5% 阈值 61/61 = 100.000%，1.0% 阈值 61/61 = 100.000%。
## 11. 93 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Builder/EditingTransitionBar.xml | 0.422% | 9 | PASS |
| Basic/PopupMenu_check.xml | 0.364% | 69 | PASS |
| Builder/LibraryView.xml | 0.294% | 482 | PASS |
| Builder/TimelineView.xml | 0.251% | 168 | PASS |
| Builder/PublishDialog.xml | 0.222% | 869 | PASS |
| Builder/DocumentView.xml | 0.163% | 789 | PASS |
| Builder/EditingVerticesBar.xml | 0.151% | 9 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.084% | 1209 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Builder/PublishPackageSettings.xml | 0.067% | 157 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/ReferenceView.xml | 0.038% | 62 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.034% | 62 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/ControllerEditDialog.xml | 0.028% | 122 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/TestView.xml | 0.021% | 66 | PASS |
| Builder/ListItemsEditDialog.xml | 0.020% | 69 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.020% | 72 | PASS |
| Builder/ViewGrid.xml | 0.017% | 28 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.016% | 36 | PASS |
| Builder/PreferencesDialog.xml | 0.015% | 42 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.014% | 42 | PASS |
| Builder/StartScene.xml | 0.011% | 105 | PASS |
| Builder/FontEditDialog.xml | 0.011% | 36 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |

其余 56 个组件均为 0.000%（逐像素一致）；抽样 93 个，0.5% 阈值 93/93 = 100.000%，1.0% 阈值 93/93 = 100.000%。
## 12. 103 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Builder/EditingTransitionBar.xml | 0.422% | 9 | PASS |
| Basic/PopupMenu_check.xml | 0.364% | 69 | PASS |
| Builder/LibraryView.xml | 0.294% | 482 | PASS |
| Builder/TimelineView.xml | 0.251% | 168 | PASS |
| Builder/PublishDialog.xml | 0.222% | 869 | PASS |
| Builder/DocumentView.xml | 0.163% | 789 | PASS |
| Builder/EditingVerticesBar.xml | 0.151% | 9 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.084% | 1209 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Builder/PublishPackageSettings.xml | 0.067% | 157 | PASS |
| Builder/TransitionListView_item.xml | 0.055% | 3 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/FindDuplicateResourceDialog.xml | 0.043% | 138 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/ReferenceView.xml | 0.038% | 62 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.034% | 62 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/ControllerEditDialog.xml | 0.028% | 122 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/MainView.xml | 0.021% | 204 | PASS |
| Builder/TestView.xml | 0.021% | 66 | PASS |
| Builder/ListItemsEditDialog.xml | 0.020% | 69 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.020% | 72 | PASS |
| Builder/ComPropertyEditDialog.xml | 0.019% | 36 | PASS |
| Builder/ViewGrid.xml | 0.017% | 28 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.016% | 36 | PASS |
| Builder/PreferencesDialog.xml | 0.015% | 42 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.014% | 42 | PASS |
| Builder/StartScene.xml | 0.011% | 105 | PASS |
| Builder/FontEditDialog.xml | 0.011% | 36 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |

其余 62 个组件均为 0.000%（逐像素一致）；抽样 103 个，0.5% 阈值 103/103 = 100.000%，1.0% 阈值 103/103 = 100.000%。
## 13. 150 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Builder/EditingTransitionBar.xml | 0.422% | 9 | PASS |
| Basic/PopupMenu_check.xml | 0.364% | 69 | PASS |
| Builder/Toolbar.xml | 0.345% | 111 | PASS |
| Builder/LibraryView.xml | 0.294% | 482 | PASS |
| Builder/TimelineView.xml | 0.251% | 168 | PASS |
| Builder/ControllerNameItem.xml | 0.229% | 2 | PASS |
| Builder/PublishDialog.xml | 0.222% | 869 | PASS |
| Builder/DocumentView.xml | 0.163% | 789 | PASS |
| Builder/EditingVerticesBar.xml | 0.151% | 9 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/HierarchyView.xml | 0.129% | 72 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.084% | 1209 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Builder/PublishPackageSettings.xml | 0.067% | 157 | PASS |
| Builder/TransitionListView_item.xml | 0.055% | 3 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/FindDuplicateResourceDialog.xml | 0.043% | 138 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/ReferenceView.xml | 0.038% | 62 | PASS |
| Builder/ReplaceObjectDialog.xml | 0.037% | 36 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.034% | 62 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/ImportPackageDialog.xml | 0.032% | 69 | PASS |
| Builder/ControllerEditDialog.xml | 0.028% | 122 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/MainView.xml | 0.021% | 204 | PASS |
| Builder/TestView.xml | 0.021% | 66 | PASS |
| Builder/ListItemsEditDialog.xml | 0.020% | 69 | PASS |
| Builder/AtlasDefinitionDialog.xml | 0.020% | 72 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.020% | 72 | PASS |
| Builder/ComPropertyEditDialog.xml | 0.019% | 36 | PASS |
| Builder/ViewGrid.xml | 0.017% | 28 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.016% | 36 | PASS |
| Builder/PreferencesDialog.xml | 0.015% | 42 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.014% | 42 | PASS |
| Builder/ChoosePackageDialog.xml | 0.011% | 36 | PASS |
| Builder/StartScene.xml | 0.011% | 105 | PASS |
| Builder/FontEditDialog.xml | 0.011% | 36 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |

其余 98 个组件均为 0.000%（逐像素一致）；抽样 150 个，0.5% 阈值 150/150 = 100.000%，1.0% 阈值 150/150 = 100.000%。
## 14. 200 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |

| Builder/addOtherButton.xml | 1.143% | 8 | **FAIL** |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Basic/PopupMenu_check.xml | 0.364% | 69 | PASS |
| Basic/PopupMenu.xml | 0.358% | 43 | PASS |
| Builder/Toolbar.xml | 0.345% | 111 | PASS |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/LibraryView.xml | 0.291% | 477 | PASS |
| Builder/TimelineView.xml | 0.243% | 163 | PASS |
| Builder/ControllerNameItem.xml | 0.229% | 2 | PASS |
| Builder/PublishDialog.xml | 0.222% | 869 | PASS |
| Builder/ChooseFontDialog.xml | 0.216% | 678 | PASS |
| Builder/DocumentView.xml | 0.161% | 777 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/HierarchyView.xml | 0.129% | 72 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Builder/ObjectToolbar.xml | 0.081% | 6 | PASS |
| Builder/TransitionListView.xml | 0.077% | 43 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Builder/PublishPackageSettings.xml | 0.067% | 157 | PASS |
| Builder/TransitionListView_item.xml | 0.055% | 3 | PASS |
| Builder/ListItemPropsPanel.xml | 0.054% | 40 | PASS |
| Builder/ConsoleView.xml | 0.052% | 85 | PASS |
| Builder/DownloadDialog.xml | 0.048% | 26 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/FindDuplicateResourceDialog.xml | 0.043% | 138 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/ReferenceView.xml | 0.038% | 62 | PASS |
| Builder/ReplaceObjectDialog.xml | 0.037% | 36 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.034% | 62 | PASS |
| Builder/ProjectSettings_branch.xml | 0.034% | 62 | PASS |
| Builder/ProjectSettings_customprops.xml | 0.034% | 62 | PASS |
| Builder/ProjectSettings_i18n.xml | 0.034% | 62 | PASS |
| Builder/FindUnusedResourceDialog.xml | 0.033% | 105 | PASS |
| Builder/PlugInView.xml | 0.033% | 76 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/ImportPackageDialog.xml | 0.032% | 69 | PASS |
| Builder/ControllerEditDialog.xml | 0.028% | 122 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/TestView.xml | 0.021% | 66 | PASS |
| Builder/ListItemsEditDialog.xml | 0.020% | 69 | PASS |
| Builder/AtlasDefinitionDialog.xml | 0.020% | 72 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.020% | 72 | PASS |
| Builder/ComPropertyEditDialog.xml | 0.019% | 36 | PASS |
| Builder/MainView.xml | 0.018% | 174 | PASS |
| Builder/ViewGrid.xml | 0.017% | 28 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.016% | 36 | PASS |
| Builder/PreferencesDialog.xml | 0.015% | 42 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.014% | 42 | PASS |
| Builder/NewVersionPrompt.xml | 0.013% | 3 | PASS |
| Builder/ChoosePackageDialog.xml | 0.011% | 36 | PASS |
| Builder/StartScene.xml | 0.011% | 105 | PASS |
| Builder/FontEditDialog.xml | 0.011% | 36 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |


其余 134 个组件均为 0.000%（逐像素一致）；抽样 200 个，0.5% 阈值 199/200 = 99.500%，1.0% 阈值 199/200 = 99.500%。
## 15. 218 全组件集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |

| Builder/GroupPathBar.xml | 11.199% | 297 | **FAIL** |
| Builder/InspectorView.xml | 4.198% | 8956 | **FAIL** |
| Builder/GearPropsPanel.xml | 3.036% | 959 | **FAIL** |
| Builder/RelationPropsPanel.xml | 1.320% | 481 | **FAIL** |
| Builder/addOtherButton.xml | 1.143% | 8 | **FAIL** |
| Basic/ComboBoxPopup.xml | 0.884% | 81 | PASS |
| Basic/TabCloseButton.xml | 0.500% | 2 | PASS |
| Builder/MenuBar.xml | 0.489% | 43 | PASS |
| Basic/ButtonWithIcon.xml | 0.452% | 7 | PASS |
| Builder/PlayButton.xml | 0.439% | 18 | PASS |
| Basic/PopupMenu2.xml | 0.364% | 69 | PASS |
| Basic/PopupMenu_check.xml | 0.364% | 69 | PASS |
| Basic/PopupMenu.xml | 0.358% | 43 | PASS |
| Builder/ControllerPanel.xml | 0.346% | 40 | PASS |
| Builder/Toolbar.xml | 0.345% | 111 | PASS |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/ControllerPanel_test.xml | 0.306% | 32 | PASS |
| Builder/LibraryView.xml | 0.291% | 477 | PASS |
| Builder/TimelineView.xml | 0.243% | 163 | PASS |
| Builder/ControllerNameItem.xml | 0.229% | 2 | PASS |
| Builder/PublishDialog.xml | 0.222% | 869 | PASS |
| Builder/ChooseFontDialog.xml | 0.216% | 678 | PASS |
| Builder/DocumentView.xml | 0.161% | 777 | PASS |
| Builder/CustomPropsPanel.xml | 0.154% | 40 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/HierarchyView.xml | 0.129% | 72 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/MultiObjectSelectPanel.xml | 0.091% | 93 | PASS |
| Builder/GearPropsItem.xml | 0.086% | 7 | PASS |
| Builder/GearPropsItem2.xml | 0.086% | 7 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Builder/ObjectToolbar.xml | 0.081% | 6 | PASS |
| Builder/TransitionListView.xml | 0.077% | 43 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/ConsoleView_item.xml | 0.068% | 6 | PASS |
| Builder/PublishPackageSettings.xml | 0.067% | 157 | PASS |
| Builder/TransitionListView_item.xml | 0.055% | 3 | PASS |
| Builder/ListItemPropsPanel.xml | 0.054% | 40 | PASS |
| Builder/ConsoleView.xml | 0.052% | 85 | PASS |
| Builder/DownloadDialog.xml | 0.048% | 26 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/FindDuplicateResourceDialog.xml | 0.043% | 138 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/PublishGlobalSettings.xml | 0.039% | 90 | PASS |
| Builder/FavoritesView.xml | 0.038% | 62 | PASS |
| Builder/ReferenceView.xml | 0.038% | 62 | PASS |
| Builder/SearchView.xml | 0.038% | 62 | PASS |
| Builder/ReplaceObjectDialog.xml | 0.037% | 36 | PASS |
| Builder/ExportPackageDialog.xml | 0.035% | 69 | PASS |
| Builder/ProjectSettings_adaptation.xml | 0.034% | 62 | PASS |
| Builder/ProjectSettings_branch.xml | 0.034% | 62 | PASS |
| Builder/ProjectSettings_customprops.xml | 0.034% | 62 | PASS |
| Builder/ProjectSettings_i18n.xml | 0.034% | 62 | PASS |
| Builder/FindUnusedResourceDialog.xml | 0.033% | 105 | PASS |
| Builder/PlugInView.xml | 0.033% | 76 | PASS |
| Builder/PlugInView_item.xml | 0.032% | 14 | PASS |
| Builder/TextPropsPanel.xml | 0.032% | 22 | PASS |
| Builder/ImportPackageDialog.xml | 0.032% | 69 | PASS |
| Builder/ChooseFolderDialog.xml | 0.031% | 69 | PASS |
| Builder/SaveConfirmDialog.xml | 0.030% | 36 | PASS |
| Builder/ControllerEditDialog.xml | 0.028% | 122 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/TestView.xml | 0.021% | 66 | PASS |
| Builder/ListItemsEditDialog.xml | 0.020% | 69 | PASS |
| Builder/AtlasDefinitionDialog.xml | 0.020% | 72 | PASS |
| Builder/PackageGroupsEditDialog.xml | 0.020% | 72 | PASS |
| Builder/ComPropertyEditDialog.xml | 0.019% | 36 | PASS |
| Builder/MainView.xml | 0.018% | 174 | PASS |
| Builder/ViewGrid.xml | 0.017% | 28 | PASS |
| Builder/ComboBoxEditDialog.xml | 0.016% | 36 | PASS |
| Builder/PreferencesDialog.xml | 0.015% | 42 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.014% | 42 | PASS |
| Builder/NewVersionPrompt.xml | 0.013% | 3 | PASS |
| Builder/ChoosePackageDialog.xml | 0.011% | 36 | PASS |
| Builder/StartScene.xml | 0.011% | 105 | PASS |
| Builder/FontEditDialog.xml | 0.011% | 36 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/Loader3DPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/LoaderPropsPanel.xml | 0.001% | 1 | PASS |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |


其余 136 个组件均为 0.000%（逐像素一致）；抽样 218 个，0.5% 阈值 212/218 = 97.248%，1.0% 阈值 213/218 = 97.706%。
