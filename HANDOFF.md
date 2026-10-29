# 交接说明（HANDOFF）

> 目的：把「用 Rust + Vue 3 重写 FairyGUI 编辑器」的进行中工作交给下一位 agent（DSH）。
> 本文件只讲**现状、结论、坑、下一步**；细节在各 `docs/*.md` 与本文件末尾的命令清单。
> **进度/门禁读数/剩余边界的唯一事实源是 [docs/STATUS.md](docs/STATUS.md)（2026-10-30）；本文若与它冲突，以 STATUS 为准。**

## 0. 一句话现状

内核（Rust）已能无损读写 FGUI 工程、能被 agent 通过 MCP 操作、能在浏览器里预览并**回写**；
「像素对齐官方渲染」的度量体系已经建好：修正 alpha 口径（`premult`）下七套结构抽样 **30/61/93/103/150/200 六套两档 100%、218 全集 217/218（99.541%）@0.5%、218/218（100%）@1%**；**291 全工程集（不做抽样）0.5% 与 1.0% 两档都是 291/291 = 100.000%**（251 个逐像素一致；非零项最大 `GroupPathBar` 13px / 0.490%）。此前四项硬边栅格 FAIL 由**官方 RoundedRectMesh 软件光栅器**解决：`InlineSearchBar` 20 → 0、`GripButton_HZ/VT` 4 → 0、`ScrollBar_HZ/VT` 4 → 0、`GroupPathBar` 20 → 13px（PASS），细则见 [p3-sweep-report.md §6·已知度量差异 4](docs/p3-sweep-report.md)。小画布绝对预算（`--abs-px 4`）保留为旁路口径，291 同值 291/291。七套结果文件带 `fingerprint`（git rev + 前端/后端源码指纹）与冻结清单（`scripts/sets/*.txt`，`--keys` 复现同一批组件），脚本会在跑扫前校验收 entry 是否与结果一致（[p3-sweep-report.md §8/§9](docs/p3-sweep-report.md)）。

## 1. 仓库地图

```
crates/
  fgui-xml/        FGUI 工程 XML 保真解析 / 原样写回 / 规范化（P0）
  fgui-model/      工程模型：包/资源、组件、校验、引用、事务化编辑、结构编辑、gear 过滤、九宫格透传
  fgui-mcp/        rmcp stdio MCP server（14 个工具）
  fgui-http/       只读 API + 静态站点 + POST /api/set（给 Vue 用）
  fgui-publish/    发布包 *_fui.bytes 解析 + 与源工程对照（publish-check）
  fgui-imgdiff/    PNG 像素对照（--bg / --grid 热力图）
  plugin-host/     mlua 插件宿主（证明官方 Lua 插件可复用）
apps/viewer/       Vite 8 + Vue 3.5：包/组件/元素/属性/画布/写入
tools/editor-capture/  官方编辑器抓图插件（Lua）；另有 editor-runtime-oracle（TestView 运行时抓图）
                       与 editor-runtime-probe（运行时树/相机/像素进程内取证）
scripts/           基线、抓图、对照、Probe 工具
docs/              P0~P3 报告（先读 p3-baseline-report.md）
refs/official/     官方渲染黄金截图（含 Probe__S* 文字度量夹具）
```

## 2. 已验收的结果

| 阶段 | 结论 | 证据 |
| --- | --- | --- |
| P0 | 590 个真实 XML 解析→写回**字节一致**；官方 HelloWorld Lua 插件零改动跑通 | `docs/p0-report.md` |
| P1 | MCP 8 工具，读/改/批量/校验/结构编辑；事务回滚；0.3s 全流程 | `docs/p1-report.md` |
| P2 | **原口径已完成（2026-10-29）**：画布选中/框选、拖拽+吸附、resize、结构编辑、新增文本/图形/图片/组件、进入子组件、撤销/重做栈（§5.8–§5.16）；五界面全流程验收通过——官方编辑器重开 5/5、像素 5/5 过 0.5%（§5.17） | `docs/p2.md` |
| P3 | 发布包对照 **0 错误**（454 切片全部在界内）；官方 glyph atlas 默认接入 + 抓图 alpha 语义校正后 6 基准组件全部 **0.000%**；七套结构抽样 **30 → 30/30、61 → 61/61、93 → 93/93、103 → 103/103、150 → 150/150**（五套两档 100%）、**200 → 200/200（100%）两档**、**218 全集 → 217/218（99.541%）@0.5%、218/218（100%）@1%**、**291 全工程集 → 291/291（100.000%）@0.5% 与 @1%**（修正口径 `premult`；251 个 0.000%；带 ≤4px 预算同为 291/291，[p3-sweep-report.md](docs/p3-sweep-report.md)） | `docs/p3-baseline-report.md` |

当前像素水位（基线工程已重置，两侧同源；空 graph + 设计态描边 Shape + 隐藏对象清理、抓图 straight-alpha 语义校正后）：

```
Button 0.0% · Checkbox 0.0%
WindowFrame 0.0% · ProgressBar 0.0% · ComboBox 0.0%
MainView 0.051%（嵌套语义/关系布局/实例 controller 已接；剩余为 toolbar 图标 AA + 头像圆环亚像素）
```

30 组件结构抽样（纯图/纯文本/九宫格/list/loader/richtext/多控制器/嵌套≥3，各 4 个）：
**0.5% 通过 30/30（100%）、1% 通过 30/30（100%）**；15 个 0.000%，其余 15 个均在
(0, 0.5%]（最大 PreferencesDialog 0.374%/1021px、ConsoleView_item 0.352%、PublishDialog
0.308%）。最后两项靠两条语义补平：TabCloseButton（4.250%→0.000%）用 SVG 8× 超采样 +
盒式降采样逼近 Skia 覆盖率抗锯齿；RelationTypePopup（3.139%→0.000%）按官方文本度量律
`textW = Σadvance + 4` 与实测空格 advance（12:3、13:3、16:4、24:5、30:7、36:8）修正自然宽。
再把抽样扩到 **61 个**（`refs/sweep64`，8 桶各 8 个）：**60/61@0.5%（98.361%）、
60/61@1%（98.361%）**，39 个 0.000%；唯一 FAIL 是 EditingTransitionBar（38px / 1.782%，
79×27 小画布预算仅 10px；半透明色在 Skia 与 canvas 的预乘合成差 6–14 灰阶）。
再扩到 **93 个**（`refs/sweep100`，每桶 12、上限 96）：**91/93@0.5%（97.849%）、92/93@1%（98.925%）**，
55 个 0.000%；两项 FAIL 同属预乘 alpha 差（EditingTransitionBar、EditingVerticesBar 0.603%/36px）。
这一轮主要靠三条新语义 + 一条栅格化改进：`middle-middle` relation 按**元素自身高度**定位（DocumentView
页签文字不再低 1px）、`list layout="flow_hz"` 逐项解析 `<item url>` 的组件（ControllerPanel 5 项全出）、
`list margin` 一律生效且按 `上,下,左,右` 解析（ProjectSettingsDialog 3.375% → 0.000%）、SVG 按目标尺寸
重栅格化 + 24× 超采样（RefreshButton 6.198% → 0.000%、ButtonWithIcon → 0.452%）；另外文本 `vars="true"`
模板变量让 ReferenceView 1347px → 40px，`scrollBar="auto"` 只在内容超出时才画轨道让 DocumentView
5.749% → 0.412%。
TimelineView 16.922% → **0.373%**（list `layout=row`/margin 顺序上,下,左,右/内容区扣滚动条/
`scroll=both` 横条/Slider `bar` 宽 = 宽×value/max）、TextPropsPanel 0.964% → **0.267%**
（graph 写了 `type` 未写色时补白底+1px 黑边、填充画在描边内圈）、LibraryView 6.704% → 0.417%。
List 实例化（defaultItem/margin/lineGap/gearText/滚动条/占位字/selectionController）已落地：
ControllerEditDialog 7.594% → 0.217%；margin 只在 `overflow=scroll` 时生效后 PreferencesDialog
→ 0.374%；组件根 bgColor 在设计视图不绘制，PublishGlobalSettings 17.6% → 0.039%；
richtext/underline/tile/leading/polygon 也已接（ConsoleView_item、CreateScrollBarDialog、
CurveGraph 归零）；实例布尔控制器属性（`grayed="true"` 等）映射到子组件同名控制器后
BasicPropsInTransPanel 3.693% → 0.000%；字号 atlas 扩到 13/16/24/30/36（空格 advance 按官方
字距，30px=7），AboutDialog 1.626% → 0.015%、StartScene 1.196% → 0.009%；
文本固定宽度自动折行 + 组件根 `overflow=scroll` 的滚动条/裁剪补齐后 PublishDialog 1.158% → 0.308%；
图片 `flip="hz"`、richtext 下划线按行高、GTree（indent/展开箭头/项宽扣滚动条）补齐后
HueSlider_grip 与 LibraryView（6.704% → 0.465%）归位；实例外层扩展合并进组件扩展后
RelationTypePopup 的默认 `title="Bottom"` 不再盖住实例标题。
逐项表与归因见 [p3-sweep-report.md](docs/p3-sweep-report.md)；`guide_check` 现已 0 条误报
（虚线判据要求 on 段颜色/alpha 恒定，排除文字字形列）。

## 3. 必须知道的八个坑（都踩过，别重踩）

1. **FGUI 的 XML 不是合范 XML**：属性值里有裸换行，浏览器 `DOMParser` / ElementTree 会把它规整成空格，直接坏数据。编解码必须留在 Rust（`fgui-xml`），前端只吃 JSON。
2. **官方编辑器 batch 模式是付费功能**：`-batchmode` 报 `This feature is only avaliable in professional FairyGUI-Editor`；`-script` 同样无效。**把 `.fairy` 路径作为唯一参数**传给 exe（等价双击）可以直接打开工程并加载项目插件。
3. **抓图必须抓 `doc.content`**：`UIPackage.CreateObject` 出来的运行时对象**永远抓不到动态字体文字**（预热/可见/置底/先开文档都试过）。正确姿势：
   `docView:OpenDocument("ui://" + pkgId + itemId)` → `FindDocument` → 抓 `doc.content.displayObject`。
4. `FPackageItem:GetURL()` 对目录里的组件返回**路径式 URL**（`ui://nk9ejx23/Button/`），`FindDocument` 找不到；`find_item` 必须过滤 `type == "component"`，否则会匹配到同名文件夹。
5. **两侧底色要统一**：viewer 加 `?bg=202020`，imgdiff 加 `--bg 202020`；否则比的是背景色不是渲染。
6. **基线工程必须可重置**：`scripts/baseline_project.mjs` 会重建副本并写 762 个文件的 sha256 manifest；`--verify` 可查手改漂移。（曾经因为在副本里做测试，把 Button 的 text/alpha 改脏，diff 虚高 16 个点。）
7. **写回只能动被改的属性**：`fgui-xml` 保留 raw，编辑时同步更新 `value+raw`，其余字节原样输出。
8. **9grid 不是 2 元组**：`size()` 只返回 `[w,h]`；`drawNineSlice` 必须用 `size4()`
   解析 `x,y,w,h`，否则 `gw/gh` 为 `undefined`，所有 9grid 会**静默退化成整图拉伸**
   （WindowFrame 曾因此虚高 8 个点，ProgressBar 修好后是 0.000%）。

