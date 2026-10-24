# P3 glyph atlas 生产化清单

> 覆盖矩阵、缺档比例、回退计数与字体许可风险。数据源：基线工程 `C:/Temp/fgui-baseline`
> （由 `D:/git-clone/future_lab/fgui_lab` 重置，见 `scripts/baseline_project.mjs`），
> 当前仓库 HEAD `c2afd9e`。本文所有数字可用第 7 节命令复现。

## 0. 结论速览

| 指标 | 数值 | 说明 |
| --- | ---: | --- |
| 工程 `<text>` 元素 | 618 | 294 个 XML；空 `text` 54，非空 564 |
| 实际用到的 (字号, 字重) | 10 种 | 全部 normal；bold/light 零使用；20/32 零使用 |
| 有 atlas 的字号 | 12 / 16 | 各 normal+bold 两套，484 字模/套 |
| 缺档（无字号 atlas） | **21 / 618 = 3.40%** | 非空口径 21/564 = 3.72% |
| 缺字（有字号、缺字形） | **21 / 564 = 3.72%** | 全部因空格；含多行文本换行被替换成空格 |
| 总体回退（元素级） | **42 / 564 = 7.45%** | 含空文本 42/618 = 6.80% |
| 运行时字符集覆盖 | **484 / 604 = 80.13%** | text+title 并集；text-only 口径 484/485 = 99.79% |
| 6 基准组件像素 diff | 5×0.000% + MainView 0.051% | 与 P3 基线报告一致 |

> **2026-10-24 更新**：已装字号扩到 **10/11/12/12\|bold/13/16/16\|bold/24/30/36**
> （10/11 为 ASCII+部分 CJK 的 114 字、13/24/36 为 StartScene 子集 111 字、30 为 ASCII 95 字，
> 空格 advance 分别为 3/3/3/—/3/4/—/5/7/8），见 §6.1。下表统计的是扩容前的 12/16 口径。

一句话：**字号覆盖不是唯一缺口。**只按 `<text>` 统计，回退率是 7.45%；把扩展
`title`（Button/Label/ComboBox/ProgressBar/Window 在运行时写入文本控件）算进字符集后，
当前 atlas 只覆盖 80.13% 的运行时字符，且空格永远缺字模（`glyph_fixture.mjs` 主动过滤）。

## 1. 统计口径

- 矩阵只统计 XML 里真实出现的 `<text fontSize="…" bold="…">`，属性缺省时 `fontSize=12`、
  `bold=false`（与 viewer `case 'text'` 一致）。空 `text` 单列，回退率分母取非空元素数。
- 字体属性 `font`、`italic` 在基线 618 个 `<text>` 里全部缺省；`bold="true"` 出现 0 次。
- 语言包：`assets_en`、`assets_fanti` 都是 0 个 XML、0 个文本元素；`i18/` 有 3 个 XML
  但 0 个文本元素（空壳）。因此矩阵只来自 `assets/`，与源工程一致。
- 字符集覆盖另算：`text` 属性 + 扩展 `title` 属性并集（`scripts/collect_charset.mjs`
  默认口径；`--text-only` 可回退旧口径）。`title` 不是 `<text>` 元素属性，所以不进入
  元素级矩阵，但会真实产生字形需求。
- viewer 先把 `\r?\n` 换成空格再查 atlas；字符集/分类保持同一口径。

## 2. 覆盖矩阵（工程实际用到的组合）

| 字号 | 粗体 | 字体 | 文本元素 | 空文本 | 非空 | atlas 字号档 | 命中 | 缺档(无字号) | 缺字(字形) | 回退率 |
| ---: | --- | --- | ---: | ---: | ---: | :---: | ---: | ---: | ---: | ---: |
| 10 | normal | 默认 | 4 | 0 | 4 | **缺** | 0 | 4 | 0 | 100.00% |
| 11 | normal | 默认 | 8 | 0 | 8 | **缺** | 0 | 8 | 0 | 100.00% |
| 12 | normal | 默认 | 596 | 54 | 542 | 有 | 522 | 0 | 20 | 3.69% |
| 13 | normal | 默认 | 2 | 0 | 2 | **缺** | 0 | 2 | 0 | 100.00% |
| 14 | normal | 默认 | 1 | 0 | 1 | **缺** | 0 | 1 | 0 | 100.00% |
| 16 | normal | 默认 | 1 | 0 | 1 | 有 | 0 | 0 | 1 | 100.00% |
| 18 | normal | 默认 | 2 | 0 | 2 | **缺** | 0 | 2 | 0 | 100.00% |
| 24 | normal | 默认 | 2 | 0 | 2 | **缺** | 0 | 2 | 0 | 100.00% |
| 30 | normal | 默认 | 1 | 0 | 1 | **缺** | 0 | 1 | 0 | 100.00% |
| 36 | normal | 默认 | 1 | 0 | 1 | **缺** | 0 | 1 | 0 | 100.00% |
| **合计** | - | - | **618** | 54 | 564 | - | 522 | 21 | 21 | 7.45% |

