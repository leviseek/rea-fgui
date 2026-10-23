# 文字光栅化对照：Canvas vs FreeType

> 目的：回答“要不要上 Rust + WebGPU 自定义渲染器才能和 FairyGUI 完全一致”。
> 结论先说：**不是。差距主要在字形光栅化，不在图形 API；先做 FreeType 字模图集，
> 比整个渲染器重写更划算。**

> **后续更正（2026-10-24）**：本文实验时把残差归为“hinting/AA/gamma 等光栅化差异”，
> 方向（用官方字模图集）正确，但**最终归因**是抓图 alpha 语义（`alpha=coverage²`）被
> `glyph_bake.py` 当覆盖率、以及旧 oracle 除 alpha；取 `sqrt(alpha)` 烘焙后 Button/Checkbox
> 文字 0.000%，且不需要换字体族或渲染器。证据与修复见
> [p3-baseline-report.md §十九](p3-baseline-report.md)。

## 方法

`scripts/glyph_compare.py` 把官方截图和 viewer 截图的文字区域转成 coverage（白字 on `#202020`），
按 ink bbox 裁切，在 ±1px 内找最佳对齐，统计：

- `mae`：平均绝对覆盖差（0–1）；
- `gt12`：覆盖差 > 12/255 的像素占比（只看字形裁切区域）；
- `shift`：最佳对齐偏移。

`--freetype` 会用 Pillow/FreeType 渲染候选字模（msyh / arial / segoeui），同样裁切对齐后比较。
Pillow 是可选的；不装也能跑 Canvas 对照。

```bash
python scripts/glyph_compare.py
python scripts/glyph_compare.py --freetype
```

## 结果（Probe 夹具，字符 `Hg`）

| 字号 | Canvas mae | Canvas gt12 | FreeType 最佳字体 | FreeType mae | FreeType gt12 |
| --- | --- | --- | --- | --- | --- |
| 10 | 0.223 | 56.0% | arial | 0.144 | 48.1% |
| 12 | 0.175 | 50.0% | segoeui | 0.123 | 37.5% |
| 16 | 0.160 | 41.4% | msyh | 0.127 | 36.6% |
| 20 | 0.161 | 41.4% | msyh | 0.138 | 36.5% |
| 32 | 0.185 | 37.7% | msyh | 0.168 | 32.9% |

- Canvas 的字形像素差异 38–56%，不是“位置差 1px”能解释的；
- FreeType 只能改善到 33–48%（约 20% 相对提升），仍不是像素级一致；
- 32px 时两者都最好，但仍有三成以上字形像素不同。

## 字体族不是主因

在主基线上把 Latin 字体换成 Segoe UI：

```
Basic__Button     14.118% → 14.118%（不变）
Basic__Checkbox   12.903% → 13.158%（变差）
Basic__ComboBox    4.300% →  4.300%（不变）
```

说明官方并不是“换一个字体族就能对上”；差异主要来自 **hinting / AA / gamma / 像素对齐**。
`ProgressBar` 已经 0.000%，也说明图形/九宫格路径不是瓶颈。

## 结论

1. **WebGPU 不是充分条件**：如果文字仍交给浏览器/系统字体栅格器，换 API 差异照旧；
2. **Rust + WebGPU 全量重写暂时不值得**：当前唯一的大差异是文字，图片/九宫格已经在 Canvas2D 做到逐像素；
3. **下一步应做官方 glyph atlas**（不是 FreeType 自渲染）：
   - 已验证“官方单字抓图 → 切 mask/advance/bearing → Canvas 贴图”能做到 0.000%；
   - FreeType 自渲染只能到 33–48%，所以不要用它去追像素一致；
   - 生产化重点是全字符集/多字号烘焙自动化与缺字回退；
4. 如果字模怎么调都降不到可接受范围，再考虑 Rust + WebGPU + 固定 FreeType 参数的完整管线；
   但目标应定义为“固定环境下的像素级一致”，不是跨平台绝对一致；
5. oracle 已清掉空 graph 设计占位（`tools/editor-capture`），WindowFrame 降到 1.1%；MainView 的
   toolbar 嵌套渲染仍未对齐，暂不拿它的整图 diff 做验收；
   `glyph_compare.py` 仍作为字形级回归尺子。

## 现状

- `apps/viewer/src/Stage.vue` 的文字行框/内边距/对齐已与官方 `lines` 对齐（dy=0）；
- 字形仍是 Canvas 光栅化，`glyph_compare.py` 作为后续 atlas 工作的基线尺子。

## 后续：官方 glyph atlas 原型已验证

按“官方烘焙字模 + Canvas 贴图”做了端到端原型：

- `scripts/glyph_fixture.mjs` 生成单字/双字 FGUI 探针；
- 官方编辑器抓图 → `scripts/glyph_bake.py` 切 mask、求 advance/bearing；
- viewer `?atlas=...` 用 `drawImage` 贴字模；
- Probe `S12L/M/C/R/B` 五个变体全部 **0.000%**（逐像素一致）；
- 批量网格（10/12/16/20/32 + CJK 样例）同样全部 0.000%；
- 颜色 tint、bold、工程实收 484 个 glyph @12/16 已烘焙，80 字长串重组验证 0.000%。

详见 [p3-glyph-atlas-prototype.md](p3-glyph-atlas-prototype.md)。因此“文字完全一致”不需要
Rust + WebGPU；下一步是字符集/字重覆盖和缺字回退。
