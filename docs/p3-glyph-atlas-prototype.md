# 官方 glyph atlas 烘焙原型

> 目标：不换 WebGPU，用官方编辑器烘焙的字模位图，在 Canvas viewer 里做到**文字逐像素一致**。
> 结果：Probe `S12L/M/C/R/B` 五个变体全部 **0.000%**，包括文字像素。

## 管线

```
glyph_fixture.mjs        生成 FGUI 探针工程（单字格 + 双字格 + 组合串）
        ↓
FairyGUI-Editor          rea-capture 插件抓官方图到 C:/Temp/fgui-official
        ↓
glyph_bake.py            切单字 mask、双字求 advance、算 bearing
        ↓
atlas-12.png/json        white mask + 度量
        ↓
viewer ?atlas=...        按 advance/bearing 贴图，替代 fillText
```

### 1. 生成探针工程

```bash
node scripts/glyph_fixture.mjs --out C:/Temp/fgui-glyph-probe \
  --chars H,g --size 12 --text Hg
```

产出 `Glyph/H12`、`Glyph/g12`（单字）、`Glyph/HH12`、`Glyph/gg12`（求 advance）、
`Glyph/Hg12`（重组校验），并写好 `C:/Temp/rea-capture-targets.txt`。

### 2. 官方抓图

```powershell
& "C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe" "C:/Temp/fgui-glyph-probe/glyph.fairy"
```

插件抓图到 `C:/Temp/fgui-official/Glyph__*.png` 后退出。

### 3. 烘焙 atlas

```bash
python scripts/glyph_bake.py --captures C:/Temp/fgui-official \
  --chars H,g --size 12 --text Hg --out refs/glyph-atlas
```

输出：

```json
{
  "fontSize": 12,
  "lineHeight": 15,
  "image": "atlas-12.png",
  "glyphs": {
    "H": { "x": 1, "y": 1, "w": 7, "h": 9, "bearingX": 1, "bearingY": 3, "advance": 9 },
    "g": { "x": 12, "y": 1, "w": 7, "h": 10, "bearingX": 0, "bearingY": 5, "advance": 7 }
  }
}
```

- mask 是**白色 + alpha=coverage**，可直接 `drawImage` 贴到任意背景；
- `bearingX/Y` 相对 pen / 行框顶；
- `advance` 来自双字图里两次命中的 x 差（官方整数推进）。

### 4. viewer 贴图

```bash
# 把 atlas 放到静态目录（原型阶段手动拷）
cp refs/glyph-atlas/* apps/viewer/dist/glyph-atlas/

# URL 加 atlas 参数
?package=Probe&component=S12L.xml&flat=1&scale=1&bg=202020
 &project=C:/Temp/fgui-text-probe&atlas=/glyph-atlas/atlas-12.json
```

`Stage.vue` 的 `drawAtlasText()`：

- 字号匹配、单行、所有字符都有字模时才走 atlas；
- 按 align 算起点，逐字 `pen += advance`，贴图位置 `pen + bearingX / lineTop + bearingY`；
- mask 是白色 alpha，按文本颜色做 `source-in` tint；
- 否则回退原来的 `fillText`，不影响普通渲染。

## 验证结果

| 变体 | 官方 vs atlas |
| --- | --- |
| Probe/S12L | **0.000%** |
| Probe/S12C | **0.000%** |
| Probe/S12R | **0.000%** |
| Probe/S12M | **0.000%** |
| Probe/S12B | **0.000%** |

`S12L` 的 `imgdiff` 输出 `diff_ratio=0.0, bbox=null`，即逐像素完全一致。
这证明：**文字像素一致不需要 WebGPU，只需要官方字模 + 正确 advance/bearing。**

## 批量烘焙：字符网格 + 多字号

单字/双字模式验证了原理；批量模式改成**每个字号一个 Grid 组件**：

