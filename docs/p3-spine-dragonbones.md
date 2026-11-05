# Spine / DragonBones 画布渲染：状态与严格 0.5% 判定（2026-11-03）

> 结论：**Spine loader3D 已接入（4.2.22）**，并按 Unity GPU 规则补了软件三角形光栅器
> （`apps/viewer/src/render/spineRaster.ts`）。单 region fixture **0.000%**；复杂 alien
> 按官方组件固定裁剪并启用官方 **straight+One** 混合后是 **0.215%（304px）**，已过 0.5%；DragonBones 4.0 setup pose **0.190%（913px）** 也已过 0.5%。
> 没有把复杂样本冒充门禁。

## 1. 真实素材与官方行为

`C:/Temp/OpenFairyGUI/packages/test-utils/test/fixtures/FairyGUI-Experiments` 是
OpenFairyGUI 的示例工程，带真实资产：

- Spine **4.2.22**：`alien-ess.json` / `alien-pro.skel`、`spineboy-ess.skel`、
  `mix-and-match-pro.skel`；atlas + PNG 在 `assets/Loader/images/`；
- DragonBones **4.0**：`dragon_ske.json` + `dragon_tex.json` + `dragon.png`。

`Loader/Main.xml` 用 **`<loader3D>`**，不是 `<spine>` 元素：

```xml
<loader3D id="n11" name="n11" xy="698,52" size="368,384"
          url="ui://hzobybbtncnbcge" autoSize="true"
          animation="run" skin="" playing="false" frame="10"/>
```

实测：

- `<spine src=...>` 元素在**设计视图和 TestView 都不渲染**（设计抓图会当 deco 清掉）；
- `<loader3D url="ui://...spine item...">` 在 **TestView 运行时**能渲染；官方参考帧
  `C:/Temp/rea-spine-rt/ref/Loader__SpineProbe.png`（368×384，粉色/青色外星人）。
- fixture：`Loader/SpineProbe.xml`（单 loader3D、`autoSize`、无 animation）。

## 2. 实现与两次关键修正

查看器新增 `loader3D` + `@esotericsoftware/spine-canvas@4.2.22`（骨架数据 4.2.22；对拍时临时切 4.0.31 验证，输出逐字节相同），
按官方 `SpineLoader.cs` 语义：

```csharp
localPosition = (anchor.x, -anchor.y);   // Canvas 等价：skel.y=anchorY, scaleY=-1
localScale    = 1 / asset.scale;
// animation 为空：ClearTrack(0) + SetToSetupPose
// frame：TrackTime = Lerp(0, AnimationEnd - AnimationStart, frame / 100)
```

两次修正：

1. **二进制路径曾画错**：`alien-pro.skel` + 4.2.120 渲染成灰/橙色（错误装配）；
   换成 `alien-ess.json` + `alien.atlas`/`alien.png`（非 PMA）后 art 正确，
   确认不是 atlas 问题，是二进制/运行时版本组合。
2. **frame 语义**：之前用 `frame / fps`，官方是 `frame / 100 × 动画时长`。

## 3. 严格 0.5% 判定

### 3.1 单 region mini：0.000%

`scripts/spine_mini_fixture.mjs` 在 `C:/Temp/rea-spine` 注入
`Loader/MiniSpine.xml`（单 bone/单 slot/单 region，16×16，anchor 8,8）。
`refs/runtime-spine`：

```
Loader/MiniSpine.xml   0.000%（0px）
```

证明 JSON/atlas/texture/anchor/scale 管线本身逐像素正确。

### 3.2 复杂 alien：旧路径 7.5%，官方混合 0.215%

`Loader/SpineJsonProbe.xml`（alien-ess，368×384，anchor 176,380）：

- 旧 `SkeletonRenderer.drawImages` / `triangleRendering`：官方 anchor 下 **35%**；
  最佳平移 `y=-6` 仍 **10,630 px / 7.5%**（368×384）；
- 新增软件光栅器后，**默认 anchor=380 + 官方组件固定裁剪**
  （`runtime_oracle --search 0`）在 **PMA** 下是 **1,203 px / 0.851%**；
