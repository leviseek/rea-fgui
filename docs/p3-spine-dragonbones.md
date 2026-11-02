# Spine / DragonBones 画布渲染：状态与严格 0.5% 判定（2026-11-02）

> 结论：**Spine loader3D 已接入（4.2.22）**，单 region fixture **0.000%**；
> 复杂 alien 骨架最佳仍 **7.5%**，0.5% 对复杂骨架不可达。
> DragonBones 4.0 仍未接。没有把复杂样本冒充门禁。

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

### 3.2 复杂 alien：最佳 7.5%

`Loader/SpineJsonProbe.xml`（alien-ess，368×384，anchor 176,380）：

- 官方 anchor 下差 **49,474 px（35%）**；
- 最佳平移 `y=-6` 仍 **10,630 px / 7.5%**（368×384）；
- 试 `death/hit/jump/run`、scale 0.98–1.01、半像素位移，均无改善；
- 差异集中在轮廓/网格边缘，属 Unity spine-unity 与 Canvas spine-canvas 的
  网格/光栅差异，不是 loader 变换。

结论：**0.5% 对单 region/简单骨架可达；对复杂骨架不可达**（除非移植 Unity 的
网格光栅器）。`refs/runtime-spine` 只收 mini；复杂样本仅作文档证据。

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