## 4. 文字行框模型（已落地，2026-10-23）

实验夹具：`scripts/text_fixture.mjs`（生成 `C:/Temp/fgui-text-probe` 与 `C:/Temp/rea-capture-targets.txt`），
官方抓图 `refs/official/Probe__S*.png`，我方抓图用 `baseline.mjs --project C:/Temp/fgui-text-probe`。
当前夹具覆盖 17 个变体：字号 10/12/16/20/32 × top/middle/bottom，另加 12px 的居中/右对齐。

改前量到的数据（ink bbox，白字 on #202020，字符 `Hg`）：

| 变体 | 字号 | 官方 | 我方 | dy |
| --- | --- | --- | --- | --- |
| S10L | 10 top/left | (3,4,14,15) | (1,0,13,10) | -4 |
| S12L | 12 top/left | (3,5,17,17) | (1,0,16,12) | -5 |
| S16L | 16 top/left | (4,6,23,22) | (2,0,21,16) | -6 |
| S20L | 20 top/left | (4,7,28,27) | (2,0,27,20) | -7 |
| S32L | 32 top/left | (5,10,44,41) | (3,0,42,32) | -10 |
| S12C | 12 center/top | (53,5,67,17) | (53,0,67,12) | -5 |
| S12M | 12 left/middle | (3,15,17,27) | (1,14,16,26) | -1 |
| S12B | 12 left/bottom | (3,26,17,38) | (1,28,16,40) | +2 |

**模型**（以 FairyGUI Unity 运行时 `TextField.cs` / `DynamicFont.cs` 为准，已被 17 个官方变体逐像素验证）：

1. 文本框内边距 **2px**：`TextField.GUTTER_X/GUTTER_Y = 2`，文本可用区为 `[x+2, x+w-4]`；
2. 动态字体行高 `lineH = round(1.25 × fontSize)`（`DynamicFont._lineHeight = font.fontSize × 1.25`，
   `GetGlyph` 返回 `height = round(_lineHeight × _scale)`；C# `Mathf.RoundToInt` 是**银行家舍入**，
   所以 10px 的 12.5 取 12，不是 13）；
3. 单行文本总高 `textH = lineH + 2 × 2`（上下 gutter）；
4. 垂直偏移 `vOff`：top=0；middle=`trunc((h - textH)/2)`；bottom=`h - textH`（负值取 0）
   （对应 `TextField.ApplyVertAlign`，`(int)(dh/2)` 向零截断）；
5. Canvas 用 `textBaseline='top'` 绘制在 `y + vOff + round(0.2727 × fontSize + 1.27)`；
   最后一项是“行框顶→字形 ink 顶”的偏移（含 gutter 2px），即 `baseline(=fontSize) - capHeight + 2`；
6. 水平：左对齐 `x+2`、右对齐 `x+w-2`、居中不变（居中的内容盒中心与元素中心重合）。

官方进程内实测（插件直接读 `FairyGUI.TextField.textWidth/textHeight/lines`，日志 `C:/Temp/fgui-text-metrics.log`）：

| fontSize | line.h | textHeight | top line.y | middle line.y | bottom line.y | baseline |
| --- | --- | --- | --- | --- | --- | --- |
| 10 | 12 | 16 | 2 | 14 | 26 | 10 |
| 12 | 15 | 19 | 2 | 12 | 23 | 12 |
| 16 | 20 | 24 | 2 | 10 | 18 | 16 |
| 20 | 25 | 29 | 2 | 7 | 13 | 20 |
| 32 | 40 | 44 | 2 | 10 | 18 | 32 |

这张表直接证伪了 `5/3` 行高：f=12 是 15 而不是 20；也证明 middle/bottom 的 `(h - textHeight)` 用的是
`textHeight = lineH + 4`。

> 原 §4 的 `lineH = round(fontSize × 5/3)` 是按 top 单组数据拟合的近似：对 f=12 会得到 20，
> 但真实行高是 15、文本总高 19；middle/bottom 会差 1px。以 `1.25f` 为准。

**落地**：`apps/viewer/src/Stage.vue` 的 `case 'text'`（含 `roundHalfEven` 银行家舍入辅助函数）。

**验证**：

- 17 个 Probe 变体（原 8 + 新增 S10M/B、S16M/B、S20M/B、S32M/B、S12R）官方/我方 ink bbox 的 **dy 全部为 0**；
- 主基线（`C:/Temp/fgui-baseline`，`--verify` 762 文件一致）：
  Button **15.9% → 15.8%**、Checkbox **19.7% → 15.3%**、WindowFrame 11.8%、
  ProgressBar 3.0% → 2.96%、ComboBox 6.8% → 6.75%、MainView 9.8% → 9.77%；
- 剩余文字差异不是位置：Button 的 CJK「确定」当时官方 ink 宽 23、我方 25——后来证实根因
  不是字形光栅化差异，而是官方抓图 alpha=coverage² 被 `glyph_bake.py` 直接当覆盖率
  （mask 被平方），叠加旧 oracle 把该 alpha 当预乘系数去做除法（见
  [p3-baseline-report.md §十九](docs/p3-baseline-report.md)）。atlas 取 `sqrt(alpha)` 后
  Button/Checkbox 文字均 0.000%。

## 5. 复现命令

```bash
# 构建 / 测试
cargo build --release && cargo test --release

# 发布包对照（0 错误）
./target/release/publish-check.exe --project D:/git-clone/future_lab/fgui_lab \
  --published D:/git-clone/future_lab/fgui_lab/ui_dist

# 基线工程（可重置）
node scripts/baseline_project.mjs --source D:/git-clone/future_lab/fgui_lab --dest C:/Temp/fgui-baseline

# 官方抓图：先写目标清单，再用 .fairy 打开编辑器
#   echo "Basic/Button" > C:/Temp/rea-capture-targets.txt   （或 Probe/S12L 等）
#   插件装在 <工程>/plugins/rea-capture（tools/editor-capture 复制过去）
"C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe" "C:/Temp/fgui-baseline/fgui_lab.fairy"
# 输出 C:/Temp/fgui-official/<包>__<组件>.png，日志 C:/Temp/fgui-capture.log

# 我方渲染 + 对照
cargo run --release --bin fgui-http -- --port 7879 --static apps/viewer/dist
node scripts/baseline.mjs --project C:/Temp/fgui-baseline \
  --components "Basic/Button.xml,Basic/Checkbox.xml,Basic/WindowFrame.xml,Basic/ProgressBar.xml,Basic/ComboBox.xml,Builder/MainView.xml" \
  --outdir refs/ours --refdir refs/official

# 热力图/逐像素
./target/release/imgdiff.exe --a refs/official/Basic__WindowFrame.png --b refs/ours/Basic__WindowFrame.png --bg 202020 --grid 8
python scripts/text_metrics.py refs/official refs/text-ours

# 文字行框夹具（17 变体，可重生）
node scripts/text_fixture.mjs
#   把 tools/editor-capture 复制到 C:/Temp/fgui-text-probe/plugins/rea-capture，再打开工程抓官方图
"C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe" "C:/Temp/fgui-text-probe/probe.fairy"
#   官方图在 C:/Temp/fgui-official/Probe__*.png，复制进 refs/official 后跑我方渲染
node scripts/baseline.mjs --project C:/Temp/fgui-text-probe \
  --components "Probe/S10L.xml,Probe/S10M.xml,Probe/S10B.xml,Probe/S12L.xml,Probe/S12M.xml,Probe/S12B.xml,Probe/S12C.xml,Probe/S12R.xml,Probe/S16L.xml,Probe/S16M.xml,Probe/S16B.xml,Probe/S20L.xml,Probe/S20M.xml,Probe/S20B.xml,Probe/S32L.xml,Probe/S32M.xml,Probe/S32B.xml" \
  --outdir refs/text-ours --refdir refs/official
python scripts/text_metrics.py refs/official refs/text-ours
```

### 5.1 字形图集：一个门（`scripts/glyph.mjs`）

这条链原来散在本节与 `docs/p3-*.md` 的七八处命令里，每条都自带一长串 `C:/Temp/...`；
现在统一从 `node scripts/glyph.mjs <台阶>` 进，参数**原样透传**给原脚本——
所以每个台阶的 `-h` 就是那条命令自己的真话，默认值不在两处重复，也就不会漂移。

| 台阶 | 原脚本 | 干什么 |
|---|---|---|
| `charset` | `collect_charset.mjs` | 扫工程 XML 抽字符集（`--text-only` 只取 `text`） |
| `fixture` | `glyph_fixture.mjs` | 生成 FGUI 探针工程（单字/双字/网格、`--bold`、`--chars-file`） |
| `bake` | `glyph_bake.py` | 抓图 → mask / advance / bearing → 字号图集 |
| `merge` | `atlas_merge.py` | 补烘：往已有字号竖向追加 |
| `install` | `install_atlas.mjs` | 安装到 `apps/viewer/public/glyph-atlas`（整体替换 + 逐套校验） |
| `coverage` | `atlas_coverage.mjs` | 覆盖率矩阵（`--no-capture` 不起浏览器） |
| `compare` | `glyph_compare.py` | 字形级回归尺子（不在生产链上） |
| `text-fixture` / `text-metrics` | `text_fixture.mjs` / `text_metrics.py` | 文字行框夹具与实测（不在生产链上） |

`node scripts/glyph.mjs plan --work <dir>` 一次打印整条链：六步各跑什么、产物落在哪、
**哪一步必须人做**（编辑器抓图那步没有替代品，命令行的都不等价）。
门本身只做两件原脚本做不了的事：**cwd 钉在仓库根**（`refs/...`、`apps/viewer/...` 这些
相对默认值在别处喊会静默落错地方）与**退出码透传**（失败要能让 `&&` 链断掉）。
自检：`node scripts/glyph_selftest.mjs`（29 条，不重跑烘焙）。

### 5.2 探针：`scripts/rea_probe.py`（提速版，2026-10-27）

`C:\Temp\rea_probe.py` 是一次性旧版，**别再用**。仓内这版把「28 分钟一次」压到分钟级，
依据全是 `ghidra.log` 的 `Total Time` 与分析器明细：

| 读数 | 旧 | 新（默认快档） |
|---|---|---|
| GameAssembly.dll 全量分析 | 1682 s | **355 s** |
| 端到端 `overview` | ≈29 min | **384 s** |
| 200 KB 的 notepad.exe | — | **130–145 s** |

四条改动：

1. **默认关掉最贵的 5 个分析器**（`REA_GHIDRA_DISABLED_ANALYZERS`：Non-Returning Discovered /
   x86 Constant Reference / Stack / Function ID / Scalar Operand）。要保伪代码质量就退保守档：
   `--analyzers "Non-Returning Functions - Discovered,x86 Constant Reference Analyzer,Function ID"`。
   禁用清单会进 analysis profile（`profile_digest`）⇒ 换了必须重开目标，这是预期行为。
