# 场景快照与命中测试（S4）

> 落地：2026-10-28 · `apps/viewer/src/Stage.vue`、`crates/fgui-model`（根级 relations 下发）
> 目标：P2 的选中/拖拽需要一个「和画出来的一模一样」的元素矩形表，同时让查看器不再解析 XML。

## 1. 单一数据源：查看器不再解析 XML

之前 `Stage.vue` 用 `DOMParser` 解析 `/api/asset` 返回的原始 XML，只为拿三样东西：

1. 组件根级 `<relation target sidePair>`（`/api/component` 的 `elements` 只走 `displayList`，不含它）；
2. 每个 displayList 元素的 `xy/size`；
3. 元素自己的 `<gearXY/gearSize/gearDisplay>`。

现在：

- `Component::json_with_pages` 额外下发 **`relations`**（根级 relation 的属性数组）；
- `elements` 本来就带深度与 attrs（含 depth-2 的 gear 子节点）；
- 查看器用 `compXmlFrom(comp)` 组装同样的布局元数据，`DOMParser` 路径已删除。

这样也顺手消灭了 P0 的裸换行坑：文本属性只经 Rust 的保真解析，不再进浏览器解析器。

## 2. 场景快照

每次 render 结束（且没有过期）后：

```js
window.__reaScene = [
  {
    id: 'n4', name: 'title', kind: 'text',
    component: 'Basic/Button.xml',   // 所属组件（嵌套时是子组件）
    depth: 0,                         // 嵌套层级
    x: 0, y: 0, w: 85, h: 25          // 画布像素坐标（含 DPR×zoom、父级位移、旋转后的 AABB）
  },
  ...
]
```

- 只为**实际画出来**的元素记录：`visible=false`、gearDisplay 隐藏、relation/group/gear 元数据都不会出现；
- 顺序 = 绘制顺序（后画的在上面），命中测试从后往前找；
- `canvas.dataset.sceneCount` 可快速看数量。

## 3. 命中测试

```js
// 画布像素坐标
window.__reaHitTest(px, py) -> SceneItem | null

// 浏览器事件坐标（clientX/clientY），内部按 canvas 的 CSS 尺寸换算
window.__reaHitTestCss(clientX, clientY) -> SceneItem | null
```

在 `capture_stage --eval` 里也能直接用（不用开 DevTools）：

```js
const r = document.querySelector('canvas').getBoundingClientRect()
window.__reaHitTestCss(r.left + r.width / 2, r.top + r.height / 2)
// => { id: "n4", kind: "text", ... }
```

## 4. 进入子组件的定位（P2，2026-10-29）

`__reaScene` 的顺序就是绘制顺序，**实例子树紧跟在实例后面**。所以双击/单击嵌套内容时
不按矩形找宿主，而是从命中位置往回找最近的 `depth === 0` 元素 —— 那就是当前文档里的
组件实例（`rootOwnerAt`）。这条判据对「实例自身没有 size」也成立：`Builder/MainView` 的
`Toolbar` 实例没有写 `size`，场景矩形是 0×0，但子元素都在，双击图标仍能进入 Toolbar。

- 双击 = 进入该实例的子组件（`componentAt` 用同一条回溯，外加「什么都没命中时按矩形兜底」）；
- 单击 = 选中宿主实例（大小/位移/结构编辑都作用在实例上），不再把嵌套 id 传给只认根级
  元素的命令层；
- 一层只进一层；进入后面包屑/`Esc`/`path=` URL 负责回退与复现（见 `docs/p2.md`）。

## 5. 运行时模式（`?runtime=1`，干净 oracle 用）

设计视图/291 抓图**不带**这个参数。它只给「运行时与设计视图不同」的语义开小口：

1. 设计态「List」占位字是引导符，官方预览/TestView 不画；`?runtime=1` 下跳过
   （设计视图/291 仍画，因为官方设计图里有它）；
2. 裸 `<ProgressBar/>` 的 GProgressBar 默认 `value=50/max=100`（官方设计视图画满格、
   运行时画半格）；带 `value`/`max` 的实例仍按实例值，Slider 不受影响；
3. 文字字形 alpha 做 `a' = 255·(a/255)^0.8`（运行时动态字体的覆盖率比设计字模略高；
   Button「确定」3.059% → 0.000%，StartScene 0.455% → 0.010%）；
4. **过渡定格** `?runtime=1&trans=<name>&at=<秒>`：把该过渡在指定时刻的属性应用到目标元素上，
   只渲染一次、不启动 RAF（官方 `TestView.PlayTransition` 定格对照用）。`flat=1` 也生效；
   291/设计视图抓图不带 `trans`/`at`，不受影响。过渡的 `time/duration` 是 XML 帧，
   按过渡 `fps`（缺省 24）折算成秒；实时播放也走同一口径。
5. **movieclip 帧/时序**：`?runtime=1&mc=<name|id>:<frame>` 定格到帧；`?mcTime=<ms>` 按
   `.jta` delay 定格到播放时刻（0/50/100/250 → f0/f1/f2/f0）；运行时默认按 delay 以 30fps
   循环重绘，设计视图画第 0 帧。`flat=1` 也生效，287 抓图不带 `mc`/`mcTime`。

设计视图/287 全部走原路径、仍 0.000%。单独验收：
`scripts/p3_progress_runtime_smoke.mjs`、`scripts/p3_button_text_runtime_smoke.mjs`，
细则见 [p3-clean-oracle.md](p3-clean-oracle.md) §3.1/§3.2。

## 6. 限制（P2 用之前要知道）

- **AABB**：旋转元素记录的是四角映射后的包围盒，不是旋转后的精确多边形；
- **裁剪**：滚动容器的 `clip` 不参与命中，滚出可视区的子元素仍可能命中；
- **文本**：矩形是元素框，不是墨迹包围盒（选中标题用框更稳，拖拽也够用）；
- **颜色/透明度**：不参与命中（透明元素若被绘制仍会命中）。

这些都能在 P2 真正做拖拽时按需补；当前快照足够做「点选元素 → 属性面板/命令」。