- 直通 alpha 受同样固定裁剪时约 1.3%；2×/4× 超采样更差；
- 差异全部在**纹理 alpha 边缘**，内部逐像素一致；不是 loader 变换，也不是网格
  顶点/UV 错位。

**0.816%/y=374 是错误基线**：`runtime_oracle.choose_crop` 会在 `--search` 半径内
把官方参考图裁剪平移以最小化与 ours 的差异。旧 ref 的 `offset=(0,6)` 是在对齐
旧版 ours，不是官方 anchor；固定 `--search 0` 后 ref 与 ours 的 bbox 都是
`(14,0)-(348,383)`，默认 anchor 380 正确。此前“374 与 GoWrapper 相机”的归因
作废；不要把搜索裁剪后的数字当官方几何。

结论：**0.5% 对单 region/简单骨架可达；复杂骨架对齐官方 blend 后也达到 0.215%**。
`refs/runtime-spine` 只收 mini；复杂样本仅作文档证据。

### 3.3 软件光栅器（`spineRaster.ts`）

官方 FairyGUI 的 `SpineLoader.cs` 只做：

```csharp
localPosition = (anchor.x, -anchor.y);
localScale    = 1 / asset.scale;
```

真正的三角形生成在 **spine-unity `MeshGenerator`**，光栅化在 **Unity GPU**；
FairyGUI 本体没有可搬运的软件光栅器。因此这里按 Unity 的固定管线规则做等价实现：

- 每个 `RegionAttachment` 用 4 顶点/2 三角形（`Attachment.uvs` + `computeWorldVertices`），
  每个 `MeshAttachment` 用其 `uvs`/`triangles`；
- 逐像素：像素中心、重心坐标插值 UV、双线性采样、纹理 clamp；
- **PMA**：纹理先按 alpha 预乘，再用 `One / OneMinusSrcAlpha`（官方 Spine 材质路径）；
- region 的 quad 用 mask 防止对角线重复混合；mesh 的重叠保留；
- 对比：mini **0.000%**；alien **0.215%**（straight+One，官方组件固定裁剪）；
  旧 Canvas 三角形路径 mini 都有 16px 偏差，已弃用。

### 3.3.1 官方定点探针：mesh/texture 已对上（2026-11-03）

用 `tools/editor-runtime-oracle` 在官方编辑器进程内定位到
`New Spine GameObject` 的 `MeshRenderer`（`Spine/Skeleton`），导出：

- **纹理**：1024×1024，`ARGB32`，`Bilinear`，`Repeat`，`mips=1`；`EncodeToPNG`
  后与仓库里的 `alien.png` **逐像素完全相同**；
- **材质**：`alien-ess_Mat` / `Spine/Skeleton`；`localPosition=(176,-380)`，
  `localScale=(100,100)`（`asset.scale=0.01`）；编辑器
  `QualitySettings.activeColorSpace=Gamma`（不是 Linear）；
- **Mesh**：68 个顶点（17 个 quad）；官方顶点 `×100 + localPosition` 与
  spine-canvas 逐顶点一致；官方三角形 `[0,2,1, 2,3,1]` 与我们的
  `[0,1,2, 2,3,0]` 是同一对角线，只是顶点环起点/方向不同；官方 UV 的 V 轴
  相对我们的顶左 UV 翻转（Unity 纹理原点在左下），视觉等价。

所以残差**不是** mesh 顶点、UV 或纹理导入；而是 Unity GPU 的双线性/
混合与软件光栅器的末位差异。要再降只能做 GPU/同一 shader 路径，或接受
这 1,203px 的纹理边缘残差。

### 3.4 收敛边界（修正 oracle 后）

修正 `choose_crop` 后，PMA 基线是 **1,203 px / 0.851%**；对齐官方
`straight+One` 后是 **304 px / 0.215%**（默认 anchor，`--search 0`）。旧 ref
上的 0.816/1,153 是 `offset=(0,6)` 搜索裁剪产生的测量假象。

官方混合对齐后重新确认：