- 缺档比例：**21/618 = 3.40%**（按非空 21/564 = 3.72%）。12/16 以外的字号完全没有 atlas，
  不是「字符缺失」，整段直接 `fillText`。
- 缺字：**21/564 = 3.72%**，缺字符只有空格 `{" ":21}`。其中 7 个是多行文本（`\n` 被
  viewer 换成空格），8 个是 `左 ->` 这类带空格标签，3 个 `ProjectSettings_quick` 提示语，
  2 个 `PlugInView_item`，1 个 `ReferenceView` 占位串。
- 未使用的候选组合（元素数 0）：`10|bold`、`10|light`、`12|bold`、`12|light`、`14|bold`、
  `14|light`、`16|bold`、`16|light`、`18|bold`、`18|light`、`20|normal`、`20|bold`、
  `20|light`、`24|bold`、`24|light`、`32|normal`、`32|bold`、`32|light`。
  即：**20 和 32 在基线里根本没用过；bold/light 也完全没用过。** 任务里点名的
  10/14/18/24 反而是真正需要的，此外还有任务清单外的 11/13/30/36。

### 2.1 缺档元素清单（21 个）

| 字号 | 数量 | 位置（assets/…） | 文本 |
| ---: | ---: | --- | --- |
| 10 | 4 | `Builder/inspectors/FrameValuePropsPanel.xml` ×2、`Builder/timeline/TimelineIndicator.xml`、`Builder/timeline/TimeTitleItem.xml` | `(100%)`、`标签`、`0` |
| 11 | 8 | `Basic/Input/XYInput.xml`、`Builder/timeline/TimelineNameItem.xml`、`Builder/timeline/TimelineView.xml` ×6 | `X`、`Transition`、`FPS: `、`24`、`frame:`、`24`、`time:`、`1s` |
| 13 | 2 | `Builder/NewVersionPrompt.xml`、`Builder/RecentItem.xml` | `新版本{0}可用，是否立刻更新？  `、`/Users/Documents/FairyGUI` |
| 14 | 1 | `Builder/dialogs/RegisterNoticeDialog.xml` | `[color=#ff9900]您好！…`（富文本标记） |
| 18 | 2 | `Builder/dialogs/PromptDialog.xml`、`Builder/dialogs/WaitingDialog.xml` | `操作成功完成`、`正在努力完成你的请求。。。` |
| 24 | 2 | `Builder/StartScene.xml` | `开始`、`最近打开项目` |
| 30 | 1 | `Builder/dialogs/AboutDialog.xml` | `FairyGUI Editor` |
| 36 | 1 | `Builder/StartScene.xml` | `欢迎使用 FairyGUI` |

### 2.2 按 package

| package | 文本元素 | 空 | 非空 | 缺档 | 缺字 | 回退率 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Builder | 556 | 19 | 537 | 20 | 21 | 7.64% |
| Basic | 61 | 35 | 26 | 1 | 0 | 3.85% |
| Test | 1 | 0 | 1 | 0 | 0 | 0.00% |

## 3. 字符集覆盖：text + title 的真实口径

`<text text>` 只覆盖了界面文案的一部分。FGUI 扩展组件把 `title` 写进文本控件，基线里
有 **715 个 `title` 属性、366 个不同值、449 个字符（120 个不在 `text` 字符集里）**，
例如 `Button title="查询依赖我的资源"`。只按 `text` 烘 atlas 会漏掉这些字：

