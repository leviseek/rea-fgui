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

- 字号匹配、白色、单行、所有字符都有字模时才走 atlas；
- 按 align 算起点，逐字 `pen += advance`，贴图位置 `pen + bearingX / lineTop + bearingY`；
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

当前 viewer atlas 只接管**白色单行文字**；`Basic/Button` 的 title 是 `#bdbdbd`，
所以主基线不会因为 atlas 变化（仍走 `fillText`）。下一步给 mask 加 tint 后，
彩色文字也能走 atlas。

## 生产化还差什么

1. **全字符集**：批量管线已支持多字号（10–32 已验证），但当前只烘了 11 个字符；
   CJK 全量要按项目字符集子集化 + 多张 atlas。
2. **字重/斜体/字体族**：atlas 键要扩成 `(fontFamily, fontSize, bold, italic)`；
   viewer 按文本元素实际样式选 atlas，缺字模回退。
3. **多行/彩色/富文本**：当前只支持单行白字；彩色可以给 mask 着色（`globalCompositeOperation` 或 tint），
   多行要按每行 pen 贴图，富文本要拆 run。
4. **构建流程**：字符网格已自动化（每个字号一张 Grid）；还需把字符集选择、校验、
   atlas 发布接入构建，避免手动打开编辑器。
5. **字体许可**：随包分发烘焙字模前确认字体 license 允许位图嵌入。
6. **atlas 加载**：生产要走工程资源/HTTP，不能手动拷 `dist`；加缓存与缺字回退。

## 结论

- “完全一致”是硬指标时，**官方 glyph atlas 是可行路线**，而且已经用 5 个对齐变体验证到 0.000%；
- 不需要先重写 Rust + WebGPU；Canvas 贴图就能逐像素一致；
- 下一步优先做**全字符集/多字号的烘焙自动化**，而不是渲染器重写。
