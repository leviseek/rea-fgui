# P3 报告：验收尺子（发布对照 + 像素对照）

> 目标：在继续投入渲染之前，先造出"能证伪"的尺子。两把：**发布产物对照**（结构与像素数据）
> 与**截图对照**（渲染结果）。

## 一、发布产物对照（已通过）

新增 `crates/fgui-publish`：按官方运行时 `UIPackage.loadPackage` 的格式读 `*_fui.bytes`。

| 项 | 实现 |
| --- | --- |
| 二进制格式 | magic `FGUI`、大端、版本号、zlib 压缩标志、字符串索引表 |
| 索引块 | 依赖(0) / 资源项(1) / 图集切片(2) / 字符串表(4) / 自定义字符串(5) |
| 资源项 | 类型、id、name、file、宽高、九宫格、分支/高清变体 |

`publish-check` 把发布包与源工程逐项比对：

```
Basic:   v7 compressed=false 源资源=165 发布项=164 切片=87  错误=0 警告=14
Builder: v7 compressed=false 源资源=581 发布项=575 切片=367 错误=0 警告=141
合计错误：0
```

校验项：id 集合、资源类型、名称（忽略扩展名）、**图片像素宽高 vs 发布宽高**、**图集切片是否越界**。
454 个切片全部落在图集内，PNG 尺寸与发布元数据**零不一致**。

### 顺带确认的三件事

1. **SVG 在发布时被光栅化为 16×16**（源文件没有像素尺寸，不能按 PNG 比）→ 归为警告；
2. **`@2x` 是独立资源项**（有独立 id 和宽高），不是"高清变体"字段；
3. **图集本身是发布时合成的资源**（`atlas0`），源 `package.xml` 里没有，比对时不算多余项。

## 二、截图对照（工具就绪，参考图待补）

| 工具 | 作用 |
| --- | --- |
| `scripts/capture_stage.mjs` | CDP 驱动无头 Chrome，截 viewer 画布（支持 `--selector/--ready`，也用于截参考渲染） |
| `scripts/baseline.mjs` | 按组件清单批量抓图；给 `--refdir` 时自动逐张跑 imgdiff |
| `crates/fgui-imgdiff` | 两张 PNG 的像素差统计：差异比例、最大/平均通道差、差异包围盒、可选差异图 |

viewer 加了 `?flat=1`（去掉棋盘底，透明背景），保证抓图可比。

```bash
# 我方渲染
node scripts/baseline.mjs --components "Basic/Button.xml,Basic/WindowFrame.xml" --outdir refs/ours
# 对照官方截图（放 refs/official/，命名规则见该目录 README）
node scripts/baseline.mjs --components "Basic/Button.xml" --outdir refs/ours --refdir refs/official
```

## 三、参考渲染器尝试（失败，已定位原因）

试了官方 `fairygui-dom@1.0.0` 作为"独立参考渲染器"：

- ✅ 能直接加载发布后的 `*_fui.bytes`（把二进制命名成 `package.xml` 即可），组件创建成功（标题 `Basic/Button 85x25`）；
- ❌ **它完全没有图集支持**：DOM 里出现 `border-image-source: url("/pkgs/Basic/null")`，
  因为图集图片的 `file` 字段为空，运行时从未解析切片表。

代码里 grep 不到 `atlas/sprite` 任何实现 → 这条路不能当 oracle，不是配置问题。

**结论**：首轮基线只能来自官方编辑器的人工截图（`refs/official/`），
之后所有 diff 都是自动化的。这也意味着"渲染回归"必须要求截图样本纳入版本库。

## 四、这把尺子能测什么

| 能测 | 测不到 |
| --- | --- |
| 元素缺失/多余、层级顺序 | 字体渲染差异（需容差） |
| 位置/尺寸偏移、九宫格接缝 | 交互态（hover/pressed） |
| 颜色/透明度错误 | 动效中间帧 |
| 文本排版粗略偏差（包围盒级） | 亚像素级 hinting |

建议阈值：先跑 5–10 个代表性组件，用 `--tolerance 12 --max-ratio 0.005`；
若文本区域噪声大，对文本包围盒单独放宽或做掩码。

## 五、下一步

