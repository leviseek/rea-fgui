# 控制器分页：视图状态、HTTP 参数与多页参考（S3）

> 落地：2026-10-28 · 代码：`crates/fgui-model`（`json_with_pages` / `gear_hidden_with`）、
> `crates/fgui-http`（`/api/component?page=`）、`apps/viewer`（切页按钮 + URL 状态）、
> `scripts/page_sweep.mjs`（多页参考集） · 结果：`refs/pages/`

## 为什么

之前「设计态 = 首页」写死在两处（`Stage.vue` 的 `effectivePages` 与 `rootCanvasSize`）。
对像素尺子没影响（官方参考图也是首页），但 P2 的预览必须能看**任意页**，而且
`gearXY/gearSize` 会改组件自身尺寸——画布尺寸不跟着页走，切页就会裁掉内容。

## 页 id 是什么

控制器在 XML 里是 `pages="0,left,1,center,2,right"`：**偶数位是页 id，奇数位是显示名**，
`selected="0"` 存的是页 id。所以「切到 center」= `align=1`，不是 `align=center`。

## HTTP

```
/api/component?project=...&package=Builder&component=TextPropsPanel.xml&page=align:1,verticalAlign:2
```

- `page` 缺省 = XML 的 `selected`（运行时语义，保持旧行为）；
- 响应多一个 `"pages": {"align":"1","verticalAlign":"2"}`；
- 元素的 `gear_hidden` 按请求的页重新计算（`Project::json_with_pages`）；
- 未知控制器 / 未知页 id 返回 400，并列出可选 id。

## 查看器

- URL `?page=align:1` 可复现；面板「控制器」一行变成页按钮，点击改 URL（`replaceState`）并重绘；
- 根画布尺寸也用同一份页状态（`rootCanvasSize` 的 `pages` 参数），所以 `gearXY/gearSize`
  改组件高度的页（如 `FramePropsPanel` 的 `tween`）不会裁切；
- 实例上的 `controller="名字,页"` 覆盖仍然叠加在页状态之上。

## 多页参考集（`refs/pages`）

```bash
node scripts/page_sweep.mjs --plan               # 写清单
node scripts/page_sweep.mjs --capture-official   # 写 targets + 同步编辑器输出
node scripts/page_sweep.mjs --capture-ours       # 按 page 参数抓我方
node scripts/page_sweep.mjs --diff               # premult 对照，写 results.json
```

`scripts/sets/pages.txt` 每行 `Pkg/Comp.xml@控制器=页id[,控制器=页id]`；
文件名 `Pkg__Comp__<slug>.png`，slug 与编辑器插件共用同一套规则。

官方抓图：把 `tools/editor-capture` 装到 `<工程>/plugins/rea-capture`，用 `.fairy` 打开工程，
插件读 `C:/Temp/rea-capture-targets.txt`，切页 → 抓图 → 退出。**没有命令行替代。**

### 官方抓图限制（2026-10-28 实测，别再踩）

官方**设计视图**在 `selectedIndex` 改变后：

| 机制 | 设计态是否跟着切页 | 能否做参考图 |
| --- | --- | --- |
| 扩展实例的 `controller="align" page="1"`（单选框选中态） | ✅ | ✅ `TextPropsPanel` 5/5 页变体 0.000% |
| 根级 relation / 组件尺寸（`gearXY/gearSize` 改高度） | 部分（尺寸变了） | ⚠️ 内容不跟着变，见下 |
| `gearDisplay` / `gearColor` | ❌（仍按原页画） | ❌ |

已量到的反例（**不要拿它们当页参考**）：

- `Builder/FramePropsPanel.xml@tween=1`：官方画布 270×164，但下半区 0 个非黑像素
  （组 `n73` 的 `gearDisplay pages="1"` 没生效）；我方是完整表单 → 13.686%。
- `Builder/BasicPropsPanel.xml@showRestrictSize=1`：官方画布 270×306（尺寸生效），
  内容仍是首页（缺「最小/最大尺寸」两行）→ 10.691%。

