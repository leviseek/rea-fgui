# FairyGUI-Editor 用现代前端技术栈重写：可行性与路线评估

> 取证对象：`C:\dev\FairyGUI-Editor`（2025-07 构建）、官方 UI 工程仓库 `D:\git-clone\FairyGUI-Editor`、真实工程 `D:\git-clone\future_lab\fgui_lab`、`D:\hall\fgui`。
> 取证方式：文件解剖 + 程序集清单 + IL2CPP 元数据字符串 + 工程 XML 统计 + 上游仓库核对。文中标〔未核〕的是推断，其余都有命令/文件出处。

---

## 0. 结论先行

**能做，但"重写编辑器"不是正确目标；正确目标是"把编辑能力变成可编程的、Web 可达的"。**

| 方案 | 内容 | 成本（估算） | 风险 | 建议 |
| --- | --- | --- | --- | --- |
| A. 全量替代官方编辑器 | 渲染 + 交互 + 控制器/关联/动效 + 发布 + 插件全对齐 | 单人 12–18 个月 / 3 人 5–7 个月 | 高（发布 byte 对齐、文本排版、插件生态） | 不建议现在做 |
| B. Web 只读 + AI 可写层 | 浏览/检查/批量改 + 复用现有 `fgui-agent` 工具链 + 发布仍交给官方编辑器 | 4–8 周 | 低 | **建议先做这个** |
| C. 官方编辑器插件化 | Lua/Puerts 插件增强官方编辑器 | 1–2 周/项 | 极低 | 立即执行，与 B 并行 |

一句话：**渲染内核不用从零写（FGUI 运行时 MIT 且已有 TS 实现），界面也不用从零画（官方编辑器 UI 工程公开）；真正贵的是"和官方发布产物 byte 级一致"和"动效/关联语义 1:1"。**

---

## 1. 官方编辑器到底是什么（取证）

| 事实 | 证据 |
| --- | --- |
| **Unity 2022.3.5 + IL2CPP 构建**（不是老版本传闻里的 WinForms） | `UnityPlayer.dll` 30.7 MB、`GameAssembly.dll` 45.9 MB、`FairyGUI-Editor_Data/il2cpp_data/Metadata/global-metadata.dat`；exe 版本串 `2022.3.5.8607574` |
| 运行时是 **FairyGUI.dll（Unity 版）** 自绘界面 | `ScriptingAssemblies.json` 含 `FairyGUI.dll`、`UnityEngine.UI.dll`、`Unity.TextMeshPro.dll` |
| 内置 **xLua + Puerts** 双脚本 | `Xlua.Core.dll`、`com.tencent.puerts.core.dll`；`StreamingAssets/Scripts/Main.lua`（`CS.FairyEditor.App` 直接暴露） |
| 动画/骨骼预览：**Spine 3.8/4.0/4.1/4.2 + DragonBones** | `spine38~42-unity.dll`、`DragonBones.dll`、`SpineCompatibilityHelper` |
| 图像处理：**libvips**（缩放/压缩/切图） | `Plugins/x86_64/libvips-42.dll` |
| 音频预览：NAudio；JSON：Newtonsoft | `NAudio.dll`、`Newtonsoft.Json.dll` |
| 代码生成器 7 套（Lua 脚本实现） | `StreamingAssets/Scripts/GenCode_{AS3,CPP,CSharp,Egret,Haxe,PIXI,TS}.lua`，入口 `Main.lua` 按 `ProjectType` 分发 |
| **编辑器界面本身就是 FGUI 工程** | 官方仓库 `ui/`：289 个 XML、2.6 MB 资源、2 个包（Basic/Builder） |
| 插件 API 面 **813 个 Lua 绑定桩** | 官方仓库 `plugin/LuaAPI/CS_*.lua`（`FairyEditor_Component` 33、`FairyEditor_View` 30、`FairyEditor_Framework` 15…） |
| 启动会外联（1 个 IP） | `fgui-net-20260811-124245.csv`：`112.74.87.157:443`，用途未确认〔未核〕（可能为版本检查/授权） |

### 编辑器功能面（从其自身 UI 工程反推，160 个界面/对话框段落）

