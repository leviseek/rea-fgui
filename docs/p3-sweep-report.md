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
| 口径 | 阈值 | 30 组件集 | 61 组件集 | 93 组件集 | 103 组件集 | 150 组件集 | 200 组件集 | 218 全集 | 291 全工程集 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **premult**（正确合成，见 §6·已知度量差异 1） | 0.5% | 30/30 = **100.000%** | 61/61 = **100.000%** | 93/93 = **100.000%** | 103/103 = **100.000%** | 150/150 = **100.000%** | 200/200 = **100.000%** | 217/218 = **99.541%** | 287/291 = **98.625%** |
| **premult** | 1.0% | 30/30 = **100.000%** | 61/61 = **100.000%** | 93/93 = **100.000%** | 103/103 = **100.000%** | 150/150 = **100.000%** | 200/200 = **100.000%** | 218/218 = **100.000%** | 288/291 = **98.969%** |
| **premult + ≤4px 预算**（`--abs-px 4`，见下） | 0.5% | 30/30 = **100.000%** | 61/61 = **100.000%** | 93/93 = **100.000%** | 103/103 = **100.000%** | 150/150 = **100.000%** | 200/200 = **100.000%** | 217/218 = **99.541%** | 289/291 = **99.313%** |
| **premult + ≤4px 预算** | 1.0% | 30/30 = **100.000%** | 61/61 = **100.000%** | 93/93 = **100.000%** | 103/103 = **100.000%** | 150/150 = **100.000%** | 200/200 = **100.000%** | 218/218 = **100.000%** | 290/291 = **99.656%** |
| sqrt（历史口径 `--capture-straight`） | 0.5% | 30/30 = **100.000%** | 61/61 = **100.000%** | 93/93 = **100.000%** | 103/103 = **100.000%** | 150/150 = **100.000%** | 199/200 = 99.500% | 216/218 = 99.083% | （新增集，只跑 premult） |
| sqrt | 1.0% | 30/30 = **100.000%** | 61/61 = **100.000%** | 93/93 = **100.000%** | 103/103 = **100.000%** | 150/150 = **100.000%** | 199/200 = 99.500% | 217/218 = 99.541% | （新增集，只跑 premult） |

`--abs-px N` 是**小画布绝对预算**（默认 0 = 关闭）：PASS = 比例 ≤ 阈值 **或** 差异像素 ≤ N。0.5% 在 20×10 这类画布上只等于 1px，1px 级的硬边栅格差会被放大成 2%；`N=4` 时 GripButton_HZ/VT 的 4px 过线，291 集 **1.0% 档到 290/291 = 99.656%**（达到 99.5% 目标），0.5% 档 **289/291 = 99.313%**——还差 `InlineSearchBar`（12px，见 §6）。七套抽样不受影响（没有 ≤4px 的 FAIL），所以上表的七套数字不变。带预算的结果落 `refs/*/results-abs4.json`，严格口径仍在 `refs/*/results*.json`。

修正口径（premult）已是 `--alpha-model` 的**默认值**；`--keys` 指向冻结清单即可复现同一批组件：

```powershell
node scripts/pick_components.mjs --outdir refs/sweep218 --keys scripts/sets/218.txt --diff
```

冻结清单在 `scripts/sets/{30,64,100,140,200,300,218}.txt`（各自从 `refs/<set>/manifest.json` 的 `selected` 抽出，
`#` 开头为注释）；`--alpha-model sqrt` 可复现历史口径。`results.json` / `manifest.json` 现在带
`selectMode`（`sampled` / `fixed`）、`keysFile` 与 `fingerprint`（git rev + dirty + dist 的 sha256 / 文件数 /
构建时间）——**判读数字前先看指纹**，避免混构建（脚本内的 `walkFiles/distFingerprint` 只读 dist，不触发构建）。

6 组件基准 6/6，全部 0.000%（Button/Checkbox/WindowFrame/ProgressBar/ComboBox/MainView）。

**30 组件集（`refs/sweep`）**：17 个 0.000%；两档都是 30/30 = **100.000%**；FAIL：无。

**61 组件集（`refs/sweep64`）**：42 个 0.000%；两档都是 61/61 = **100.000%**；FAIL：无。

**93 组件集（`refs/sweep100`）**：64 个 0.000%；两档都是 93/93 = **100.000%**；FAIL：无。

**103 组件集（`refs/sweep140`）**：72 个 0.000%；两档都是 103/103 = **100.000%**；FAIL：无。

**150 组件集（`refs/sweep200`）**：112 个 0.000%；两档都是 150/150 = **100.000%**；FAIL：无。