1. 你截 5–10 张官方截图放 `refs/official/`，跑一次 `baseline.mjs --refdir`，确定真实噪声水位；
2. 根据 diff 的包围盒定位渲染缺陷（九宫格/文本基线/图集取整），逐个修；
3. 尺子稳定后再上 PixiJS 重写渲染层与动效时间轴。


---

## 六、官方截图怎么来的（已跑通）

**关键发现**：`-batchmode` 是**专业版功能**（实测 `UserActionException: This feature is only avaliable in professional FairyGUI-Editor`），
`-script` 也不生效；但**把 `.fairy` 路径作为唯一参数**传给 exe（等价双击工程）能直接打开工程，
随后项目插件自动加载 —— 全程进程内，无 OS 输入合成。

`tools/editor-capture/`（插件）在工程打开后：建对象 → 挂 GRoot（移出可视区）→ 等 0.4s →
`FairyGUI.CaptureCamera` 渲染 → `EncodeToPNG` → 退出。

产出 `refs/official/` 6 张（Basic/Button、Checkbox、WindowFrame、ProgressBar、ComboBox，Builder/MainView）。

## 七、首轮 diff（真实缺陷）

```
Basic__Button       84.7% → 19.5%   （修掉 gearDisplay 后）
Basic__Checkbox     84.2%
Basic__WindowFrame  11.4%
Basic__ProgressBar   3.0%
Basic__ComboBox      2.5%
Builder__MainView   99.9%
```

已修：**渲染器忽略 `gearDisplay`** —— 按控制器选中页过滤后，Button 从「同时画出 up/down 两张底图」
变成只剩 up 一张，diff 84.7% → 19.5%。实现放在 `fgui-model`（`gear_hidden`），MCP/HTTP/渲染三处共用。

待查：Checkbox（疑似同一类控制器/子组件问题）、MainView（100% 但尺寸已一致，属整图偏移或整层缺失）、
文本度量（ProgressBar/ComboBox 的 2–3% 噪声主要在文字区域）。


## 八、第二轮（统一底色 + gearDisplay）

抓图两侧统一到同一个底色（viewer `?bg=202020`，imgdiff `--bg 202020`），避免"我方不透明、官方透明"的假差异：

```
Basic__Button       84.7% → 18.6%
Basic__Checkbox     84.2% → 13.8%
Basic__WindowFrame  11.4% → 11.1%
Basic__ProgressBar   3.0%
Basic__ComboBox      2.5%
Builder__MainView   99.9% →  9.4%
```

两处修复：
1. `gearDisplay` 过滤（`fgui-model::gear_hidden`，MCP/HTTP/渲染共用）；
2. 基线底色统一 + 抓图 100% 缩放（`?scale=1`）。

## 九、已知的尺子缺陷（必须修）

官方抓图对**部分组件的文字不渲染**：`Basic/Checkbox` 的 `title` 文本在官方截图里是空的
（opaque 像素仅 196，全是左侧 14×14 方框），而我们渲染出了 `Title`。
说明 `CaptureCamera` 对离屏/被遮挡对象只保证了图形层，动态字体网格没生成。

在这个缺陷修掉之前，**文本区域的 diff 不可信**（Button/Checkbox 剩余 13–19% 主要就是文字）。
修复方向：给抓图插件一个专用的隐藏 Stage（自带 UI 相机），或改用文档视图截图。


## 十、文字抓不出来：已排除的四种可能

`Basic/Checkbox` 的 `title` 在官方抓图里始终缺失（opaque 像素恒为 196，只有左侧 14×14 方框）。
依次验证并**排除**：

| 尝试 | 结果 |
| --- | --- |
| 抓图前额外渲一次做"字体预热" | 无变化 |
| 把对象放到 (0,0)（可见，不再藏到屏幕外） | 无变化 |
| 放到 GRoot 最底层（被编辑器 UI 遮挡） | 无变化 |
| 先 `App.docView:OpenDocument(url)` 打开文档再建对象（`ok=true`） | 无变化 |

结论：`CaptureCamera` 抓到的对象里，**动态字体的文字网格从未生成**（图形层正常）。
这更像是编辑器的字体渲染走的是文档视图自己的渲染路径，而不是运行时对象路径。

### 可选的三条出路

1. **TestView 抓屏**：`App.testView:Start()` 会以完整渲染显示当前组件（含文字），
   配合进程内 `ScreenCapture.CaptureScreenshot`，再按舞台矩形裁切；需要先关网格/辅助线。
