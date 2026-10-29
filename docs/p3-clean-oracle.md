# 干净 oracle：官方运行时（TestView / Test Camera）

> 落地：2026-10-29 · 插件 `tools/editor-runtime-oracle/` · 采集/对照 `scripts/runtime_oracle.py`
> 参考集：`scripts/sets/runtime6.txt` · `refs/runtime/`

## 1. 为什么还要一把尺子

门禁里的 `refs/sweep*` 是**设计视图**尺子：官方编辑器打开组件文档，抓 `doc.content`。
设计视图有它自己的清理规则（空 graph、设计态描边、loader 占位、`visible=false` 对象），
而且运行时语义并不总跟设计态一致：根 `bgColor` 设计视图不画，controller/gear 的页在
设计视图里不刷新，ProgressBar 的 `value` 在设计视图里是满格。

干净 oracle 换一条路：用编辑器的 **TestView** 把组件放进**运行时舞台**，再抓 **Test Camera**。
抓到的就是 `UIPackage.CreateObject` 出来的运行时对象（默认控制器页），没有设计态装饰。

## 2. 方法

1. `tools/editor-runtime-oracle/` 装进工程 `plugins/`（其它抓图插件先移走）；
2. 插件打开目标文档、设为 active、`App.testView:Start()`；
3. 把 **Test Camera** 的 clear color 改成透明（默认 `SolidColor #666`），
   `RenderTexture` 渲染 + `ReadPixels` 保存整张画面；
4. `scripts/runtime_oracle.py`：
   - 按组件 `root_attrs.bgColorEnabled` 选背景：有根底色用 `bgColor`（运行时真的画），
     否则 `202020`；同时用 `capture_stage` 抓查看器 `flat=1&scale=1&runtime=1&bg=<背景>`
     （`runtime=1` 见 §3.1；设计视图/291 抓图不带）；
   - 运行时 full 的 alpha bbox 正好等于设计尺寸时以 bbox 为准；否则从相机中心/设计尺寸
     反推位置，在 ±6px 内搜索与查看器图差异最小的裁剪；
   - 运行时裁剪按**预乘 alpha** 合成到背景（`rgb + bg×(1−a)`），与查看器图逐像素比较
     （tolerance 12，与 `imgdiff` 同口径）。
5. 结果写 `refs/runtime/{ref,ours}/`、`results.json`、`manifest.json`、`logs/`、`meta/`。

**一次编辑器进程只测一个组件**：实测同一进程第二次 `TestView.Start()`/`Reload()`
会让编辑器退出（打开第二个文档也会）。`scripts/runtime_oracle.py` 为每个组件起一次
编辑器；6 个组件约 1 分钟。`ComboBox` 退出偶发 segfault（139），PNG 已落盘时按成功处理。

## 3. 参考集结果（2026-10-29）

查看器 dist `750989ab89a3fcce` · 工程 `C:/Temp/rea-oracle2`（baseline 副本）

| 组件 | 差异 | 像素 | 结论 |
| --- | --- | --- | --- |
| Basic/ComboBox.xml | **0.000%** | 0 | 运行时与查看器一致（maxΔ=2，低于 tolerance） |
| Builder/MainView.xml | **0.009%** | 82 | PASS；去掉设计态「List」占位字后 |
| Builder/StartScene.xml | **0.004%** | 40 | PASS；去掉设计态「List」占位字后 |
| Basic/Button.xml | **0.000%** | 0 | PASS；运行时文字覆盖率 alpha^0.8（§3.2） |
| Basic/ProgressBar.xml | **0.000%** | 0 | PASS；运行时 `value=50/max=100`（`?runtime=1`，§3.1） |
| Basic/WindowFrame.xml | **1.265%** | 634 | 唯一剩余；外框右/下 2px 的**软阴影**采样（§4） |

合计 **5/6 过 0.5%、5/6 过 1.0%**。唯一剩下的是 WindowFrame 外侧 2px 的**软阴影**（源图
`f1.png` 外圈 alpha 139/100/66/40）：运行时 9grid 采最外 2px（#666 上 70/93），设计视图/查看器
采内侧 2px（46/62）。这是**同一张图的软阴影**，不是 GList blur——WindowFrame 根是 `Label`，
不含 GList；图 2 就是图 1 第 6 行的边缘放大。clip-before-9grid 试过 4.014%、外圈 source
shift 试过 4.804%，都更差；要收需按运行时 9grid UV/顶点做逐边采样。

### 3.1 ProgressBar：运行时 `value/max` 已接（2026-10-29）

`Basic/ProgressBar.xml` 的根是裸 `<ProgressBar/>`：官方**设计视图画满格**，官方**运行时**
GProgressBar 默认 `value=50/max=100`、画半格。查看器原来只有实例显式写 `value` 才收窄，
所以设计视图 0.000%、运行时 42.562%。

