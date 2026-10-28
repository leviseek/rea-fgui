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
     否则 `202020`；同时用 `capture_stage` 抓查看器 `flat=1&scale=1&bg=<背景>`；
   - 运行时 full 的 alpha bbox 正好等于设计尺寸时以 bbox 为准；否则从相机中心/设计尺寸
     反推位置，在 ±6px 内搜索与查看器图差异最小的裁剪；
   - 运行时裁剪按**预乘 alpha** 合成到背景（`rgb + bg×(1−a)`），与查看器图逐像素比较
     （tolerance 12，与 `imgdiff` 同口径）。
5. 结果写 `refs/runtime/{ref,ours}/`、`results.json`、`manifest.json`、`logs/`、`meta/`。

**一次编辑器进程只测一个组件**：实测同一进程第二次 `TestView.Start()`/`Reload()`
会让编辑器退出（打开第二个文档也会）。`scripts/runtime_oracle.py` 为每个组件起一次
编辑器；6 个组件约 1 分钟。`ComboBox` 退出偶发 segfault（139），PNG 已落盘时按成功处理。

## 3. 参考集结果（2026-10-29）

查看器 dist `decd49865e48f69b` · 工程 `C:/Temp/rea-oracle2`（baseline 副本）

| 组件 | 差异 | 像素 | 结论 |
| --- | --- | --- | --- |
| Basic/ComboBox.xml | **0.000%** | 0 | 运行时与查看器一致（maxΔ=2，低于 tolerance） |
| Builder/MainView.xml | **0.015%** | 141 | PASS；toolbar 图标 AA |
| Builder/StartScene.xml | **0.455%** | 4372 | PASS；列表/文本/richtext 区域 |
| Basic/WindowFrame.xml | **1.265%** | 634 | FAIL@0.5%；9grid 边框/标题栏 1px |
| Basic/Button.xml | **3.059%** | 65 | FAIL@0.5%；「确定」两字运行时 AA（maxΔ=16） |
| Basic/ProgressBar.xml | **42.562%** | 864 | FAIL@0.5%；**运行时进度条 50% vs 设计视图满格** |

合计 **3/6 过 0.5%、3/6 过 1.0%**。这不是回归——三条 FAIL 正是设计视图尺子看不见的
**运行时 vs 设计态**差异：

1. **ProgressBar（语义差）**：运行时按 `value/max` 画到约 50%，设计视图画满格；
   查看器跟设计视图，所以整条 bar 右半段是 diff。若以后要对齐运行时，先给查看器的
   ProgressBar 接 `value/max`。
2. **Button（文字 AA 差）**：设计视图的字模来自 `glyph_bake`（`alpha=coverage²` 取 sqrt），
   运行时的动态字体走真实字体栅格；两字区域 maxΔ=16、65px 超 tolerance。图形/9grid 区域一致。
3. **WindowFrame（9grid 光栅差）**：运行时 GPU 9grid 与设计视图的软件 RoundedRectMesh
   在边框/标题栏差 1px；老设计基线把两边都对齐到软件光栅，所以是 0.000%。

`ComboBox/MainView/StartScene` 说明运行时路径本身是通的；`StartScene` 的 0.455% 仍在
0.5% 内，MainView 甚至比设计基线（0.051%）更低。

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