2. **收尾杀进程树**：旧脚本只 `terminate()` node，Ghidra 的 java 会继续烧 CPU（实测残留
   1617 s 墙钟 / 1888 CPU 秒 / 1.3 GB）。现在先优雅关，再 `taskkill /T /F` 我们自己的树，
   最后按**「启动时间晚于本次开跑」**认领本次启动的 Ghidra java（`--keep-sessions` 可关）。
   这条判据是试错换来的：按会话目录名不行（目录名由「目标 + profile」决定，同目标下次同名）、
   按 `ownership.json` 的 pid 也不行（那是中间层 cmd，java 挂在它下面却认不到）。
3. **结果落仓库** `.agent-cache/probe/`（gitignored），不再写 `C:\Temp`。
4. **分阶段计时**：`open_binary` 是懒的（0.1 s），时间全在**第一个真操作**上——
   看这一行就知道分析花了多久，别再给 `open_binary` 调超时。

两个反直觉读数，别踩：**堆大小不是瓶颈**（12G 145 s vs 2G 136 s）；**小目标也要两分钟**
（JVM + Ghidra framework 启动是固定税）⇒ 宁可一次开会话问十个问题，也别跑十次。
`--show-config` 看解析结果，`--reap-orphans` 列孤儿会话（只列不打）。

### 5.3 离线门禁：`scripts/gate.mjs`（2026-10-28）

像素数字只对产出它的那份构建有效。`gate.mjs` 把这件事变成机器约束：

```bash
node scripts/gate.mjs            # 指纹 + 八套结果 + 291 全量复算 + 基线自检（约 2s）
node scripts/gate.mjs --all-diff # 八套全部复算
node scripts/gate.mjs --full     # 再加 cargo test 与 Basic/Builder 发布字节对照（约 4s）
```

- **硬门禁是 viewer 源码指纹**：`results.json` 里存了 src/public/lock 的 EOL 归一哈希，源码一变就直接红；dist 字节不参与比较（CRLF/scoped-id 不可跨 checkout 复现）
  ——改了渲染没重抓，过不去。
- 盖章后允许继续提交文档/脚本；只有 `crates/fgui-model`、`crates/fgui-http`、`apps/viewer/{src,public}`
  有新提交才会拦（这几处会影响像素）。
- 基线副本用 `baseline_project.mjs --verify` 核 manifest；抓图现在**先删旧图再抓**，失败显式 `capture-failed`，
  不会拿上一轮的图冒充成功。
- 负向自检（已验证）：把一张 ours 换成别的组件图 → gate 退出 1；恢复后退出 0。
  **注意**：尺寸不一致时 imgdiff 返回 `diff_pixels=0 / diff_ratio=1`，只比像素数会漏判，gate 同时校验 ratio。
- 换机/重抓：`baseline_project.mjs` 重建副本 → `pnpm -C apps/viewer build` →
  `pick_components.mjs --keys scripts/sets/291.txt --capture-ours --diff` → 其余套 `--diff`。
  我方抓图内部走 `scripts/capture_batch.mjs`（**单浏览器 c=10 并发**）：291 张 ~50s；
  c=10 与串行逐字节一致（2026-10-28 实测 153/153），**c≥20 会换掉保真，别调**。

### 5.4 命令层与写锁（S2，2026-10-28）

- **写入口收口**：`apply` / `apply_struct` / 导入 / 撤销共用 `.fgui-mcp.lock`，并且**读工程之前**拿锁
  （结构编辑原先只锁写盘那一段，两个写者会各自读到旧状态）。
- **命令层**：`Command`（set / struct）+ `apply_commands`；一条命令一次事务，批次里后面的失败会
  用已产生的逆命令把前面的也回滚；返回 `inverse`（已按撤销顺序）与 `journal_id`。
- **逆操作**：set 改回旧值（原来没有就 remove）；add/clone → remove 新 id；move → move 回原下标；
  remove → restore（元素原文 `raw` + 原下标，连 `<item>` 子节点与缩进逐字节还原）。
- **编辑日志**：`REA_JOURNAL_DIR` 或 `%USERPROFILE%/.rea/journal` 下的 JSONL，一条命令一行，
  记命令 + 逆命令 + 写入后文件 FNV 哈希；`/api/undo` 先校验哈希再回放，**toggle**（再调一次=重做）。
  多步撤销由调用方持有 inverse 栈（P2 的命令栈），服务端不假装自己是无限撤销。
- **HTTP**：`POST /api/commands`、`POST /api/undo`；契约在 [docs/commands.md](docs/commands.md)。
- **门禁升级**：results 指纹增加 **fgui-http 二进制哈希**（dist 只覆盖前端，服务端换了也必须重抓）；
  原先「盖章后源码有新提交」的检查删除，改为比对 dist + 二进制两个哈希。

### 5.5 控制器分页（S3，2026-10-28）

- **模型**：`Component::json_with_pages` / `gear_hidden_with` 按传入页状态算可见性；
  `json()` 仍用 XML `selected`（旧行为不变）。页 id = `pages` 列表偶数位（`0,left,1,center` => 0/1）。
- **HTTP**：`/api/component?page=align:1,verticalAlign:2`；响应多 `"pages"`，未知控制器/页 id 返回 400。
- **查看器**：控制器面板变成页按钮，URL `?page=...` 可复现；`rootCanvasSize` 用同一份页状态，
  所以 `gearXY/gearSize` 改组件高度的页不会裁切（`FramePropsPanel tween=0` 270×65 与我方 0.000%）。
- **多页尺子**：`scripts/page_sweep.mjs` + `scripts/sets/pages.txt` → `refs/pages`（5 行全部 0.000%），
  门禁新增 `pages` 集；官方抓图仍走 `tools/editor-capture`，targets 支持 `@ctrl=id` 后缀。
- **官方设计态限制**（实测，别踩）：切 `selectedIndex` 后 `gearDisplay/gearColor` 不刷新，
  只有「扩展 controller/page」和部分 layout 生效；`FramePropsPanel@tween=1`（13.686%）、
  `BasicPropsPanel@showRestrictSize=1`（10.691%）是反例，已写进 [docs/pages.md](docs/pages.md)。

### 5.6 场景快照与去 XML（S4，2026-10-28）

- **单一数据源**：`Component::json_with_pages` 下发根级 `relations`；查看器用 `compXmlFrom(comp)`
  从 `/api/component` 的 JSON 组装布局元数据，**删掉 DOMParser**（不再解析 `/api/asset` 的原始 XML，
  顺带绕开 P0 的裸换行坑）。
- **场景快照**：render 结束发布 `window.__reaScene`（id/name/kind/component/depth + 画布像素 AABB，
  只含实际画出来的元素，顺序=绘制顺序）与 `__reaHitTest(px,py)` / `__reaHitTestCss(clientX,clientY)`；
  `canvas.dataset.sceneCount` 可看数量。契约见 [docs/scene.md](docs/scene.md)。
- **限制**：旋转用 AABB、滚动 clip 不参与命中、文本用元素框而非墨迹框。
- 验证：改完重抓 291 与改前逐字节一致（采样 addOtherButton/Checkbox/FlatTextButton_as/FramePropsPanel 均 0.000%）。

### 5.7 分页语义 oracle（gearDisplay / gearColor，2026-10-28）

- 设计视图的**像素**不随 `SwitchPage` 重建显示列表，但**模型**会：`FObject.internalVisible` /
  `internalVisible2` / `grayed` / `color` 是可靠官方语义。
- `tools/editor-gear-oracle`（项目插件）按 `Pkg/Comp@ctrl=page` 切页，输出 FObject 树 TSV；
  `scripts/gear_oracle.mjs --check` 用查看器 `window.__reaScene` 逐元素对比（隐藏/可见、grayed、文本色）。
- 目标集 `scripts/sets/gear-pages.txt`（8 项），结果 `refs/gear/`；2026-10-28 **8/8 通过**，
  包含此前的像素反例（FramePropsPanel tween=1、BasicPropsPanel showRestrictSize=1）——
  证明是官方设计图像错了，不是我方渲染。
- 以后扩页只需加 `gear-pages.txt` + 重跑官方 oracle 与 `--check`。

### 5.8 P2 首段：画布选中 / 拖拽 / 撤销栈（2026-10-28）

- **点选**：`Stage` 用 `__reaHitTestCss`（S4 场景快照）命中，发 `select`；画布/元素列表/属性面板三向同步，
  选中框画在**独立 overlay canvas** 上。
- **拖拽**：只拖根级元素；虚线预览 + 松开提交一条 `set xy` 到 `/api/commands`，坐标按画布 CSS 比例换算。
- **撤销栈**：命令返回的 `inverse` 进客户端栈；顶栏按钮 + `Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y`；
  属性面板「保存」也改走 `/api/commands`，属性编辑同样可撤销。
- **像素基准不受影响**：overlay 是第二个 canvas，`?flat=1` 不画；Basic/Button 抓图 0 diff。
- 验收：`node scripts/p2_smoke.mjs --project C:/Temp/rea-p2`（CDP 合成 PointerEvent，无 OS 输入合成）。
- 仍差：5 界面全流程验收（吸附/多选/resize/结构编辑/进入子组件/资源型新增见 §5.10–§5.16）。

### 5.9 抓图稳定性门与分页选中态（2026-10-28）

- **竞态**：官方抓图原来固定等 0.5s 就截，重组件/慢机器可能截到未画完的画面。
- **稳定性门**：首抓 0.8s，之后每 0.4s 再抓，**连续两次 PNG 逐字节一致**才落盘（最多 6 次；
  仍不稳记 `stable=no`）。时序可用 `C:/Temp/fgui-capture-options.txt` 覆盖；日志 `tries/stable`
  是证据。另外 `pick_components` 的编辑器超时放到 30 分钟、参考图同步大小写不敏感。
- **291 重抓结论**：290/290 与旧 refs 逐字节一致，`stable=no` 为 0 —— 291 基准没被竞态污染；
  同一批 9 个重组件「0.5s vs 2.6s 首抓」也逐字节相同。
- **但分页参考图确实截早了**：`refs/pages` 5 张旧图缺选中单选框高亮（76px/张）。新图已更新，
  并修了查看器 `controller/page` 选中判定（不再要求扩展上写 `checked="true"`）——修完 5/5 @0.000%。

### 5.10 P2 吸附/对齐（2026-10-28）

- 拖拽时把被拖元素的左/中/右、上/中/下与其他根级元素、组件边界比对，阈值 6 CSS px；
  命中显示红色参考线并吸附到整数坐标；**Alt 临时关闭**。
- 覆盖层仍画在独立 overlay canvas；flat 抓图不画，291 像素基准不受影响。
- 验收：`scripts/p2_snap_smoke.mjs`（B 拖到 12 吸到 A 左缘 10；Alt 拖到 13 不吸）。
- 未做：多选/框选、resize、嵌套拖拽、结构编辑 UI、5 界面验收。

### 5.11 P2 多选/框选（2026-10-28）