- 官方纹理与 `alien.png` **逐像素相同**；材质/纹理参数已导出（见 3.3.1）；
- 官方 mesh 68 顶点与我们的顶点一致；三角形只是同一对角线的不同绕序；
- 残差 304px 集中在纹理 alpha 边缘，内部一致；已低于 0.5%；
- 因此 UV 半 texel、全局 scale、线性色空间、超采样、WebGL 软件 GPU 这些
  方向不再是“未验证的假设”，而是已经用顶点/纹理证据排除。

`refs/runtime-spine` 仍只收 mini 的 0.000%；复杂样本不进 gate。

### 3.5 静态性复核：不是帧、也没有插帧

`SpineJsonProbe.xml` 的 loader3D **没有 `animation`/`playing`/`frame`**；官方
`SkeletonAnimation` 的 `_animationName` 为空，`Initialize` 不会建动画 track，
`OnChangeSpine` 走 `state.ClearTrack(0)`，最终是 setup pose。为排除“延时截到
随机帧”：

- 同一 fixture 在官方编辑器里分别等 **1.8s 与 5.0s** 抓全画面，PNG 的 md5 都是
  `eb5f4971ea182acc10a39d1b17401119`，逐字节相同；
- 两次独立 oracle 的 ref 都是 `176eb2806f6eec36185f6a2d227b1a6d`，ours 都是
  `4ec448aab767089e6b778efd6b3e403d`；
- 1.8s→5.0s 若在播 30fps 动画会推进约 96 帧，不可能逐字节相同。

官方 `SkeletonAnimation.Initialize` 只有 `_animationName` 非空才
`state.SetAnimation`，否则 `LateUpdate -> Update(0)` 不推进时间；FairyGUI
`GLoader3D.OnChangeSpine` 在无动画时只 `ClearTrack(0)`。因此**不存在起始帧偏差**，
也不存在为首尾连贯插帧；1~2 帧的假设与“内部逐像素一致、仅 1px 边缘”的差异形态
不符。动画对比如果以后要做，必须显式 `playing=false + frame` 或
`Time.timeScale=0` 定格。

### 3.6 实际编辑器二进制的 IL2CPP 核对（修正 GitHub 源码假设）

之前用 FairyGUI-unity / spine-unity 的 GitHub 源码推断“官方行为”，这**不能代表
编辑器内置运行时**；编辑器是 IL2CPP，实际绑定版本要按 `GameAssembly.dll` 的
方法指针确认。按 `scripts/il2cpp-map.py` 的方法表 + capstone 反汇编：

- `FairyGUI.GLoader3D.OnChangeSpine` 实际 VA `0x180633150`；
- 它调用的是 **Spine40**，不是 GitHub 上的 4.2/spine42：
  - `AnimationState.GetCurrent` `0x181411b60`
  - `AnimationState.SetAnimation` `0x181472f30`
  - `AnimationState.ClearTrack` `0x181472380`
  - `SkeletonData.FindAnimation` `0x181498f60`
  - `Skeleton.SetSkin` `0x18148c8e0`
  - `Skeleton.SetSlotsToSetupPose` `0x18148cab0`
- 无 `animation` 时走 `ClearTrack(0)`；`frame` 的 `AnimationEnd-AnimationStart`
  只在 `SetAnimation` 分支里，不存在额外插帧/起始帧补偿；
- `SkeletonAnimation.Initialize` 实际 VA `0x1814ad120`，只有 `_animationName`
  非空才调 `SetAnimation`；`SpineJsonProbe` 为空，所以是 setup pose。

这解释了为什么“1~2 帧偏差”不成立。真正的剩余差异是 **blend**：官方 material
没有 `_STRAIGHT_ALPHA_INPUT`，纹理是 straight，shader 采样后**不预乘**，再用
`One / OneMinusSrcAlpha` 混合；查看器先预乘/再 source-over，才会在 alpha 边缘
更暗、更窄。

OpenFairyGUI 本地仓库是 headless 工程工具链（没有渲染器）；其线上编辑器用
LayaAir + Laya.SpineSkeleton，和 Unity 不是同一渲染器，不能作为 Unity 0.5
像素基线；只能另做 Laya 对照。

