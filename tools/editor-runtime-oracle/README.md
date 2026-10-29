# 官方运行时干净 oracle（TestView / Test Camera）

把本目录复制到目标工程的 `<工程>/plugins/rea-runtime-oracle/`，并把工程里其它抓图插件
（如 `rea-capture`）移走/改名，避免同时抢 TestView。然后用编辑器打开工程即可。

```bash
FairyGUI-Editor.exe "C:/Temp/rea-oracle2/fgui_lab.fairy"
```

## 它抓什么

与 `tools/editor-capture`（设计视图 `doc.content`）不同，这里走 **TestView**：

1. 打开目标组件文档 → `App.docView.activeDoc = doc`；
2. `App.testView:Start()`，组件进入 TestView 的**运行时舞台**；
3. 把 **Test Camera** 渲染到 RenderTexture，`ReadPixels` 保存整张画面；
4. 抓之前把 Test Camera 的 clear color 改成**透明 alpha**（默认是 `SolidColor #666`），
   这样组件边缘的 alpha 不丢；
5. 退出编辑器。

TestView 里的组件是真正的 `UIPackage` 运行时对象：空 graph / 设计态描边 / loader 占位 /
`visible=false` 对象都不会出现，控制器/gear/scroll 走运行时语义；不需要 `editor-capture`
那套设计态清理规则。

## 一次只能测一个组件

实测（2026-10-29）：**同一编辑器进程里第二次 `App.testView:Start()` 或 `Reload()` 会让编辑器退出**
（打开第二个文档也一样）。所以插件只读一行：

```
C:/Temp/fgui-runtime-target.txt   ->   Basic/Button.xml
```

采集器 `scripts/runtime_oracle.py` 为每个组件起一次编辑器进程；6 个组件约 1 分钟。
`Basic/ComboBox.xml` 在退出时偶发 segfault（139），但 PNG/JSON 已落盘；采集器把
「产物存在」当成功并记录退出码，不要因为 139 丢掉已抓到的图。

## 输出

- `C:/Temp/fgui-runtime/full-<Pkg>__<Comp>.png`：**整张 Test Camera 画面**，透明 alpha。
  组件在画面中心；不在这里裁，因为裁切/对齐要用查看器图做匹配（见 `runtime_oracle.py`）。
- `C:/Temp/fgui-runtime/<Pkg>__<Comp>.json`：`width/height`、内容中心 `center`、
  `expectedTopLeft`、Test Camera 的 `pixelRect`、屏幕尺寸、中心偏置 `bias`。
- 日志：`C:/Temp/fgui-runtime.log`（每次启动先清空；采集器会复制到 `refs/runtime/logs/`）。

## 中心偏置

TestView 的内容中心相对 Test Camera 视口中心向左上偏 **6.5px**（本机 2560×1369 下用
Button 85×25 与 ComboBox 100×20 的 alpha bbox 标定）。插件按相机 `pixelRect` 推导中心，
所以换窗口尺寸仍可用；若换 DPI/编辑器版本，先跑一个不透明组件（Button）核对 bbox 中心，
必要时调 `CENTER_BIAS`。

## 限制

- 只覆盖**默认控制器页**（TestView 第一次 Start 的页）；页/动效切换还没接。
- 一次一个组件；291 全量也可以跑（`runtime_oracle.py --keys scripts/sets/291.txt`），
  约 50 分钟，别塞进 `gate.mjs`。
- `docContainer` 里除了运行时对象，还可能有 inspector 弹窗（270×255 等）；插件按 `doc.content`
  的设计尺寸选对象，采集器再校验尺寸、不对重抓（不要用 `GetChildAt(0)`，Button 85×25 时
  弹窗反而更大）。
- 运行时根 `bgColor` 会被 TestView 画出来（设计视图不画）；采集器按 `root_attrs` 选背景，
  否则会得到「整屏差」。`WindowFrame` 的 n0 超出组件尺寸（-4,-4 359×149）时用设计尺寸裁剪，
  溢出部分被裁掉，与查看器画布一致。
- `WindowFrame` 外框右/下最后 2px 的运行时 9grid 边框 alpha 比设计视图亮（隐藏预览背景
  `n21`、关 `tv`/`docContainer` 的 `opaque` 都无效果；clip-before-9grid 反而 4.014%）；
  编辑器属性探针：WindowFrame 根 `overflow=visible`、`margin=0`、`clipSoftness=0`；
  `recentList` `overflow=hidden`、`margin=0`、`clipSoftness=0` —— 边缘虚化/GList 虚化都未启用。
  这是运行时光栅/资源路径差异，设计视图/291 仍是 0.000%，不是查看器回归。