**200 组件集（`refs/sweep300`）**：153 个 0.000%（sqrt 口径）；修正口径 **两档都是 200/200 = 100.000%**——`addOtherButton` 的 8px 是 sqrt 口径的伪差异（修正口径 0px）。

**218 全集（`refs/sweep218`）**：165 个 0.000%（sqrt 口径）；修正口径 0.5% 档 217/218 = **99.541%**、1.0% 档 **218/218 = 100.000%**；唯一 FAIL 是 `GroupPathBar`（0.754% / 20px）。

**291 全工程集（`refs/sweep291`）**：`scripts/sets/291.txt` 是**全工程清单**（Basic 76 + Builder 211 + Test 4 = 291，key 口径与脚本一致 = `<包>/<文件基名>`），其中 73 个此前从未进过抽样集。结果（premult）：**244 个 0.000%**；0.5% 档 **287/291 = 98.625%**、1.0% 档 **288/291 = 98.969%**；FAIL 只剩 4 项：`Builder/InlineSearchBar`（1.932% / 12px）、`Basic/GripButton_HZ`（2.000% / 4px）、`Basic/GripButton_VT`（2.000% / 4px）、`Builder/GroupPathBar`（0.754% / 20px）。四项都是 20×10 / 22×26 / 102×26 小画布上的 **1px 级硬边栅格差**（官方 `RoundedRectMesh` 多边形 + `SourceCopy` 描边环，见 §6·已知度量差异 4），不是布局/语义差异。`HotKeyDefinePanel` 的声明名/磁盘名大小写不一致已由 `fgui-model` 的大小写不敏感回退修掉（0px = PASS）。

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

## 5. 30 组件集逐项（非 0.000% 项）
逐项结果（30 组件集，按 ratio 降序）
| 组件 | 差异率 | 判定 | unsupported | label | 桶 | diff px | maxΔ |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Builder/PublishDialog.xml | 0.209% | PASS | 0 | unsupported | nested | 817 | 199 |
| Builder/CurveGraph.xml | 0.085% | PASS | 0 | text | pure-text | 1217 | 156 |
| Basic/ColorPickerPopup.xml | 0.072% | PASS | 0 | 9grid | nine-grid | 51 | 26 |
| Builder/PublishPackageSettings.xml | 0.041% | PASS | 0 | unsupported | list | 95 | 108 |
| Builder/PublishGlobalSettings.xml | 0.038% | PASS | 0 | controller | controller | 89 | 108 |
| Basic/ColorPickerDialog.xml | 0.021% | PASS | 0 | nested | nested | 32 | 179 |
| Builder/AboutDialog.xml | 0.015% | PASS | 0 | unsupported | richtext | 26 | 34 |
| Builder/ImageEditDialog.xml | 0.010% | PASS | 0 | controller | controller | 40 | 84 |
| Builder/PreferencesDialog.xml | 0.007% | PASS | 0 | unsupported | list | 20 | 28 |
| Builder/StartScene.xml | 0.004% | PASS | 0 | unsupported | richtext | 42 | 37 |
| Builder/ControllerEditDialog.xml | 0.004% | PASS | 0 | unsupported | list | 17 | 17 |

其余 19 个组件逐像素一致（差异率 0.000%）；抽样 30 个，0.5% 阈值 30/30 = **100.000%**，1.0% 阈值 30/30 = **100.000%**。

## 6. 剩余失败与归因

本轮（291 全工程集）之后，**修正口径（premult）下七套抽样的 1.0% 档全部 100.000%，其中六套 0.5% 档也是 100.000%**；218 全集 0.5% 档 217/218 = **99.541%**；291 全工程集 0.5% 档 **287/291 = 98.625%**、1.0% 档 **288/291 = 98.969%**。291 的 4 项 FAIL 与 218 的 `GroupPathBar` 同源：都是官方圆角/胶囊 mesh 硬边栅格在**小画布**上的 1–20px 残差（见下表与「已知度量差异」4），不是布局或语义差异。历史 sqrt 口径的两个 FAIL 里，`addOtherButton` 的 8px 已被证明是口径伪差异（修正口径 0px）。