2. **文档视图裁切**：已打开的文档本身渲染正确，取文档画布屏幕矩形后裁切窗口截图。
3. **专用隐藏 Stage**：给抓图对象单独建一个带 UI 相机的 Stage（FGUI 支持多 Stage，但编辑器内可能有冲突，需验证）。

在选定方案前，**文本区域的像素对比不作为验收依据**；图形区（图片/九宫格/底色）的对比仍然有效。


## 十一、文字终于抓到了（根因 + 修法）

前一轮的结论"抓不到文字"是对的，但**根因不是字体预热**，而是**抓错了对象**：
`UIPackage.CreateObject` 出来的运行时对象走的是运行时渲染路径，动态字体网格不生成；
编辑器真正渲染的是**文档的 `doc.content`**。

改法：`docView:OpenDocument("ui://" + pkgId + itemId)` → `FindDocument` → 抓 `doc.content.displayObject`。
（注意 `FPackageItem:GetURL()` 对目录里的组件返回**路径式 URL**，`FindDocument` 找不到；
用 `ui://<包id><资源id>` 才行；另外 `find_item` 必须过滤 `type == "component"`，否则会匹配到同名文件夹。）

两侧都有文字后，数字反而上升——这说明之前的 18%/13% 是"我方有字 vs 官方没字"的假低：

```
Basic__Button       18.6% → 32.6%
Basic__Checkbox     13.8% → 19.7%
Basic__ComboBox      2.5% →  6.8%
Basic__WindowFrame  11.1% → 13.5%
Basic__ProgressBar   3.0%
Builder__MainView    9.4% →  9.8%
```

现在的差异才是**真实渲染差异**，下一步按区域拆：文字度量（字体/行高/字重）与图形（九宫格取整）。


## 十二、热力图定位 + 两个新发现

`imgdiff --grid 8` 把差异按 8×8 网格排序，直接指出脏在哪：

| 组件 | 最脏的格子 | 判断 |
| --- | --- | --- |
| Button | 左列 93%、文字行 65–68% | 文字 + 左边缘 |
| Checkbox | 右侧 3–4 列 60–100% | 文字 |
| WindowFrame | **第 0 行全部 60%** | 九宫格上边框 |

### 发现 1：九宫格参数在 package.xml，不在元素上

`package.xml` 里图片资源带 `scale="9grid" scale9grid="18,36,345,205"`，
而我们的 `ResourceInfo` 只保留了 id/name/kind/path/exported —— **9 宫格信息在模型层就丢了**，
渲染层只能整图拉伸。这正是 WindowFrame 顶边整条差异的来源。

### 发现 2：基线工程必须是干净的

Button 的 32.6% 里有很大一部分是**我们自己的测试改动**：
`text="UI-已保存-…"`（超长，被裁切）和 `alpha="0.5"`（早期 smoke 测试写的）。
恢复成 `text="确定"`、删掉测试插入的 `graph` 后，diff 回落到 18.2%。

教训：**基线用的工程副本要纳入版本管理或每次从源重置**，否则测的是自己的脏数据。

## 十三、本轮改动

- `imgdiff --grid N`：差异热力网格（定位到具体区域）；
- `imgdiff --bg`：两侧合成到同一底色；
- Stage：`?zoom=N`（放大排查）、`?trace=1`（输出绘制清单）、文本按元素矩形裁剪；
- 抓图插件改用 `doc.content`（含文字）；
- 新增 `scripts/png_probe.py`（逐像素对比）。

当前：Button 18.2% / Checkbox 19.7% / WindowFrame 13.5% / ProgressBar 3.0% / ComboBox 6.8% / MainView 9.8%。


## 十四、可重置基线工程（第 3 步）

新增 `scripts/baseline_project.mjs`：

```bash
node scripts/baseline_project.mjs --source <FGUI 工程> --dest C:/Temp/fgui-baseline
node scripts/baseline_project.mjs --dest C:/Temp/fgui-baseline --verify   # 查是否有手改漂移
```

- 每次**删库重建**副本（跳过 `.objs/.git/node_modules`），并装入 `tools/editor-capture` 插件；
- 写 `.baseline-manifest.json`（assets + settings 全量 sha256，762 个文件）；
- 基线抓图与渲染对照都指向这个副本，`--verify` 能立刻发现"工程被测试改脏"。

