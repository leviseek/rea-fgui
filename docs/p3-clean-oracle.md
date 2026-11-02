# 干净 oracle：官方运行时（TestView / Test Camera）

> 2026-11-01 基线切换：canonical 编辑器 UI（`D:/ai-work/fgui-agent/FairyGUI-Editor/ui`，Unity，287 组件）取代 `fgui_lab`；291→287（去掉 Test 4），218→217（去掉 Test 1）。下文**历史**段落里的 291/218 指旧 lab 副本。

> 落地：2026-10-29 · 插件 `tools/editor-runtime-oracle/` · 采集/对照 `scripts/runtime_oracle.py`
> 参考集：`scripts/sets/runtime6.txt` · `refs/runtime/`
> 2026-10-30 收口：6/6 过 0.5%（WindowFrame 1.265% → 0.000%，§3.3）· 取证插件 `tools/editor-runtime-probe/`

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
     （`runtime=1` 见 §3.1；设计视图/287 抓图不带）；
   - 运行时 full 的 alpha bbox 正好等于设计尺寸时以 bbox 为准；否则从相机中心/设计尺寸
     反推位置，在 ±6px 内搜索与查看器图差异最小的裁剪；
   - 运行时裁剪按**预乘 alpha** 合成到背景（`rgb + bg×(1−a)`），与查看器图逐像素比较
     （tolerance 12，与 `imgdiff` 同口径）。
5. 结果写 `refs/runtime/{ref,ours}/`、`results.json`、`manifest.json`、`logs/`、`meta/`。

**一次编辑器进程只测一个组件**：实测同一进程第二次 `TestView.Start()`/`Reload()`
会让编辑器退出（打开第二个文档也会）。`scripts/runtime_oracle.py` 为每个组件起一次
编辑器；6 个组件约 1 分钟。`ComboBox` 退出偶发 segfault（139），PNG 已落盘时按成功处理。

查看器侧可用 `--renderer pixi` 改抓 `.pixi-canvas`（需 `apps/viewer/dist` 已构建）：
`python scripts/runtime_oracle.py --skip-editor --renderer pixi --outdir C:/Temp/rea-runtime-pixi`。
Pixi 只覆盖 image/text/graph 组件；loader/list 会回退，Wrapper 组件的 `.pixi-canvas` 不存在。

## 3. 参考集结果（2026-10-29 建集 · 2026-10-30 收口）

查看器 dist `750989ab89a3fcce` · 工程 `C:/Temp/rea-oracle2`（baseline 副本）· 重跑耗时 58 s

| 组件 | 差异 | 像素 | 结论 |
| --- | --- | --- | --- |
| Basic/ComboBox.xml | **0.000%** | 0 | 运行时与查看器一致（maxΔ=2，低于 tolerance） |
| Builder/MainView.xml | **0.009%** | 82 | PASS；去掉设计态「List」占位字后 |
| Builder/StartScene.xml | **0.004%** | 40 | PASS；去掉设计态「List」占位字后 |
| Basic/Button.xml | **0.000%** | 0 | PASS；运行时文字覆盖率 alpha^0.8（§3.2） |
| Basic/ProgressBar.xml | **0.000%** | 0 | PASS；运行时 `value=50/max=100`（`?runtime=1`，§3.1） |
| Basic/WindowFrame.xml | **0.000%** | 0 | PASS；maxΔ=1。对照背景改用 TestView 实测底色 `#999999`（§3.3） |

合计 **6/6 过 0.5%、6/6 过 1.0%**（2026-10-30 重跑，58 s）。

> WindowFrame 曾长期挂在 **1.265%（634px）**，被记成「运行时 9grid 采最外 2px、设计视图采内侧
> 2px 的软阴影差异」。**这个结论是错的**，2026-10-30 进程内取证推翻：运行时与设计视图的 9grid
> 几何与采样**逐像素一致**，差异全部来自「对照背景色选错」。细则与证据见 §3.3。

