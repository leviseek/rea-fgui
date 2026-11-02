# 官方运行时干净 oracle（TestView / Test Camera）

把本目录复制到目标工程的 `<工程>/plugins/rea-runtime-oracle/`，并把工程里其它抓图插件
（如 `rea-capture`）移走/改名，避免同时抢 TestView。然后用编辑器打开工程即可。

```bash
FairyGUI-Editor.exe "C:/Temp/rea-oracle2/FairyGUI-Editor.fairy"
```

## 它抓什么

与 `tools/editor-capture`（设计视图 `doc.content`）不同，这里走 **TestView**：

1. 打开目标组件文档 → `App.docView.activeDoc = doc`；
2. `App.testView:Start()`，组件进入 TestView 的**运行时舞台**；
3. 把 **Test Camera** 渲染到 RenderTexture，`ReadPixels` 保存整张画面；
4. 抓之前把 Test Camera 的 clear color 改成**透明 alpha**（默认是 `SolidColor #666`），
   这样组件边缘的 alpha 不丢；
5. 把 TestView 垫在内容底下的**不透明底色**读出来写进 meta 的 `backdrop`（有 root `bgColor`
   时就是 bgColor，没有时是编辑器默认的 `#999999`）。底色**故意不隐**〔未核，按混合模型推得〕：
   隐了以后半透明像素直接落在透明黑上，RT 的 alpha 会变成 `a²`，预乘合成口径就失真了；
   正确做法是让查看器用同一块底色当背景（见
   [docs/p3-clean-oracle.md §3.3](../../docs/p3-clean-oracle.md)）；
6. 退出编辑器。

TestView 的像素/扩展语义走运行时（空 graph / 设计态描边 / loader 占位 / `visible=false`
对象都不出现，控制器/gear/scroll 按运行时算），不需要 `editor-capture` 那套设计态清理规则。
但进程内 dump（2026-11-01）显示它的可见显示树是 **`FairyEditor.FDisplayObject` 预览树**
（`docContainer` 下的 GComponent 只是背板），不是可直接取 `GTransition` 的 `UIPackage` 对象；
所以过渡只能 `PlayTransition`，不能 seek（见下节）。

## 一次只能测一个组件

实测（2026-10-29）：**同一编辑器进程里第二次 `App.testView:Start()` 或 `Reload()` 会让编辑器退出**
（打开第二个文档也一样）。所以插件只读一行：

```
C:/Temp/fgui-runtime-target.txt   ->   Basic/Button.xml
                                      Builder/RefreshButton.xml@trans=t0@t=0.25
                                      Builder/McProbe.xml@mc=mc@frame=3
```

`@trans=<name>@t=<秒>` 是过渡定格：插件 `TestView:PlayTransition(name)` 播放，
并把 `Time.timeScale` 降到 0.05（一帧抖动 16ms → 0.8ms，24fps 下 ≈0.02°），
在游戏时间 t 秒抓图；实测时刻写进 meta 的 `transitionElapsed`，采集器据此让查看器
`?trans=&at=` 定格同一时刻。RefreshButton 的四个时刻（0/0.25/0.5/0.75s）与查看器逐像素
0 差异；MainView 的 `newVersionShow` 0.2/0.5s 见 §3.4。

`@mc=<name>@frame=N` 是 movieclip 帧定格：需要 fixture
`node scripts/movieclip_fixture.mjs` 往 oracle 副本注入 `Builder/McProbe.xml`。
TestView 真正渲染的是 display tree 里的 **`FairyEditor.AniSprite`**；设计对象 `FMovieClip`
的 `frame` 改了不会同步过去（早先 refs 全同、oracle 空过）。插件在 AniSprite 上
`playing=false; frame=N`，等 0.2s 重绘后抓图；`scripts/movieclip_playback_smoke.mjs` 验时序。