## 十五、九宫格透传（第 1 步）

问题：`scale9grid` 只存在于 `package.xml`，模型层丢了，渲染只能整图拉伸。

改法：
1. `ResourceInfo` 增加 `scale` / `scale9`；
2. 新增 `Project::component_json`，给每个 image 元素补 `nine: {scale, grid}`（跨包 `pkg` 也解析）；
3. MCP `fgui_read` 与 HTTP `/api/component` 统一走它；
4. Stage 用 `nine.grid` 做九宫格切片。

效果：WindowFrame 13.5% → 11.8%。

### 剩下的 2px 之谜

逐像素看顶部：

```
官方: y0 44  y1 235  y2 0    y3 234
我方: y0 21  y1 11   y2 35   y3 235
```

我方第 3 行 == 官方第 1 行 → **整体下移约 2px**。该图片元素是 `xy="-4,-4" size="359,149"`（比组件 353×142 大 6/7px），
偏移量与九宫格上边（36px）都在，怀疑是编辑器对"超出组件矩形的装饰边"有额外锚定/裁切规则，
下一步用固定色块做单变量实验（改 xy、改 size、去掉 9grid）逐项确认。

---

## 十六、文字行框模型落地（第 4 步）

### 模型

以 FairyGUI Unity 运行时源码为准（`TextField.cs`、`DynamicFont.cs`），行框不是 `5/3 × fontSize`：

| 项 | 规则 |
| --- | --- |
| 文本框内边距 | `GUTTER_X = GUTTER_Y = 2`；可用区 `[x+2, x+w-4]` |
| 动态字体行高 | `lineH = round(1.25 × fontSize)`（`Mathf.RoundToInt` 银行家舍入，10px 的 12.5 取 12） |
| 单行文本总高 | `textH = lineH + 4` |
| 垂直偏移 | top=0；middle=`trunc((h-textH)/2)`；bottom=`h-textH`（负值取 0） |
| 绘制 y | `y + vOff + round(0.2727 × fontSize + 1.27)`（`textBaseline='top'`） |
| 水平 | 左 `x+2`、右 `x+w-2`、居中不变 |

原交接里的 `round(fontSize × 5/3)` 只按 top 拟合：f=12 得到 20，但真实行高是 15、文本总高 19；
用它算 middle/bottom 会差 1–5px。改为 1.25f 后，17 个变体（10/12/16/20/32 号 × top/middle/bottom，
外加 12px 居中/右对齐）的 ink bbox `dy` **全部为 0**。

### 官方进程内度量（直接证据）

REA 对编辑器安装目录的静态分析（`rea analyze`）识别出 `StreamingAssets/Scripts/Puerts/editor.d.ts`
（1.38MB 官方 API 声明），其中 `FairyGUI.TextField` 暴露 `textWidth / textHeight / lines`；
据此让抓图插件在截图前直接读取这些值，写入 `C:/Temp/fgui-text-metrics.log`。实测：

| fontSize | line.h | textHeight | top line.y | middle line.y | bottom line.y | baseline |
| --- | --- | --- | --- | --- | --- | --- |
| 10 | 12 | 16 | 2 | 14 | 26 | 10 |
| 12 | 15 | 19 | 2 | 12 | 23 | 12 |
| 16 | 20 | 24 | 2 | 10 | 18 | 16 |
| 20 | 25 | 29 | 2 | 7 | 13 | 20 |
| 32 | 40 | 44 | 2 | 10 | 18 | 32 |

`line.h = round(1.25f)`（10px 的 12.5 取 12，银行家舍入）、`textHeight = line.h + 4`、
`line.y = 2 + vOff` 全部对上；这是比截图更硬的证据，也解释了为什么 `5/3` 模型在 bottom 上差 1px。

### 主基线变化

历史口径（设计态装饰筛选后、atlas 接入前）：

```
Basic__Button        14.1% →  8.1%
Basic__Checkbox      12.9% → 10.7%
Basic__WindowFrame    1.1% →  0.0%
Basic__ProgressBar    0.0% →  0.0%
Basic__ComboBox       4.3% →  0.0%
Builder__MainView     1.9% →  0.5%
```