```bash
node scripts/glyph_fixture.mjs --grid --out C:/Temp/fgui-glyph-grid \
  --chars "H,g,A,B,C,确,定,中,文,按,钮" \
  --sizes 10,12,16,20,32 --text Hg

# 打开 C:/Temp/fgui-glyph-grid/glyph.fairy，抓图到 C:/Temp/fgui-official
python scripts/glyph_bake.py --grid C:/Temp/fgui-glyph-grid/grid-manifest.json \
  --captures C:/Temp/fgui-official --metrics C:/Temp/fgui-text-metrics.log \
  --out refs/glyph-atlas
```

产出 `atlas-10/12/16/20/32.png+json` 和 `index.json`；viewer 用：

```text
&atlas=/glyph-atlas/index.json
```

`drawAtlasText()` 会按文本元素的 `fontSize` 从 index 选对应 atlas。

### 关键修正：advance 取 `line[0].w`

`measure_text` 的 `textWidth` 含左右各 2px gutter；真正的 advance 是
`lines[0].w`（例如 12px 的 `H`：`textW=13`，`line w=9`）。批量脚本必须用 line w，
否则每个字会多 4px，整串错位。

### 批量验证

- 每个字号的 `Text<size>`（`Hg`）重组：`10/12/16/20/32` 全部 **0.0000 / 0.00%**；
- 每个字号的 `CJK<size>`（`确定中文按钮`）重组：全部 **0.0000 / 0.00%**；
- viewer 用 `index.json` 渲染 `CJK12/CJK16/CJK32`：**0.000%**；
- viewer 渲染 `Probe S12L/S16L/S32L`：**0.000%**。

一个实现细节：Grid 组件抓图会在 40px 边界带**编辑器网格线**（黑 1px），
所以不要拿整张 Grid 图做全图 diff；网格只用于切 cell 内的 glyph mask，
整串验证用独立的 `Text<size>`/`CJK<size>` 组件。这些组件没有网格线，可 0 差异。

另一个抓图坑：viewer 页面在宽画布时，右侧属性栏会盖住 canvas 区域，`Page.captureScreenshot`
会把侧栏也截进去。`capture_stage.mjs --canvas-data` 直接取 `canvas.toDataURL()`，
`baseline.mjs` 已默认走这条路。

### 颜色 tint

atlas 只存白色 mask；`drawAtlasText` 用离屏 canvas + `source-in` 生成 tinted atlas，
再按文本颜色贴图。验证组件 `Tint<size>`（`#bdbdbd`）：

- `Tint12/Tint16/Tint32` vs 官方：**0.000%**；
- `Basic/Button`（title `#bdbdbd`）开 atlas 后 **14.118% → 13.271%**，文字部分已精确，
  剩余是按钮九宫格边缘与图标 AA。

### 全字符集 + bold

```bash
node scripts/collect_charset.mjs --project D:/git-clone/future_lab/fgui_lab \
  --out C:/Temp/charset-lab.txt        # 485 字（实际用到的字符）

node scripts/glyph_fixture.mjs --grid --bold \
  --chars-file C:/Temp/charset-lab.txt --sizes 12,16 --cols 24 \
  --out C:/Temp/fgui-glyph-full --text Hg

# 打开 glyph.fairy 抓图后：
python scripts/glyph_bake.py --grid C:/Temp/fgui-glyph-full/grid-manifest.json \
  --captures C:/Temp/fgui-official --metrics C:/Temp/fgui-text-metrics.log \
  --out C:/Temp/glyph-atlas-full
```

结果：

- 484 个 glyph（去掉空格）@12/16，正常 + bold 共 4 套 atlas；
- `Sample<size>`（80 字长串）重组：12/16 全部 **0.0000 / 0.00%**；
- viewer 用 `C:/Temp/glyph-atlas-full/index.json` 渲染 `Sample12/Sample16`：**0.000%**；
- `TextB12/TextB16`（bold）与 `Tint12`：**0.000%**。

这证明这套管线能覆盖**工程实际字符集 + 多字号 + bold + 颜色**，不需要全量 CJK 2 万字。

### 生产路径（默认加载）

viewer 现在默认读取 `/glyph-atlas/index.json`，不再需要手动加 `?atlas=`：

```bash
node scripts/install_atlas.mjs --from C:/Temp/glyph-atlas-corrected \
  --to apps/viewer/public/glyph-atlas --charset C:/Temp/charset-lab.txt
```