所以**像素参考集**只收可被官方设计态证明的页：`refs/pages` 5 行全部 0.000%。

## 语义 oracle：gearDisplay / gearColor 的页

设计视图的**像素**不可信，但设计视图的**模型**是官方语义：`doc:SwitchPage(name, index)`
之后，`FObject.internalVisible` / `internalVisible2` / `grayed` / `color` 会按页正确翻转
（2026-10-28 实测：`FramePropsPanel@tween=0` 的 n86/n105/n127 `internalVisible=false`，
`tween=1` 全部 true；这与官方设计图像相反，证明图像是坏的、模型是对的）。

- 官方侧：`tools/editor-gear-oracle`（项目插件）读 `C:/Temp/rea-gear-targets.txt`，
  切页后把 FObject 树写成 `C:/Temp/fgui-gear-oracle.tsv`；
- 我方侧：`scripts/gear_oracle.mjs --check` 用查看器的 `window.__reaScene`（id + color/grayed）
  逐元素对比：官方隐藏的必须没画、官方可见的必须画、文本颜色/grayed 一致；
- 目标集：`scripts/sets/gear-pages.txt`（8 个页变体）；结果 `refs/gear/results.json`。

2026-10-28 结果：**8/8 通过**，包括此前像素反例：

| 目标 | 官方语义 | 结果 |
| --- | --- | --- |
| `FramePropsPanel@tween=0` | n86/n105/n127 隐藏 | 我方没画 ✓ |
| `FramePropsPanel@tween=1` | 全部可见 | 我方全画 ✓ |
| `BasicPropsPanel@showRestrictSize=1` | 最小/最大尺寸行可见 | 我方全画 ✓ |
| `ComboBox@button=0/1`、`Checkbox@button=0/1` | 可见性/grayed/文本色 | 一致 ✓ |

结论：`gearDisplay/gearColor` 的页不需要再等像素参考图；**语义对齐已完成**。
以后新增页只要加进 `gear-pages.txt`，跑一次官方 oracle + `--check`。

## 门禁

`scripts/gate.mjs` 的 `SETS` 已含 `pages (refs/pages, 5)`：默认做指纹与结果校验，
`--all-diff` 时连同 5 张页图一起复算。改动 viewer 或 fgui-http 后必须重抓（dist/http 指纹会拦）。

## 抓图稳定性门（2026-10-28）

原来的抓图是「打开文档 → 固定等 0.5s → 抓一张」，是竞态：慢机器/重组件上内容可能还没画完。
现在 `tools/editor-capture` 改成：

1. 首抓延迟默认 **800ms**；
2. 之后每 **400ms** 再抓一次，**连续两次 PNG 逐字节一致**才落盘；
3. 最多 6 次，仍不一致就用最后一帧并记 `stable=no`（正常工程不应出现）。

时序可用 `C:/Temp/fgui-capture-options.txt` 覆盖（`open_delay_ms` / `settle_ms` / `max_tries`），
方便做压力测试。日志里的 `tries=N stable=yes/no` 是抓图是否稳定的直接证据。

验证：

- 291 张官方图用新时序全量重抓：**290/290 与旧 refs 逐字节一致**（`HotKeyDefinePanel` 也一致），
  `stable=no` 为 0 —— 现有 291 基准**没有**被提前截。
- 同一批 9 个重组件用「首抓 0.5s」与「首抓 2.6s」对比：逐字节相同。
- **但 5 张分页参考图确实截早了**：旧图缺了选中单选框的高亮（76px/张），新图带高亮。
  这也暴露了查看器的一个真 bug：`<Button checked="true" controller="c" page="1"/>` 的选中态
  原来要求扩展上写了 `checked="true"` 才判定，导致 page=1/2 的单选永远不亮；
  已改成「宿主控制器当前页 == page」即选中。修完后页参考 **5/5 @0.000%**。