- **Shift 点选**切换单个；**空白处拖框**选中与矩形相交的根级元素；元素列表 Shift 点击同效。
- 多选后拖任一选中元素 → 一起移动，提交为**一批 set 命令**，撤销栈只占一条；
  主选中（最后选中的）显示在属性面板，顶部标「已选 N 个」。
- **多选拖动不吸附**（单选才吸附）；选中框：多选淡蓝、主选中加粗。
- 验收：`scripts/p2_multi_smoke.mjs`（A+B 一起 +20、C 不动；撤销一次一起回；空白框选 3 个）。
- 仍未做：resize、嵌套拖拽、结构编辑 UI、5 界面验收。

### 5.12 P2 Resize（2026-10-28）

- 单选出现 8 向手柄；拖动改 `xy/size`（含 w/n 方向同时改 xy），最小 1px；
  **Shift + 角手柄**保持原始宽高比；一次 resize 一条命令、一个撤销条目。
- 只支持单选 resize；旋转元素按 AABB 处理（不重算旋转几何）。
- 手柄/预览画在独立 overlay canvas，flat 抓图不变。
- 验收：`scripts/p2_resize_smoke.mjs`（右下 40x30、左上 15,15/15x15、Shift 40x40）。
- 仍未做：嵌套拖拽、结构编辑 UI、5 界面验收。

### 5.13 P2 结构编辑第一刀（2026-10-28）

- 元素面板加「删除 / 克隆 / 上移 / 下移」，支持多选批量；全部走 `/api/commands` 的 `struct`，
  一次操作一条撤销。上移/下移按选中块整体挪一格（相邻选中不拆散）。
- 删除带 `<item>` 子节点的 list 撤销后**逐字节还原**（`restore` 用元素原文）；
  克隆后自动选中新元素；删除后清空选中。
- 只对根级元素开放；嵌套元素双击进入子组件后按「当前文档的根级元素」编辑（§5.15）。
- 验收：`scripts/p2_struct_smoke.mjs`（克隆/删除 list/多选删除/上移，每步撤销字节一致）。

### 5.14 P2 新增元素 + 自闭合 displayList 修复（2026-10-28）

- 元素面板新增「文本 / 图形」下拉 + 「新增」：插到当前选中之后（无选中追加），新增后自动选中，
  一条撤销。
- **模型 bug（重要）**：`<displayList/>` 自闭合时，`insert_element_at` 只插子节点、不清
  `self_closing`，`write_raw` 仍输出 `/>` —— API 报 `written=true` 但文件没变。
  已修：插入时强制展开；add/clone 的逆操作带 `collapse_if_empty`，撤销时若父节点变空且原本
  自闭合，则清空子节点并恢复 `<displayList/>`，保证逐字节还原。新增 `tests/struct_empty.rs` 两条回归。
- 验收：`scripts/p2_add_smoke.mjs`（文本/图形/连续两次新增，撤销均逐字节还原）。

### 5.15 P2 进入子组件（2026-10-29）

- **交互**：双击画布上的组件实例进入子组件（点在实例内部任意元素上都算，包括没有
  `size` 的 Toolbar 这类实例）；元素列表的根级 `component` 行双击同效；属性面板上方的
  「进入子组件」按钮同效。面包屑 `根包/根组件 › 子包/子组件` 逐层可点，`Esc` 返回上级，
  每层页状态与选中随面包屑保存/恢复。
- **定位**：场景快照按绘制顺序排，实例子树紧跟在实例后面；双击/单击嵌套内容时从命中
  位置往回找最近的 `depth 0` 元素（`rootOwnerAt`），不依赖实例矩形（实例 `size` 可能缺省）。
  单击嵌套内容现在会选中宿主实例（此前会清空选中）；拖拽/双击都作用在实例上。
- **解析**：`src` 资源 id 优先，`fileName` 仅在 id 缺失/查不到时兜底（官方编辑器旧缓存）；
  `pkg` 是包 id，经 `/api/info` 的 `packages[].id` 换成包名；同一个组件已在路径里时拒绝递归。
- **命令包名**：进入跨包子组件后，set/struct 命令用 `/api/component` 返回的 `package`，
  不是左侧面板的包（`docPkg`），所以 `Builder/MainView → Basic/ComboBox` 的写入落在 Basic。
- **URL**：`package`/`component` 是根文档，`path=包/组件,...` 是逐层进入；`page=` 只描述
  当前层（`path` 存在时，加载完路径后再应用）。刷新可回到同一层。
- **验收**：`node scripts/p2_enter_smoke.mjs` —— 嵌套内容点选宿主、同包/跨包进入、子组件
  内改属性 + 撤销逐字节还原、面包屑返回/Esc 返回、跨文档撤销、列表双击、`path=` 复现。
  真机抽查：`Builder/MainView → Builder/Toolbar → Basic/ComboBox`。
- **像素基准**：crumbs 条在画布外；`?flat=1` 抓图不变——重建后九套 1151 张 ours 与改前**逐字节一致**（git 无 PNG 改动），results 只更新 dist/http 指纹与时间戳。

### 5.16 P2 资源型元素新增（2026-10-29）

- **入口**：元素面板「新增」的类型扩到 `文本 / 图形 / 图片 / 组件`；选图片/组件时旁边出现
  资源选择器，只列**当前文档所在包**的资源（`docPkg`，不是左侧面板的包）。
- **初始尺寸**：图片优先用 package.xml 声明尺寸（SVG 的 `width/height`），否则读位图固有尺寸
  （`img.decode()`，4×3 夹具实测）；组件取子组件 `<component size>` 的声明尺寸。
  XML 写完是 `src`/`fileName`/`size`/`xy`，9grid 仍由 package.xml 的资源元数据在渲染时生效。
- **防呆**：组件选择器排除当前文档自己（自实例化）；异步读尺寸期间换了文档就放弃这次新增；
  选择器没有这类资源时「新增」禁用并提示「当前包无此类资源」。
- **验收**：`node scripts/p2_add_resource_smoke.mjs` —— 图片 4×3 + 场景渲染、组件 100×60 +
  自实例化排除、连续新增两次后逐次撤销、字节还原全过。
- **边界**：跨包资源选择器未做（要进另一包选资源，先切左侧包/或后续补）；图片初始框是源尺寸，
  9grid 的拉伸由用户 resize 决定。

### 5.17 P2 五界面全流程验收（2026-10-29）

原口径最后一刀：`scripts/p2_5ui_accept.mjs` 在 `fgui_lab` 副本（`C:/Temp/rea-p2-5ui`）上
只用 viewer 人用交互完成 5 个真实界面的改造，再让**官方编辑器重开**并逐像素对照：

| 界面 | 改造 | XML diff |
| --- | --- | --- |
| Basic/Button.xml | 9grid 背景 85→89（撤销/重做）+ 标题「确定修改」 | +2 −2 |
| Basic/ComboBox.xml | 箭头 83,3→80,4 + 新增 ComboBoxItem 实例 | +2 −1 |
| Basic/WindowFrame.xml | 内容区 345×114→355×120 + 标题「我的窗口」 | +2 −2 |
| Builder/MainView.xml | menuBar 0,0→8,8 + 进入 StartScene 改文案 + Esc 返回 | +1 −1 |
| Builder/StartScene.xml | 克隆 richtext（330,166/「新建项目」）+ 删欢迎语 | +2 −2 |

- **结果**：`/api/validate` **0 error**；官方编辑器重开改后工程 `code=0 / 7.9 s / 5/5 stable`；
  `refs/p2-accept5` 像素 5/5 过 0.5%（Button/ComboBox/WindowFrame 0.000%、MainView 0.014%、
  StartScene 0.059%）。StartScene 的 568px 是新增「体验」字模回退 + 链接/logo AA，非结构问题。
- **固定清单** `scripts/sets/p2-accept5.txt`；官方抓图需要副本里装 `tools/editor-capture`
  （`baseline_project.mjs` 会装）。该集是**改后**工程验收集，**不进 gate**（门禁仍锁 291 基线）。
- **复现**：`baseline_project.mjs` → `p2_5ui_accept.mjs` → `pick_components --plan /
  --capture-official / --capture-ours --diff`（完整命令在 `docs/p2.md`「五界面全流程验收」）。
  证据 JSON `.agent-cache/p2-5ui-accept.json`（gitignored）。
- **剩余债**：我方的「编辑 → 从零发布 → 改回 → 与官方字节一致」已由
  `scripts/publish_after_edit_smoke.py` 验证；**官方编辑器对改后工程重新发布**的字节对照
  仍未自动化（batch 发布是付费功能），五界面验收只证明官方编辑器能打开/渲染改后 XML。

### 5.18 干净 oracle：TestView / 运行时对象（2026-10-29 建 · 2026-10-30 收口 6/6）

设计视图尺子（`refs/sweep*`）看不见运行时语义；新加一把**运行时**尺子：

- 插件 `tools/editor-runtime-oracle/`：打开文档 → `App.testView:Start()` → 把 **Test Camera**
  的 clear color 改透明 → `RenderTexture` 渲染 + `ReadPixels` 保存整张画面。组件是真正的
  运行时对象，不需要空 graph/设计态描边/loader 占位/visible=false 清理。
- **一次编辑器进程只测一个组件**：实测同一进程第二次 `TestView.Start()`/`Reload()` 会让
  编辑器退出（打开第二个文档也会）。`scripts/runtime_oracle.py` 每个组件起一次编辑器；
  6 个 ~1 分钟。ComboBox 退出偶发 segfault 139，PNG 已落盘时按成功处理。
- 采集器按 **TestView 实际垫的底色**选背景：插件把 wrapper 里那张底色 GGraph 的颜色写进
  meta 的 `backdrop`（有 root `bgColor` 时就是 bgColor，没有时是编辑器默认的 `#999999`），
  没有该字段则用 `BG_DEFAULT=#999999`；`bgSource` 记在 results 里。
  alpha bbox 恰好是设计尺寸时用 bbox，否则在相机中心 ±6px 搜索对齐；运行时裁剪按
  预乘 alpha 合成后与查看器比（tolerance 12）。
- **结果（`refs/runtime`，6 组件，2026-10-30 重跑 58 s）**：**6/6 全过 0.5% 与 1.0%**——
  ComboBox / ProgressBar / Button / **WindowFrame** 均 **0.000%**（maxΔ ≤7）、
  MainView **0.009%**、82px）、StartScene **0.004%**（40px）。老设计基线仍是 `gate.mjs` 的
  291 套（100%，本轮重跑 9 套 / 1151 行全过）。`docContainer` 的 inspector 弹窗（270×255）
  曾让 MainView 抓错对象；插件现在按 `doc.content` 设计尺寸选，采集器再校验尺寸/重抓。
- **设计态「List」占位字是引导符**（2026-10-29 主人指出）：官方预览/TestView 不画，
  `?runtime=1` 下跳过；MainView 0.015% → **0.009%**、StartScene 0.010% → **0.004%**。
  设计视图/291 仍画（官方设计图里有它），门禁不变。