### 3.1 ProgressBar：运行时 `value/max` 已接（2026-10-29）

`Basic/ProgressBar.xml` 的根是裸 `<ProgressBar/>`：官方**设计视图画满格**，官方**运行时**
GProgressBar 默认 `value=50/max=100`、画半格。查看器原来只有实例显式写 `value` 才收窄，
所以设计视图 0.000%、运行时 42.562%。

现在由 `?runtime=1`（Stage 的运行时模式）只给这一处开口：

- 设计视图（无参数）：保持官方满格 → 287 设计基线 0.000%（`refs/sweep287` 重抓后逐张一致）；
- 运行时模式（`?runtime=1`）：裸 ProgressBar 且无 `value` 时按 50/100 收窄；
  有 `value`/`max` 时仍按实例值；Slider 不动。
- 单独验收 `node scripts/p3_progress_runtime_smoke.mjs`：
  `design 0px`（vs `refs/sweep287/ref`）、`runtime 0px`（vs `refs/runtime/ref`）、
  `mode delta 864px / 42.562%`（证明参数真的走到渲染）。
- 干净 oracle 重跑：ProgressBar **42.562% → 0.000%**。
- **「List」占位字是设计态引导符**，官方预览/TestView 不画；`?runtime=1` 下不画：
  MainView **0.015% → 0.009%**、StartScene **0.010% → 0.004%**（设计视图/287 仍画，
  因为官方设计图里有它）。

### 3.2 Button：运行时文字覆盖率 alpha^0.8（2026-10-29）

设计字模来自 `glyph_bake`（`alpha=coverage²` 取 sqrt），运行时动态字体走真实字体栅格：
Button「确定」的边缘 alpha 在运行时约等于设计字模的 **alpha^0.8**（同位置、同核心色，
maxΔ=16、65px 超 tolerance）。

`?runtime=1` 时 `tintedAtlas` 在 tint 后对 alpha 做 `a' = 255·(a/255)^0.8`（只动 alpha，
不动 RGB；设计视图无参数、完全不经过）。干净 oracle 重跑：

- Button **3.059% → 0.000%**（0px，maxΔ=7）；
- StartScene 的文字区 **0.455% → 0.010%**（92px）；
- MainView 不变（0.015%）；设计视图/287 全部 0.000%。

单独验收 `node scripts/p3_button_text_runtime_smoke.mjs`：
`design 0px`（vs `refs/sweep287/ref`）、`runtime 0px`（vs `refs/runtime/ref`）。

> 插件采集侧同时修了 `docContainer` 里 inspector 弹窗（270×255）被误当运行时对象的问题：
> 按 `doc.content` 的设计尺寸选，采集器再校验尺寸、不对重抓（MainView 曾因此抓成 270×255）。

### 3.3 WindowFrame 收口：不是 9grid 软硬差异，是 TestView 底色（2026-10-30）

**取证工具**：`tools/editor-runtime-probe/`（新）——一次编辑器进程内 dump 相机 + TestView
运行时 GObject/DisplayObject 树 + Unity Renderer，并**在进程内 `GetPixel` 采样**右/下边缘。
此前只探针过**设计态**对象（`FairyEditor.FComponent`），所以一直没看见运行时树里的东西。

**第一步：先证明 9grid 本身没有软硬差异。** 把运行时全画面（`C:/Temp/fgui-runtime/full-*.png`）
与源图 `f1.png`（382×253，`scale9grid="18,36,345,205"`，四边 4px 黑色软阴影 alpha 139/100/66/40）
按 9grid 几何对齐后逐像素核对：

- 映射就是 `源坐标 = 目标坐标 + (27,108)`（左边框 18 / 上边框 36 按 1:1，右 19 / 下 12 按 1:1）；
- 内部不透明像素逐个相等；**组件矩形外**的右/下外圈（目标 dx=353,354 / dy=142..144）
  alpha = 66,40 / 100,66,40，与源图逐字节一致；