| 口径 | 字符数 | atlas 覆盖 | 缺口 |
| --- | ---: | ---: | --- |
| 仅 `<text text>`（旧 `collect_charset.mjs`） | 485（含空格） | 484 / 485 = 99.79% | 空格 |
| **`text` + `title` 并集（新默认）** | **604** | **484 / 604 = 80.13%** | **120 个，含空格、`568@Cbkvw`、`与乘九于仅代依倍允…`** |

四套 atlas（12、12\|bold、16、16\|bold）都是 484 字模，覆盖率相同。`charset.txt`
（485 字，text-only）是当前安装包的来源口径，`pack.json` 的 `charsetCount=485` 也还是旧值。

实测例：`Builder/ReferenceView.xml` 渲染 4 个文本，`atlasFallback=4`、`atlasFallbackMissingGlyph=4`，
缺字符 `[" ","依","我","询","赖"]` —— 正是 `title="查询依赖我的资源"` 里的字。

## 4. 缺字回退：计数与日志（本次交付）

### 4.1 viewer（`apps/viewer/src/Stage.vue`）

`drawAtlasText()` 每次调用先计入 `atlasStats`，`renderOnce()` 开头重置，结束后写到 canvas
dataset；flat 抓图（`capture_stage.mjs --canvas-data`）和 `--eval` 都能直接读到：

| dataset 键 | 含义 |
| --- | --- |
| `data-atlas-text` | 本次渲染走 atlas 路径的文本元素数 |
| `data-atlas-hit` | 整串命中 atlas 的次数 |
| `data-atlas-fallback` | 回退 `fillText` 的总次数 |
| `data-atlas-fallback-no-size` | 原因：该字号没有 atlas |
| `data-atlas-fallback-missing-glyph` | 原因：atlas 有字号但缺字形（如空格） |
| `data-atlas-fallback-not-loaded` | 原因：atlas 图片/数据未加载 |
| `data-atlas-fallback-rate` | `fallback / text` 的百分数字符串 |
| `data-atlas-fallback-glyphs` | 缺失字符 JSON 数组（如 `[" ","依"]`） |
| `data-atlas-missing-key` | 缺字号时的 atlas key 列表（如 `24,36`） |
| `data-atlas-text-keys` | 本次实际用到的 atlas key 列表 |

`?atlas=off`（或 `atlas=0`）显式关闭 atlas 不计回退，避免把「对照实验」误报成缺字。
示例（实测）：

```text
Basic/Button      atlasText=1 hit=1 fallback=0 noSize=0 missingGlyph=0 rate=0.00%  keys=12
ReferenceView     atlasText=4 hit=0 fallback=4 noSize=0 missingGlyph=4 rate=100.00% glyphs=[" ","依","我","询","赖"] keys=12
StartScene        atlasText=3 hit=0 fallback=3 noSize=3 missingGlyph=0 rate=100.00% missingKey=24,36
```

### 4.2 构建侧

- `scripts/collect_charset.mjs`：默认扫描 `text` + `title`，打印 text/title/title-only 字符数；
  `--text-only` 保留旧口径。基线结果：`text-attrs 485`、`title-attrs 449`、并集 **604**、
  title-only **119**（`atlas_coverage.mjs` 会把 `\r?\n` 先归一化成空格，因此它报 text 484 /
  title-only 120；并集与覆盖率两边一致，差的 1 个就是换行/空格的归属）。
- `scripts/glyph_bake.py`：新增 `--charset <file>` 覆盖报告，烘焙后自动报告并写
  `charset-report.json`；新增 `--report-only --out <atlas-dir> --charset <file>` 只校验现有
  atlas、不重烘。报告含每套 atlas 的 `glyphs / charsetCount / missing / missingCount / coverage`，
  有缺口时打印 warning。空格用 `(space)` 显示。
- `scripts/install_atlas.mjs`：安装时读字符集，逐套计算缺失并写入 `pack.json` 的
  `charsetCoverage`；有缺口时打印 warning，但**不阻断安装**（口径是「先能装、再暴露缺口」）。
  实测当前安装包：`484/485 = 99.79%`（旧 485 字口径），新口径 `484/604 = 80.13%`。

### 4.3 基线侧

新增 `scripts/atlas_coverage.mjs`（Node 内置模块，无依赖），一次输出三节：

1. 覆盖矩阵（按 (字号, 粗体) 的实际元素数、命中/缺档/缺字/回退率）；
2. atlas 字符集覆盖（text+title 并集，逐套 listed missing）；
3. 6 基准组件的 viewer 实测：`capture_stage.mjs --eval` 读 dataset，再跑
   `imgdiff --capture-straight` 复核像素。