**当前口径（默认 glyph atlas + 自动 pre-multiplied alpha 校正，2026-10-24）**：

```
Basic__Button        0.000%
Basic__Checkbox      0.000%
Basic__WindowFrame   0.000%
Basic__ProgressBar   0.000%
Basic__ComboBox      0.000%
Builder__MainView    0.497%（阈值内）
```

六组件全部通过；Button 不需要线性空间文字合成，原因见 §十九。

### 复现

见 HANDOFF §5 的「文字行框夹具」段。旧 `Probe__Text*` 截图是早期夹具遗留，`text_metrics.py`
默认只量当前 `Probe__S*` 集合。

---

## 十七、9grid 解析 bug 与官方参考图的 graph 设计占位

### 9grid 其实从未生效

`Stage.vue` 的 `size()` 只返回 `[w, h]` 两个值，但 `drawNineSlice()` 用
`const [gx, gy, gw, gh] = size(box)` 解构四个值 → `gw/gh` 恒为 `undefined`，条件
`!gw || !gh` 永远成立，所有 9grid 图片都走了「整图拉伸」的 fallback。

修复：新增 `size4()` 专门解析 4 元组；同时补上 9grid 绘制漏掉的 `ctx.translate(x, y)`
（此前超界图片 `xy="-4,-4"` 会被画到 `0,0`）。效果：

```
Basic__WindowFrame  11.8% → 3.7%
Basic__ProgressBar   3.0% → 0.0%（逐像素完全一致）
```

ProgressBar 的 0.000% 说明：在同一组官方图/同一截图管线下，渲染管线本身可以做到逐像素一致；
之前的 3% 不是「噪声底」，是 9grid 没生效。

### 非显示元素被画成虚线占位框

`component_json` 的 `elements` 里包含 `relation`、`gearDisplay`、`gearColor` 等结构元数据；
viewer 的 `default` 分支把它们当成未知组件，在 `(0,0)` 画了 `20×20` 虚线框，污染所有组件左上角。
修复：`relation` / `gear*` 直接跳过。Button/Checkbox 的左边缘差异因此下降。

### 其他修复

- `text`/`graph` 之外的 `component` 现在递归加载并渲染子组件（带循环栈 + JSON 缓存）；
  MainView 9.77% → 2.185%（`--canvas-data` 直接取 canvas，去掉了 page 截图里 viewer 侧栏的叠影；
  8.80% 那版是 page 截图污染）。后续 §十八 清理设计态装饰、并修 toolbar 嵌套语义后到 0.509%；
- SVG 元素没有 `size` 时，用 `package.xml` 的 `width/height`（如 ComboBox 箭头 12×12），
  不再用 SVG 的 128×128 固有尺寸；ComboBox 6.3% → 4.3%。
- 渲染加串行队列 + 渲染序号，避免组件切换时两次异步 `render()` 叠画。

### 官方参考图里的 graph 设计占位（已清理）

官方 `doc.content` 抓图里的虚线框和「Graph」标签**不是编辑器 UI chrome**，而是编辑器对
`<graph type="empty">`（无填充、无描边）的设计视图占位。运行时这种 graph 不产生任何像素。

抓图插件现在在截图前遍历 `doc.content`，把 `type=empty` / 无 fill / 无 line 的 `FGraph`
**从显示列表移除**（保存父节点与索引），截完立刻按原位置放回。这样参考图等价于运行时渲染，
同时保留 `ComboBox` 等 `type=rect` 的真实图形。效果：

```
Basic__WindowFrame    3.7% → 1.077%（两个空 graph 的虚线框/标签消失）
Builder__MainView     2.2% → 1.876%（holder 空 graph 消失）
Basic__Button / Checkbox / ComboBox  不变（本来就没有空 graph）
```

Button 顶部/底部的边框是 9grid 图片本身，不是虚线；此前把它当成 chrome 是误判。
WindowFrame 加上设计态装饰筛选后已到 0.000%。

**MainView 参考图不是“不完整”的**：清理 graph 后官方图就是 1200×800 透明主体 + 顶部 toolbar +
左下 `text` 占位。随后本轮又补了设计态装饰筛选（见 §十八），并修完 toolbar 的嵌套组件语义；
MainView 从 1.876% 降到 0.509%。剩余差异是官方抓图把隐藏的 `logItem` 也抓进来产生的鬼影
（左下 `text`）以及 toolbar 图标的 AA，不是大块语义缺失。后续已在 §二十 把这段残差降到 0.040%
（隐藏对象 + relation/controller/flat 占位修复）。