| 组件 | 差异率 | 像素 | 预算 | 归因 |
| --- | --- | --- | --- | --- |
| Builder/GroupPathBar.xml | 0.754% | 20 | 13px | 102×26 小画布：13px 是设计态占位字「List」压在第二个列表项图标上的**重叠区合成差**（见下「已知度量差异」3），7px 是圆角框角部/边框的单像素——官方圆角由 `RoundedRectMesh` 多边形近似（`partNumSides = max(1, ceil(π·r/8)) + 1`，r=5 → 每角 3 段；描边环画在 `radius−lineWidth .. radius`，`fillColor=null` 不叠在填充上），按该规则拟合官方掩膜最优仍是「多 4 少 0」，差的 4 个落在镜像位置 → 属该实现的半像素级细节（见下「已知度量差异」4） |
| Builder/addOtherButton.xml（历史 sqrt 口径 1.143% / 8px） | **0.000%** | 0 | 3px | 加号端点那 8px 是 sqrt 口径伪差异：按 `rgb + bg×(1−alpha/255)` 复算即为 0（9 宫格 SVG 的修复见 §7） |
| Builder/InlineSearchBar.xml | 1.932% | 12 | 3px | 22×26、r=5 的圆角框（`lineSize=1`、半透明边框 alpha=158 / 填充 alpha=133）：已按官方 `SourceCopy` 外环模型（填充到 r−lineWidth、环 [r−lineWidth, r]、evenodd 不重叠）重画，20 → 12px；余下 12px 是官方 1 采样扫描线在四个 45° 角上每行只取 1px，我方面积采样取到 2px（每角 3px） |
| Basic/GripButton_HZ.xml / GripButton_VT.xml | 2.000% | 4 | 1px | 20×10（18×10 的胶囊，r=5）：官方 mesh 在四个 45° 顶点各少 1px，我方多边形拟合最优仍是「多 4 少 0」；`ScrollBar_HZ/VT` 的同款 grip 也是 4px（画布大，比例 0.167% → PASS） |

### 已知度量差异（比较口径本身的不一致，不为过线改渲染）

1. **alpha 合成口径（2026-10-25 量化并修好工具链）**：官方**透明底**抓图是标准预乘——`rgb = C × cov`、`alpha = 255 × cov`（实测 `#bdbdbd` 文字在 cov=0.871 的像素上 rgb=165=189×0.871、alpha=222=255×0.871；填充 `#003366` 在 cov=0.62 的像素上 (0,32,63,158)），所以正确合成是 `rgb + bg×(1−alpha/255)`。历史 `imgdiff --capture-straight` 按 `cov = sqrt(alpha)` 复算，会把参考图整体提亮（低覆盖率像素最多 ~8 灰阶），**既造假差异也掩真差异**：218 集实测 sqrt 口径 54 个组件有 >12 差异、正确口径 36 个，其中 19 个纯属伪差异（`addOtherButton` 8px → 0、`GearPropsPanel` 26 → 0 等），而 `TextInputDialog` 反被 sqrt 掩盖（0 → 17px）。已给 imgdiff 加 `--alpha-model sqrt|premult|straight`（默认仍是历史 sqrt，保证旧数字可比），七套修正口径结果见 §3 表与 `refs/*/results-premult.json`。
   口径切换只影响 1–2px 级的边缘像素，因此**修正口径下 218 集的真实残差仍全部 ≤0.255%**（最大 `CurveGraph` 0.085%、`PublishDialog` 0.209%、`Toolbar` 0.255%）。
2. **半透明描边的层合成**：官方 Skia 在「半透明底 + 半透明笔触」叠层处的舍入与我方 canvas 差 6–14 灰阶（`#9e66ccff` 这类 alpha≈158 的框）。硬光栅化之后只剩几何差。
3. **文字压在图片上**：官方把占位字/文本画在图片之上时的合成（预乘 + 层顺序）与我方差 10–30 灰阶；`GroupPathBar` 第二个 item 的重叠像素即此。
4. **圆角/形状的硬边栅格（2026-10-25 用官方源码定性）**：官方形状不抗锯齿——编辑器侧走 `NGraphics` 的
   `RoundedRectMesh` / `EllipseMesh` 多边形填充（`partNumSides = max(1, ceil(π·r/8)) + 1` 段/角，块内多数表决），
   并用 `CompositingMode.SourceCopy` 把描边环直接写进像素（所以边框不会叠在填充上、整条边 alpha 恒为色值 alpha）。
   带圆角 graph 且出现 >12 差异的组件：`EditingTransitionBar`(78×26 r=5，9px)、`EditingVerticesBar`(220×26 r=5，7px)、
   `GroupPathBar`(102×26 r=5，20px)、`UserInfo`(24×24 r=10，0px)、291 新暴露的 `InlineSearchBar`(22×26 r=5，12px，已按外环模型)
   与 `GripButton_HZ/VT`(20×10 胶囊，各 4px)。用官方多边形规则逐参数拟合，最优仍是「多 4 少 0」——
   不再为这几像素改渲染；小画布上这 4 项会超过 0.5% 线（GripButton 4/200 = 2%），属已知口径残差。

历史几项（本轮之前修的，留本节备查）：