- 只有**组件矩形内**的最后 2px 不一样：源图那里是 alpha 139/100 的黑阴影，运行时读出
  **不透明**的 70/93。

12 个采样点全部满足 `RT = 153 × (1 − a_src)`（拟合残差 ≤0.9/255），且 alpha 恒为 255
⇒ 那些像素是**合成在一块不透明 153 灰上**的，不是采样位置不同。

**第二步：找到那块灰。** 探针 dump 出来的运行时树（WindowFrame）：

```
G0 docContainer (FairyGUI.GComponent, 2262x1228, opaque=true)
  G1 (FairyGUI.GComponent, 353x142)          ← 采集器认作「运行时对象」的 wrapper
    G2 FairyGUI.GGraph 353x142 color=rgba(0.600,0.600,0.600,1.000) = #999999   ← 就是它
    G2 FairyGUI.GGraph 353x142 color=rgba(0,0,0,0)
D0 FairyGUI.Container 353x142 (layer 9)
  D1 FairyGUI.Shape  gColor=#999999  mesh=FairyGUI.RectMesh  tex=White Texture(1x1)
  D1 FairyGUI.Container → D2 FairyEditor.FDisplayObject(FComponent) → 真正的内容
```

即 **TestView 在内容底下垫了一张恰好等于内容尺寸的不透明底色**。三个组件交叉验证：

| 组件 | root `bgColorEnabled` | 垫底 GGraph 实测色 |
| --- | --- | --- |
| Basic/WindowFrame.xml（353×142） | 无 | `rgba(0.6,0.6,0.6,1)` = **#999999** |
| Basic/ProgressBar.xml（145×14） | 无 | `rgba(0.6,0.6,0.6,1)` = **#999999** |
| Builder/StartScene.xml（1200×800） | `bgColor="#383838"` | `rgba(0.220,0.220,0.220,1)` = **#383838** |

⇒ 规则：**有 root bgColor 用 bgColor，没有用编辑器默认的 0.6 灰**。这也解释了为什么只有
WindowFrame 露馅：Button/MainView/StartScene 有 bgColor，而采集器本来就把 bg 取成 bgColor；
ComboBox/ProgressBar 内容全不透明，底色根本不露面。

**第三步：改对照背景，而不是改渲染。** 插件把实测底色写进 meta（`"backdrop":"#999999"`），
`runtime_oracle.py` 在没有 root bgColor 时用它当 bg（`bgSource=testViewBackdrop`），
`BG_DEFAULT` 从 `#202020` 改成 `#999999` 兜底。结果：

- WindowFrame **1.265%（634px）→ 0.000%（0px，maxΔ=1）**；
- 其余 5 个不动（Button/ComboBox/ProgressBar 0.000%、MainView 0.009%、StartScene 0.004%）；
- 参考图 `refs/runtime/ref/*` **一个字节都没变**（那些像素本来就是合成好的不透明色），
  变的只有 `ours/Basic__WindowFrame.png`——**错的一直是我方对照背景，不是官方渲染**。
- 设计视图门禁不受影响：`node scripts/gate.mjs` 9 套 / 1146 行全过（287 复算逐张一致）。

**被推翻的旧假设（别再走）**：`TestView.xml` 的 `n21` 声明为 790×400 `fillColor="#00383838"`，
探针实测运行时被 relation 拉到 2264×1293、`color=rgba(0.220,0.220,0.220,0.000)`——**alpha=0**，
藏它当然无效；`Container.opaque` 只管命中测试、不画任何东西
（上游 `FairyGUI-unity/Scripts/Core/Container.cs:637`；本机 vendored 副本
  `D:/git-clone/XIHFrameWork/Packages/FairyGUI-unity/Scripts/Core/Container.cs`：`opaque` 只出现在
  `HitTest` 的 `if (target == null && opaque && ...)` 里，全文没有任何绘制分支），所以「关 opaque 无效」也是必然；
clip-before-9grid（4.014%）与外圈 source shift（4.804%）都是在改一个本来正确的渲染。