- **运行时模式 `?runtime=1`（2026-10-29）**：
  - ProgressBar：裸 `<ProgressBar/>` 官方设计视图画满格、运行时 GProgressBar 默认
    `value=50/max=100` 画半格。Stage 只在 `?runtime=1` 时按 50/100 收窄（实例显式
    value/max 仍按实例；Slider 不动）。单独验收 `scripts/p3_progress_runtime_smoke.mjs`：
    design 0px、runtime 0px、mode delta 864px/42.562%；ProgressBar **42.562% → 0.000%**。
  - 文字：运行时动态字体的覆盖率比设计字模高，字形 alpha 做 `a' = 255·(a/255)^0.8`。
    Button **3.059% → 0.000%**、StartScene **0.455% → 0.010%**；单独验收
    `scripts/p3_button_text_runtime_smoke.mjs`（design 0px / runtime 0px）。
  - 两者只在 `?runtime=1` 生效；设计视图/291 抓图不带参数，全部 0.000%。
  干净 oracle 的 ours 现在带 `runtime=1`。
- ~~**WindowFrame 剩余 1.265% 是软阴影**~~ **已收口（2026-10-30）0.000%，且旧归因作废**：
  新增取证插件 `tools/editor-runtime-probe/`（进程内 dump 相机 + 运行时 GObject/DisplayObject 树 +
  Unity Renderer + `GetPixel` 采样）证明两件事：① **运行时与设计视图的 9grid 几何/采样逐像素
  一致**（映射就是 `源 = 目标 + (27,108)`，组件矩形外的右/下外圈 alpha 66,40 / 100,66,40 与源图
  逐字节相等）；② 矩形内最后 2px 之所以不同，是因为 **TestView 在内容底下垫了一张恰好等于
  内容尺寸的不透明底色 GGraph**（`FairyGUI.Shape` + `RectMesh` + White Texture），12 个采样点全部
  满足 `RT = 153×(1−a_src)`（残差 ≤0.9/255）、alpha 恒 255。底色规则：**有 root bgColor 用 bgColor
  （StartScene 实测 `#383838`），没有用编辑器默认 0.6 灰（WindowFrame / ProgressBar 实测
  `#999999`）**。所以只需把对照背景改成它（`BG_DEFAULT` 由 `#202020` → `#999999`，并优先用插件
  上报值）：WindowFrame **634px → 0px**，`refs/runtime/ref/*` 一个字节没变（错的一直是我方
  对照背景）。旧结论里「运行时采外圈 / 设计采内圈」与「#666 上 70/93」均作废（#666 是相机
  默认 clear color，不是底色）；`n21` 是 790×400 的 `fillColor=#00383838`（alpha=0），
  `Container.opaque` 只管命中测试不画东西（上游 `Container.cs:637`），所以那两条路必然无效；
  clip-before-9grid（4.014%）/ source shift（4.804%）是在改一个本来正确的渲染。证据链与遗留
  观察（ref RGB 已含底色、脚本再合成一次 bg 造成 MainView/StartScene 残差）见
  [p3-clean-oracle.md §3.3](docs/p3-clean-oracle.md)。
- 参考集 `scripts/sets/runtime6.txt`；**不进 gate**（目标不同 + 一次一个编辑器进程）。
  291 全量约 50 分钟：`python scripts/runtime_oracle.py --keys scripts/sets/291.txt`。
  细则与复现见 [p3-clean-oracle.md](docs/p3-clean-oracle.md)。

## 6. 环境

- Rust 1.95（mise）、Node 24.22.1（mise，`rea` CLI 绑这个版本）、pnpm 11.18。
- 官方编辑器：`C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe`（已授权，`%APPDATA%/Hex-Rays` 无关；配置在 `%APPDATA%/FairyGUI-Editor`）。
- Chrome：`C:/Program Files/Google/Chrome/Application/chrome.exe`（CDP 抓图脚本会自动分配端口）。
- REA 6.7.0 已接入（`rea` CLI + MCP）。`rea analyze C:\dev\FairyGUI-Editor` 能识别出发行版里的
  `StreamingAssets/Scripts/Puerts/editor.d.ts`（官方 API 声明）；但 Ghidra 直接分析 45MB 的
  IL2CPP `GameAssembly.dll` 在默认 330s 启动超时内完不成，文本规则优先用 Lua 插件读
  `FairyGUI.TextField.lines/textHeight`（进程内、秒级、直接证据）。
- 源工程（**只读，别改**）：`D:/git-clone/future_lab/fgui_lab`；一切实验都在 `C:/Temp/` 副本里做。

## 7. 边界与纪律

- **不做 OS 级输入合成**（`mouse_event`/`keybd_event`/`SendKeys`）：编辑器操作一律走进程内插件 API；
- 抓图时把对象放在 GRoot 上（宁可闪一帧）比藏到屏幕外可靠；
- 别杀不认识的 PID（曾把用户的阿里云盘进程当成残留 Chrome 杀掉）；
- 提交信息格式：`option: 中文描述`（见 `~/.pi/agent/GIT_COMMIT_GUIDELINES.md`）。

## 8. 路线图（剩余）

1. ~~文字行框模型~~ 已完成（§4）。~~字形光栅化~~ 也已解决：不是字体族问题，而是抓图
   `alpha=coverage²` 被当覆盖率烘焙 + 旧 oracle 除 alpha（见
   [p3-baseline-report.md §十九](docs/p3-baseline-report.md)）。官方 glyph atlas 已批量化：
   12/16 正常+bold 四套（工程实收 485 字、烘 484）重组 0.000%；
   **20/32 还没有 atlas，仍走 `fillText` 回退（Probe S20*/S32* 分别 2.6%/3.4%）**；
   10/11/12/12bold/13/14/16/16bold/18/24/30/36 已有字模。多行已按 `\n` + `lineH` 分行实现；
   下一步 italic/多字重，不急着换 WebGPU；
2. ~~WindowFrame 2px 之谜~~ 已定位：`size()` 只返回两个值，9grid 全走整图拉伸；已修
   `size4()` + `ctx.translate(x,y)`。随后清理了官方抓图里的空 graph 占位和设计态描边 Shape
   （规则见 [p3-baseline-report.md §十八](docs/p3-baseline-report.md)），WindowFrame/ProgressBar/
   ComboBox 均已 0.000%；
3. **文字残差**：官方 glyph atlas 已默认接入 `/glyph-atlas/index.json`（`install_atlas.mjs`
   安装 484 字包，`?atlas=off` 可回退）。Button/Checkbox/WindowFrame/ProgressBar/ComboBox
   已全部 0.000%。Checkbox 先前 7.0% 是抓图字体设置（`Common.json` 曾写成 Microsoft YaHei UI）
   叠加 `glyph_bake.py` 用 RGB 反推 coverage；Button 的 3.7% 是旧 oracle 把
   `alpha=coverage²` 当预乘系数除 alpha 的假残差（不透明底文字被提亮 30+ 灰阶）。
   两处都修在“抓图 alpha 语义 = straight-alpha 合成”这一条上：烘焙取 `sqrt(alpha)`，
   `imgdiff` 改为 `--capture-straight`（`cov=sqrt(alpha)`）。六组件全过；
4. ~~MainView 0.5%~~ 已降到 **0.040%**：oracle 抓图前隐藏 `visible=false` 对象
   （logItem/newVersionPrompt），viewer 补 relation 增量语义、实例 `controller="c1,0"`
   覆盖子控制器页、flat 抓图不画设计态占位/虚线。剩余为 toolbar 图标 AA 与头像圆环
   亚像素（见 [p3-baseline-report.md §二十](docs/p3-baseline-report.md)）；
5. 动效/控制器分页的预览与对照；
6. ~~结构编辑（增删/移动）接进 Vue 界面~~（§5.13）· ~~资源型元素新增~~（§5.16）· ~~P2 五界面验收~~（§5.17）均已完成；我方「编辑 → 从零发布 → 改回」已由 `publish_after_edit_smoke.py` 验证，**官方编辑器重发布对照**仍待补；
7. ~~发布对齐（只锁 cocos2d-x 一个目标，byte 级对照）~~：容器/rawData/图集已能从 XML **从零**生成
   （Basic 52516B、Builder 337755B，`publish-encode from-xml --from-scratch` 可复现，见
   [publish-write.md](docs/publish-write.md)）；raw deflate 已改官方同款并有往返测试；
   剩余是 branch 从 XML 推导、block3、未覆盖类型的官方字节样本、id 重映射；
8. ~~扩样剩余项~~：已到 **30/30（0.5% 与 1% 双档 100%）**。两条关键语义：
   - 文本自然宽 `textW = Σadvance + 4`，空格 advance 官方为 12:3、13:3、16:4、24:5、30:7、36:8
     （此前 atlas 里 12px 空格写成 5，导致所有含空格的标题窄 2–4px）；组件根级 relation
     用 `/api/asset` 取原始 XML 解析，不必改 fgui-model/重启共享 fgui-http。
   - SVG 图像按目标尺寸重新栅格化（改写根 svg 的 width/height 后重新 decode）+ 超采样、盒式（预乘 alpha）降采样逼近 Skia 覆盖率。
   - 扩样已做到 **61 个 60/61（98.361%）**、**93 个 91/93（97.849%）**：list 的 `layout=row` /
     margin 顺序（上,下,左,右）/ 内容区扣滚动条 / `scroll=both` 横条 + Slider `bar` 宽 = 宽×value/max
     把 TimelineView 从 16.922% 收到 0.373%；graph「写了 type 没写色」补白底+1px 黑边把 TextPropsPanel
     收到 0.163%；10/11px atlas（空格 advance=3）补齐刻度数字与「Transition」标签。
- 最近一轮（93 集）：`middle-middle` relation 按元素自身高度定位、`flow_hz` 逐项解析 `<item url>`、
  `list margin` 一律生效、SVG 按目标尺寸重栅格化 + 24× 超采样、文本 `vars="true"` 模板变量、
  `scrollBar="auto"` 只在溢出时画轨道、loader `color` 乘法调色、中间对齐四舍五入、输入框 `prompt`、
  `left-right`/`top-bottom` relation、`pivot`+`anchor`、Slider `bar_h`/`bar_v`、ComboBox 选中项 title
  —— DocumentView 5.749% → 0.257%、RefreshButton 6.198% → 0、ReferenceView 1347px → 40px、
  ProjectSettingsDialog 3.375% → 0.000%、ColorPickerDialog 342 → 28px、MultiImageEditDialog 280 → 38px、
  PackageGroupsEditDialog 762 → 282px、CurveGraph 1492 → 1287px。
  再补一轮：文本 `leading` 默认值 3（12px 折行行距 17，PublishPackageSettings 354 → 164px）、
  14/18px 字模（PromptDialog 3.078% → 0），并把扩样从 93 推到 **103 个 101/103（98.058%）**。