### 当前结论

- 渲染层已修掉五类真实缺陷：9grid 未切片、非显示元素占位框、9grid 忽略 xy、空 graph 设计占位、
  设计态描边 Shape 混入参考图。
- 文字行框 17/17 `dy=0`；ProgressBar/WindowFrame/ComboBox 0.000%；Button 8.1%、Checkbox 10.7%
  只剩文字光栅化；MainView 0.509%（本节为历史水位；Button/Checkbox 与 MainView 的最终归因
  与修复见 §十九/§二十）。
- 字形级实测见 [p3-text-rasterization.md](p3-text-rasterization.md)：Canvas 差 38–56%，
  FreeType 候选 33–48%；下一步做 FreeType glyph atlas，而不是先重写 WebGPU 渲染器。
- **官方 glyph atlas 原型已验证**：Probe S12 的 L/M/C/R/B 五个变体全部 0.000%
  （[p3-glyph-atlas-prototype.md](p3-glyph-atlas-prototype.md)），证明文字逐像素一致可以不换 WebGPU。

---

## 十八、设计态装饰筛选规则

官方 `doc.content` 是**编辑器设计视图**，除真实控件外还带两类只属于设计期的装饰：

1. **空 graph 占位**：`<graph type="empty">`（或既无可见 fill、也无 `lineSize>0` 描边）在运行时
   不产生像素；设计视图却给它画虚线框 + 「Graph」标签。处理：截图前把该 `FGraph` 的
   `displayObject` 从父容器移除（记下 parent/index），截完按原位置放回。
2. **包装容器里的描边 Shape**：编辑器为每个可编辑对象套 `FairyEditor.FDisplayObject`，
   其第 0 个子节点是内容；`index >= 1` 的 `FairyGUI.Shape` 是设计态描边。
   处理：只隐藏 index ≥ 1 的 Shape，`index 0` 绝对不能动——运行时 graph 本身就是 Shape。

**反例（必须记住）**：如果无脑隐藏所有 `FairyGUI.Shape`，`ComboBox` 的真实 rect graph 也会被
藏掉，diff 从 4.30% 直接飙到 **99.30%**。所以第 0 个子节点必须保留。

`shoot()` 的正确顺序：

```text
hide_blank_graphs → hide_deco_shapes → CaptureCamera.Capture
→ 先 restore_deco_shapes，再 restore_graphs（两步都包 pcall）
```

**死路**：试过清 `FGraph.auxline1` / `auxline2`（编辑器辅助导引线属性），抓图逐像素不变，
不要在这条路上继续花时间；必须从显示列表移除/隐藏对象本身。

重置基线并重抓后（`scripts/baseline_project.mjs` + 插件抓图），设计态装饰计数：

```
deco shapes hidden: WindowFrame 1 / ComboBox 1 / Button 1 / Checkbox 1 / ProgressBar 0
```

注意：本仓库已把两个空 graph 的 displayObject 移除，因此 WindowFrame 的「空 graph 占位」
为 2（`dragArea`、`contentArea`）；`deco shapes` 计数是另一条独立规则，不要求等于旧任务单的 3。

六张参考图的防回归断言：`scripts/guide_check.py` 扫描 12px 周期虚线（2–5px 实 / 5–9px 空），
`baseline.mjs --refdir` 开头会先跑它；当前 28 张参考图检出 **0 条**。

**下一步两条主线**：

- 文字残差 → **官方 glyph atlas**（已验证 0.000%，见 `docs/p3-glyph-atlas-prototype.md`）；
  下一步是生产接入（按字号/字重加载 atlas、缺字回退）。
- MainView 残差 → **嵌套组件语义**已在本仓库接入（跨包 `pkg` id→name、extension 配对、
  relation 布局、loader 原生尺寸、`ui://` 解析）；剩余残差来自官方抓图把隐藏的 `logItem`
  画出来 + viewer 的 relation/controller/flat 占位语义，已在 §二十 修复到 0.040%。

## 十九、官方抓图的 alpha 语义与 Button 3.671% 的归因纠正（2026-10-24）