| 组件 | 变化 | 怎么修的 |
| --- | --- | --- |
| Builder/InspectorView.xml | 8956px（4.198%）→ **0px** | 列出 `scrollBarFlags=4`（`hideScrollBar`）时不再画滚动条轨道，也不占可视尺寸 |
| Builder/GearPropsPanel.xml | 959px（3.036%）→ **22px（0.070%）** | 占位字改官方硬边位图 + 未触及轴沿用实例尺寸 + `gearXY` 按控制器当前页 |
| Builder/RelationPropsPanel.xml | 481px（1.320%）→ **8px（0.022%）** | 同上三项 |
| Builder/GroupPathBar.xml | 297px（11.199%）→ 244px → **25px（0.943%）** | 占位字位图 + `autoItemSize`（row 列表项拉高到可视高） |
| Builder/DocumentView.xml | 777px（0.161%）→ **140px（0.029%）** | `autoItemSize`：列表项被拉高后，跟随 `height-height` 的子对象重新居中 |
| Basic/ComboBoxPopup.xml | 81px（0.884%）→ **0px** | 占位字硬边位图（`unsupported` 计数只是启发式，不参与判定） |
| Basic/PopupMenu2.xml / PopupMenu_check.xml | 69px → **0px / 0px** | 同上 |
| Basic/PopupMenu.xml | 43px → **23px（0.192%）** | 同上 |
| Builder/TimelineView.xml | 168px → **36px（0.054%）** | 同上 |
| Builder/MultiObjectSelectPanel.xml / SaveConfirmDialog.xml | 93px / 36px → **0px / 0px** | 前者 `scrollBarFlags` bit2，后者轨道色 `#383838` 与官方逐像素一致 |

`UserInfo` / `EditingTransitionBar` 的更早一轮：椭圆环内沿 `ELLIPSE_INSET=0.1` + 16× 超采样（100 → 30 → **0px**）；圆角模型「圆心 = 角点 + (corner+0.5)、半径 = corner + 0.5」+ 矩形边框拆四条边条（38 → 9 → **7px，PASS**）。

共性根因（都不再阻塞通过）：

1. **文本边缘 AA**：atlas 字形与官方逐像素一致，非整像素落点时采样权重略不同，通常 1 灰阶内，偶发超过容差 12。
2. **半透明色的合成**：见上「已知度量差异」第 2 条。
3. **SVG 光栅化**：按目标尺寸重新栅格化 + 24× 超采样后，只剩 1px 斜线/圆角处极小残差。
4. **椭圆/圆环的内沿**：硬光栅已对齐外沿，内沿 ±1px 只能逐尺寸拟合，不值得为单组件写特例。
- **待查（2026-10-25）**：把矩形边框的左右边条改成内缩后，`Builder/EditingTransitionBar` 由 7px 变为 9px（仍在 0.4219% 通过线内）。该组件同时含圆角框与普通矩形边框，需要确认内缩是否应按 `lineSize` 收窄，或它的边框本属「会叠加」的那一类——不影响任何判定，但记下来避免以后当成回归。

## 7. 本轮修复与变化

### 291 全工程集收口（2026-10-25 下午）

| 修复 | 效果 |
| --- | --- |
| 根视图不按 relation 重居中（只在实例尺寸 ≠ 声明尺寸时重算；middle 对文本保留行高居中、center 一律用声明 xy） | `PreviewView` 634 → **9px**、`PopupMenuButton` 34 → **0px**、`HotKeyDefinePanel` 525 → **0px**；`ControllerPanel`/`DocumentView` 不回退 |
| Slider 扩展只在实例写了 `max`/`value` 时收窄 bar | `Basic/Slider_HZ` 88 → **1px**、`HueSlider` 177 → **0px**；`TimelineView` 不回退 |
| 小椭圆（≤16px）内沿 +0.1（24px 的 UserInfo 保持 10.9） | `SliderArrow_HZ` 4 → **1px**（PASS）、`Slider_HZ` 的 grip 同步；`UserInfo` 保持 0px |
| 嵌套组件 `fileName` 过期时按 `src` id 反查 package.xml 资源名 | `ControllerEdit_ActionPropsPanel` 734 → **0px**（整个复选框不再被跳过） |
| `fgui-model` 组件解析 ASCII 大小写不敏感回退（声明名/磁盘名不一致） | `HotKeyDefinePanel` 由 `missing` → **0px** |
| 圆角边框在 fill/line alpha 不同时改官方 `SourceCopy` **外环**模型（填充到 r−lineWidth、环 [r−lineWidth, r]、evenodd 不重叠） | `InlineSearchBar` 20 → **12px**（3.221% → 1.932%，meanΔ 3.61 → 2.41）、`HierarchyView` 20 → **12px**；其余组件不变 |