**遗留观察（本轮不动）**：ref 的 RGB 已经合成在不透明底色上，脚本还会按预乘 alpha 再合成一次
bg。不透明像素是恒等变换；半透明像素（字模边缘）会多加 `bg×(1−a')`，而 RT 里的 a' **不是真实覆盖率**
（StartScene 实测最小 183/255≈0.72；符合「alpha 通道也走 `SrcAlpha OneMinusSrcAlpha`、在不透明底上
累加」的模型 `a'=a²+(1−a)`〔未核，模型最小值 0.75 与实测 0.72 差一点〕），
所以 MainView 82px / StartScene 40px 的残差来自这一次多余合成。要归零得把对照改成直接比 RGB，
并顺带解决 Button 那 1px 的 crop 偏移（其 alpha bbox 比 `expectedTopLeft` 低 1 行）。

### 3.4 过渡定格：fps / 方向 / 轴心 / 循环（2026-11-01）

组件：`Builder/RefreshButton.xml` 的 `t0` —— `Rotation 0→360`，`time=0`、`duration=24`、
`ease=Linear`、`repeat=-1`。XML 的帧按过渡 `fps`（缺省 24）折算，所以一圈 = 1 s。

方法（`scripts/sets/runtime-trans.txt`）：

1. 插件对 `Pkg/Comp.xml@trans=t0@t=<秒>` 调 `TestView:PlayTransition("t0")`；
2. TestView **没有** `GTransition.time`/seek 入口——进程内 dump 显示可见内容是
   `FairyEditor.FDisplayObject` 预览树（`docContainer` 下的 GComponent 只是背板），
   所以用 `Time.timeScale=0.05` 把一帧抖动从 16 ms 压到 0.8 ms（24fps ≈0.02°），
   再按实测游戏时间（meta 的 `transitionElapsed`）抓图；
3. 查看器用 `?runtime=1&trans=t0&at=<秒>` 定格同一时刻（只算 attrs、渲染一次）；
4. 预乘 alpha 合成 + tolerance 12，逐像素比。

结果（`refs/runtime-trans`，8 个定格）：

| 组件 / 过渡 | t | 期望 | 差异 |
| --- | --- | --- | --- |
| RefreshButton / t0 | 0 | rotation 0° | **0.000%（0px）** |
| RefreshButton / t0 | 0.25 | rotation 90° | **0.000%（0px）** |
| RefreshButton / t0 | 0.5 | rotation 180° | **0.000%（0px）** |
| RefreshButton / t0 | 0.75 | rotation 270° | **0.000%（0px）** |
| MainView / newVersionShow | 0.2 | `newVersionPrompt` y=-12（滑入中途） | **0.009%（82px）** |
| MainView / newVersionShow | 0.5 | y=21（到位） | **0.158%（1514px）** |
| MainView / hideProbe | 0.25 | y=-7.5（滑出中途） | **0.009%（82px）** |
| MainView / hideProbe | 0.5 | y=-34 + `visible=false` | **0.009%（82px）** |

RefreshButton 四点全零说明：XML 帧→秒的 fps 口径、旋转方向、`pivot=0.5,0.5` 轴心、
`repeat=-1` 的整轮循环都与官方预览一致。

MainView 的 `newVersionShow` 是 `Visible true` + `XY y:-34→21`（12 帧 @24fps）：
- 0.2s 的 82px 正好等于 MainView 基线（无过渡）的运行时文字残差，说明**滑入中途的位置/
  可见性完全一致**（menuBar 在 prompt 之后绘制，盖住 banner 上半部，所以没有文字差）；
- 0.5s 的 1514px 全部落在 banner 的文字与三个按钮上（bbox y=31..47、x=395..932），
  背景/边框/位置 0 差异——这是 13px 动态字体的 AA/覆盖率差，不是过渡语义。

