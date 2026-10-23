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

```
Basic__Button       15.9% → 14.1%
Basic__Checkbox     19.7% → 12.9%
Basic__WindowFrame  11.8% →  1.1%（清理空 graph 设计占位后）
Basic__ProgressBar   3.0% →  0.0%   （逐像素完全一致）
Basic__ComboBox      6.8% →  4.3%
Builder__MainView    9.8% →  1.9%   （清理 holder 空 graph；toolbar 嵌套渲染仍未对齐，见 §十七）
```

Checkbox 的拉丁标题 ink bbox 已与官方完全一致，剩余差异是左侧勾选框的九宫格边缘。
Button 的剩余差异主要不是位置：CJK「确定」官方 ink 宽 23、我方 25，属 Canvas 与 Unity 的 CJK
字形光栅化/字体回退差异；文字行框位置已对齐（dy=0）。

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
  8.80% 那版是 page 截图污染），但官方 MainView 参考图本身只有顶部一条不透明，绝大多数区域透明，
  说明 `doc.content` 抓图对多控制器/嵌套组件并不完整，MainView 的 diff 暂不作为质量指标。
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
WindowFrame 剩下的 1.1% 主要是图片边缘和 1px 边框 AA。

**MainView 参考图也不再是“不完整”的**：清理后官方图就是 1200×800 透明主体 + 顶部 toolbar +
左下 `text` 占位。viewer 目前把 toolbar 的嵌套组件渲染成文字/SVG 占位，且整图填了背景色；
1.876% 是 `imgdiff --bg 202020` 把官方透明区域合成成同色后得到的，不能当质量指标。
下一步应先修 toolbar 的嵌套组件与图标渲染，而不是追 MainView 的 diff。

### 当前结论

- 渲染层已修掉四类真实缺陷：9grid 未切片、非显示元素占位框、9grid 忽略 xy、空 graph 设计占位混入参考图。
- 文字行框 17/17 `dy=0`；ProgressBar 0.000%；WindowFrame 1.077%。
- Button/Checkbox 的剩余差异主要是字体光栅化；ComboBox 剩余是箭头 AA；
  MainView 受 toolbar 嵌套渲染影响，暂不追像素。
- 字形级实测见 [p3-text-rasterization.md](p3-text-rasterization.md)：Canvas 差 38–56%，
  FreeType 候选 33–48%；下一步做 FreeType glyph atlas，而不是先重写 WebGPU 渲染器。
- **官方 glyph atlas 原型已验证**：Probe S12 的 L/M/C/R/B 五个变体全部 0.000%
  （[p3-glyph-atlas-prototype.md](p3-glyph-atlas-prototype.md)），证明文字逐像素一致可以不换 WebGPU。