视图：`HierarchyView`、`LibraryView`、`DocumentView`、`ConsoleView`、`SearchView`、`ReferenceView`、`FavoritesView`、`PlugInView`、`TransitionListView`、`TestView`、`Toolbar/ObjectToolbar/AlignToolbar`、`GroupPathBar`、`InlineSearchBar`、`CanvasSettingsPanel`、`CustomArrangePanel`、`EditingTransitionBar`、`EditingVerticesBar`。
对话框：建工程/建包/建组件/建按钮/建字幕(Label)/建 MovieClip/建 Font/建 Plugin/图集定义/控制器编辑/自定义属性/对齐/颜色选择/字体选择…

元素使用统计（编辑器自身 UI 工程）：`component` 1850、`image` 696、`Button` 666、`text` 617、`relation` 546、`gearDisplay` 323、`controller` 214、`group` 201、`ComboBox` 82、`list` 62、`loader` 43、`gearColor/Look/XY/Text/Size/Icon` 共 106、`transition` 4。

> 解读：编辑器 UI 本身对动效/gear 用得不算重（4 条 transition），但它**必须支持用户工程的完整语义**——这是两回事。

---

## 2. 数据模型：重写真正的工程量

工程 = 目录 + XML + 图片 + 设置：

```
xxx.fairy                 <projectDescription type="Unity" version="3.0"/>
assets/<包>/package.xml   资源登记（id/name/exported/scale9grid/qualityOption…）
assets/<包>/**/*.xml      组件定义（displayList + controller + transition + gear + relation）
settings/{Publish,Adaptation,Common,i18n,CustomProperties}.json
```

真实工程规模（`fgui_lab`，3 个包、含 `assets / assets_en / assets_fanti` 多语言分支）：
组件 294 个，平均 2.7 KB，**最大单组件 93 KB**；元素计数与编辑器 UI 工程同量级（component 1568、relation 548、gearDisplay 323、controller 215）。

`Publish.json` 揭示发布管线复杂度：`binaryFormat`、`atlasSetting`（maxSize 2048 / paging / pot / forceSquare / allowRotation / trimImage）、`include2x/3x/4x`、`includeHighResolution`、`branchProcessing`（分支处理 0/1/2 三态）、`seperatedAtlasForBranch`、`codeGeneration`。

**关键结论：发布产物是"每种运行时一套二进制格式"（Unity/Egret/Laya/PIXI/Cocos/AS3/CPP/Haxe…）。Web 重写如果不锁定目标，就要复刻 N 套序列化器——这是最容易失控的地方。**

---

## 3. 可复用资产（决定"能不能做"）