**hide 的边界**：`newVersionHide` 的目标设计态 `visible=false`，且 items 里没有
`Visible true`；官方 `TestView.PlayTransition` 每次都从设计态起播，所以直接播 hide
永远是隐藏的（实测 4.957%，不是渲染差异）。为了对照同一组动作，`scripts/transition_fixture.mjs`
往 **oracle 副本**的 MainView.xml 注入 `hideProbe`（hide 的 items 前面补一条
`Visible true`，startValue 用 **20** 让 t=0.25 落在整数 y=-7，避开半像素边框 AA；
其余相同）；0.25 的 82px 是滑出中途（menuBar 遮挡上半部）、0.5 的 82px 是隐藏后的
基线残差。fixture 只改 `C:/Temp/rea-oracle2`，不碰源工程，幂等，重建 oracle
副本后要先跑一次。

- 目标首次 `Visible=true` 时要加载嵌套组件，采集器的默认 1.4s settle 不够（会停在冻结前的帧）；
  `runtime_oracle.py` 对过渡项改为 `--wait 15000`。顺带修正了一个真实 bug：查看器此前把过渡帧当 60fps 播，
24fps 的 1s 动画 0.4s 就播完（预览快 2.5 倍）；`render/transition.ts` 现在按 `fps` 折算，
`scripts/transition_check.mjs` 有 fps 断言（进 `gate --full`）。

边界：这是**定格**对照，不是逐帧等价；中间帧靠 `PlayTransition` 实时采样（时序已用慢放压到
<1 帧），Shake 仍是线性衰减近似、Animation 只写属性、子过渡 autoPlay 未做。

### 3.5 movieclip 帧/时序：6/6 @0.000%（2026-11-01）

`Builder/loading.jta`（6 帧 / 41ms / 21×19）在源工程里没有被任何组件引用，没法直接抓
官方帧。fixture：`scripts/movieclip_fixture.mjs` 往 **oracle 副本**注入
`Builder/McProbe.xml`（21×19 的 `<movieclip src="jkkbiubt">`），只改 `C:/Temp/rea-oracle2`。

**官方渲染对象不是设计 FMovieClip**：TestView 的 display tree 里真正画 movieclip 的是
`FairyEditor.AniSprite`；改设计 `FMovieClip` 的 `frame` 不会同步过去。早先的 6 张 refs
全同、oracle 空过（2026-11-01 发现）。插件现在在 AniSprite 上 `playing=false; frame=N`，
等 0.2s 重绘后抓图；顺序是**先停播再设帧**，反过来（先等再设）不会重绘，6 帧全抓成第 0 帧。

查看器：
- `?runtime=1&mc=<name|id>:<frame>` 定格到帧；
- `?mcTime=<ms>` 按 `.jta` delay 定格到播放时刻（0/50/100/250 → f0/f1/f2/f0）；
- 运行时默认按 delay 以 30fps 循环重绘；设计视图画第 0 帧。

结果 `refs/runtime-mc`：frame **0..5 全部 6/6 @0.000%（0px）**；`mcTime` 四点与官方帧
**0px**（`scripts/movieclip_playback_smoke.mjs`，含显式 `mc` 优先与实时播放推进）。

边界：画布播放 30fps 节流（.jta 41ms，视觉可能跳帧）；`spine/dragonbones` 仍未接对，评估与官方测试参考见 [p3-spine-dragonbones.md](p3-spine-dragonbones.md)；
重建 oracle 副本后要先跑一次 fixture 脚本。

### 3.6 Spine loader3D：严格 0.5% 可行性（2026-11-02）

真实素材在 `FairyGUI-Experiments`（Spine 4.2.22，`Loader/Main.xml` 用 `<loader3D>`；
`<spine>` 元素设计视图/TestView 都不渲染）。用 `spine-canvas@4.2.22` 按官方
`SpineLoader.cs` 语义（`localPosition=(anchor.x,-anchor.y)`、`scale=1/asset.scale`、
`frame` 是 0..100 百分比）接 `loader3D`。