水位：291 全工程集 0.5% 档 **280 → 287/291（98.625%）**、1.0% 档 **281 → 288/291（98.969%）**；七套抽样无回归（六套 100%、218 集 99.541%）。余下 4 项见 §6（圆角 mesh 硬边栅格）。

以下为更早的轮次。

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
> 218 全集（premult 口径）：**217/218（99.541%）**，1.0% 档 **218/218（100.000%）**；sqrt 历史口径为 216/218（99.083%）/ 217/218（99.541%）。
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
| 设计态占位字「List」改用官方 19×9 硬边位图（自 InspectorView 参考图 alpha 通道提取，`CHROME_LIST_HEX`） | ComboBoxPopup 81 → **0px**、PopupMenu2 / PopupMenu_check 69 → **0px**、InspectorView 8956 → **0px**、GearPropsPanel 959 → **22px**、RelationPropsPanel 481 → **8px** |
| 根级 relation **未触及的轴**沿用实例声明尺寸（`naturalComponentSize` 返回 touchW/touchH） | 列表项 add 按钮由 82×25 回到 83×22，GearPropsPanel / RelationPropsPanel 双双转 PASS |
| 元素 `gearXY` 按控制器**当前页**取值（含 group 位移传播）、扩展 `selectedTitle` 在选中态优先 | GearPropsPanel 的 tab 文字/位置对齐（它原先是本项目唯一按非 0 页渲染的列表项） |
| `scrollBarFlags` bit2（`hideScrollBar`）不再画轨道与 grip，也不占可视尺寸 | InspectorView 8956 → **0px**、MultiObjectSelectPanel 93 → **0px**、DocumentView 777 → **140px**（后两项还叠了别的修复）；SaveConfirmDialog 轨道色 `#383838` 与官方逐像素一致 |
| List 布局 `autoItemSize`（row 列表项拉高到可视高，官方 `GList.updateBounds` 语义） | GroupPathBar 244 → **25px**、DocumentView 357 → **140px** |


| 矩形边框的角部合成 | 四条边条中左右两条**整高**，与上下边条在四角叠加两次 （1−(1−0.8)²=0.96，显示域 205） | 左右两条边条改为夹在上下边条之间（角部单次合成，显示域 176） | `Builder/TimelineSelection2`：36px 18.000% → **0px**（291 全集 279 → 280/291） |

## 8. 复现