实测（2026-10-24，`flat=1&scale=1&bg=202020`）：

| 组件 | text | hit | fallback | no-size | missing-glyph | 回退率 | 像素 diff |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Basic/Button | 1 | 1 | 0 | 0 | 0 | 0.00% | 0.0000% PASS |
| Basic/Checkbox | 1 | 1 | 0 | 0 | 0 | 0.00% | 0.0000% PASS |
| Basic/WindowFrame | 0 | 0 | 0 | 0 | 0 | 0.00% | 0.0000% PASS |
| Basic/ProgressBar | 0 | 0 | 0 | 0 | 0 | 0.00% | 0.0000% PASS |
| Basic/ComboBox | 0 | 0 | 0 | 0 | 0 | 0.00% | 0.0000% PASS |
| Builder/MainView | 0 | 0 | 0 | 0 | 0 | 0.00% | 0.0399% PASS |

说明：`WindowFrame`/`ProgressBar`/`ComboBox`/`MainView` 的文本都在嵌套组件或
`title` 扩展里，`MainView` 自身 XML 没有 `<text>`（7 个 component，工具栏图标无文字），
所以 `atlasText=0` 是正常的，不代表 atlas 生效。真正验证 atlas 命中看 Button/Checkbox
（各 1 个 12px 文本、`data-atlas-hit=1`、像素 0.000%）。

## 5. 字体许可

### 5.1 已确认

- 抓图工程 `settings/Common.json` 的 `font` 为空字符串，表示使用官方编辑器默认字体；
  `fontScheme=["默认字体"]`。没有随工程携带任何字体文件。
- 用 PIL/FreeType 把 atlas 字模跟 Windows 候选字体逐字渲染比对（best MAE over ±2px）：
  12/16px × normal/bold 四组里 **Microsoft YaHei Regular（`msyh.ttc`）/ Bold（`msyhbd.ttc`）
  全面最接近**，且优势明显：
  - 16 normal：YaHei 0.281 < SimHei 0.332 < YaHei Light 0.338 < YaHei Bold 0.348；
  - 16 bold：YaHei Bold 0.246 < YaHei 0.390 < SimHei 0.450；
  - 12 normal：YaHei 0.304 < SimHei 0.329；12 bold：YaHei Bold 0.289 < YaHei 0.424。
- 本机字体来源：`C:\Windows\Fonts\msyh.ttc`（19,704,352 B，SHA-256
  `D79C55E68B1131EEA0CC1C47BE4F572D964F28C682E143DB2AD09C1E4CB07A3F`）、
  `msyhbd.ttc`（16,883,552 B，SHA-256
  `4508821B3DFFE01F0EF5E5326A3E60DF705A44633858811F67B6982DCE3F6EE6`）；
  系统 Windows 10 Pro 26H2（build 26300）。
- `msyh.ttc` 内 index 0/1（Microsoft YaHei / Microsoft YaHei UI）用 PIL 渲染结果完全一致，
  仅凭字模无法区分，能确认的是 family = **Microsoft YaHei**。

结论：**字模派生自 Windows 系统字体 Microsoft YaHei（Regular/Bold），不是 FairyGUI
随包字体。** `docs/p3-glyph-atlas-prototype.md` 也记录了抓图时曾把 `Common.json` 的
`font` 设成 `Microsoft YaHei UI`、之后恢复默认空。

### 5.2 风险

`apps/viewer/public/glyph-atlas/*.png|json` 是把 Microsoft YaHei 字形栅格化后的位图/度量
数据，会随 viewer 静态资源（以及将来打包的桌面应用）一起分发。**仓库内没有任何许可证
文件能证明微软允许这样再分发**；Windows 字体通常按 Windows 许可使用，是否允许把位图
字模嵌入/随应用分发，取决于具体 EULA 条款与分发形态，本仓库无法自行确认。在确认前，
不应把 atlas 作为公开 release 资产分发，也不应把它当作「已清权」的素材。

### 5.3 待法务/官方确认清单

1. 字体名与来源：Microsoft YaHei Regular/Bold（`msyh.ttc`/`msyhbd.ttc`，Windows 10/11 系统字体）。
2. 授权文本：Microsoft 字体 EULA 中关于「将字形渲染为位图并随应用分发」的条款是否允许；
   是否需要 Windows 许可随附、是否有数量/用途限制。
