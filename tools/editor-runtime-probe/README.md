# 官方运行时 TestView 探针（进程内取证）

把本目录复制到目标工程的 `<工程>/plugins/rea-runtime-probe/`，**同时把其它会抢 TestView 的插件
移走/改名**（`rea-runtime-oracle`、`rea-capture`），然后用编辑器打开工程即可：

```bash
cp -r tools/editor-runtime-probe C:/Temp/rea-oracle2/plugins/rea-runtime-probe
mv C:/Temp/rea-oracle2/plugins/rea-runtime-oracle C:/Temp/rea-oracle2/plugins/rea-runtime-oracle.disabled
echo "Basic/WindowFrame.xml" > C:/Temp/fgui-runtime-target.txt
C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe C:/Temp/rea-oracle2/FairyGUI-Editor.fairy
```

一次进程只探一个组件（与 runtime-oracle 同一个限制：TestView 第二次 `Start()`/`Reload()`
会让编辑器退出）。个别组件（实测 `Basic/ComboBox.xml`）探完不退，`timeout` 兜住即可，日志已落盘。

## 它 dump 什么

`App.testView:Start()` 之后，在**运行时**状态下取直接证据（只用编辑器进程内 API，无 OS 级输入合成）：

1. **所有相机**：`clearFlags` / `backgroundColor` / `cullingMask` / `depth` / `pixelRect` / `targetTexture`；
2. **TestView 的 GObject 树**（深度 ≤4）与 **docContainer 的 GObject 树**：类型 / name / xy / size /
   visible / alpha / grayed / opaque / GGraph 的 `color`；
3. **运行时对象的 DisplayObject 树**：`graphics.color` / `shader` / `blendMode` / `contentRect` /
   **`meshFactory` 类型**（如 `FairyGUI.RectMesh`）/ 纹理名与尺寸 / `uvRect` / 材质，
   以及 Container 的 `opaque` / `clipRect` / `clipSoftness` / `mask` / `renderMode` / `paintingMode`；
4. **祖先链**（自己 → Stage）：逐层的 visible / alpha / opaque / clipRect / mask；
5. **Unity Renderer 全量**：`FindObjectsOfType(Renderer)` 的 gameObject 名 / layer / bounds / 材质色
   （兜非 FairyGUI 的 quad）；
6. **进程内像素采样**：渲染一次到 RenderTexture，`ReadPixels` 后用 `GetPixel` 读右/下边缘内外各 2px、
   中心、左上外一点，和树一起落日志。

> ⚠️ `GetPixel` 的 y 是**纹理坐标（左下原点）**，采样点按画面左上原点算，必须 `sh-1-y` 翻一次。
> 2026-10-30 第一版没翻：`right-2` 读到全透明、`outside-tl` 反而读到 alpha=100，翻后两处都对上。

## 输出

- `C:/Temp/fgui-runtime-probe.log`（每次启动先清空）
- 输入仍是 `C:/Temp/fgui-runtime-target.txt`（单行 `Pkg/Comp.xml`，与 runtime-oracle 共用）

## 它解决过什么

**WindowFrame 1.265% 的「9grid 软硬差异」**（2026-10-30 收口）：树 dump 直接指出 TestView 在
运行时对象外面套了一层 wrapper，wrapper 的第 0 个子节点是一张**恰好等于内容尺寸**的不透明
底色 GGraph（`FairyGUI.Shape` + `RectMesh` + White Texture）：

```
G1 FairyGUI.GComponent 353x142            ← 采集器认作「运行时对象」的 wrapper
  G2 FairyGUI.GGraph 353x142 color=rgba(0.600,0.600,0.600,1.000) = #999999
  G2 FairyGUI.GGraph 353x142 color=rgba(0,0,0,0)
```

有 root `bgColor` 的组件（StartScene `#383838`）这块底色就是 bgColor，没有的就是 `#999999`。
所以「运行时 9grid 采最外 2px / 设计视图采内侧 2px」的旧结论是错的——两边采样逐像素一致，
差的只是**对照背景色**。完整证据链与修复见
[docs/p3-clean-oracle.md §3.3](../../docs/p3-clean-oracle.md)。

## 什么时候再用它

- 官方运行时画面里出现「我方渲染解释不了」的常量色/常量 alpha：先 dump 树，看是不是编辑器
  自己垫的装饰（底色、描边、占位），别急着改渲染链路；
- 怀疑某个属性（`opaque` / `clipSoftness` / `margin` / `renderMode` / `paintingMode`）在运行时的
  真实取值：这里读的是运行时对象，不是设计态 `FairyEditor.F*`；
- 需要确认某张图走的 meshFactory 与纹理（实测见到 `FairyGUI.RectMesh`、`FairyGUI.Image`，
  官方文档里还有 `RoundedRectMesh`）以及它实际绑的纹理尺寸 / `uvRect`。