`install_atlas.mjs` 会整体替换目标目录、校验每个字号条目与 PNG、写 `pack.json`
（来源 / 字号 / 每个字号的 glyph 数 / 字符集）；`?atlas=off` 可关闭，
`?atlas=<index.json>` 可覆盖。完整 484 字包（12/16 正常+bold）默认加载后的六组件基线：

| 组件 | diff |
|---|---:|
| Basic/Button | **0.000%** |
| Basic/Checkbox | **0.000%** |
| Basic/WindowFrame | **0.000%** |
| Basic/ProgressBar | **0.000%** |
| Basic/ComboBox | **0.000%** |
| Builder/MainView | 0.040%（oracle 去隐藏对象 + relation/controller/flat 占位修复后；剩余 toolbar/头像亚像素） |

Checkbox 的 `Title` 已精确。先前 7.046% 的来源有两层：网格抓图工程的
`settings/Common.json` 曾被改成 `Microsoft YaHei UI`，且 `glyph_bake.py` 用 RGB 反推
coverage。恢复默认空字体后，Grid 抓图带**真实 alpha 通道**；但该 alpha 是
`coverage²`（见 [p3-baseline-report.md §十九](p3-baseline-report.md)），烘焙必须取
`sqrt(alpha)` 才是真实覆盖率。按此重烘 12/16 正常+bold 四套 atlas 后 Checkbox 归零。

Button 一度在旧 oracle 下显示 3.671%，那是把 `coverage²` 的 alpha 当覆盖率去做
“线性预乘除 alpha”造成的假残差（不透明底文字边缘被提亮 30+ 灰阶）；同时 `glyph_bake.py`
直接把 alpha 当 mask，导致字模覆盖率被平方、最右淡列被 `ink_bbox` 丢弃（`确` w=11）。
两处一起修复后 Button 0.000%，且 Grid12 与官方 Button 的「确」逐列覆盖率和一致——
**不存在相位/偏移差异**。`imgdiff` 的比较口径改为 `--capture-straight`
（`cov=sqrt(alpha)`，`shown=rgb+bg·(1-cov)`；旧 `--premultiplied-linear` 为别名）。

## 生产化还差什么

1. **全字符集**：`collect_charset.mjs` 默认按 `text=` + 扩展 `title=` 提取（基线 604 字，
   title-only 约 120）；当前烘焙仍用旧的 485 字 text-only 口径，覆盖率 484/604 = 80.13%。
   还要按字体/字号/粗体组合分别生成，并处理空格/控制符（空格当前被网格过滤）。
2. **字重/斜体/字体族**：bold 已覆盖 12/16 并验证 0.000%；还需 italic、不同 font family、
   多字重（Light/Medium/Bold）以及 atlas 键扩展。
3. **多行/富文本**：颜色 tint 已完成；多行要按每行 pen 贴图，富文本要拆 run。
   当前 viewer 把 `\n` 换成空格后单行绘制，多行本身仍是未覆盖项。
4. **构建流程**：字符网格已自动化（每个字号一张 Grid）；还需把字符集选择、校验、
   atlas 发布接入构建，避免手动打开编辑器。
5. **字体许可**：随包分发烘焙字模前确认字体 license 允许位图嵌入（字模来自 Microsoft YaHei，
   详见 `docs/p3-atlas-production.md` 第 5 节）。
6. **atlas 加载**：生产要走工程资源/HTTP，不能手动拷 `dist`；加缓存与缺字回退
   （fallback 计数已落在 viewer 的 canvas dataset 与 `scripts/atlas_coverage.mjs`）。

## 结论

- “完全一致”是硬指标时，**官方 glyph atlas 是可行路线**，而且已经用 5 个对齐变体验证到 0.000%；
- 不需要先重写 Rust + WebGPU；Canvas 贴图就能逐像素一致；
- 下一步优先做**全字符集/多字号的烘焙自动化**，而不是渲染器重写。

> 生产化清单（覆盖矩阵、缺档比例、回退计数、字体许可、补齐工作项）见
> [`docs/p3-atlas-production.md`](p3-atlas-production.md)。