3. 分发形态：当前是 `apps/viewer/public/glyph-atlas/` 静态 PNG+JSON（Web）；
   将来桌面安装包是否内嵌同一批文件；是否会被当作字体软件（font software）再分发。
4. FairyGUI 侧：官方编辑器抓图产物的使用条款是否对「用编辑器渲染出的字模」有额外限制。
5. 兜底方案：若不允许，改用开源字体（如 Noto Sans CJK / Source Han Sans）重烘；代价是
   与官方编辑器默认字体的字形/度量不同，P3 的 0.000% 像素基线需要重建，且
   `advance`/`lineHeight` 需重新对齐官方编辑器行为（或接受 viewer 与官方编辑器不再逐像素一致）。

## 6. 补齐缺档的最小工作项

按「收益/成本」排序。**不需要 bold/light**（基线零使用），也**不需要 20/32**（基线零使用）。

> 2026-10-24 进展：**W1 已完成**（`atlas-12.json` 补空格字模 `advance=5`，含空格文本不再整串回退）；
> **W2 的 12px 部分已完成**（生产夹具抓 Grid12、烘焙 604 字集后，把 119 个缺字合并进已安装的
> 12px atlas，保留原字模避免 6 基准回归；新旧字模逐像素对照 12px MAE=0.000）。16px 已烘出
> （MAE 0.46）但未替换安装包。`atlas-12.png` 由 6191×15 长成 6191×97，行宽布局见
> `C:/Temp/merge_atlas.py` 做法（旧图在上、缺字按 500px 折行在下）。
>
> **2026-10-24 更正（重要）**：工程实际使用的字号是 **12/13/16/24/36**，不是 20/24/32。用 `--eval`
> 读 `canvas.dataset.atlasTextKeys / atlasMissingKey` 实测：StartScene = "12,13,16,24,36"、缺 "13,36"；
> BasicPropsInTransPanel、CurveGraph 的 atlasTextKeys 只有 "12"（此前把它们的残差归因为 20/32 文本是
> 错的）。按 20/24/32 烘了一套（夹具 + Grid20/24/32 抓图 + bake + 安装）后 StartScene 反而从 1.196%
> 涨到 1.715%（24px 字模与编辑器实际渲染有相位差），已整体回滚（`git checkout -- public/glyph-atlas`）。
> 结论：下一轮补字模前先量 `atlasMissingKey`，按 13/36/24 依次烘，且每次只装一档、复测 StartScene。

### 6.1 2026-10-24 第二轮：字号扩容（13/24/30/36）

已装入的字号（`apps/viewer/public/glyph-atlas/index.json`）：

| 字号 | 字集 | 空格 advance | 覆盖 |
| --- | --- | --- | --- |
| 10 | 114 字（ASCII + 刻度/标签用 CJK） | 3 | `Builder/TimelineView.xml` 刻度数字 |
| 11 | 114 字 | 3 | `Builder/TimelineView.xml` 的「Transition」 |
| 12 / 12\|bold | 604（text+title 并集） | **3** | 全工程 |
| 16 / 16\|bold | 604 | 4 | 全工程 |
| 13 | StartScene 子集 111 字（ASCII 95 + 该组件 CJK） | 3 | `Builder/RecentItem.xml` 路径文本 |
| 24 | StartScene 子集 111 字 | 5 | `Builder/StartScene.xml` |
| 30 | ASCII 95 字 | 7 | `Builder/AboutDialog.xml` 大标题 |
| 36 | StartScene 子集 111 字 | 8 | `Builder/StartScene.xml` 标题 |

- **空格 advance 按官方 TextField 实测**：12:3、13:3、16:4、24:5、30:7、36:8。不是线性缩放，
  也不能用 `A A` − `AA` 的墨迹差反推（trim 掉空白会高估）。正确口径是探针组件
  （`ProbeLabel.xml`/`ProbeSpace.xml` 注册到 `Builder/package.xml`，用编辑器
  `FGUI_CAPTURE_DUMP_TREE=1` dump 每个 `FTextField.size`）：
  **`textW = Σadvance + 4`**，`+4` 是 TextField 的左右各 2px gutter；空格的值由
  `中 文`（12+adv+12）与纯中文串反解。填错会让整串文字整体偏移。