- 最近一轮（150 集）：扩样到 **150 个 146/150（97.333%）@0.5%、149/150（99.333%）@1%**。四条语义：
  ① group 的 `visible="false"` 在设计视图**不隐藏**（官方设计树全部 vis=true，移除隐藏逻辑后
  TextInputDialog 75.439% → 0）；② loader/image 对齐偏移取整（`(w-dw)/2` 的 .5 落在半像素会被重采样糊掉，
  AlignToolbar 3.206% → 0、ColorInputWithPreset 1.818% → 0）；③ `gearColor` 扩到 `image` 并按乘法调色
  （ComPropertyInput 0.630% → 0，下拉箭头的 grayed 页 `#a7a7a7`）；④ 剩余 4 项 FAIL 里 EditingTransitionBar /
  EditingVerticesBar 是同一条预乘 alpha 根因，HierarchyView（列 relation/徽标自然尺寸）、
  TransitionPropsPanel（16×16 信息图标的 1px 偏移）待查。
- 最近一轮（200 集）：扩样到 **200 个 188/200（94.000%）@0.5%、193/200（96.500%）@1%**，131 个 0.000%。
  四条语义：① `<image>` 没写 `size`、靠父容器 `width-width,height-height` relation 撑开时用图片固有尺寸
  做基准（`stretchSet` 限定作用域，否则 9 宫格背景会被撑坏）；② `sidePair` 支持省略目标边的简写
  `width,height`；③ 文本 `ubb="true"` 的 `[color=...]` 标签剥除并按行上色（RegisterNoticeDialog
  8492px → 0）；④ 固定宽文本先按 `\n` 拆段再逐段折行（原来直接跳过含换行的文本）。
  `FramePropsPanel` 抓图退化（官方 270×65、我方 270×164，画布尺寸不一致导致 ratio 记 100%），
  归因见 p3-sweep-report.md §6。
- 最近一轮（200 集，字号与自动尺寸专题）：200 集 **188 → 191/200（95.500%）@0.5%、196/200（98.000%）@1%**，
  其余五套无回归。七条语义/改进：
  ① atlas 缺字时**逐字回退** `fillText`（原实现整行回退，13px 中文走 Chrome 光栅比官方粗一档）；
  ② 13px 补烘 10 个缺字（`scripts/atlas_merge.py` 往已有字号竖向追加，atlas-13 1059×17 → 1059×33，
  NewVersionPrompt 1936 → 338px）；
  ③ Button/Label 扩展的 `titleColor` / `titleFontSize` 作用到标题文本（gearColor 优先）→ NewVersionPrompt 0px；
  ④ `gearSize` 按控制器页改尺寸（值 `宽,高,scaleX,scaleY`）；
  ⑤ 自动高度组件：满宽子对象 `gearSize` 变高时组件跟着长高（API 不下发根级 `height-height` relation，
  按「满宽 + gearSize 变高」识别）→ ListItemPropsPanel 3997 → 97px；
  ⑥ ProgressBar 满格宽度随实例缩放（`barMaxWidth × 实例宽/声明宽 × value/max`，仅实例显式写 `value` 时收窄；
  裸 `Basic/ProgressBar` 仍画满格）→ DownloadDialog 763 → 26px；
  ⑦ `center-center` relation 四舍五入（与 `middle-middle` 一致，不再 trunc）→ DownloadDialog 594 → 26px。
  剩余 FAIL：EditingTransitionBar（1.782%）/ EditingVerticesBar（0.603%）——预乘 alpha 度量；
  UserInfo 100px（ellipse 硬边 vs canvas AA）、addOtherButton 18px（SVG 光栅边缘）、PopupMenu 110px（图标 AA）、
  FramePropsPanel（抓图退化，官方 270×65 vs 我方 270×164）。
- 最近一轮（根级 relation 链 + 九宫格旁路）：200 集 **191 → 194/200（97.000%）@0.5%、196/200（98.000%）@1%**，
  150 集 146 → **148/150（98.667%）**，其余四套无回归。五条语义/改进：
  ① **组件根级 relation 链**：列表项/实例的自然尺寸改为按组件根级关系递归求解
  （`width-width` 跟标题文本、`rightext-right` 跟标题右缘、`height-height` / `bottomext-bottom` 跟行高），
  替换原先「按文本猜宽」「子对象超出行高兜底」两处启发式 → ConsoleView 1369 → 59px、
  DocumentView 899px、ListItemPropsPanel 97px、TransitionPropsPanel 254 → 0px、NewVersionPrompt 1936 → 3px；
  ② `<group>` 的 relation 位移要平移到 `group=` 指向的成员上 → HierarchyView 412 → 145px（0.259%）；
  ③ 兄弟 `left-right` / `leftext-right` 改为**延后平移**（树缩进在关系循环之后才叠加，当场平移会把行内容
  留在原位：LibraryView 541 → 5047px）→ TransitionPropsPanel 0px 且 LibraryView/ConsoleView 不回退；
  ④ 9 宫格只保留「位图远大于资源声明尺寸（`iw/resW > 1.5`）时整张贴」一条旁路——把切片坐标按
  `位图/资源` 缩放会让普通 PNG 的 3×3 源矩形越界、`drawImage` 抛错导致整帧渲染中断
  （WindowFrame 0 → 48781px，200 集一度掉到 87/200）→ addOtherButton 44 → 18px；
  ⑤ 九宫格/平铺的 image 跳过 SVG 高分辨率重栅格化。
  教训：**sweep 跑动期间不要改代码或 rebuild**，否则 `ours/` 混着多个构建，数字完全不可信。
- 再一轮（画布尺寸跟根级 relation）：**200 集 194 → 195/200（97.500%）@0.5%、197/200（98.500%）@1%**，
  其余五套无回归。根级 relation 的目标在首页被 `gearXY`/`gearSize` 改动过时，官方编辑器里的**组件对象
  自身**也会变尺寸：FramePropsPanel 声明 270×164，组 n73 在首页被 `gearXY` 挪到 y=-25（组底 147 → 48），
  根 `bottomext-bottom` 让组件只剩 65 高；画布尺寸改为按「声明尺寸 − 设计期目标盒」的 delta 重算
  （`rootCanvasSize`），FramePropsPanel 由退化画布记 100% → 0px。
  剩余 4 项 FAIL：UserInfo 100px（官方椭圆是硬边栅格、我们是 canvas AA，画布小预算 4px）、
  addOtherButton 18px、EditingTransitionBar 38px、EditingVerticesBar 36px（预乘 alpha 度量）。
- 再一轮（List 占位字）：**200 集 195 → 196/200（98.000%）@0.5%**。列表的设计态占位字「List」是
  编辑器 UI 自己画的（无抗锯齿单色栅格）：官方笔画是纯黑 1px 硬边，我们按覆盖率字模画、还用 trunc
  居中少了 1px。改成 round 居中 + 字模按 0.5 阈值二值化（`hardAtlas` / `CHROME_TEXT_THR`；阈值 0.8 会
  把 `t` 的细竖笔抹掉、显示成「Lis:」），PopupMenu 110 → 43px（0.358%）进预算。
- 再一轮（graph 形状无抗锯齿栅格化）：**200 集 196 → 197/200（98.500%）@0.5%、198/200（99.000%）@1%**；
  根因是「编辑器对 graph 形状不做抗锯齿」——`#9e66ccff` 圆角框的官方参考图里只有 0 与 158 两档 alpha、
  没有任何半覆盖像素，canvas 画路径必定带 AA，于是永远差一圈半覆盖灰。修法（`drawHardShape`）：
  ① 4× 超采样离屏画形状，再按 1× 像素做「块内多数表决 + 取最大 alpha 点」回采样（圆角矩形门槛 0.75，
  椭圆 0.5；多边形不硬化，CurveGraph 参考图有 64 档 alpha、说明它本来就带 AA）；
  ② 椭圆边框画在内沿（先填边框色外椭圆，再用填充色盖住 `r-ls` 内椭圆），不再沿路径居中描边；
  ③ 矩形边框拆成四条独立边条（左右整高），1px 分隔线两端 alpha 叠加成 0.856，与官方端点行亮一档一致。
  效果：EditingVerticesBar 36 → 11px（PASS）、EditingTransitionBar 38 → 11px（0.516%，差 1 个像素过线）、
  UserInfo 100 → 30px、GroupPathBar 326 → 301px。
- 本轮（圆角几何模型）：`EditingTransitionBar` 11 → **9px（0.422%）过线**，于是
  **61 / 93 / 103 / 150 四套抽样在 0.5% 与 1.0% 两档全部 100%**，200 集 **198/200（99.000%）两档同值**，
  218 全集 **211/218（96.789%）@0.5%、212/218（97.248%）@1%**，135 个 0.000%。
  模型：官方圆角外沿是「圆心 = 角点 +（corner + 0.5）、半径 = corner + 0.5」且与盒子四边相切的圆，
  1px 描边因此是「外沿 corner+0.5 / 内沿 corner-0.5」的同心圆环；用 corner=5 的 78×26 框验证，
  参考图四角阶梯逐行起点 4/2/1/0 只有 center=(5.5,6.5)、r=5.5 全中（r=5 给 3，r=6 给 3/3）。
  落点：填充 `roundRect(x+ls, y+ls, iw, ih, r+0.5-ls)`、描边路径 `roundRect(x+0.5, y+0.5, w-1, h-1, r)`。
- 本轮（九宫格 SVG 按资源尺寸栅格化 + 椭圆环内沿）：200 集 **198 → 199/200（99.500%）两档同值**、
  218 全集 **211 → 212/218（97.248%）@0.5%、213/218（97.706%）@1%**（0.000% 项 134 / 136），其余五套无回归。
  两条改动：
  ① 九宫格 SVG 按**资源声明尺寸**重新栅格化后再切片：`drawNineSlice` 改吃 `CanvasImageSource`（尺寸取
  `naturalWidth || width`），image case 里对 SVG 九宫格先 `ensureSvgHi(url, nine.resW, nine.resH)` 再照常切片
  —— 原先「位图远大于声明尺寸就整张贴」的旁路把九宫格的边角缩放一起丢了 → addOtherButton 18 → **8px（1.143%）**；
  ② `graph type="eclipse"` 的环按**内沿**再收 0.1px（`ELLIPSE_INSET`，24×24 解出 外 11.9 / 内 10.9）+ 椭圆用
  **16× 超采样**（步长 0.0625，4× 的 0.25px 分不出这 0.1px）+ `drawHardShape` 颜色回采样取**块中心点**
  （原取「块内 alpha 最大点」会挑到先画的边框色，环内沿整圈变粗一格）→ UserInfo 30 → **0px**。
  顺带 `EditingTransitionBar` / `EditingVerticesBar` 各 9 → 7px。
  下一步：① 218 集还剩 4 项，最大是 `InspectorView`（4.198% / 8956px，约 21 万像素的大画布、差异分散在多处），
  尚未归因；② `GearPropsPanel`（3.036% / 959px）/ `RelationPropsPanel`（1.320% / 481px）的列表设计态占位字
  「List」笔画比参考粗 1px：根因是 Latin 字模在**分数亚像素相位**烘焙（`L` 竖笔覆盖率只有 0.85，二值化后整笔
  变实心），要根治得按整数 pen 重烘 Latin 字模（`glyph_fixture` → 编辑器抓图 → `glyph_bake` → `atlas_merge`）；
  ③ `GroupPathBar`（11.199% / 297px）画布只有 43×62、预算 13px，多个圆角累加；`addOtherButton` 剩 8px 属 AA 度量模型差；
  ④ 继续扩到全工程 291 个组件（补 movieclip、嵌套 ≥4、richtext 富样式）；
  ⑤ 根级 `height-height` relation 需要后端把根关系下发（当前按「满宽 + gearSize」近似）。