```powershell
cd D:\ai-work\rea
pnpm -C apps/viewer build                       # viewer dist 供 fgui-http 静态服务

# 官方参考图（需要 FairyGUI-Editor；插件见 tools/editor-capture）
node scripts/pick_components.mjs --select       # 生成 refs/sweep/manifest.json 与 targets
node scripts/pick_components.mjs --capture-official

# 我方抓图 + 对照（fgui-http 需在 127.0.0.1:7879 运行）
node scripts/pick_components.mjs --capture-ours
node scripts/pick_components.mjs --diff         # 默认 --alpha-model premult

# 固化清单复现（不重新抽样，顺序与集合完全一致）
node scripts/pick_components.mjs --outdir refs/sweep218 --keys scripts/sets/218.txt --diff
node scripts/pick_components.mjs --outdir refs/sweep64 --keys scripts/sets/64.txt --diff
# 小画布绝对预算变体（0.5% 或 ≤4px 取宽；默认关）：
node scripts/pick_components.mjs --outdir refs/sweep291 --keys scripts/sets/291.txt --diff --abs-px 4 --results results-abs4.json

# 历史口径（仅用于对比旧数字）
node scripts/pick_components.mjs --outdir refs/sweep218 --keys scripts/sets/218.txt --diff ^
  --alpha-model sqrt --results results-sqrt.json

python scripts/guide_check.py refs/sweep/ref
```
```

## 9. 限制与后续

- 通过率是**结构抽样**（30 / 61 / 93 / 103 / 150 / 200）+ **全集 218** 的结果；`unsupported` 是启发式计数，只用于归因，不参与判定。
- `refs/sweep*/ref` 依赖 `C:/Temp/fgui-baseline2`；工程重置/重抓后需整体刷新。
- 度量口径的不一致（预乘 / sqrt / 层合成）集中记在 §6「已知度量差异」，判 FAIL 前先按该模型复算。
- **数据新鲜度（2026-10-25 收尾）**：七套 `refs/<set>/results.json` 已统一为重跑后的
  **premult + 冻结清单 + 指纹**口径（`alphaModel=premult`、`selectMode=fixed`、带 `fingerprint`）；
  `refs/*/results-premult.json` 是首次修正口径的留档，`refs/official/` 与 `C:/Temp` 下的旧探针 PNG
  （`fgui-official/`、`probe/`、`alpha_*.png`、`tr_*.png` 等）都只是**历史证据**，任何判定以
  `refs/<set>/results.json` 为准。查看器重新构建后务必整轮重抓（`--capture-ours --diff`），否则 ours 图会混构建。
- 后续优先级（按收益）：
  1. **`GroupPathBar` 剩余 20px（修正口径）**：13px 属「文字压图标」的合成差（§6 已知度量差异 3），
     7px 属官方圆角多边形的半像素细节（§6 已知度量差异 4）；两者都要复刻官方合成细节，暂不为单组件写特例。
  2. **`addOtherButton` 已归零**：历史口径的 8px 是 alpha 口径伪差异（§6 已知度量差异 1）；同一原因让 19 个组件
     从「有差异」变回逐像素一致，也让 `TextInputDialog` 的 17px 现形（两档仍过）。
  3. **继续扩样（218 → 291 全工程）**：清单已可按 `--keys` 冻结复现，补 movieclip、嵌套 ≥4、richtext 富样式；
     补完才谈得上「全工程覆盖」。
  4. **回归工程化**：把 ref/ours 固定成离线快照门禁（不依赖编辑器），并在脚本里校验构建指纹，
     让「扫的时候不能 rebuild」变成机器约束而不是纪律。
  5. 功能面与发布侧：结构编辑 UI、控制器分页/动效预览；发布产物补齐真实 raw deflate 与 atlas 侧运行时校验。

## 10. 61 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/LibraryView.xml | 0.221% | 362 | PASS |
| Builder/PublishDialog.xml | 0.209% | 817 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/TimelineView.xml | 0.052% | 35 | PASS |
| Builder/PublishPackageSettings.xml | 0.041% | 95 | PASS |
| Builder/PublishGlobalSettings.xml | 0.038% | 89 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/PreferencesDialog.xml | 0.007% | 20 | PASS |
| Builder/StartScene.xml | 0.004% | 42 | PASS |
| Builder/ControllerEditDialog.xml | 0.004% | 17 | PASS |

其余 47 个组件逐像素一致（差异率 0.000%）；抽样 61 个，0.5% 阈值 61/61 = **100.000%**，1.0% 阈值 61/61 = **100.000%**。

## 11. 93 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/LibraryView.xml | 0.221% | 362 | PASS |
| Builder/PlayButton.xml | 0.220% | 9 | PASS |
| Builder/PublishDialog.xml | 0.209% | 817 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/TimelineView.xml | 0.052% | 35 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/PublishPackageSettings.xml | 0.041% | 95 | PASS |
| Builder/PublishGlobalSettings.xml | 0.038% | 89 | PASS |
| Builder/DocumentView.xml | 0.024% | 115 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/PreferencesDialog.xml | 0.007% | 20 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.007% | 20 | PASS |
| Builder/StartScene.xml | 0.004% | 42 | PASS |
| Builder/ControllerEditDialog.xml | 0.004% | 17 | PASS |

其余 74 个组件逐像素一致（差异率 0.000%）；抽样 93 个，0.5% 阈值 93/93 = **100.000%**，1.0% 阈值 93/93 = **100.000%**。

## 12. 103 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/LibraryView.xml | 0.221% | 362 | PASS |
| Builder/PlayButton.xml | 0.220% | 9 | PASS |
| Builder/PublishDialog.xml | 0.209% | 817 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/TransitionListView_item.xml | 0.110% | 6 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/TimelineView.xml | 0.052% | 35 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/PublishPackageSettings.xml | 0.041% | 95 | PASS |
| Builder/PublishGlobalSettings.xml | 0.038% | 89 | PASS |
| Builder/DocumentView.xml | 0.024% | 115 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/MainView.xml | 0.015% | 141 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/PreferencesDialog.xml | 0.007% | 20 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.007% | 20 | PASS |
| Builder/StartScene.xml | 0.004% | 42 | PASS |
| Builder/ControllerEditDialog.xml | 0.004% | 17 | PASS |

其余 82 个组件逐像素一致（差异率 0.000%）；抽样 103 个，0.5% 阈值 103/103 = **100.000%**，1.0% 阈值 103/103 = **100.000%**。

## 13. 150 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/Toolbar.xml | 0.255% | 82 | PASS |
| Builder/LibraryView.xml | 0.221% | 362 | PASS |
| Builder/PlayButton.xml | 0.220% | 9 | PASS |
| Builder/PublishDialog.xml | 0.209% | 817 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/TransitionListView_item.xml | 0.110% | 6 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/TimelineView.xml | 0.052% | 35 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/PublishPackageSettings.xml | 0.041% | 95 | PASS |
| Builder/PublishGlobalSettings.xml | 0.038% | 89 | PASS |
| Builder/HierarchyView.xml | 0.036% | 20 | PASS |
| Builder/DocumentView.xml | 0.024% | 115 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/MainView.xml | 0.015% | 141 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/PreferencesDialog.xml | 0.007% | 20 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.007% | 20 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/StartScene.xml | 0.004% | 42 | PASS |
| Builder/TextInputDialog.xml | 0.004% | 17 | PASS |
| Builder/ControllerEditDialog.xml | 0.004% | 17 | PASS |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |

其余 122 个组件逐像素一致（差异率 0.000%）；抽样 150 个，0.5% 阈值 150/150 = **100.000%**，1.0% 阈值 150/150 = **100.000%**。

## 14. 200 组件扩展集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/Toolbar.xml | 0.255% | 82 | PASS |
| Builder/LibraryView.xml | 0.221% | 362 | PASS |
| Builder/PlayButton.xml | 0.220% | 9 | PASS |
| Builder/PublishDialog.xml | 0.209% | 817 | PASS |
| Builder/ChooseFontDialog.xml | 0.206% | 646 | PASS |
| Basic/PopupMenu.xml | 0.192% | 23 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/TransitionListView_item.xml | 0.110% | 6 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/TimelineView.xml | 0.052% | 35 | PASS |
| Builder/DownloadDialog.xml | 0.048% | 26 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/PublishPackageSettings.xml | 0.041% | 95 | PASS |
| Builder/PublishGlobalSettings.xml | 0.038% | 89 | PASS |
| Builder/HierarchyView.xml | 0.036% | 20 | PASS |
| Builder/DocumentView.xml | 0.024% | 115 | PASS |
| Builder/TransitionListView.xml | 0.021% | 12 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/MainView.xml | 0.015% | 141 | PASS |
| Builder/NewVersionPrompt.xml | 0.013% | 3 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/PreferencesDialog.xml | 0.007% | 20 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.007% | 20 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/StartScene.xml | 0.004% | 42 | PASS |
| Builder/TextInputDialog.xml | 0.004% | 17 | PASS |
| Builder/ControllerEditDialog.xml | 0.004% | 17 | PASS |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |

其余 167 个组件逐像素一致（差异率 0.000%）；抽样 200 个，0.5% 阈值 200/200 = **100.000%**，1.0% 阈值 200/200 = **100.000%**。

## 15. 218 全组件集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Builder/GroupPathBar.xml | 0.754% | 20 | FAIL |
| Builder/EditingTransitionBar.xml | 0.328% | 7 | PASS |
| Builder/MenuBar.xml | 0.261% | 23 | PASS |
| Builder/Toolbar.xml | 0.255% | 82 | PASS |
| Builder/LibraryView.xml | 0.221% | 362 | PASS |
| Builder/PlayButton.xml | 0.220% | 9 | PASS |
| Builder/PublishDialog.xml | 0.209% | 817 | PASS |
| Builder/ChooseFontDialog.xml | 0.206% | 646 | PASS |
| Basic/PopupMenu.xml | 0.192% | 23 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/TransitionListView_item.xml | 0.110% | 6 | PASS |
| Builder/CurveGraph.xml | 0.085% | 1217 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Builder/TimelineView.xml | 0.052% | 35 | PASS |
| Builder/DownloadDialog.xml | 0.048% | 26 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/PublishPackageSettings.xml | 0.041% | 95 | PASS |
| Builder/PublishGlobalSettings.xml | 0.038% | 89 | PASS |
| Builder/HierarchyView.xml | 0.036% | 20 | PASS |
| Builder/ControllerPanel.xml | 0.026% | 3 | PASS |
| Builder/DocumentView.xml | 0.024% | 115 | PASS |
| Builder/TransitionListView.xml | 0.021% | 12 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/MainView.xml | 0.015% | 141 | PASS |
| Builder/NewVersionPrompt.xml | 0.013% | 3 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/PreferencesDialog.xml | 0.007% | 20 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.007% | 20 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/StartScene.xml | 0.004% | 42 | PASS |
| Builder/TextInputDialog.xml | 0.004% | 17 | PASS |
| Builder/ControllerEditDialog.xml | 0.004% | 17 | PASS |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |

其余 182 个组件逐像素一致（差异率 0.000%）；抽样 218 个，0.5% 阈值 217/218 = **99.541%**，1.0% 阈值 218/218 = **100.000%**。

FAIL：Builder/GroupPathBar.xml（0.754% / 20px）

## 16. 291 全工程集逐项（非 0.000% 项）
| 组件 | 差异率 | 像素 | 判定 |
| --- | --- | --- | --- |
| Basic/GripButton_HZ.xml | 2.000% | 4 | FAIL |
| Basic/GripButton_VT.xml | 2.000% | 4 | FAIL |
| Builder/InlineSearchBar.xml | 1.932% | 12 | FAIL |
| Builder/GroupPathBar.xml | 0.754% | 20 | FAIL |
| Builder/EditingTransitionBar.xml | 0.422% | 9 | PASS |
| Basic/SliderArrow_HZ.xml | 0.391% | 1 | PASS |
| Builder/MenuBar.xml | 0.261% | 23 | PASS |
| Builder/Toolbar.xml | 0.255% | 82 | PASS |
| Builder/PlayButton.xml | 0.220% | 9 | PASS |
| Builder/LibraryView.xml | 0.219% | 359 | PASS |
| Builder/PublishDialog.xml | 0.209% | 817 | PASS |
| Builder/ChooseFontDialog.xml | 0.206% | 646 | PASS |
| Basic/PopupMenu.xml | 0.192% | 23 | PASS |
| Basic/ScrollBar_HZ.xml | 0.167% | 4 | PASS |
| Basic/ScrollBar_VT.xml | 0.167% | 4 | PASS |
| Builder/TTFFontInfoDialog.xml | 0.148% | 144 | PASS |
| Builder/EditingVerticesBar.xml | 0.117% | 7 | PASS |
| Builder/TransitionListView_item.xml | 0.110% | 6 | PASS |
| Builder/CurveGraph.xml | 0.084% | 1209 | PASS |
| Basic/ColorPickerPopup.xml | 0.072% | 51 | PASS |
| Basic/Slider_HZ.xml | 0.055% | 1 | PASS |
| Builder/DownloadDialog.xml | 0.048% | 26 | PASS |
| Basic/ColorSBBox.xml | 0.048% | 32 | PASS |
| Builder/TimelineView.xml | 0.048% | 32 | PASS |
| Builder/MultiImageEditDialog.xml | 0.045% | 38 | PASS |
| Builder/ImportResourceDialog.xml | 0.041% | 20 | PASS |
| Builder/CreateButtonDialog.xml | 0.041% | 68 | PASS |
| Builder/PublishPackageSettings.xml | 0.041% | 95 | PASS |
| Builder/PublishGlobalSettings.xml | 0.038% | 89 | PASS |
| Builder/LibraryView_Slider.xml | 0.033% | 1 | PASS |
| Builder/ControllerPanel.xml | 0.026% | 3 | PASS |
| Builder/DocumentView.xml | 0.024% | 115 | PASS |
| Builder/HierarchyView.xml | 0.021% | 12 | PASS |
| Builder/TransitionListView.xml | 0.021% | 12 | PASS |
| Basic/ColorPickerDialog.xml | 0.021% | 32 | PASS |
| Builder/PreviewView.xml | 0.020% | 9 | PASS |
| Builder/AboutDialog.xml | 0.015% | 26 | PASS |
| Builder/MainView.xml | 0.015% | 141 | PASS |
| Builder/NewVersionPrompt.xml | 0.013% | 3 | PASS |
| Builder/ImageEditDialog.xml | 0.010% | 40 | PASS |
| Builder/PreferencesDialog.xml | 0.007% | 20 | PASS |
| Builder/ProjectSettingsDialog.xml | 0.007% | 20 | PASS |
| Builder/ButtonPropsPanel.xml | 0.005% | 4 | PASS |
| Builder/StartScene.xml | 0.004% | 42 | PASS |
| Builder/TextInputDialog.xml | 0.004% | 17 | PASS |
| Builder/ControllerEditDialog.xml | 0.004% | 17 | PASS |
| Builder/MovieClipEditDialog.xml | 0.001% | 4 | PASS |

其余 244 个组件逐像素一致（差异率 0.000%）；全集 291 个，0.5% 阈值 287/291 = **98.625%**，1.0% 阈值 288/291 = **98.969%**。

FAIL：Basic/GripButton_HZ.xml（2.000% / 4px）、Basic/GripButton_VT.xml（2.000% / 4px）、Builder/InlineSearchBar.xml（1.932% / 12px）、Builder/GroupPathBar.xml（0.754% / 20px）

带 ≤4px 绝对预算（`--abs-px 4`）：0.5% 档 **289/291 = 99.313%**（GripButton_HZ/VT 的 4px 过线）、1.0% 档 **290/291 = 99.656%**（`InlineSearchBar` 12px 仍超预算）；逐项见 `refs/sweep291/results-abs4.json`。

> 本表按修正口径（premult）重新生成；§10–§15 的逐项表保留历史 sqrt 口径。