**结论先行**：Button 的 3.671% 是旧 oracle 的**假残差**，不是渲染误差；真正需要修的是
`glyph_bake.py` 把「alpha=coverage²」当成了覆盖率。CJK AA、1px 水平偏移、亚像素相位
三种归因都被像素数据否定。

### 19.1 抓图语义（实测模型）

`FairyGUI.CaptureCamera` 把 `displayObject` 渲到一张 RT 再 `ReadPixels`，RT 里是
**sRGB 空间的 straight-alpha 合成**：RGB 已按源 alpha 预乘，alpha 通道也被乘了一次，
所以 alpha 是 coverage²（透明底）或 `1-a+a²`（不透明底），不是覆盖率本身。

| 证据 | 模型 | 残差 |
|---|---|---|
| `Basic__Button` 文字区 202 个半透明像素 | `rgb = 69 + 120a`，`alpha = 1 - a + a²` | 最大 1/255 |
| `Basic__Checkbox` 透明底文字 | `rgb = 189a`，`alpha = a²` | 逐像素吻合 |
| `Glyph__Grid12` 透明底整格 | `rgb = 255·sqrt(alpha)` | mean 0.38 / max 4 |

例：Button row7 x30 官方 `(108, a=199)` → `a=(108-69)/120=0.325`，`1-a+a²=0.781`（预测 199）。
因此 **alpha 不是覆盖率**，`s2l(rgb)/alpha` 的“线性预乘除 alpha”会把不透明底文字边缘
错误提亮 30+ 灰阶——这就是 3.671% 的全部来源。

### 19.2 正确口径

```
cov   = sqrt(alpha)                 // 覆盖率（透明底 a²、不透明底 1-a+a² 都适用）
shown = rgb + bg·(1 - cov)          // 参考图合成到 202020 后的显示色
```

`imgdiff` 新增 `--capture-straight`（`--premultiplied-linear` 保留为别名），
`scripts/baseline.mjs` 默认传该参数。

### 19.3 真实渲染缺陷与修复

- `glyph_bake.py` 对透明抓图直接取 alpha 当 mask → **字模覆盖率被平方**，文字边缘变细：
  `确` 最左列真实 coverage 0.106 被烘成 0.011，最右淡列 0.092→0.0085 被 `ink_bbox`
  阈值 0.02 丢弃，`确` 的 w 只有 11；
- 改为透明抓图 `sqrt(alpha)` 后重烘 12/16 正常+bold 四套 atlas：`确` = w12 h12
  bearingY=1 advance=12（与官方 ink bbox 吻合）；
- 用 `sqrt(alpha)` 后的 Grid12 与官方 Button 的「确」逐列覆盖率和完全一致
  （列和 `[1.1,6.5,6.6,4.6,4.9,7.9,5.8,6.1,8.0,5.0,8.5,0.7]`，w=12）→ **没有相位/偏移差异**。
  旧报告里的“官方 ink bbox x0 比我们少 1px”是平方 mask 丢淡列 + 旧 oracle 提亮叠加出来的假象。

### 19.4 校正后六组件

```
Basic/Button        0.000%  PASS
Basic/Checkbox      0.000%  PASS
Basic/WindowFrame   0.000%  PASS
Basic/ProgressBar   0.000%  PASS
Basic/ComboBox      0.000%  PASS
Builder/MainView    0.040%  PASS（见 §二十）
```

17 个 Probe 文字夹具 ink bbox **dy 全部为 0**；12/16 变体 0.000%。10/20/32 变体
（S10*/S20*/S32*，1.9%/2.6%/3.4%）没有对应 atlas，仍走 `fillText` 回退——属于
atlas 覆盖矩阵待补项，不是本次回归。

## 二十、MainView 0.497% → 0.040%（oracle 与 viewer 语义，2026-10-24）

### 20.1 oracle：抓图前隐藏 visible=false 对象

`tools/editor-capture/main.lua` 新增 `hide_hidden_objects`：递归组件子树，把
`displayObject.visible == false` 的节点从父节点摘除，抓完按父/索引恢复（均 pcall）。
实测隐藏：`WindowFrame` 2 个（dragArea/contentArea，此前已被 blank graph 规则移除）、
`Builder/MainView` 3 个（holder graph 已作 blank graph 移除 + **logItem** + **newVersionPrompt**），
其余组件 0。`refs/official/Builder__MainView.png` 重抓后参考图不再出现隐藏对象。

