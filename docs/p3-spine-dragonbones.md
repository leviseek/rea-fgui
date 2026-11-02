# Spine / DragonBones 画布渲染：现状与评估（2026-11-02）

> 结论：**官方编辑器能渲染真实 Spine，但查看器的 loader3D 还没接对**。
> 本轮尝试的 `spine-canvas@4.2.120` 路径已回退，仓库不包含半成品渲染器；
> 官方参考帧与可复现路径记在下面，供下一轮开工。

## 1. 真实素材与官方行为

`C:/Temp/OpenFairyGUI/packages/test-utils/test/fixtures/FairyGUI-Experiments` 是
OpenFairyGUI 的示例工程，带真实的 Spine/DragonBones 资产：

- Spine 4.2.22：`alien-pro.skel`（368×384，anchor 176,380）、`spineboy-ess.skel`、
  `mix-and-match-pro.skel`；atlas + PNG 在 `assets/Loader/images/`。
- DragonBones 4.0：`dragon_ske.json` + `dragon_tex.json` + `dragon.png`。

`Loader/Main.xml` 用 **`<loader3D>`** 而不是 `<spine>` 元素：

```xml
<loader3D id="n11" name="n11" xy="698,52" size="368,384"
          url="ui://hzobybbtncnbcge" autoSize="true"
          animation="run" skin="" playing="false" frame="10"/>
```

实测：

- `<spine src=...>` 元素在设计视图和 TestView 里都**不渲染**（design capture 的
  “deco shapes hidden” 会把它清掉）；
- `<loader3D url="ui://...spine item...">` 在 **TestView 运行时**能渲染，官方参考帧在
  `C:/Temp/rea-spine-rt/ref/Loader__SpineProbe.png`（368×384，外星人侧视，粉色/青色）。
- 为了稳定对照，用 `Loader/SpineProbe.xml`（只放一个 loader3D、`autoSize`、
  无 animation）作为 fixture；官方 runtime 抓图成功。

## 2. 本轮尝试与失败点

在查看器里加了 `loader3D` 分支 + `@esotericsoftware/spine-canvas@4.2.120`：

- 能加载 `alien-pma.atlas` + `alien-pma.png` + `alien-pro.skel`（SkeletonBinary），
  能按 setup pose / `run` 动画帧渲染；
- 但渲染结果是**错误的装配**：官方参考是粉色/青色的侧视外星人，我们画出来是
  灰/橙色、头部不同，还多一个白色圆形附件；与官方差 **~82k px / 58%**（368×384）。
- 试过 setup pose、`run`/`death`/`jump`/`hit`、不同 anchor/scale/flip，均无改善；
  说明不是简单的 loader 变换问题，更像 **skin/atlas region 映射**（或 4.2.22 骨架
  与 4.2.120 runtime 的兼容）不对。

已回退全部未提交改动（`Stage.vue`、`api.ts`、`fgui-model` 的 require 字段、
`package.json`/lock），`gate --full` 仍 PASS；不把错误渲染器留在仓库。

## 3. 下一轮的正确做法

1. **先对齐版本**：示例骨架是 Spine **4.2.22**；npm 的 `@esotericsoftware/spine-canvas`
   有 `4.2.116..4.2.120`，先用 **4.2.22 导出的 JSON 版**骨架（`alien-ess.json`）验证
   runtime 解析，排除二进制版本差。
2. **定位 skin/region**：在 Node/浏览器里 dump `SkeletonData.skins`、每个 slot 的
   attachment、`TextureAtlas.regions` 的 name/u/v，和官方渲染逐附件对照；重点查
   重名 region（alien 与 mix-and-match 共用 atlas）和 `path` 前缀。
3. **loader3D 语义**：FGUI 的 `anchor`（176,380）、`autoSize`、`animation/frame/loop`
   与 skeleton 的 `data.x/y/width/height` 的关系；官方 ref 已固定，逐参数拟合。
4. **DragonBones 4.0**：官方示例是 4.0（不是 5.x）；需要 DragonBones runtime 或
   自写 image display 的 setup pose，先做一个单 slot 的 fixture。
5. 验收仍走 `runtime_oracle.py`：fixture 组件 + TestView ref，目标 0.5% 内；
   真实 368×384 参考比 16×16 合成素材有意义得多。

## 4. 复现路径（本机，不入库）

```bash
# 官方参考（fixture 已注入 C:/Temp/rea-spine）
python scripts/runtime_oracle.py --project C:/Temp/rea-spine \
  --keys C:/Temp/spine-keys.txt --outdir C:/Temp/rea-spine-rt
# 参考帧：C:/Temp/rea-spine-rt/ref/Loader__SpineProbe.png
```

素材来源：`C:/Temp/OpenFairyGUI/packages/test-utils/test/fixtures/FairyGUI-Experiments`。