## 4. DragonBones 4.0 setup pose：0.190%

`dragon_ske.json` / `dragon_tex.json` / `dragon.png` 已接（DragonBones **4.0** JSON，
33 bones / 33 image displays，无 mesh/deform）：

- `apps/viewer/src/render/dragonBones.ts` 按 DragonBones 4.0 的 Y-down setup pose
  解析 bone 链、slot z 顺序和 image display；
- `loader3D` 的 `dragonbones` 分支不再画占位框，直接绘制 setup pose；
- fixture：`scripts/dragon_fixture.mjs` 注入 `Loader/DragonProbe.xml`（800×600，
  `ui://hzobybbtbiss6`，`autoSize=false`）；
- 官方组件固定裁剪（`--search 0`）对照：setup pose **913 px / 0.190%**，maxΔ=20；
  `DragonProbeAnim`（`stand`，`playing=false`，`frame=15`）**922 px / 0.192%**；
  差异只在 author / 龙边缘，龙本体逐像素一致；
- `drawDragonBones` 把 bone 帧 `transform` 视为对 setup 的**增量**，按目标帧定格；
- `refs/runtime-dragon` + `scripts/sets/runtime-dragon.txt` 留证。

边界：目前只支持 JSON image display 的 setup pose 和**单帧定格**；实时时间轴播放、
mesh/deform、slot 动画、IK/约束未接；复杂 DragonBones 仍需完整 runtime 才能追逐帧。

## 5. 复现（本机外部素材，不入库）

```bash
# oracle 副本：FairyGUI-Experiments 的副本（含 Loader 包）
cp -r "C:/Temp/OpenFairyGUI/packages/test-utils/test/fixtures/FairyGUI-Experiments" C:/Temp/rea-spine
node scripts/spine_mini_fixture.mjs --project C:/Temp/rea-spine
python scripts/runtime_oracle.py --project C:/Temp/rea-spine \
  --keys scripts/sets/runtime-spine.txt --outdir refs/runtime-spine

# 复杂样本（仅文档证据）
python scripts/runtime_oracle.py --project C:/Temp/rea-spine \
  --keys C:/Temp/spine-json-keys.txt --outdir C:/Temp/rea-spine-json
```

素材来源：`C:/Temp/OpenFairyGUI/packages/test-utils/test/fixtures/FairyGUI-Experiments`。

## 6. loader3D 布局与预览裁剪（2026-11-06）

- 官方 `GLoader3D.SetDragonBones` 的 `localPosition=(anchor.x,-anchor.y)`、`UpdateLayout`
  会把内容按 `align`/`vAlign`/`fill` 放进 loader 框；**只有 package.xml 里的
  `width/height` 非 0 才会执行这段布局**。资源尺寸写 0 时内容固定落在左上角。
- 屏坐标换算：DragonBones 原点在 loader 内的偏移就是资源 `anchor`（**不是** AABB 的
  `x/y` 本身），Canvas y-down 下等价于 `translate(anchor.x, anchor.y)`；align 偏移在
  外层，先 `align` 后 `anchor`。查看器之前漏了 `anchor`，所以非 0 anchor 的资源会整体
  偏到左上角；现在 `Stage` 把 `res.anchor` 传进 `drawDragonBones`。
- 预览/截图只覆盖组件显示区域，超出部分会被裁掉。mesh fixture 的 `width/height/anchor`
  取 **mesh display 顶点的真实包围盒**：`w=maxX-minX`、`h=maxY-minY`、
  `anchor=(-minX,-minY)`；再加 `align="center" vAlign="middle"`，居中偏移用 `floor`
  （官方整数落点）。这样 600×300 画布内内容 bbox 是 57..534 / 24..275，不贴边。
- 证据：`refs/runtime-dragon-mesh` 的 mesh / 5.5 时间轴 / FFD 三帧在居中布局下仍是
  **3/3 @0.000%（0px）**；`MechaProbe`（500×500，居中）**0.140%**。
  老 `DragonProbe` 保持原来的左上角布局以复用 `refs/runtime-dragon` 的 4.0 基线。