| 资产 | 内容 | 许可 | 复用价值 |
| --- | --- | --- | --- |
| **FGUI 运行时** | `FairyGUI-unity`(C#)、`FairyGUI-cocos2dx`(C++)、`FairyGUI-cocoscreator`(TS)、`FairyGUI-layabox`(TS)、`FairyGUI-egret`(JS)、`FairyGUI-threejs`(TS)、`FairyGUI-dom`(TS) | **MIT**（unity 仓库 LICENSE 已核） | ★★★★★ 渲染/布局/控制器/关联/动效语义已有 TS 参考实现 |
| **编辑器自身 UI 工程** | `ui/` 289 XML + 资源，README 明写 "You can use it freely" | 无 LICENSE 文件，README 授权 | ★★★★☆ 界面规格直接复用（省 2–3 个月 UI 还原） |
| **Lua 插件 API 桩** | `plugin/LuaAPI/*.lua` 813 个 | 同上 | ★★★★☆ 现成的"编辑器对象模型契约"，可当兼容性测试基线 |
| **你的 `fgui-agent` 工具链** | `list-resources / validate --strict / register-component / sprite / next-id / slice-psd / compose / spec-check / gen-constants / gen-types` + 编辑器桥（`fgui-mcp-probe` + 邮箱服务器） | 自有 | ★★★★★ 数据层/校验层/切图层已完成，重写时直接当 core 包 |
| **上游 JS 生态** | `psd2fgui`(JS)、`FairyGUI-dom`、`FairyGUI-threejs` | 各自仓库 | ★★★☆☆ 先例证明"浏览器里跑 FGUI"可行 |

> 注意：官方编辑器本体闭源（IL2CPP 原生）。**不要反编译 GameAssembly 复用其逻辑**——法律与工程都划不来；上面这些公开资产已经覆盖"规格"层面。

---

## 4. 难点排序（贵的地方都不在 UI）

1. **像素级渲染一致性**（P0）
   - 文本：bmfont、富文本(UBB)、字体度量、行高/字距、TMP 与 Canvas 的排版差异；
   - 图集：trim/padding/rotation/多倍图、九宫格缩放取整；
   - 遮罩/滤镜/混合模式；不同 DPI 下的取整。
   - → 必须建立**视觉回归基线**（Playwright 截图 diff + 容差定义），否则永远扯不清"这是 bug 还是差异"。
2. **动效与关联系统**（P0）
   - `transition`（ease 曲线表、逐帧、循环、autoPlay）、11 类 `gear`、`relation` 尺寸/位置联动、`controller` 多页驱动。
   - → 语义必须 1:1；"看起来差不多"会在复杂工程里雪崩。
3. **发布管线**（P0，最容易被低估）
   - MaxRects 打包、二进制序列化、分支处理、多倍图、代码生成。
   - → **锁定 1 个目标**（建议 `cocos2d-x` 或 `cocoscreator`，与你主战场一致），其余目标后置。
4. **插件生态**（P1）
   - 现有插件是 Lua/Puerts(.NET)。Web 端要么 `wasmoon`/`lua-wasm` 兼容层 + 宿主 API 映射，要么宣告不兼容、另立 TS 插件 API。
   - → 你自己的 `fgui-mcp-probe` 就是 Lua 插件，先决定它要不要活着。
5. **工程级能力**（P1）
   - Undo/Redo（命令化文档模型）、引用检查、全库搜索、大工程性能、崩溃恢复、自动保存。
6. **系统集成**（P2）
   - 拖拽、剪贴板、文件监听、多窗口、热键、PSD 导入、Spine/DragonBones 预览、音频。

---

## 5. 技术栈方案

| 层 | 推荐 | 理由 |
| --- | --- | --- |
| 外壳 | **Electron + Node utility process**（备选 Tauri 2） | 必须有 Node 侧能力（读写工程、调 vips、打包、跑 `fgui-agent`）；Electron 直接复用你现有 TS 工具链，Tauri 要重写 Rust 侧 |
| 编辑 UI | React 19 + Zustand + Tailwind | 面板/树/属性表是典型表单密集型；不要用 FGUI 自己画编辑器 UI（除非你想连 UI 层都自举） |
| 画布 | **PixiJS v8（WebGL2/WebGPU）**，显示对象模型参考 `fairygui-egret/threejs` | FGUI 有 pixi/threejs 运行时先例；Canvas2D 后端可做降级/截图基线 |
| 文档模型 | 自研不可变文档 + 命令栈；XML 解析复用 `fgui-agent` 的 parser（抽成 `@fgui/core`） | 避免两套真源 |
| 发布 | 先把官方编辑器发布产物当"黄金样本"，Web 端只做**校验与比对**，不做发布 | 降低"必须完全一致"的正面战场 |
| 验收 | ① 发布产物 byte-level diff；② 截图 diff；③ `validate --strict` | 三条都能自动化，才是真可控 |

### 为什么不是"Electron 里塞个网页版编辑器"这么简单

官方编辑器 = Unity 渲染 + IMGUI/FGUI 交互 + 原生文件监听 + Lua 插件。Web 端要把这四层分别替换：渲染（Pixi/Canvas）、交互（DOM 事件 + 自研命中测试）、文件（Node fs + chokidar）、插件（Lua-in-WASM 或 TS API）。**四层里只有"渲染"有现成参考实现。**

---

## 6. 分阶段路线（含通过标准与 kill criteria）

| 阶段 | 周期 | 交付 | 通过标准 |
| --- | --- | --- | --- |
| **P0 技术验证** | 1–2 周 | 用 `fairygui-dom`/`pixi` 运行时在浏览器加载一个真实工程的**发布产物**；同时写最小 `package.xml` 解析器 | 3 个真实界面与官方编辑器截图对照，差异可逐条解释（字体/取整/图集） |
| **P1 只读 Web 视图** | 4–6 周 | 层级树 + 属性面板 + 资源库 + 画布预览；对接 `fgui-agent` 的 `list-resources/validate`；给 agent 提供"看"的接口 | 任意工程的概览、定位、引用查询能在 3 秒内出结果 |
| **P2 可写编辑器（核心）** | 2–3 月 | 拖拽/对齐/吸附/九宫格/尺寸/文本编辑；命令栈 Undo/Redo；XML 回写 + `validate --strict` 必过；git 友好 diff | 用 `fgui_lab` 真工程完成 5 个真实界面的**全流程改造**，回写后官方编辑器打开无报错 |
| **P3 语义完整** | 3–6 月 | controller/relation/gear/transition 时间轴；发布（**只锁 1 个目标**）；图集预览 | 发布产物与官方编辑器 **byte 级一致**（同一工程、同一设置） |
| **P4 生态** | 3–6 月 | TS 插件 API + 迁移工具；多目标发布；PSD/Spine | 至少 2 个真实插件迁移成功 |

**Kill criteria（任一触发就转向 B/C 方案）**
- P0 阶段文本排版差异无法收敛到"可接受阈值"（说明 1:1 不可能，只能做近似预览）；
- P2 回写的 XML 无法稳定通过 `validate --strict`（说明文档模型理解不到位）；
- P3 发布产物无法 byte 对齐且差异不可解释（说明序列化语义没吃透）。

---

## 7. 成本估算（估算，非实测〔未核〕）

| 目标 | 人力 | 时间 | 说明 |
| --- | --- | --- | --- |
| 只读视图 + AI 写入 | 1 人 | 4–8 周 | 复用现有工具链，风险低 |
| 可替代 60% 日常编辑 | 1–2 人 | 4–6 个月 | 缺动效/发布也能干活 |
| 可替代 90% | 3 人 | 8–12 个月 | 需专人啃发布与动效 |
| 完全替代 + 插件生态 | 3–4 人 | 12–18 个月 | 基本等于重做一家商业编辑器 |

---

## 8. 建议（针对当前处境）

1. **别把"重写"当目标，把"可编程"当目标。**
   你已经有 `fgui-agent`（CLI + 编辑器桥），这是别人没有的资产。先把它的能力做成 Web 只读/可写视图，收益立竿见影：agent 能"看"工程、能批量改、能校验。
2. **官方编辑器短期不可替代**：发布格式与动效语义是护城河。**发布继续交给官方编辑器**，Web 端只做"编辑 + 校验 + 对比"。
3. **什么时候才值得全量重写**：① 需要非 Windows 协作（美术/策划在浏览器改 UI）；② 官方编辑器稳定性/性能卡死你的生产管线；③ 你要把它做成产品卖。否则投入产出比不成立。
4. **立刻可做的小事先做**：官方编辑器插件（Lua/Puerts）能覆盖 80% 的"体验痛点"，成本是重写的 1/50。你的 `fgui-mcp-probe` 已经证明这条路通。
5. **合规**：运行时 MIT 可用；编辑器 UI 工程作者允许自由使用；**不要**反编译 `GameAssembly.dll` 搬运其逻辑。联网校验行为（`112.74.87.157:443`）用途未确认，若重写动机包含"去联网校验"，请自行评估授权条款。

---

## 附录：取证命令与文件

```bash
# 技术栈
ls -la C:/dev/FairyGUI-Editor
cat  C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/ScriptingAssemblies.json
cat  C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/app.info
ls   C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/StreamingAssets/Scripts
ls   C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/Plugins/x86_64

# UI 工程与插件 API
ls   D:/git-clone/FairyGUI-Editor/ui/assets
ls   D:/git-clone/FairyGUI-Editor/plugin/LuaAPI | wc -l     # 813
grep -c "<string" C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/StreamingAssets/Locales/en/strings1.xml   # 1256

# 真实工程规模
find D:/git-clone/future_lab/fgui_lab -name "*.xml" | wc -l   # 297
cat  D:/git-clone/future_lab/fgui_lab/settings/Publish.json

# 外联证据
cat  C:/dev/FairyGUI-Editor/fgui-net-20260811-124245.csv
```