现在由 `?runtime=1`（Stage 的运行时模式）只给这一处开口：

- 设计视图（无参数）：保持官方满格 → 291 设计基线 0.000%（`refs/sweep291` 重抓后逐张一致）；
- 运行时模式（`?runtime=1`）：裸 ProgressBar 且无 `value` 时按 50/100 收窄；
  有 `value`/`max` 时仍按实例值；Slider 不动。
- 单独验收 `node scripts/p3_progress_runtime_smoke.mjs`：
  `design 0px`（vs `refs/sweep291/ref`）、`runtime 0px`（vs `refs/runtime/ref`）、
  `mode delta 864px / 42.562%`（证明参数真的走到渲染）。
- 干净 oracle 重跑：ProgressBar **42.562% → 0.000%**。
- **「List」占位字是设计态引导符**，官方预览/TestView 不画；`?runtime=1` 下不画：
  MainView **0.015% → 0.009%**、StartScene **0.010% → 0.004%**（设计视图/291 仍画，
  因为官方设计图里有它）。

### 3.2 Button：运行时文字覆盖率 alpha^0.8（2026-10-29）

设计字模来自 `glyph_bake`（`alpha=coverage²` 取 sqrt），运行时动态字体走真实字体栅格：
Button「确定」的边缘 alpha 在运行时约等于设计字模的 **alpha^0.8**（同位置、同核心色，
maxΔ=16、65px 超 tolerance）。

`?runtime=1` 时 `tintedAtlas` 在 tint 后对 alpha 做 `a' = 255·(a/255)^0.8`（只动 alpha，
不动 RGB；设计视图无参数、完全不经过）。干净 oracle 重跑：

- Button **3.059% → 0.000%**（0px，maxΔ=7）；
- StartScene 的文字区 **0.455% → 0.010%**（92px）；
- MainView 不变（0.015%）；设计视图/291 全部 0.000%。

单独验收 `node scripts/p3_button_text_runtime_smoke.mjs`：
`design 0px`（vs `refs/sweep291/ref`）、`runtime 0px`（vs `refs/runtime/ref`）。

> 插件采集侧同时修了 `docContainer` 里 inspector 弹窗（270×255）被误当运行时对象的问题：
> 按 `doc.content` 的设计尺寸选，采集器再校验尺寸、不对重抓（MainView 曾因此抓成 270×255）。


## 4. 边界

- **默认控制器页**：TestView 第一次 Start 的页；页/动效切换尚未接（控制器分页另有
  `gear-pages` oracle）。
- **一次一个组件**：291 全量可跑
  `python scripts/runtime_oracle.py --keys scripts/sets/291.txt`，约 50 分钟；
  **不进 `gate.mjs`**（门禁仍锁设计视图的 291 基线，两者目标不同）。
- 内容中心偏置 6.5px 是本机 2560×1369 标定的；插件按相机 `pixelRect` 推导，换窗口/DPI
  先用 Button 核对 bbox 中心。
- 根 `bgColor` 必须按组件设置，否则整屏差；`WindowFrame` 的 n0 超出组件尺寸时按设计尺寸
  裁剪，溢出部分与查看器画布一样被裁掉。
- **WindowFrame 的外框边缘**：运行时 9grid 把右/下最后 2px 采成更亮的 alpha；这是运行时光栅/
  资源路径与设计视图软件 9grid 的差异，设计视图/291 仍是 0.000%。TestView 预览背景 `n21`
  隐藏、`tv`/`docContainer` 的 `opaque` 关闭都无效果；要收需实现 Unity-sliced 9grid 的运行时
  边框采样（或对齐运行时图集的 border/padding），不影响设计门禁。
- 参考图是**运行时**语义，不能直接替换 `refs/sweep*` 的设计视图基线；两者并列为两把尺子。

## 5. 复现

```bash
# 0) 干净副本 + 装运行时插件（rea-capture 改名/移走）
node scripts/baseline_project.mjs --source D:/git-clone/future_lab/fgui_lab --dest C:/Temp/rea-oracle2
cp -r tools/editor-runtime-oracle C:/Temp/rea-oracle2/plugins/rea-runtime-oracle
mv C:/Temp/rea-oracle2/plugins/rea-capture C:/Temp/rea-oracle2/plugins/rea-capture.disabled

# 1) 查看器服务（静态目录 = 当前 dist）
./target/release/fgui-http.exe --port 7879 --static apps/viewer/dist

# 2) 采集 + 对照（默认 runtime6；--skip-editor 复用上次 full PNG）
python scripts/runtime_oracle.py --base http://127.0.0.1:7879
python scripts/runtime_oracle.py --base http://127.0.0.1:7879 --skip-editor
```

产物：`refs/runtime/results.json`（每行 `ratio/diffPixels/maxDelta/bbox/offset/bg`）、
`logs/`（每次编辑器进程的 TestView 日志）、`meta/`（中心/相机矩形）。