- 该度量律同时是**组件根级 relation 的自然宽**来源：`FlatTextButton_as` 的
  `<relation target="n0" sidePair="width-width"/>` 让按钮宽 = textW + 6（左右各 3px 的
  title 边距），`RelationTypePopup` 的 `percent` 再按兄弟 relation 跟随，因此空格从 5 改成 3
  后 RelationTypePopup 的 `%` 与下划线一次对齐（3.139% → 0.000%）。
- `glyph_bake.py` 修复**覆盖率高估**：抓图整张画布带透明留白时（大字号 Grid 常见），
  旧逻辑按全图统计判「透明底」并用 `sqrt(alpha)`，导致每格 alpha≈1 → 整格 ink。
  现改为 `bake_grid()` 逐格取右下角像素 alpha>128 判不透明底，再用 `(rgb.min-BG)/(255-BG)`；
  重烘 30px 后 validation `Hg` MAE 从 0.85 降到 0.000。
- 抓图有效区约 **1440×1208**：`--cols 24` 的 30px Grid（cell=90，宽 2160）只有前 16 列 ×
  14 行被渲染，其余字模为空。生产大字号要减列（12 列 / 96px cell）或拆页。
- 实测效果：AboutDialog 1.626% → **0.015%**、StartScene 1.196% → **0.009%**（均 PASS；后续修正
  空格 advance 与 12px 绘制路径后进一步收敛）。
- **10/11px**：`glyph_fixture.mjs --grid --chars-file C:/Temp/charset-timeline.txt --sizes 10,11
  --cols 12`（charset 114 字 = ASCII 95 + TimelineView 的刻度/标签字），bake validation
  `mae=0.0000`，空格 advance=3。装之前这两档走 `fillText` 回退，Chrome 与编辑器字形差 1px 级；
  装上后 TimelineView 从 2423px 降到 827px（其余靠 list 语义修复降到 250px）。

### W1 空格字模（收益最高，21 个元素 / 3.72% 回退）

- `scripts/glyph_fixture.mjs:58` 目前 `chars.filter((ch) => ch !== ' ')`，空格永远没有 cell；
  `glyph_bake.py` 的 `bake_grid()` 已支持「无 ink 的 cell」→ 生成 `mask=(0,0)`、
  `advance=round(textW)` 的 advance-only 字模，所以只差把空格放进网格 + 拿到可靠 advance。
- 建议实现：网格不再过滤空格；另加 `SpaceProbe<fs>` 组件（text 分别为 `A A` 和 `AA`），
  bake 侧用 `w("A A") - w("AA")` 求空格 advance，避免依赖编辑器日志里空格 `textW` 是否被 trim。
- 成本：改 fixture/bake ~30–45 分钟；需要一次官方抓图（与 W2 合并，不额外开编辑器）。
- 验收：`Builder/ReferenceView.xml` 回退 4→0；含空格/多行文本的 21 个元素回退清零
  （多行仍是单行拼接，见「残余风险」）。

### W2 重烘字符集 + 8 个缺失字号（覆盖 604 字符、10/11/13/14/18/24/30/36）

- 字符集：`node scripts/collect_charset.mjs --project C:/Temp/fgui-baseline --out C:/Temp/charset-baseline-titles.txt`
  → 604 字（新默认含 title）。
- 夹具：`node scripts/glyph_fixture.mjs --grid --chars-file C:/Temp/charset-baseline-titles.txt --sizes 10,11,12,13,14,16,18,24,30,36 --cols 24 --out C:/Temp/fgui-glyph-prod --text Hg`
  （无 `--bold`；12/16 与现有档一起重烘，避免新旧口径混用）。
- 抓图：由 Lead 串行跑官方编辑器 batch，抓 `Grid10…Grid36` 等 10 个 Grid + `Text<fs>`/`CJK<fs>`；
  一次批量即可，不需要按字号分 10 次。
- 烘焙：`python scripts/glyph_bake.py --grid C:/Temp/fgui-glyph-prod/grid-manifest.json --captures C:/Temp/fgui-official-prod --metrics C:/Temp/fgui-text-metrics-prod.log --out C:/Temp/glyph-atlas-prod --charset C:/Temp/charset-baseline-titles.txt`
- 安装：`node scripts/install_atlas.mjs --from C:/Temp/glyph-atlas-prod --to apps/viewer/public/glyph-atlas --charset C:/Temp/charset-baseline-titles.txt`
  然后 `pnpm -C apps/viewer build`（dist 才会更新；fgui-http 直接读 dist）。
