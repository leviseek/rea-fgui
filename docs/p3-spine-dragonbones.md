# Spine / DragonBones 画布渲染：状态与严格 0.5% 判定（2026-11-03）

> 结论：**Spine loader3D 已接入（4.2.22）**，并按 Unity GPU 规则补了软件三角形光栅器
> （`apps/viewer/src/render/spineRaster.ts`）。单 region fixture **0.000%**；复杂 alien
> 最佳 **0.816%**（诊断平移 y=374），仍高于 0.5%。DragonBones 4.0 仍未接。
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

查看器新增 `loader3D` + `@esotericsoftware/spine-canvas@4.2.22`（**与骨架同版本**），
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

### 3.2 复杂 alien：旧路径 7.5%，软件光栅器 0.816%

`Loader/SpineJsonProbe.xml`（alien-ess，368×384，anchor 176,380）：

- 旧 `SkeletonRenderer.drawImages` / `triangleRendering`：官方 anchor 下 **35%**；
  最佳平移 `y=-6` 仍 **10,630 px / 7.5%**（368×384）；
- 新增软件光栅器后，在 **`spineAnchorY=374`** 诊断平移下 **1,153 px / 0.816%**
  （PMA、1× 采样；直通 alpha 为 1.325%）；
- 试 2×/4× 超采样（1.08%/0.868%）与半像素位移，均无改善——官方就是 1× 硬边；
- 差异全部在**纹理 alpha 边缘**（见 imgdiff 轮廓），内部逐像素一致；不是 loader
  变换，也不是网格顶点/UV 错位。

结论：**0.5% 对单 region/简单骨架可达；复杂骨架仍差在 Unity 纹理采样边缘**。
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
- 对比：mini **0.000%**；alien **0.816%**（374 诊断）；旧 Canvas 三角形路径 mini
  都有 16px 偏差，已弃用。

**374 与资源 anchor=380 的差**：官方 `SpineLoader` 把 3D 对象交给 `GoWrapper` 的
相机/RenderTexture，再由 UI 显示；`localPosition` 的 y=-380 不等于最终画布 y。
本 fixture 的官方等效 y 是 **374**。查看器保留 `?spineAnchorY=` / `?spineAnchorX=`
诊断参数，默认仍按资源 anchor；不把 374 写死。残差 1,153 px 集中在边缘，属于
Unity 纹理导入/过滤与 Canvas 采样差异；要再降需复刻 Unity 的纹理导入（alpha 膨胀/
压缩）而不是继续调顶点。

### 3.4 进一步收敛的尝试与边界（2026-11-03）

在 0.816% 之后继续做了 A/B（全部以 `SpineJsonProbe`、y=374、PMA 为基线）：

| 尝试 | `diff>12` px | 结论 |
|---|---:|---|
| 原始 PMA 软件光栅器 | **1,153** | 当前最优 |
| UV 平移 ±0.25/±0.5/±1 texel（U/V 分开试） | 18,819–37,356 | 0 最好，排除半 texel 偏移 |
| 全局 scale 0.998/0.999/1.001/1.002 | 9,833/3,489/3,734/10,199 | 1.0 最好，排除相机缩放 |
| 2×/4× 超采样 | 1,533/1,226 | 官方是 1× 硬边，SSAA 反而糊 |
| 线性色空间（sRGB→linear） | 8,168–11,991 | 官方是 Gamma，不是 Linear |
| WebGL2 GPU（同一套顶点/UV） | 1,782（PMA）/7,639（直通） | GPU 双线性/混合不如软件路径贴近 |
| 直通 alpha / 原始 PNG / alpha 膨胀 | 1,866/1,866/1,802 | 均差于 PMA |
| 使用 `alien-pma.png` 直接当 PMA 纹理 | 1,173 | 略差，图集仍是非 PMA |
| alpha 全局缩放 0.95（诊断） | 1,087 | 只小幅降，且平均误差变大；不是真实成因 |

残差集中在 **head 顶部（277px）、eye（186px）、leg 区域（187px）** 等纹理高
频边缘；内部逐像素一致。综合排除：全局平移/缩放、UV 半 texel、色空间、
GPU/软件采样、超采样。剩余差异只能来自 **Unity 纹理导入（alpha 膨胀/预乘
精度）与 loader3D 的 GoWrapper 相机/RenderTexture 采样**；已不在“顶点/UV
是否正确”的层面。

这些实验性 WebGL/raw-PNG 路径**没有留在仓库**：默认仍走
`render/spineRaster.ts` 的软件 PMA 路径，保证可复现的 0.816%，而
`refs/runtime-spine` 仍只收 mini 的 0.000%。

## 4. DragonBones

仍是 4.0 资产（`dragon_ske.json`/`dragon_tex.json`/`dragon.png`），
`loader3D` 分支尚未渲染；需要 DragonBones 4.0 runtime 或单 slot 自写 display。
先做单 slot fixture，再决定是否值得追 0.5%。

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