- **简单 fixture（单 bone/单 slot/单 region，16×16）**：官方 TestView 与查看器
  **0.000%（0px）**，证明 JSON/atlas/texture/anchor 管线本身逐像素正确。
- **复杂 alien**（19 slots/20 bones、带网格）：官方 anchor 下差 49,474 px（35%）；
  最佳平移（y=-6）仍 **10,630 px / 7.5%**；试 `death/hit/jump/run`、scale、半像素都无改善。
  剩余是 Unity spine-unity 与 Canvas spine-canvas 的网格/光栅差异，不是 loader 变换。

结论：**0.5% 对单 region/简单骨架可达；对复杂骨架不可达**（除非移植 Unity 的网格光栅）。
`refs/runtime-spine` 只放 mini（0.000%）；复杂样本仅作文档证据，不冒充门禁。
DragonBones 4.0 仍未接。

## 4. 边界

- **默认控制器页**：TestView 第一次 Start 的页；页切换另有 `gear-pages` oracle，
  过渡另有 `runtime-trans` 定格集（§3.4）。
- **TestView 的内容是编辑器预览树**：进程内 dump 的可见树是 `FairyEditor.FDisplayObject`
  （`docContainer` 下的 GComponent 只是背板），不是可直接取 `GTransition` 的 `UIPackage`
  对象；过渡只能走 `TestView:PlayTransition`，不能 seek（用慢放 + 实测 elapsed 对齐，§3.4）。
- **一次一个组件**：287 全量可跑
  `python scripts/runtime_oracle.py --keys scripts/sets/287.txt`，约 50 分钟；
  **不进 `gate.mjs`**（门禁仍锁设计视图的 287 基线，两者目标不同）。
- 内容中心偏置 6.5px 是本机 2560×1369 标定的；插件按相机 `pixelRect` 推导，换窗口/DPI
  先用 Button 核对 bbox 中心。
- 根 `bgColor` 必须按组件设置，否则整屏差；`WindowFrame` 的 n0 超出组件尺寸时按设计尺寸
  裁剪，溢出部分与查看器画布一样被裁掉。
- **对照背景 = TestView 实际垫的底色**（有 root bgColor 用它，没有用 `#999999`；插件写进 meta
  的 `backdrop` 字段，脚本据此选 bg）。**不要**把它改成固定值，也**不要**去隐藏那块底色
  〔未核，按混合模型推得〕：底色一隐，半透明像素就直接落在透明黑上，按
  `Blend SrcAlpha OneMinusSrcAlpha` 会得到 `rgb=S·a`、`alpha=a²`，而脚本的预乘合成会拿
  `a²` 当覆盖率用（a=0.545 时算出 107 而不是 70），口径整体失真（§3.3）。
- WindowFrame 的外框边缘已收口（0.000%）；「运行时 9grid 与设计视图软件 9grid 有差异」的旧结论
  作废，证据见 §3.3。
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

# 3) （只在要查运行时画面里的未知常量色/常量 alpha 时）进程内取证：
#    探针与 oracle 互斥，先把 oracle 插件改名，免得两个插件抢 TestView
mv C:/Temp/rea-oracle2/plugins/rea-runtime-oracle C:/Temp/rea-oracle2/plugins/rea-runtime-oracle.disabled
cp -r tools/editor-runtime-probe C:/Temp/rea-oracle2/plugins/rea-runtime-probe
echo "Basic/WindowFrame.xml" > C:/Temp/fgui-runtime-target.txt
C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe C:/Temp/rea-oracle2/FairyGUI-Editor.fairy   # 自己会退；个别组件不退用 timeout 兜
#    读 C:/Temp/fgui-runtime-probe.log
```

产物：`refs/runtime/results.json`（每行 `ratio/diffPixels/maxDelta/bbox/offset/bg/bgSource`）、
`logs/`（每次编辑器进程的 TestView 日志，含插件报的 `backdrop=`）、
`meta/`（中心/相机矩形/`backdrop`）。