### 20.2 viewer：补齐三条语义

1. **relation 目标=父容器按增量**：原实现把 `width-width` 直接令 `w=tw`，把
   `right-right`/`bottom-bottom` 算错。正确为
   `w = ow + (tw-cw)`、`h = oh + (th-ch)`、`x = tw-cw+ox`、`y = th-ch+oy`
   （`cx`/`cy` 为父容器设计尺寸）。修复后 menuBar 的 2px 分隔线回到 y=20，
   UserInfo 圆环 24×24 不再被拉伸。
2. **实例 controller 覆盖**：实例上的 `controller="c1,0"` 会把子组件内部控制器设到指定页；
   现在 `parseControllerOverrides()` 合并进 `prepareChild` 的 selected 表。MainView 的
   `userInfo controller="c1,0"` 由此选到 community.svg（官方参考图头像），而不是
   professional.svg（UserInfo.xml 自带 `selected="1"`）。
3. **flat 抓图不画设计态占位**：`?flat=1` 时缺失资源虚线框、未知组件占位框、`list` 分支
   都不再落墨（只记 `data-unsupported` 计数），`list` 走空实现。消除了 menuBar 里
   y=1 / y=20 两条整行虚线。

### 20.3 剩余 0.040%

383 个像素/0.040%：toolbar 图标边缘 AA（x 272–851 共 10 余处，单处 ≤90 px）与
UserInfo 头像圆环亚像素（1–2 灰阶）。都不再是语义错误，留作已知亚像素残差。

## 二十一、扩样到 30 个组件：通过率与剩余归因（2026-10-24）

6 个基准只覆盖最简单的渲染路径，不能代表 `list`/`loader`/`richtext`/多控制器/深嵌套。
`scripts/pick_components.mjs` 从工程 291 个组件按 8 个结构桶各抽 4 个（seed 固定），
由官方编辑器一次抓图、viewer 抓图后用 `imgdiff --capture-straight` 对照，得到：

| 阈值 | 通过 | 通过率 |
| --- | --- | --- |
| 0.5% | 7 / 30 | 23.333% |
| 1.0% | 10 / 30 | 33.333% |

完整逐项表、桶覆盖、最差 10 与复现命令见 [p3-sweep-report.md](p3-sweep-report.md)。
本轮为扩样顺带修的五处（都已在 `Stage.vue` / `guide_check.py` 落地）：

1. **group 可见性**：成员引用可能是组 id（`n147_lry0`）而不是组名，组还可嵌套；
   `computeGearHidden` 用 `name/id/attrs.id` 三键匹配 + 父组隐藏向子组不动点传播；
2. **根层统一 `prepareChild`**：根组件自身的扩展实例（如 NumericInput 的 `<Label title>`）、
   实例 controller 覆盖与关系布局不再被绕过；
3. **缺 `autoSize` 的旧文本框**：官方编辑器打开时会按文本自动尺寸（`textW×textH`）重设，
   仅内存态；复刻后 TextButton 22.865% → **0.000%**（居中 pen 5→4），全工程 65 个非空旧文本框受益；
4. **实例扩展覆盖嵌套组件默认扩展**：`name=title/icon` 的子对象优先用外层扩展，
   RelationTypePopup 9.453% → 5.418%（标题恢复，剩余是兄弟 target 关系）；
5. **多行文本**：按 `\n` 分行、`lineH` 步进、`vOff` 用整体高度、逐行按 align 调整 pen；
   CreateScrollBarDialog 的 6 行说明文字恢复。

同时修掉 `guide_check` 的误报：10px 帮助文本的 `lineH=12` 会让字形笔画列呈「12px 周期」，
旧判据把它当编辑器虚线；现在额外要求 on 段颜色/alpha 恒定（1px overlay 才满足），
`refs/official` 28 张与 `refs/sweep/ref` 30 张参考图均 0 条导引。

剩余失败集中在能力缺口而非排版：`list`/`loader`/`richtext`/`movieclips` 及 items 模板
（15 项的首要标签）、兄弟 target 关系（RelationTypePopup 系列）、10/20/32 glyph atlas
（S10/S20/S32 回退 1.9%/2.6%/3.4%）、九宫/图标 1px 细节。