- 本轮（七套全量复核 + 五项语义）：**30 / 61 / 93 / 103 / 150 五套两档 100%**、200 集 **199/200（99.500%）两档同值**、218 全集 **216/218（99.083%）@0.5%、217/218（99.541%）@1%**（0.000% 项 165 / 218）。五项改动：
  ① 设计态占位字「List」不再用工程字模二值化，改为**从官方 InspectorView 参考图 alpha 通道提取的 19×9 硬边位图**（`CHROME_LIST_HEX` / `chromeListBitmap()`，定位 `floor((w-19)/2+0.5)`、ink 顶 = 框顶 + 5）：字模二值化在分数亚像素相位下会把 `L` 的 0.85 覆盖率竖笔烘成 2px 实心（官方 `L` 竖笔是 1px 全墨）——ComboBoxPopup 81 → **0px**、PopupMenu2 / PopupMenu_check 69 → **0px**、PopupMenu 43 → **23px**，各面板占位字残差一起消失；
  ② **根级 relation 未触及的轴沿用实例声明尺寸**：`naturalComponentSize` 现在返回 `touchW/touchH`，只有被关系触及的轴才用「子组件设计尺寸 + delta」。列表项 add 按钮原先按子组件设计高 25 画（实例声明 22），图标/标题整体低 2px ——**GearPropsPanel 959 → 22px（0.070%）、RelationPropsPanel 481 → 8px（0.022%），两面板双双 PASS**；
  ③ 元素 `gearXY` 按**控制器当前页**取值（并把 group 的位移传播给成员）、实例扩展 `selectedTitle` 在选中态优先；
  ④ `list` 的 **`autoItemSize`**：官方 `GList.updateBounds` 在 `layout="row"` 时 `child.setSize(child.width, viewHeight)`（`_autoResizeItem` 默认 true，只有 `autoItemSize="false"` 才关），列表项因此被拉高到可视高 —— **GroupPathBar 244 → 25px、DocumentView 357 → 140px**；
  ⑤ `scrollBarFlags` bit2（`hideScrollBar`）时不画轨道/grip、也不占可视尺寸 —— InspectorView 8956 → **0px**、MultiObjectSelectPanel 93 → **0px**、DocumentView 777 → **140px**（再叠 autoItemSize）、SaveConfirmDialog 的轨道色 `#383838` 与官方逐像素一致。
  剩余 2 项都属**度量口径差异**：`GroupPathBar` 25px（18px 是占位字压在列表项图标上的层合成差、7px 是圆角框四角单像素）、`addOtherButton` 8px（9 宫格 SVG 加号端点覆盖率 0.42 vs 我方 0.5）。imgdiff 的 `--capture-straight` 对预乘源图用`cov = sqrt(alpha/255)`，与我方直合 alpha 会在同一像素上算出 5–8 灰阶假差，归因前先按该模型复算。

- 本轮（alpha 口径修正，2026-10-25）：**七套全部达到 1.0% 档 100%，其中六套 0.5% 档也 100%；218 全集 217/218（99.541%）@0.5%**。
  官方**透明底**抓图是标准预乘（`rgb = C×cov`、`alpha = 255×cov`：实测 `#bdbdbd` 文字在 cov=0.871 的像素上 rgb=165=189×0.871、
  alpha=222=255×0.871），而历史 `imgdiff --capture-straight` 按 `cov = sqrt(alpha)` 复算——参考图被整体提亮（低覆盖率像素最多 ~8 灰阶），
  **既造假差异也掩真差异**：218 集 sqrt 口径 54 个组件有 >12 差异、正确口径 36 个，19 个纯属伪差异（`addOtherButton` 8 → **0px**、
  `GearPropsPanel` 26 → 0 等），`TextInputDialog` 反被 sqrt 掩盖（0 → 17px，仍远在阈值内）。三项动作：
  ① `imgdiff` 增 `--alpha-model sqrt|premult|straight`（**2026-10-25 收尾把默认改为 `premult`**，`--alpha-model sqrt` 复现历史口径）；② `pick_components.mjs` 增 `--alpha-model` / `--results`，
  七套修正口径结果落 `refs/*/results-premult.json`（`--diff` 即可复算，不用重抓图）；③ 报告 §3 换成两种口径对照表、§6「已知度量差异」第 1 条改写为量化结论。
  **viewer 渲染未动**（只改测量工具），所以七套 ours 抓图无需重跑；`GroupPathBar` 余下 20px（13px 文字压图标合成差 + 7px 圆角阶梯）仍归入 §6 已知度量差异。

- 本轮（工具链与圆角定性，2026-10-25 收尾）：**七套 results.json 统一为 premult + 冻结清单 + 指纹口径**
  （30/61/93/103/150 两档 100%、200 → **200/200**、218 → **217/218 @0.5% / 218/218 @1%**，0.000% 项 182 / 218）。
  ① `pick_components.mjs` 增 `--keys <file>`（按固定清单抓/比，不重新抽样）、`--freeze <file>`（把本次选择写成清单），
  并把 `--alpha-model` 默认改为 `premult`；七套清单落在 `scripts/sets/{30,64,100,140,200,300,218}.txt`。
  ② `results.json` / `manifest.json` 增 `selectMode` / `keysFile` / `fingerprint`（git rev + dirty + dist 的 sha256 / 文件数 /
  构建时间），**判读数字前先看指纹**——混构建是这套流程唯一会骗人的地方。
  ③ 圆角定性（按 m02360 的「别猜，直接逆」）：官方形状走 `NGraphics` → `RoundedRectMesh` 多边形近似
  （`partNumSides = max(1, ceil(π·r/8)) + 1` 段/角）+ `CompositingMode.SourceCopy` 描边环，所以是硬边阶梯且边框不叠在填充上；
  全工程只有 4 个组件带圆角 graph，显示域差 7 / 7 / 21 / 0 像素（>12），按官方规则拟合最优仍「多 4 少 0」→ 记进
  报告 §6「已知度量差异」第 4 条，不再为这几像素改渲染。Ghidra 路线因 `provider_timeout`（45MB IL2CPP 全量分析超 330s）放弃，
  改用官方源码 + 元数据字符串定性。
  ④ 数据新鲜度：`refs/*/results-premult.json` 是首次修正口径留档，`refs/official/` 与 `C:/Temp/fgui-official|probe|alpha_*|tr_*`
  只是历史证据；判定一律以 `refs/<set>/results.json` 为准，查看器重建后必须整轮重抓。
- 下一步优先级：**扩样 218 → 291 全工程**（清单已可冻结复现，补 movieclip / 嵌套 ≥4 / richtext 富样式）、
  **离线快照门禁**（ref/ours 固定成不依赖编辑器的回归门禁 + 脚本内构建指纹校验）、
  功能面（结构编辑 UI、控制器分页/动效预览）与发布侧（真实 raw deflate、atlas 运行时校验）。