`@pre=<name>@preT=<秒>` 会先播一条前置过渡再播主过渡（查看器按同样顺序叠 attrs）。
注意：`PlayTransition` 每次从**设计态**起播，`newVersionHide` 的目标设计态
`visible=false` 且没有 `Visible true` 项，直接播 hide 永远不可见；对照 hide 用
`node scripts/transition_fixture.mjs` 注入的 `hideProbe`（hide + 首帧 Visible true）。

采集器 `scripts/runtime_oracle.py` 为每个组件起一次编辑器进程；6 个组件约 1 分钟。
`Basic/ComboBox.xml` 在退出时偶发 segfault（139），但 PNG/JSON 已落盘；采集器把
「产物存在」当成功并记录退出码，不要因为 139 丢掉已抓到的图。

## 输出

- `C:/Temp/fgui-runtime/full-<Pkg>__<Comp>.png`：**整张 Test Camera 画面**，透明 alpha。
  组件在画面中心；不在这里裁，因为裁切/对齐要用查看器图做匹配（见 `runtime_oracle.py`）。
- `C:/Temp/fgui-runtime/<Pkg>__<Comp>.json`：`width/height`、内容中心 `center`、
  `expectedTopLeft`、Test Camera 的 `pixelRect`、屏幕尺寸、中心偏置 `bias`，以及
  **`backdrop`**：TestView 垫在内容底下的不透明底色（十六进制，没探到则 `null`）。
  采集器拿它当对照背景：有 root `bgColor` 时它就是 bgColor，没有时是编辑器默认的
  `#999999`（rgba(0.6,0.6,0.6,1)）。证据与来龙去脉见
  [docs/p3-clean-oracle.md §3.3](../../docs/p3-clean-oracle.md)。
- 日志：`C:/Temp/fgui-runtime.log`（每次启动先清空；采集器会复制到 `refs/runtime/logs/`）。

## 中心偏置

TestView 的内容中心相对 Test Camera 视口中心向左上偏 **6.5px**（本机 2560×1369 下用
Button 85×25 与 ComboBox 100×20 的 alpha bbox 标定）。插件按相机 `pixelRect` 推导中心，
所以换窗口尺寸仍可用；若换 DPI/编辑器版本，先跑一个不透明组件（Button）核对 bbox 中心，
必要时调 `CENTER_BIAS`。

## 限制

- 默认只覆盖**默认控制器页**（TestView 第一次 Start 的页）；页切换走 `gear-pages`，
  过渡定格用 `runtime-trans`（`@trans`/`at`）。
- 一次一个组件；291 全量也可以跑（`runtime_oracle.py --keys scripts/sets/291.txt`），
  约 50 分钟，别塞进 `gate.mjs`。
- `docContainer` 里除了运行时对象，还可能有 inspector 弹窗（270×255 等）；插件按 `doc.content`
  的设计尺寸选对象，采集器再校验尺寸、不对重抓（不要用 `GetChildAt(0)`，Button 85×25 时
  弹窗反而更大）。
- 运行时根 `bgColor` 会被 TestView 画出来（设计视图不画）；采集器按 `root_attrs` 选背景，
  否则会得到「整屏差」。`WindowFrame` 的 n0 超出组件尺寸（-4,-4 359×149）时用设计尺寸裁剪，
  溢出部分被裁掉，与查看器画布一致。
- ~~`WindowFrame` 外框右/下最后 2px 比设计视图亮~~ **已收口（2026-10-30，0.000%）**：不是运行时
  9grid 与设计视图软件 9grid 的差异（两者几何与采样逐像素一致），而是 TestView 在内容底下
  垫了一张恰好等于内容尺寸的不透明底色（无 root bgColor 时 = `#999999`），而采集器拿
  `#202020` 当对照背景。现在底色由插件实测上报（`backdrop`）、采集器跟着选 bg。
  当时走不通的几条路（隐藏 `n21`、关 `opaque`、clip-before-9grid、4.804% 的 source shift）
  为何必然无效，见 [docs/p3-clean-oracle.md §3.3](../../docs/p3-clean-oracle.md)；取证用
  的树 dump 工具是 `tools/editor-runtime-probe/`。