- 注意：**不要**从 `C:/Temp/glyph-atlas-corrected` 重装。该目录里的字模是修正前的
  平方 alpha（`确` w=11、中心 alpha≈133），当前 public 的才是正确 sqrt 烘焙（w=12、中心 235）；
  `pack.json` 的 `source` 字段已过期，重烘后应由 install 脚本覆盖。
- 成本：夹具 5 分钟、抓图 10–15 分钟（Lead 串行窗口）、烘焙 5–10 分钟、安装+构建 3 分钟、
  验证 10 分钟 → **约 45–60 分钟**（不含排队）。

### W3 验证与回归

- `node scripts/atlas_coverage.mjs`：6 组件应保持 5×0.000% + MainView 0.0399%，
  `charsetCoverage` 从 80.13% 升到 100%（空格靠 W1）。
- 再抓 `Builder/ReferenceView.xml`、`Builder/StartScene.xml` 两个回退样本，确认
  `atlasFallback=0`、`atlasMissingKey` 为空。
- 若要给缺失字号也建官方像素基线，需要给 `Builder/StartScene.xml`（24/36px）等补参考图；
  这属于 P3 基线扩展，不是本轮 atlas 的阻塞项。

### 不在最小集内

- bold/light/italic、多字重/字体族：基线零使用，先不做。
- 20/32：零使用，不做。
- 多行/富文本：当前 `case 'text'` 把 `\n` 换成空格后单行绘制，`drawAtlasText` 也不支持
  多行；即使补齐空格，多行文本仍是「单行 + 空格」，与官方编辑器不同。这是独立工作项
  （需要按行拆分 + lineHeight 排布 + 逐行 atlas 命中），不在本清单内。

## 7. 复现命令

```bash
# 1) 覆盖矩阵 + 字符集 + 6 组件回退/diff（会覆盖 C:/Temp/atlas-coverage）
node scripts/atlas_coverage.mjs
node scripts/atlas_coverage.mjs --no-capture        # 只算矩阵/字符集，不启动 headless Chrome

# 2) 字符集（text+title 并集）
node scripts/collect_charset.mjs --project C:/Temp/fgui-baseline --out C:/Temp/charset-baseline-titles.txt
node scripts/collect_charset.mjs --project C:/Temp/fgui-baseline --out C:/Temp/charset.txt --text-only

# 3) 校验已安装 atlas 的字符集覆盖（不重烘）
python scripts/glyph_bake.py --report-only --out apps/viewer/public/glyph-atlas \
  --charset C:/Temp/charset-baseline-titles.txt

# 4) 单个组件回退 dataset（示例）
node scripts/capture_stage.mjs \
  --url "http://127.0.0.1:7879/?package=Builder&component=ReferenceView.xml&flat=1&scale=1&bg=202020&project=C%3A%2FTemp%2Ffgui-baseline" \
  --out C:/Temp/atlas-debug/refview.png --key Builder/ReferenceView.xml --canvas-data \
  --eval "(() => ({...document.querySelector('canvas').dataset}))()"
```

产物：`C:/Temp/atlas-coverage/atlas-coverage.json`、`atlas-coverage.md`、`viewer/*.png`。

## 8. 残余风险

- **字符集口径仍可能漏字**：文本还可能来自运行时拼接、i18n 表、富文本标记；604 是当前
  能从工程静态 XML 提取的保守下界（比旧的 485 更接近真实）。
- **空格/多行**：见 W1 与「不在最小集内」；多行文本即使有空格字模也不是正确的多行渲染。
- **字体许可**：见第 5 节，未清权前不要公开分发 atlas。
- **atlas 来源可追溯性**：`pack.json` 的 `source` 已过期（指向修正前目录），重烘后必须由
  `install_atlas.mjs` 重写；否则下一个人可能从错误目录重装，把 0.000% 回归成 7%。
- **参考图覆盖**：官方像素基线只有 6 个组件；新增字号/字符集的正确性主要靠
  `Text<fs>`/`CJK<fs>` 的 mae/gt12 验证，缺少更多端到端 refs。