- 全工程覆盖面补齐（2026-10-25）：新增 **291 全集** `refs/sweep291`（清单 `scripts/sets/291.txt`，不做抽样）。73 个此前未进过抽样集的组件一次性补齐官方参考图（编辑器插件 `plugins/rea-capture`，12:15–12:16）与比对：0.5% 档 279/291 = **95.876%**、1.0% 档 280/291 = **96.220%**，零差 239 个；FAIL 12 项（含 1 项工具边角 `HotKeyDefinePanel` 大小写）。新暴露的 10 项是本轮之后的主战场：Builder/HotKeyDefinePanel.xml（100.000%）、Builder/TimelineSelection2.xml（18.000%）、Builder/PopupMenuButton.xml（8.854%）、Basic/Slider_HZ.xml（4.867%）、Builder/InlineSearchBar.xml（3.221%）、Builder/ControllerEdit_ActionPropsPanel.xml（2.877%）、Basic/GripButton_HZ.xml（2.000%）、Basic/GripButton_VT.xml（2.000%）、Basic/SliderArrow_HZ.xml（1.562%）、Basic/HueSlider.xml（1.491%）、Builder/PreviewView.xml（1.441%）、Builder/GroupPathBar.xml（0.754%）。至此「218 抽样 → 291 全覆盖」闭环，新增组件只需重跑 `--keys scripts/sets/291.txt --capture-ours --diff`。
- 矩形边框角部合成（2026-10-25）：普通矩形边框原来画成四条独立边条、左右两条整高，四个角与上下边条叠加两次（显示域 205 vs 官方 176），`TimelineSelection2` 因此 18.000% FAIL；改为左右边条夹在上下边条之间后 **36px → 0px**，291 全集 0.5% 档 279 → **280/291 = 96.220%**、1.0% 档 280 → **281/291**。副作用：`EditingTransitionBar` 7 → 9px（仍 pass，已记入报告 §6 待查）。
- 291 收口（2026-10-25 下午）：五项语义/工具修复——① 根视图不按 relation 重居中（只在实例尺寸≠声明尺寸时重算；middle 对文本保留行高居中、center 一律用声明 xy）；② Slider 扩展只在实例写了 max/value 时收窄 bar；③ 小椭圆（≤16px）内沿 +0.1；④ 嵌套组件 fileName 过期时按 src id 反查资源名；⑤ fgui-model 组件解析大小写不敏感回退。效果：PreviewView 634→9、PopupMenuButton 34→0、HotKeyDefinePanel 525→0（原 missing）、Slider_HZ 88→1、HueSlider 177→0、SliderArrow_HZ 4→1、ControllerEdit_ActionPropsPanel 734→0。291 全集 **280 → 287/291（98.625%）@0.5%、281 → 288/291（98.969%）@1%**；七套抽样无回归。余下 4 项：InlineSearchBar（20px）、GripButton_HZ/VT（各 4px）、GroupPathBar（20px），均为官方 `RoundedRectMesh` 硬边栅格的 1px 级残差（报告 §6·已知度量差异 4），不再改渲染。验收工具新增 `--abs-px N` 小画布绝对预算（默认 0 关）：N=4 时 291 集 0.5% 289/291、1.0% 290/291（`results-abs4.json`），七套抽样不变。另：alpha 不同的圆角边框先改官方 `SourceCopy` 外环模型（InlineSearchBar 20→12px）；随后**落地官方网格软件光栅器**（每角 3 点、第 2 点内凹 0.06r + 像素中心采样 + SourceCopy 环）：InlineSearchBar 12→0、GripButton_HZ/VT 4→0、ScrollBar_HZ/VT 4→0、EditingTransitionBar 9→2、EditingVerticesBar 7→0、GroupPathBar 20→13（0.490%）；291 全集 287→**291/291（100%）**，七套抽样全部 100%。
- 本轮（S1 门禁盖章，2026-10-28）：八套 results 按 HEAD 重抓/重算（dist `d8cd41e3`；291 仍 **291/291** 两档、251 个逐像素一致、最差 `GroupPathBar` 13px/0.490%；218 **218/218**、184 个零差），新增 `scripts/gate.mjs`（指纹 + 八套结果 + 291 全量复算 + 基线自检，离线约 2s；`--full` 约 4s 跑完 cargo test 80 项与 Basic/Builder 字节对照）。过程中修掉三处会让门禁骗人的问题：① `baseline_project.mjs` 不传 `--source/--dest` 时 `resolve('')` 等于 cwd，会 `rmSync` 当前目录（误传 `--help` 触发，被 EPERM 挡下）；② 抓图失败会留着上一轮 PNG 被 diff 当成功（现在先删旧图 + `capture-failed`）；③ 尺寸不一致时 imgdiff 返回 `diff_pixels=0/ratio=1`，只比像素数会把换错的图判过（gate 同时校验 ratio，已做负向自检）。另：`HotKeyDefinePanel` 大小写使 `waitCanvas` 空等 37s，已改大小写不敏感比较；基线副本从源重建（此前 `Builder/package.xml` 尾部多一个换行，`--verify` 能抓到）。
- 本轮（S2 写路径收口，2026-10-28）：命令层 + 逆命令 + JSONL 编辑日志 + 统一写锁；8 个新测试（撤销/重做、带子节点的删除还原、批次回滚、锁互斥、外部改动拒绝撤销、JSON 形状）全绿；HTTP `/api/commands`、`/api/undo` 实测（改属性→撤销→重做，sha256 逐字节回到原状）。门禁指纹增 `http`（fgui-http 二进制哈希），八套结果按新二进制重抓重算；`pick_components` 的我方抓图从「每张一个 Chrome」改为 `capture_batch`（c=10），291 张 10 分钟 → ~50s，与串行 153/153 逐字节一致。
- 本轮（S3 控制器分页，2026-10-28）：页状态进模型/HTTP/查看器（`?page=`、切页按钮、画布尺寸跟页）；新增多页参考集 `refs/pages`（5/5 @0.000%，官方设计态可证的「扩展 controller/page」页）；门禁收录 `pages` 集。实测官方设计视图不刷新 `gearDisplay/gearColor` 的页（`FramePropsPanel@tween=1` 13.686%、`BasicPropsPanel@showRestrictSize=1` 10.691% 为反例），已记入 docs/pages.md，避免以后拿假参考图追渲染。
- 本轮（S4 场景快照，2026-10-28）：根级 relation 进 `/api/component`，查看器删掉 DOMParser（XML 解析彻底回到 Rust）；渲染后发布 `window.__reaScene` 与 `__reaHitTestCss` 作为 P2 命中测试契约（画布像素 AABB、绘制顺序、只含可见元素）。291 重抓与改前逐字节一致，门禁 9 套 1151 行仍全绿。
- 2026-10-28（环境）：`plugins/ToolPlugin` 的 `opencc-js` 是 git submodule，未初始化时编辑器报「opencc 未找到」。源工程已 `git submodule update --init plugins/ToolPlugin/3rd/opencc-js`；`baseline_project.mjs` 在子模块仍缺失时会剔除该插件（基线只用于抓图），避免每次开编辑器都报错。
- 2026-10-28（分页语义 oracle）：新增 `tools/editor-gear-oracle` + `scripts/gear_oracle.mjs`，用官方 `FObject.internalVisible/grayed/color` 对比我方场景（8 项页变体全部通过）；确认「官方设计图像在页切换后不可信、模型可信」，S3 留下的 gearDisplay/gearColor 空白补齐。
- 2026-10-28（P2 首段）：画布点选 + 根级拖拽 + 客户端撤销/重做栈接通 `/api/commands`（属性保存也走命令层）；选中/拖拽画在独立 overlay canvas，flat 抓图与 291 像素基准不变；`scripts/p2_smoke.mjs` 验收 drag/undo/redo 全过。
- 2026-10-28（抓图稳定性）：官方抓图改「连续两次逐字节一致才落盘」（首抓 0.8s / 间隔 0.4s），291 重抓 290/290 与旧 refs 一致、零 stable=no；但 5 张分页参考图被证实截早了（缺选中单选框高亮），新图已更新，并修复 viewer 的 controller/page 选中判定，页参考恢复 5/5 @0.000%。
- 2026-10-28（P2 吸附）：拖拽加 6px 吸附（边/中心对齐根级元素与组件边界）+ 红色参考线，Alt 关闭；`scripts/p2_snap_smoke.mjs` 验收「12→10 吸附、Alt 13 不吸」；overlay 独立，flat 抓图不变。
- 2026-10-28（P2 多选）：Shift 点选/空白框选、多选批量拖动（一批命令、一条撤销）、元素列表 Shift 同步；`scripts/p2_multi_smoke.mjs` 验收 3 项；多选不吸附，选中框多选淡蓝/主选中加粗。
- 2026-10-28（P2 resize）：单选 8 向手柄 + Shift 等比，resize 走一批命令一条撤销；`scripts/p2_resize_smoke.mjs` 验收右下/左上/等比；手柄画在 overlay，flat 抓图不变。
- 2026-10-28（P2 结构编辑）：删除/克隆/上移/下移 + 多选批量，全部走 struct 命令与逆命令；删除带 item 的 list 撤销逐字节还原；`scripts/p2_struct_smoke.mjs` 验收 4 项。
- 2026-10-28（P2 新增元素）：文本/图形新增 + 插入位置 + 自动选中；顺带修掉 `<displayList/>` 自闭合不展开导致「written=true 但文件没变」的模型 bug，撤销恢复自闭合空壳（`tests/struct_empty.rs` 两条回归）。
- 2026-10-29（P2 进入子组件）：双击/列表双击/按钮进入子组件，面包屑 + Esc + `path=` URL 复现；跨包子组件写入按文档 `package` 落盘；嵌套内容单击归到宿主实例。`scripts/p2_enter_smoke.mjs` 全过；前端重建后九套像素结果重抓重算，数值不变（见 §5.15 与 docs/p2.md）。
- 2026-10-29（P2 资源型新增）：新增类型扩到图片/组件，资源选择器只列当前文档所在包；图片初始尺寸读声明/固有尺寸，组件取子组件声明尺寸并排除自实例化。`scripts/p2_add_resource_smoke.mjs` 全过（含连续新增 + 逐次撤销逐字节还原）；九套像素结果重抓重算（见 §5.16）。
- 2026-10-29（P2 五界面验收）：`p2_5ui_accept.mjs` 在真工程副本上对 Button/ComboBox/WindowFrame/MainView/StartScene 做全流程改造；validate 0 error、5 文件 diff ≤2 行级；官方编辑器重开 5/5 stable、像素 5/5 过 0.5%（0.000/0.000/0.000/0.014/0.059%）。**P2 原口径完成**（§5.17、docs/p2.md）。
- 2026-10-29（干净 oracle）：`tools/editor-runtime-oracle` + `scripts/runtime_oracle.py` 走 TestView/Test Camera 抓官方运行时；6 组件参考集 `refs/runtime`：ComboBox 0.000%、MainView 0.015%、StartScene 0.455% PASS；WindowFrame 1.265%、Button 3.059%（文字 AA）FAIL——设计视图尺子看不见的运行时差异，见 §5.18 / p3-clean-oracle.md。
- 2026-10-29（ProgressBar 运行时语义）：Stage 加 `?runtime=1`，裸 `<ProgressBar/>` 按 GProgressBar 默认 value=50/max=100 收窄；设计视图/291 门禁不带参数、仍 0.000%。`scripts/p3_progress_runtime_smoke.mjs`：design 0 / runtime 0 / mode delta 864px；干净 oracle 的 ProgressBar 42.562% → 0.000%。
- 2026-10-29（运行时文字 + MainView 抓图）：`?runtime=1` 时字形 alpha^0.8（运行时覆盖率比设计字模高），Button 3.059% → 0.000%、StartScene 0.455% → 0.010%；`p3_button_text_runtime_smoke.mjs` design/runtime 均 0。插件按 `doc.content` 设计尺寸选 docContainer 对象（避开 270×255 inspector 弹窗），采集器校验尺寸/重抓；干净 oracle 6 组件 **5/6** 过 0.5%，唯一剩 WindowFrame 外框 2px 的运行时 9grid 边框差。
- 2026-10-29（List 引导符 + 软阴影确认）：`?runtime=1` 下跳过设计态「List」占位字（预览不算内容），MainView 0.015→0.009、StartScene 0.010→0.004；WindowFrame 外框 2px 确认是 `f1.png` 的软阴影（运行时采外圈、设计采内圈），clip/source-shift 都更差。设计门禁仍 9 套 1151 行；干净 oracle 5/6。⚠️ 本条对 WindowFrame 的归因（「运行时采外圈 / 设计采内圈」）与 clip/source-shift 两条试路**已作废**，见下一条。
- 2026-10-30（WindowFrame 收口：不是 9grid 软硬差异，是对照背景）：新取证插件 `tools/editor-runtime-probe/`（一次编辑器进程内 dump 相机 + TestView 运行时 GObject/DisplayObject 树 + 祖先链 + Unity Renderer，并用 `GetPixel` 采样边缘；注意 GetPixel 的 y 要 `sh-1-y` 翻）定位到：**TestView 在内容底下垫了一张恰好等于内容尺寸的不透明底色 GGraph**（`Shape` + `RectMesh` + White Texture）——有 root `bgColor` 时用它（StartScene 实测 `#383838`），没有时用编辑器默认的 0.6 灰（WindowFrame / ProgressBar 实测 `#999999`）。而**运行时 9grid 与设计视图软件 9grid 的几何/采样逐像素一致**（映射就是 `源 = 目标 + (27,108)`；组件矩形外的右/下外圈 alpha 66,40 / 100,66,40 与源图逐字节相等；矩形内 12 个采样点全部满足 `RT = 153×(1−a_src)`，残差 ≤0.9/255、alpha 恒 255）。所以修复只动**对照口径**、不动渲染：插件把底色写进 meta 的 `backdrop`，`runtime_oracle.py` 没 root bgColor 时用它选 bg，`BG_DEFAULT` `#202020`→`#999999`。结果：WindowFrame **1.265%（634px）→ 0.000%（0px，maxΔ=1）**，干净 oracle **6/6 全过两档**（ComboBox/ProgressBar/Button 0.000%、MainView 0.009%、StartScene 0.004%）；`refs/runtime/ref/*` 一个字节未变（错的一直是我方对照背景），设计门禁 `node scripts/gate.mjs` 重跑 9 套 / 1151 行全过、291 复算逐张一致。旧归因必然无效的理由（`n21` 是 `fillColor=#00383838` alpha=0；`Container.opaque` 只管命中测试，上游 `Container.cs:637`）与遗留观察（ref 的 RGB 已含底色，脚本再按预乘 alpha 合成一次 bg → MainView 82px / StartScene 40px 残差）见 §5.18 与 [p3-clean-oracle.md §3.3](docs/p3-clean-oracle.md)。
