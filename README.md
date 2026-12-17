# rea —— FairyGUI 编辑器内核重写（Rust + Vue 3）

> 目标不是"再写一个编辑器"，而是把 FGUI 的编辑能力做成**可编程、AI 可驱动**的内核：
> 一个 Rust 内核（文档模型 / 编解码 / 校验 / 发布 / MCP），两个外壳（CLI 与 Vue 3 界面）。
>
> **当前进度、门禁读数与剩余边界以 [docs/STATUS.md](docs/STATUS.md) 为准（2026-11-01）。**
> 2026-11-01 基线已切到 canonical 编辑器 UI（Unity，287 组件；291→287 去 Test，218→217 去 Test 1）。

## 现状

**P0/P1/P2 已通过（P2 原口径 2026-10-29 完成）**——画布点选、根级元素拖拽、吸附/对齐、
多选/框选、8 向 resize、结构编辑（新增/删除/克隆/上移/下移）、命令栈 Undo/Redo、
**进入子组件**（双击实例 / 面包屑 / `Esc` / `path=` URL 复现，跨包子组件写入落到自己的包）、
**新增图片/组件**（当前包资源选择器 + 初始尺寸）都已跑通；5 个真实界面全流程改造后
**官方编辑器重开 5/5、像素 5/5 过 0.5%**（`scripts/p2_5ui_accept.mjs`、`refs/p2-accept5`）。
细则见 [docs/p2.md](docs/p2.md)；
暂停/重启的原始依据见 [docs/p2-report.md](docs/p2-report.md) §6.1。
**P3 验收尺子已就绪**（发布对照 0 错误，像素对照工具链可用）：
[docs/p0-report.md](docs/p0-report.md) · [docs/p1-report.md](docs/p1-report.md) ·
[docs/p2-report.md](docs/p2-report.md) · [docs/p3-baseline-report.md](docs/p3-baseline-report.md)。背景与选型见
[docs/fgui-editor-rewrite-assessment.md](docs/fgui-editor-rewrite-assessment.md)。

| 指标 | 结果 |
| --- | --- |
| 语料 | 590 个 XML / 4 个真实工程 / 1.26 MB |
| 解析 → 原样写回 | **590/590 字节一致** |
| 规范化输出 → 再解析 | **590/590 语义一致** |
| 全量解析耗时 | **6.9 ms**（12,953 元素 / 57,538 属性） |
| 官方 Lua 插件 | **HelloWorld 零改动跑通**（菜单注册 → 点击 → onDestroy 清理） |
| MCP 工具 | **14 个**，读/改/反查/校验/批量/结构编辑/撤销/发布全能，全流程 0.5 s |
| 结构编辑 | add / clone / move / remove，缩进与行尾跟随原文件；写锁 + 回滚 |
| 只读视图 | 包/组件/元素/属性 + Canvas2D 预览（九宫格、文本、图形） |
| 界面写入 | 改属性 → 保存 → 事务写回（CDP 实测：文件 sha256 变化、notice「已写入 1 个属性」） |
| 写入 diff | 改 1 个属性 → 20 行文件只变 **1 行**；坏引用自动回滚 |
| 资产导入 | PSD 合成图/图层/嵌套组件/文本/State/List/9grid/gearColor/透明度/clipping；Spine `.skel/.json`；DragonBones `aabb`；导入后校验 + 自动回滚 |

> 语料里的 Basic/Builder **就是官方编辑器自己的 UI**：canonical `D:/ai-work/fgui-agent/FairyGUI-Editor/ui`
> （Unity，287 组件）与测试副本 `fgui_lab`（CocosCreator fork）Basic/Builder 归一化后 748/748 相同；
> `Test` 是 lab fixture。编辑器 UI 闭环（官方发布自身 UI / 我方从零发布 100%）见
> [docs/STATUS.md](docs/STATUS.md)「编辑器 UI 闭环」。

## 结构

```
crates/
  fgui-xml/        FGUI 工程 XML 的保真解析 / 原样写回 / 规范化输出
    src/lib.rs
    src/bin/roundtrip.rs   语料级回归工具（字节 + 语义双重校验）
  fgui-model/      工程模型：包/资源索引、组件读写、引用反查、校验、事务化编辑
  fgui-mcp/        rmcp stdio MCP server（14 个工具）
  fgui-http/       只读 HTTP API + 静态站点（给 Vue 外壳用）
  fgui-publish/    发布包（*_fui.bytes）读取 + 与源工程对照（publish-check）
  fgui-import/     资产导入：image/font/sound + PSD 切图 + Spine/DragonBones
  fgui-imgdiff/    两张 PNG 的像素差统计（imgdiff）
  plugin-host/     最小 FGUI 插件宿主（mlua）：证明 Lua 插件可兼容
apps/
  viewer/          Vite 8 + Vue 3.5 只读视图（包/组件/元素/属性）
scripts/
  oracle_check.py  与 Python ElementTree 交叉验证语义树
  mcp_smoke.py     P1 端到端验收（JSON-RPC over stdio）
  ui_smoke.mjs     P2 界面写入验收（CDP 驱动无头 Chrome）
  capture_stage.mjs 截取 viewer 画布 / 参考渲染
  baseline.mjs     批量抓图 + 与官方截图逐张对照
docs/              评估报告与 P0 结论
```

## GPUI 原生工作区（实验）

在资源库打开已登记的 TTF、OTF 或 TTC 字体可查看家族、样式、字形数、字面度量和示例字符覆盖；字体集合只显示首个字面。加载 Builder 皮肤并打开组件后，右侧「插件」页会读取工程 `plugins` 下的清单，可刷新检查插件名称、版本及入口状态。刷新只读取清单；点击「加载插件」才会运行当前工程中选定的 Lua 入口。

**运行菜单插件**：将可信的 `HelloWorld` 目录放到 `<工程>/plugins/HelloWorld/`（含 `package.json` 和 `main.lua`）。打开组件，点「插件 → 刷新插件列表 → 加载插件」，在「工具 → Say hello world」执行，控制台会显示 `[HelloWorld] Hello world`。点「卸载插件」或关闭窗口会调用 `onDestroy` 并移除该插件的菜单。修改脚本后卸载再加载。

**工程与文档 API（GPUI，Lua 5.4 子集）**：加载入口和点击菜单时可读取 `App.project`、`App.docView`。列表按官方约定用 `.Count` 和从 0 开始的下标。支持按包名或 ID 取包、按名称或 ID 找资源、解析 `ui://`、打开和查找组件标签、查询直接子对象和当前选区。例如，在插件入口注册一个命令：

```lua
App.menu:GetSubMenu('tool'):AddItem('修改标题', 'setTitle', function()
    local pkg = App.project:GetPackageByName('Basic')
    local item = pkg and pkg:FindItemByName('A')
    if not item then return end
    local doc = App.docView:OpenDocument(item:GetURL(), true)
    local label = doc and doc.content:GetChild('label')
    if label then
        doc:SelectObject(label, true, true)
        label:SetProperty('text', '新标题')
        fprint(doc.docURL, doc:GetSelection().Count)
    end
end)
```

将示例中的包、组件及文本对象名称换成工程中的实际名称。每次回调重新获取文档和对象，使用 `SetProperty('text'/'name', value)` 或 `SetXY(x, y)` 编辑活动组件；一次回调只改一个组件，成功合并为一步撤销，报错放弃本次文档操作。写盘仍需在编辑器中保存。不提供 `CS`、直接文件读写或模块加载。每窗口最多 8 个插件，各自独立运行；每个入口限 1 MiB，Lua 内存 8 MiB，单次回调 50 万条 Lua 指令。只加载可信插件。

**数据面板示例**：将 [gpui-weekly-panel](tools/gpui-weekly-panel) 目录复制到工程的 `plugins/`，打开 480×340 的空组件，加载「每周活动面板」，执行「工具 → 生成每周活动面板」。修改 [main.lua](tools/gpui-weekly-panel/main.lua) 顶部的 `metrics` 表即可替换指标；默认 4 行，最小宽度 408，最小高度为 148 + 44 × 行数。写盘前可整批撤销。

- `obj:SetSize(w,h)`、`obj:SetProperties({font='Arial',fontSize=16,color='#344C6B',bold=true,alpha=0.85})`；`doc:ApplyStyle({a,b},style)` 将样式应用于多个对象。颜色用 #RRGGBB 或 #AARRGGBB，透明度 0–1。受 Gear 控制的属性需用页值接口。
- `doc.content:SetChildIndex(obj,0)` 置底，`SwapChildren(a,b)` 或 `SwapChildrenAt(i,j)` 交换直接子级。图层索引从 0 开始；批量参数使用从 1 开始的普通 Lua 数组。
- `doc:Layout({a,b,c},{columns=2,x=24,y=24,columnGap=12,rowGap=8})` 按列最大宽度和行最大高度计算网格并写入坐标。省略列数为横排，1 列为竖排。需要明确的正宽高。批量属性和 Layout 是 GPUI 扩展，调整数据后需重新执行布局。

**批量制作示例**：把 [tools/gpui-batch-labels](tools/gpui-batch-labels) 整个目录复制到工程的 `plugins/`，打开一个可编辑、尚无 `rowState` 控制器的组件（建议至少 100×90）。刷新并加载「批量状态标签」，执行「工具 → 生成三行状态标签」。切换 `rowState` 的「普通」「选中」页核对三行文字。整次生成可一步撤销，保存后才写入组件。重复运行会检查同名控制器。

- `doc:InsertObject(kind, {x=8,y=8}, index)` 可插入 `ui://` 图片或组件，也支持 `text`、`richtext`、`inputtext`、`graph`、`loader`、`loader3D`、`list`；下标从 0 开始，省略或 -1 为追加。`CopySelection()`、`Paste()` 使用当前组件的剪贴板，粘贴后可用 `SetXY` 定位。`RemoveObject(obj)`、`DeleteSelection()` 遵循编辑器的锁定和引用检查。
- `doc.content:GetController(name)`、`doc:SwitchPage(name,i)`、`doc:RemoveController(name)` 对应控制器查询、预览切页和删除。控制器可用 `GetPages()`、`AddPage(name)`、`RemovePageAt(i)` 和 `SetSelectedIndex(i)`。纯切页不写默认页。
- GPUI 简化接口：`doc:AddController(name)` 接收名称并创建一个初始页，官方接口接收 XML。`RenamePage(i,name)`、`SetDefaultPage(i)`、`doc:BindGear(kind,name)` 和 `doc:SetGearValue(kind,value)` 是扩展方法。Gear 操作针对当前单选对象。示例使用这些扩展，适用于 GPUI 宿主。

原生运行预览支持单张 PNG 图集的 Spine JSON 区域附件和 DragonBones JSON 图片附件，可选择动画、皮肤及帧，随帧动画时钟暂停或继续。骨骼支持平移、旋转和缩放。Spine 的 `attachment` 轨道可换图或隐藏，所选皮肤缺少附件时回退到默认皮肤；DragonBones 的 `displayFrame` 按帧切图，索引 `-1` 隐藏。暂不支持 `.skel` 播放、网格、IK、遮罩和多页图集。原生发布 Unity 使用 `<包>_fui.bytes`，CocosCreator 使用 `<包>.bytes`，两者的旋转切片方向不同。

[GPUI 原生版官方功能对齐表](docs/gpui-editor-parity.md) 按入口、操作、保存和官方重开记录验收结果。浏览器版另见[编辑器壳对齐表](docs/editor-parity.md)。

对含明确起止坐标的 XY 补间，选择“添加路径”或“编辑路径”可拖动三次贝塞尔控制点，保存为单个带 path 的补间，重新打开后仍可编辑。控制点输入为画布绝对坐标，XML 和发布包使用相对起点的坐标。解除路径须输入“解除”。通过“插入节点”拆分当前段，在上一段和下一段之间切换。绿色中间点可以拖动；直线、二次和三次曲线可以混用。镜像手柄只影响相邻三次曲线。移除中间点会重塑曲线，应用前可取消，保存后可撤销。另有“贝塞尔转帧”用于一次性展开普通补间。

时间轴“循环与标签”支持起止标签、重复次数（0 不重复、-1 持续循环）和往返。文字、图片、组件、列表和树的属性区按本地 Builder 模板定位字段；无皮肤时使用原生表单。 图片支持水平、垂直和双向翻转；线性填充的原点用 0（左或上）和 1（右或下），比例为 0–1。工具栏可以打开发布设置或只发布当前包定义。 径向填充支持 90°、180°、360°、原点 0–3 和顺逆时针。启用滚动分页（scrollBarFlags 含 8）的子组件、列表可绑定父控制器，发布时按控制器顺序编码。相邻三次曲线可以切换平滑或尖角节点。

运行预览中，可用父控制器切换已绑定的分页视图，滚轮翻页会反向更新当前实例的控制器。时间轴支持 Catmull-Rom 样条：连续样条各段均分该段组时长，可输入中间点的绝对画布坐标。资源库“与编辑器链接”开启后跟随活动文档。

时间轴支持标签跳转、单次/循环预览和静音倒放。文件菜单的发布设置可以显式记住范围和内容（工程根目录 `.rea-publish-options`）。工程分支可创建并在新窗口打开。多语言入口可为主干单选文本保存独立译文（`.rea-locales/lang-语言代码/包ID-资源ID-对象ID.txt`），不会修改原文；可预览当前组件的本地译文，或选择 FairyGUI 语言 XML（`<string name="包ID资源ID-对象ID">`）预览当前组件和嵌套组件的文本、gearText 分页及默认值，未匹配的文本保留原文。退出后恢复编辑状态，可检查缺失项并单独导出已译 XML（不覆盖已有文件），暂不随发布输出。分支窗口支持以当前分支覆盖主干内容后发布当前包或全部包，可仅发布定义。 分支窗口还支持按资源筛选覆盖状态，关闭全部文档后从主干创建副本、定位主干文件及比较磁盘内容。

在「工程分支」可直接打开组件副本或按行号对照主干和分支磁盘 XML（最多 100 处摘要）。继承资源只读，副本保存前核对分支 ID 和路径。多语言面板输入语言代码后可打开翻译表，分页筛选缺失项并编辑普通文本、Gear 文本、列表条目和按钮等组件实例的标题。

第十八轮：主干目标包可从 PNG/JPEG 序列新建 24 fps 动画（按文件名自然排序），或用已登记的图片创建位图字体，例如 `Digits;0=zero.png;1=one.png`。分支组件保存后可按顶层对象 ID 对照主干，选择普通属性同步到草稿，批量同步可一步撤销。仅单侧存在的对象和类型变化只展示。 语言 XML 导入按当前组件及其引用的子组件匹配，已有译文默认保留，确认后逐项保存。

主干资源库点击使用独立图片的 UIBuilder `.fnt` 可进入位图字体编辑器：选择字形、替换同包图片、调整水平和垂直偏移及字符步进、输入预览文字，支持撤销、重做和冲突保护。选择装载器可绑定工程图片并调整填充和对齐。

第二十九轮：多边形可在检查器逐点切换并单独输入 X、Y；锁定顶点后禁用坐标修改、拖动与增删，锁定只在当前文档会话有效。正多边形“全部重置”恢复默认半径，可以撤销。3D 装载器读取 Spine JSON 和 DragonBones JSON 的版本、尺寸、骨骼数和动画列表，点击动画名写入属性；Spine .skel 仅读取版本与尺寸，动画名可手填。资源库批量选择与导出回归见 library_mouse（GPUI 测试窗口）。

第二十八轮：图形检查器可切换顶点编辑。拖动显示局部坐标或半径倍率，吸附时显示辅助线。双栏资源库支持 Shift 连选、Ctrl+Shift 追加范围、全选和清空。3D 装载器可绑定或解除 Spine / DragonBones 资源，校验主文件和清单声明的依赖；尚不预览骨骼动画。

第二十七轮：R 模式下可沿半径拖动正多边形控制点；普通多边形顶点拖动吸附其他顶点的横纵坐标，拖动中按 Alt 暂停吸附，双击顶点输入局部 x,y。双栏资源库右侧 Ctrl 点击逐项多选，底栏批量导出或取消导出，直接写入主干同一包的 package.xml。3D 装载器可编辑动画名、皮肤、帧、颜色、播放、循环、自动大小、填充和对齐，暂不渲染 3D 内容。

第二十六轮：多边形在画布按 R 进入顶点编辑，Shift 点击边的中段插入顶点（含闭合边），Alt 点击顶点删除，至少保留三个不全共线的点。正多边形的“顶点半径”按顶点顺序输入 0～1 的倍率，英文逗号分隔，例如四边形填 1,1,1,0.5；清空恢复默认，之后可改边数。双栏资源库根据栏宽和缩略图尺寸自动排成网格。对象工具栏可插入空的 3D 内容装载器（loader3D），支持保存与撤销，暂不预览 3D 内容。

第二十五轮：单选可调整尺寸的未变换多边形，在画布按 R 后拖动橙色顶点，松手应用，Esc 取消，R 退出。正多边形可设置边数（3～1024）和起始角（度）；有逐顶点半径时保留原边数。双栏资源库右下角可切换列表或小、中、大缩略图。

第二十四轮：在 Builder 资源库的双栏模式下，点右下角尺寸按钮切换预览，仍可把图片拖到画布。图形检查器的类型下拉框可把矩形或椭圆改成多边形，首次按对象尺寸生成三角形。点“顶点坐标”输入相对左上角的坐标，例如 `20,0,40,20,0,20`（3～1024 个顶点，自动闭合）。切换回矩形或椭圆保留顶点，形状和每次坐标修改可分步撤销。

第二十三轮：Builder 资源库点“两栏显示”，左栏选包或目录，右栏列出直属资源；再点当前目录可折叠或展开，定位当前文档会同步两栏。多选可编辑图形可统一修改线宽、描边色或填充色，每次应用可整批撤销。图形色块用棋盘格显示透明度。

第二十二轮：Builder 图形检查器可在矩形和椭圆之间切换。点颜色块或右侧箭头编辑描边和填充。矩形圆角写入 FairyGUI 的 `corner` 属性，支持一个半径或按左上、右上、左下、右下输入四个非负整数，例如 `8,0,8,0`。切换到椭圆会保留矩形的圆角设置。

第二十一轮：Builder 资源库点“所有包”可按包筛选，跨包定位会解除筛选。已导出的资源在图标右下角显示红点。主干选中资源后用“资源 → 导出标记”，输入“导出”或“取消”并保存，直接更新 `package.xml`，不进入组件撤销栈。画布聚焦时 `Ctrl+A` 全选可见对象，组按整体选中。

第二十轮：多选可按主选对象同宽、同高，或按画布位置自动排成表格（列数为对象数平方根向上取整，单元格采用最大宽高）。组件实例可单独设置控制器初始页，列表可直接切换选择模式和自动尺寸。独立图片字体支持新增字形、确认移除和撤销；同包唯一登记的单页 BMFont 图集可预览并编辑字形的水平偏移、垂直偏移和字符步进；保存前检查图集范围和字体文件冲突。分支对照可将无依赖、无冲突、有明确名称和尺寸的自闭合文本或图形按主干顺序追加至分支末尾，并与所选属性一起撤销。

选择文字对象可从文字样式区进入字号、颜色和对齐等编辑；选择图片可定位源资源，组件实例可打开源组件，列表或树可直接管理条目。运行预览检测到播放中的序列帧后，可暂停或继续整棵组件树的序列帧时钟；按钮、滚动和动效仍可独立运行。

时间轴选中普通 XY 补间并打开“贝塞尔转帧”后，可在预览画布拖动橙色和蓝色控制点，坐标输入与曲线同步，应用前不改动文档。Shift 多选后拖动已选条身整体移帧，拖动补间右端按比例缩放选区，起点固定在最早选中帧。也可以点击时长减半、加倍或统一设置缓动。时间冲突、越界、补间缩短到不足一帧时整批取消。

时间轴中点选关键帧、Shift 点选其他轨道帧后，可复制并在当前动效的播放头粘贴。保留帧间距，同轨起始帧冲突时整批取消。选中普通 XY 补间（2–240 帧），点“贝塞尔转帧”，输入两个绝对控制点（例如 0,80;80,80）。预览后应用会把原补间替换为逐帧线性 XY 段，覆盖原缓动；可一步撤销。转换不保留可再编辑的路径元数据，不支持循环、标签和已有路径的补间。

调整组件尺寸支持同一轴两个不同锚点联合约束和百分比传递。冲突、循环或受保护元素会阻止布局修改。

控制器管理中，“联动子组件”按对象 ID、控制器名、页面 ID 输入，例如 `view,state,1`；“播放动效”按名称、次数、延迟秒数、退出时停止输入，例如 `slide,2,0.25,true`。两类动作在运行预览中触发。解除子联动输入对象 ID，解除动效输入“解除”。同页有多条同类动作指向同一目标时，编辑器会拒绝覆盖。

外观控制可分别切换透明度、变灰和触摸，动画控制切换播放或暂停时保留帧号。序列帧多选后可按原顺序批量复制到选区末尾，一步撤销。序列帧选定区间并暂停后，可直接跳转到区间首帧或末帧。

树形条目“降级”会将整棵子树放到前一个同级节点下；“提升”仅允许同级末项，避免改变后续节点的父级。列表可设置自动尺寸。时间轴“后续 ±1 帧”统一移动起始帧在播放头及之后的轨道项，保留时长，一次撤销；遇到同轨起始帧冲突或越界时取消整批。补间增加 Quart 和 Quint 的 In、Out、InOut 曲线。

控制器管理支持“联动页面”：在源页面输入同组件的目标控制器名和页面 ID（如 mode,1）。设计预览按来源页和目标页切换，循环或矛盾的联动不会部分生效。属性控制支持显示、位置、尺寸、外观、颜色、动画、文本、图标、第二可见性和字号。外观值按透明度、角度、变灰、触摸填写，后两项用 0 或 1。列表/树支持条目名称、选中标题和图标、行列数量、选择模式和树缩进。

“资源 → 回收站”可将单条登记和原文件恢复到原包，当前名称、文件或 ID 冲突时拒绝覆盖。备份保留在 .rea-trash。“文件 → 发布设置”可在当前会话选择单包或全部包、完整发布或仅定义。外部变更提示中的“查看差异”可将本地顶层普通属性合并到磁盘版本；同一属性发生冲突时逐项选择本地或磁盘。结构修改、锁定或删除的目标不做自动合并。合并重置原历史，结果保留在内存，核对后再保存。

不带参数运行 `rea-gpui-editor` 可选择工程目录或新建 Unity 工程。原生工作台的“文件”菜单可新建 Unity 类型工程或打开工程目录（在新窗口打开）。新建包后会将它选作目标包，可直接新建第一个组件。“资源 → 目标包”可切换包，选“跟随文档”恢复按当前文档定位。指定包时新组件放在包根目录；跟随文档时新组件放在同一目录。

主干工程支持“资源 → 导入素材”（图片、字体、音频和 JTA，逐个校验，重名不覆盖，默认导出）和“文件 → 发布当前包”。发布从磁盘 XML 生成定义和图集，在所选目录下创建独立子目录，并读回校验定义；也可以发布全部包或仅输出所有定义。完整发布按解码后的文件名复制声音和杂项文件。主干 Unity 工程按包配置生成 C# 到本次输出目录，详见[发布对照](docs/parity/modules/P.md)。原生窗口中，组件属性、画布移动、缩放、旋转、对象增删和结构命令先更新内存文档。修改过的标签显示圆点；“暂存”应用普通属性后可继续编辑。撤销、重做也只更新文档，回到保存时的内容会清除修改标记。点“保存文档”写入当前组件，或通过“文件 → 全部保存”校验并批量写入各文档。

保存前会在工程锁内核对登记与磁盘原文。遇到外部修改，保留草稿并拒绝覆盖；“放弃并重载”确认后读取磁盘版本并重置该文档的历史。关闭有改动的标签或窗口可选择保存、放弃或取消。发布前请先处理未保存的文档。多选可统一设置透明度、旋转、缩放、倾斜和轴心。单选后按住 Alt+Shift 从对象内拖动可预览旋转，Esc 取消，松手应用到内存文档。

资源菜单支持复制、新建目录、跨包移动和移动所在目录。选中资源后，“跨包移动”输入目标包和目录（如 UI/icons/），“移动所在目录”输入包内完整新路径（如 /widgets/icons/），也可用于目录改名。迁移保留资源 ID，更新登记组件的 pkg、fileName 和 ID 型 URL；先关闭相关文档并保存其余修改。重名或 ID 冲突会中止。移入回收站前须关闭所有文档，输入“删除 文件名”确认；原文件和登记快照保留在工程 .rea-trash 下。资源操作直接写盘，移动单个资源和回收要求文件系统支持硬链接。图片支持普通、平铺、拖动九宫格或按 x,y,宽,高 输入中心区域。文本支持字体、字号、行距、字距、对齐和样式；颜色支持预设、RGBA 滑条和十六进制输入。

画布获得焦点后按 R 或选“视图 → 变换手柄”，绿色手柄旋转，橙色手柄调整轴心。普通可缩放对象多选后可拖动包围框，整次缩放一步撤销。活动文档每两秒核对磁盘，发生变化可查看首处差异，取消保留本地内容，确认后仅重载当前文档。

显示列表支持按名称或 ID 搜索，点击图层的可见性和锁定列切换状态。检查器可修改变灰、不可触摸、倾斜以及矩形的描边宽度、线色、填充色和圆角。颜色输入 \#RRGGBB 或 \#AARRGGBB，圆角输入一个或四个逗号分隔的非负整数。

在仓库根目录运行，参数是包含 assets/ 的工程目录，末尾可选分支名：

```bash
cargo run --locked --manifest-path apps/gpui-viewer/Cargo.toml -- "工程目录"
cargo run --locked --manifest-path apps/gpui-viewer/Cargo.toml --no-default-features -- --check "工程目录"
cargo test --locked --manifest-path apps/gpui-viewer/Cargo.toml
```

**直接使用 FairyGUI 编辑器工程作为工作台 UI**：可执行文件旁的 `ui/`、当前目录下的 `FairyGUI-Editor/ui/` 或相邻的 `../fgui-agent/FairyGUI-Editor/ui/` 会自动识别。也可以从 Git Bash 显式指定本机工程（`FGUI_UI` 优先，设为空字符串使用纯 GPUI 界面）：

```bash
FGUI_UI=D:/ai-work/fgui-agent/FairyGUI-Editor/ui cargo run --locked --manifest-path apps/gpui-viewer/Cargo.toml -- "待编辑工程目录"
```

要用 REA 编辑自身界面，可将两个路径指向同一份可编辑的 UI 工程副本。例如在 Builder 中移动 ObjectToolbar 的 text 控件，保存后点顶部“重载界面”。渲染器重新读取 XML、图片和跨包组件；按钮按名称绑定，点击区域随布局更新。加载界面本身只读，重载失败保留上一版，启动时缺少资源则使用原生布局。

工作台从本机 Builder、Basic 包读取布局、图标、控件和选中态。顶部工具栏可运行预览、重载界面、修改组件尺寸和适应画布；左侧工具栏可插入文本与矩形、组合、对齐和分布。资源库支持全部折叠和定位当前文档（清除搜索），活动文档标签可直接关闭。灰显命令未绑定或当前不可用。

资源树、图层、控制器、动效列表、文档与面板标签、检查器、按钮和输入框使用官方资源。基础属性显示名称、位置、尺寸、缩放、倾斜、轴心、不透明度和旋转；可编辑的成对数值一起修改。类型字段复用对应属性面板的标签。动效轨道与播放头、运行预览栏、序列帧播放和帧参数也复用本机组件。GPUI 负责动态数据、文本输入、画布、滚动与拖拽等交互。资源只读，不随仓库分发；重载失败保留原界面。

左上是资源库，可按路径、名称或 ID 搜索。左下按组件切换“图层 / 控制器 / 动效”：图层只列显示对象，Shift 点击可多选；控制器直接切页，点“管理”展开页面操作；动效列表可打开指定时间轴或新建动效。点“专注画布”收起两侧，“显示面板”恢复。

右侧跟随选区。单选按位置与尺寸、外观、内容分组，淡紫色字段可编辑；关联、Gear、列表项在相应对象上分开显示。“原始”保留对象及子节点字段。多选显示成组和对齐，至少三个对象可等距分布。组件尺寸在 Builder 工具栏的显示设置按钮中，纯 GPUI 模式下在画布标题栏。编辑中请先保存或取消再切换面板。

序列帧工作台右侧切换“帧 / 画布 / 素材”：编辑和替换当前帧、调整预览与裁剪、导入导出和资源设置各有入口。播放控制和缩略图时间轴固定在底部。
可改已有的单行 text/title/tooltips/prompt、xy/size/scale/pivot、alpha/rotation。
画布左键点选最上层的可见矩形，嵌套内容选中所属实例。滚轮围绕光标缩放，中键拖动平移，“适应”恢复居中。
左键拖动会实时预览内容。Shift 点击增减选区，拖动已选元素可整组移动。单选时拖动边角的八个手柄调整尺寸，最小为 1。靠近画布或其他元素的边缘、中心时自动吸附并显示参考线，按住 Alt 暂停吸附。

在资源库搜索 `loading.jta`，点击标有“动画”的资源即可打开 MovieClip 预览。初始停在首帧，点击“播放”循环观看；“上一帧 / 下一帧”按源帧顺序逐帧定位并暂停，窗口失焦也会暂停。“返回编辑”回到原文档。

点击“编辑帧”可改当前帧的附加延迟、偏移、尺寸和已有纹理编号（从 0 开始，-1 为空帧），也可改整段动画的帧率、基础间隔、循环等待和画布尺寸。点击“应用到预览”查看草稿。工具栏支持复制、前移、后移、移除帧和切换往返播放。撤销和重做仅作用于此次打开的动画，最多保留 64 步。

点击底部缩略图可暂停并定位到该帧，长序列可用“上一组 / 下一组”翻页。Ctrl 点击增减选帧，Shift 点击选连续范围，也可按住修饰键翻页。暂停后拖动缩略图可排序：向前拖放到目标之前，向后拖放到目标之后；拖动已选帧会保持整组选帧的相对顺序。多选后点击“批量延迟”可统一设置附加延迟，整组操作可一步撤销。点击播放区的倍速按钮可在 1×、2×、4×、0.5× 间循环，仅影响预览。

点击“导入序列”多选 PNG、JPEG 文件（单批合计不超过 128 MiB），按文件名自然顺序插入当前帧之后，例如 run2 在 run10 前。新帧使用原图尺寸、零偏移和零附加延迟，画布按需扩大。整批导入可一步撤销，任何文件校验失败都不会插入帧。“替换图片”只替换当前帧，保留偏移和延迟，不影响共用纹理的其他帧。

在缩略图上用 Ctrl 或 Shift 多选，点击“对齐与画布”。水平居中、垂直居中、底部对齐按各帧矩形相对当前画布计算；“平移选中帧”给各帧加上相同的位移（向右、向下为正）。这几项只修改选中的非空帧。“适配全部帧画布”按整段动画的非空帧矩形并集重新设置画布，包含原来被裁掉的部分，并把左上角移至原点，保留帧间相对位置。计算使用帧尺寸，不扫描纹理内部的透明边缘。每次操作可一步撤销，确认预览后点击“保存动画”。

点击“裁透明边”，设置 Alpha 阈值（1–255，默认 1）和每侧边距（默认 0 像素）。Alpha 大于等于阈值的像素决定边界，较高阈值可能裁掉淡边。“裁当前帧纹理”仅裁当前帧，边距限于原图范围，自动补偿偏移，其他帧即使共用纹理也不受影响。“裁整段画布”取所有帧可见区域的并集，包含原画布外的内容，再加边距，保留原纹理和帧间相对位置。没有有效像素时保留原草稿。两种操作均可一步撤销，点击“保存动画”后写盘。

打开“洋葱皮”可以在当前画面上叠加前、后各一张源帧（各 25% 不透明度，首尾不跨界）。叠影只用于预览，不会写入动画或导出的 PNG。点击“调整偏移”暂停播放，在画布上拖动当前帧，松手后整次拖动可一步撤销。方向键每次移动 1 个原图像素；拖动时按 Esc 或移出画布松手取消，未拖动时按 Esc 退出偏移模式。编辑只影响当前帧，点击“保存动画”才写盘。

拖动播放头会暂停并按帧时长定位。多选后点击“设为区间”，从所选首帧到末帧连续播放；点击“取消区间”或选中区间外的帧可恢复全段。点击“正序 / 倒序”和“循环 / 单次”切换模式。循环沿用动画的往返与循环等待设置；单次只走一程，播完停在终点，再按播放从起点重播。空格播放或暂停，左右方向键逐帧，Home / End 定位到区间首尾；输入框编辑期间不响应播放快捷键。播放范围、方向和模式仅用于预览。

点击“导入精灵图”选择一张 PNG 或 JPEG，填写列数、行数、左右和上下边距、列间距和行间距。边距按每侧计算，单位为像素。例如 1024 × 512 的图设置 8 列、4 行，边距和间距均为 0，可切出 32 张 128 × 128 的帧。扣除边距和间距后必须能整除。用“上一格 / 下一格”检查预览，点击“插入当前帧之后”按从左到右、从上到下的顺序加入草稿，保留透明格。整批可一步撤销。

点击“导出 PNG 序列”并选择父目录，编辑器会新建 `<动画名>_frames`，从 `frame_00001.png` 开始按源帧顺序导出当前草稿。每张图都使用完整画布尺寸，保留透明背景、偏移和空帧。已有同名目录时请选择其他位置。导出不写回 `.jta`；PNG 不包含帧延迟或往返播放设置。

点击“资源设置”可切换平滑采样（默认开启）和设置图集归属。图集名留空使用默认图集；同一包、同一发布分组内，填相同名称的动画共用一张图集。选“每张纹理独立”（`alone_npot`）按纹理原尺寸单独出图，共用纹理的帧只出一份。点击“保存资源设置”单独更新 `package.xml` 或当前分支的 `package_branch.xml`，重新发布后生效。登记文件有外部修改时，请取消后重新打开设置。

点击“保存动画”才会写入 .jta。保存前会校验文件是否被外部修改；遇到冲突会保留草稿并拒绝覆盖。保存后仍可在同一窗口撤销，再保存以写回先前状态。未保存时点击“返回编辑”会提示是否放弃草稿。分支继承的主干资源和 v100 文件仅支持预览。

组件画布按 `frame`（从 0 开始）显示静帧。“运行预览”按 `playing` 和 `gearAnimation` 播放 MovieClip 或引用它的 Loader；动效时间轴按播放头时间采样。帧时长与发布器一致：分别截断基础间隔和帧附加延迟到整数毫秒后相加，往返播放不重复端点，循环等待加在回到首帧时。以 Builder 的 `loading.jta` 为例，6 帧各 82 ms。复核官方 TestView 定格图（Git Bash）：

```bash
FGUI_UI="工程目录" cargo test --locked -p fgui-render --test movieclip -- --include-ignored --nocapture
```

在空白处拖动框选完全包围的元素；按住 Ctrl 可从元素上开始框选，Shift 追加。画布获得焦点后，方向键移动 1 个设计像素，Shift 配合方向键移动 10 个。Esc 取消当前手势。工具栏按选区外边界对齐，横向或纵向等距分布需要至少三个元素并保留首尾位置。
Ctrl+C / Ctrl+V 在同一组件内复制粘贴可移动元素，每次偏移 10 像素。副本使用新 ID 和名称，同批元素的 relation 目标指向副本。粘贴、微调和排版均进入文档草稿，每次操作可整批撤销。

从资源库拖动图片或组件到画布，松手点是新元素的左上角。跨包引用会写入 pkg。工具栏的“文本”和“矩形”在组件中央创建元素；单选后用“上移”和“下移”改变绘制顺序。选区可用“删除”或画布聚焦时的 Delete 移除。结构编辑进入文档草稿，整批删除可一次撤销。若选区含锁定、gearXY 控制或仍被引用的元素，请先解除限制。

运行预览支持顶层及嵌套面板的输入框（`text input="true"` 或 `inputtext`）：点击聚焦，Tab / Shift+Tab 切换可见可编辑字段，`prompt` 显示提示，`maxLength` 按可见字符限制长度，`password` 遮罩输入并禁用复制和剪切。相同组件的各个实例独立保存试填内容，Tab 按显示列表顺序跨面板切换。`restrict` 可指定数字范围（`0-9`）、组合字符集（`A-Z0-9_`）、排除（`^0-9`）及反斜杠转义；先过滤再限制长度。列表行模板和变换图层内暂不提供输入覆盖层。显式设置 `singleLine="false"` 可使用多行输入，支持 Enter 换行、自动折行、上下移动、Shift 跨行选择、Home / End 和滚轮滚动。密码框保持单行。重新运行或退出会丢弃试填值。

运行预览中可点击或拖动顶层和嵌套面板的滑块；点击“联动进度条”后拖动滑块，预览会按滑块百分比更新同一面板实例内的进度条（临时演示，不写入绑定）。下拉框点击展开，滚轮翻看选项，点击选项切换标题和所在面板的绑定控制器，点击外部关闭。同一组件的多个实例分别保存试用值，滚动后菜单跟随控件当前位置展开。

顶栏“运行预览”可试用顶层和嵌套面板内的按钮。各面板实例独立保存临时控制器页，点击只改变所在实例，重新运行恢复初始状态。列表默认单选；`selectionMode="multiple"` 下 Ctrl 点击可追加或取消，Shift 点击按锚点连续选择，Ctrl+Shift 追加区间；`multipleSingleClick` 可逐项点选或取消。滚动保留选择。树节点折叠后，区间选择跳过隐藏的子项。`scroll="horizontal"` 支持普通滚轮及横向滚动；`scroll="both"` 支持双轴滚动，Shift+滚轮横移。选中样式由行模板的 down 页决定。列表行模板内的按钮可独立悬停、按下、切换本行控制器和播放音效。点击按钮不选中整行；指针停在按钮上也可滚动列表，滚动会取消尚未松开的点击。按住列表内容可横向或纵向拖动，沿可滚动方向移动达到 5 个组件单位时取消点击；快速松手后惯性减速，遇到边界停止。拖动滚动条滑块可直接定位，松手即停。普通组件 `overflow="scroll"` 也支持滚轮、拖动、惯性与滑块定位。嵌套时优先滚动指针下的内层容器；到达边界后，继续滚轮或再次起拖可由外层接手。旋转、缩放容器按绘制时的轴心和裁剪范围逐层命中，支持内部按钮、列表内容拖动和滚动条滑块；顶层滑块按变换后的轴向拖动。支持悬停、按下、移出松手取消、Check/Radio 选中、绑定控制器切页和根组件及子面板控制器的播放动效动作。“重新运行”重置预览，“返回编辑”保留文档页面和撤销历史。控制器的 `change_page` 可按 `fromPage` / `toPage` 条件切换同组件或 `objectId` 指定的子面板页面，支持连续触发与按索引（`~1`）、页名（`~2`）同步。循环链路会跳过当前正在处理的控制器。多条动效可以并行播放；同名动效按面板实例隔离，在同一实例重触发则从头播放。各自动效遵循 `delay`、`playTimes`，结束保留末帧，`stopOnExit` 仅移除对应实例的指定动效。同一实例多条动效修改同一属性时，后触发且已开始的轨道优先。

运行预览在 Windows 下使用工程内已登记的声音资源。按钮点击读取 `sound` 和 `soundVolume`（0～1），动效的 `Sound` 轨道使用 0～100% 音量。按钮、根动效及各面板共用最多 16 路声音。切页停止或重播动效只清理对应实例的该条动效及其嵌套音效。顶栏“静音”立即停声，重新运行时保留静音选择。窗口失焦会停声，恢复焦点或开启声音后只播放新触发的音效。

在画布选中目标元素，切到左下角的“动效”页，点“新建动效”或选择已有动效打开时间轴。选择“录位置 / 录尺寸 / 录透明度 / 录旋转 / 录缩放”后，用播放头指定帧并在预览中拖动可见元素。向右、向下分别增加宽和高，透明度向下每个组件单位降低 1%。录制时可定位到至少两秒处；第 0 帧写即时值，末尾追加线性补间，重复录制同一端点会更新原值。松开保存一次，移出画布松开或窗口失焦取消。横拖每单位旋转 1°，缩放沿两轴每单位变化 1%。在补间内部拖动会拆成两段，保留首尾值和总时长；再次录制连续接点会同步两侧。各段独立应用原缓动，非线性曲线的速度可能变化。循环、路径、重叠或不连续的接点和 Gear 控制属性请用表单处理。

在父时间轴定位播放头，点击“子动效触发”，选择实例和子动效。填写次数或选择“播放一次 / 循环”，保存后在稍后的帧为同一实例、同一动效添加“停止”。开始点和停止点可分别拖动，先删除停止点再删除对应开始点。每个点单独保存和撤销。

父时间轴可预览已有的子组件动效触发项（`type="Transition" target="实例ID" value="子动效名,次数"`）。按父帧定位，按各自的 `frameRate` 换算。正数指定播放次数，-1 循环；0 用开始到停止之间的时长限制每一轮。单次播放停在截断处，循环播放重复截短的一段。相同资源的不同实例各自播放，同一实例后触发的动效接管预览。缺失或递归引用计入未支持项。

时间轴按目标和属性分轨，重叠的条目自动错行。点击条目联动目标选区；拖动条身移动起始帧，拖动右端调整补间时长，按整数帧吸附。松手保存一次，移出轨道区松手或窗口失焦取消。用“缩小 / 放大”调整刻度。可在播放头处添加关键帧，或编辑已有项的起始帧、持续帧数、起止值和缓动。有效草稿自动预览中间帧，可拖动定位、播放或取消；表单点击“保存动效”应用至文档草稿，保存文档后写入 XML，每次保存可单独撤销。删除动效或关键帧需输入“删除”，被当前组件引用的动效不能删除或重命名。点击动效名切换，播放、暂停、逐帧或拖动时间轴定位，点击“返回编辑”退出。预览按 XML 的 `frameRate`（默认 24）采样，支持顶层元素的位置、尺寸、缩放、旋转、轴心、透明度、显隐与常见缓动，以及图形填充、文本、图片和 Loader 的颜色。repeat=-1 的轨道持续循环，有限轨道独立结束；时间轴显示一段代表性时长，拖动会暂停并定位至该段。未支持的项会显示跳过数量。

父时间轴点击“添加音效”，选择工程中的 sound 资源、输入触发帧和音量（0–100%），保存后可拖动调时。Windows 预览使用系统 MCI 解码，支持的格式取决于系统解码器。直接播放会触发经过的音效点，暂停会停止当前声音，定位和逐帧操作保持静音。子组件按各自帧率和触发次数联动音效；停止点只终止该实例及后代的声音，停止帧上的新音效不会触发。资源库中点击标记“试听”的音频以 50% 音量播放，再点“停止”或切换音频即可停止；试听不会写入工程。

单选列表或树后，在右侧选择默认模板，用“新增”添加同级项，用“子项”添加子节点。可编辑标题、图标和单项模板，清空单项模板会回退到默认模板。上下移动以同级为单位，树节点会带上整棵子树；删除需输入“删除”确认。可切换单列、单行、横向流式、纵向流式并设置列距与行距。点击项仅预览模板的 down 页，不写入工程。

多选带明确位置和尺寸的独立元素，按 Ctrl+G 成组，Ctrl+Shift+G 解组。拖动任一成员或按方向键移动整组。选中组后，在属性面板选“横排”或“竖排”并保存像素间距，成员按显示列表顺序排列，另一轴坐标保持不变，组边界自动贴合成员。“自由”保留当前坐标并关闭自动排列。暂不支持嵌套组布局、固定网格或受控成员的重排。

单选元素后，在右侧“关联”页选择父组件或同级元素，设置边缘、居中、跟宽或跟高。“固定间距 / 百分比”切换计算方式，再点击关系按钮写入；点“移除”解除关系。关系保留原有间距，不会立即贴齐。点击“组件尺寸”输入宽,高（例如 640,480）实时预览，取消不写盘，保存将尺寸及联动位置作为一步写入，可整体撤销。循环、歧义、缺少必要尺寸或涉及受控位置等不支持的布局会提示错误。

左下角的“控制器”页可新建控制器。点控制器旁的“管理”可改名或删除控制器，也可新增、改名、前移、后移和删除页面。点击页面只切换当前文档的预览；“设为默认”会写入 selected，重新打开组件时使用。排序保留页 ID，默认页用“默认”标识。控制器名使用英文字母、数字、下划线或短横线。

删除页或控制器需输入“删除”确认。删除页同步移除对应的 Gear 页值；不能删除最后一页。删除控制器会解除当前组件内的关联 Gear；有列表选择等未解除的引用时会拒绝删除。修改进入组件草稿，保存文档后写入 XML，每次操作可独立撤销。

单选元素后，可在可见性、位置、尺寸、颜色或文本一行选择控制器绑定，随后按页编辑或解绑。绑定、编辑、解绑进入文档草稿，可撤销。新绑定以基础属性为默认值；隐藏元素可从显示列表选回。单选绑定绝对或百分比位置的元素可拖动或用方向键微调当前页，基础 xy 不变。尺寸输入宽,高，颜色输入 #RRGGBB 或 #AARRGGBB，文本仅支持不含 | 的非空单行。百分比位置输入整数像素，按组件宽高换算并保存比例；暂不支持多选受控元素移动。

原生窗口回归（需要 Windows 图形会话，单独运行）：隐藏窗口使用临时工程，键盘走 GPUI 分发，鼠标调用画布共用处理函数。日志报告实际窗口缩放；125%、150%、200% 另测设备像素取整后的逻辑坐标，不切换系统 DPI。

```bash
cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml native_canvas_window -- --ignored --nocapture --test-threads=1
```

测量拖动时的 CPU 预览耗时（Git Bash，真实工程只读，需包含 Builder 下的 RelationLabel、TimelineView、LibraryView）：

```bash
FGUI_BENCH_PROJECT="工程目录" cargo test --locked --manifest-path apps/gpui-viewer/Cargo.toml drag_preview_timing -- --ignored --nocapture
```
在画布内松开生成一条编辑记录，移出画布松开或切换窗口取消。拖动嵌套成员会移动最外组，任一成员受保护时整批拒绝。普通旋转对象可平移；非默认缩放、旋转后调整尺寸仍受限。
**组件草稿经保存文档或全部保存写入 XML**，历史按打开的标签隔离；关闭标签会清空该标签的历史。
外部修改导致冲突时请取消输入并关闭、重新打开组件。分支中未创建副本的组件只读。
`--check` 只检查组件读取。工作区中央为 Rust 交互画布，保存与撤销/重做后更新。
静态预览支持控制器首页、列表项、滚动条、字模及 SVG 图标。复杂列表布局、变换及动画等仍以 apps/viewer 为准。

在仓库根目录复算原生静态预览（需要本机已有 `refs/sweep287/ref` 官方截图）：

```bash
cargo build --release --bin imgdiff
cargo run -p fgui-render --example sweep -- "工程目录" out/gpui-g2
```

输出目录包含每个组件的 PNG 和 `results.json`。按 `scripts/sets/287.txt` 逐张比较，
使用 premult、背景 202020、像素容差 12；未全部达到 0.5% 时命令返回非零退出码。

原生动效对照（默认使用仓库已有的四张 TestView 定格图）：

```bash
cargo run --locked --offline -p fgui-render --example motion_oracle -- "工程目录" out/gpui-motion
```

离线复验透明度、缩放和颜色：`cargo test --locked --offline -p fgui-render --test motion_testview`。`tests/fixtures/motion/Probe.xml` 的三个区域分别测试 Linear 透明叠色、以 `(0.25, 0.75)` 为轴心的 Quad.Out 非等比缩放、Sine.InOut 颜色插值。`testview.json` 按采集顺序保存两轮官方 TestView 的第 0～13 帧，行格式为 `[实测秒数, 叠色 RGB, 缩放矩形左上及右下坐标（右下不含）, 颜色 RGB]`。两轮均在隔离工程中用该 XML 替换 `Builder/basic/RefreshButton.xml`，由插件以 0.05 倍速连续采集 `probe`，按实测底色 `#383838` 合成；已逐像素确认这些数据可还原全部 28 张官方图。测试对叠色和颜色逐通道限制差值 ≤1，缩放只允许边缘一像素内的差异，每轮至少 12 张缩放形状完全相同，每帧仍须通过整图 0.5% 门槛。

嵌套动效：`cargo test --locked --offline -p fgui-render --test nested_testview -- --nocapture`。`crates/fgui-render/tests/fixtures/motion/Parent.xml` 和 `Child.xml` 在隔离工程中分别借用 Builder/basic/RefreshButton.xml 和 Builder/MenuBar.xml 的资源槽。TestView 以 0.05 倍速连续采集，每组 22 张，JSON 保存实测秒数与四个 8×8 方块的左边界，已逐像素核对能还原原图。四行依次为重复两次、第二实例、父级往返、父级时钟。

- `finite.json`：父子均为 24 fps，第二实例播放三次且不带停止指令，按 `(n+0.19)/24` 秒采集，严格比较整图。
- `nested.json`：原始 XML（24/12 fps），第二实例循环，第 7 帧发送 `move,0`。`control.json` 调换为 12/24 fps 并把循环改为四次。两组按 `(n+0.18)/24` 秒采集。TestView 中两组均表现为每秒 24 帧，第二实例越过停止点继续播放。XML 的 `fps` 不指定播放帧率，因此这两组都按默认 24 fps 播放。三组均检查倒序定位。

严格复现 TestView 差异：`cargo test --locked --offline -p fgui-render --test nested_testview mixed_fps_strict_parity -- --ignored --nocapture`。两组各有两张第二行偏 1 像素，严格比较仍会失败。常规测试另按 `sdk-edges.json` 中的 SDK 坐标逐帧核对；`scripts/nested_sdk.cjs` 会从官方包复算并校验这份数据，TestView 原始数据保持不变。

官方发布交叉验证：在仓库根目录运行 `node scripts/nested_sdk.cjs <FairyGUI-cocoscreator 的 source 目录>`，使用可信的 fairygui-cc 1.2.2 源码和 apps/viewer 已安装的 TypeScript。脚本在 Node 中运行 SDK 的 UIPackage、Transition 和补间管理器，用最小位置对象代替 Cocos 场景，以不超过 1/6000 秒的步长推进到采样时间。输出是坐标，不是渲染截图。可在最后追加同名发布包目录做诊断；仅默认目录执行官方基准断言。

`crates/fgui-render/tests/fixtures/motion/published/` 中六个包由官方编辑器 PublishHandler 从隔离 Unity 工程生成（无图集）。Mixed、Control、Finite 对应上述三组 XML；另三组沿用 Mixed，子级改为 24 fps，Late 保持第 7 帧停止，Early 改为第 4 帧停止，Once 在 Early 基础上改为只播一次。第二个实例从父第 2 帧开始，每轮 4 帧。

- 官方三组均写入 2/24 秒的开始时间、4/24 秒的子动效时长和 20/24 秒的父时钟时长。另在隔离工程的同一个 transition 上同时给出 `fps` 和 `frameRate`，官方发布包采用父 50、子 56 的 `frameRate`。原生预览、模型和 XML 发布均按 `frameRate`（默认 24）换算；API 对外仍用 `fps`。
- SDK 把 `move,0` 与同实例的前一个开始事件配对，按两者时间差限制每轮长度。Early 无限重复前半段；Once 停在 x=24；Late 的限制长于一轮，继续重复。原生预览与嵌套音效采用同一轮长；新实例触发会切断旧播放。这组 Cocos SDK 结果不能直接代表所有引擎版本。

非循环动效也可用仓库已有的两张 `newVersionShow` 定格图复算：

```bash
cargo run --locked --offline -p fgui-render --example motion_oracle -- "工程目录" out/show refs/runtime-trans Builder/MainView.xml newVersionShow
```

非循环动效的原生整数帧写入 `frames/`，`targetStates` 记录采样副本中各目标的坐标和显隐，`holdsEnd` 比较原生末帧与下一帧。`officialFrames` 仅列出时长内有官方定格图的最近整数帧。完整对照需另采第 0～13 帧（24 fps，含 12 帧终点与后一帧），按 TestView 元数据固定画布裁剪，并按实测时间和预乘 Alpha 合成结果比较。`newVersionHide` 的初始目标默认隐藏；在隔离工程副本中仅把 `newVersionPrompt` 的初始 `visible` 改为 `true`，官方与原生都使用该副本，保留原始动效轨道。

可在输出目录后追加参考目录、组件键和动效名（默认 `refs/runtime-trans Builder/RefreshButton.xml t0`）。命令按官方元数据中的 `transitionElapsed × fps` 采样，采用采集底色，逐像素比较 RGB；每张图尺寸须相同，任一通道差超过 12 的像素占比须 ≤0.5%。`native/`、`diff/` 与 `results.json` 的行顺序对应。`cycle/` 另存原生整帧序列，逐帧与下一圈比较（含接点）；此自检只适用于动效时长正好等于重复周期的循环，不能代替缺失的官方参考帧。

## 快速开始

```bash
# 1) 语料回归：字节一致 + 规范化语义一致
cargo run --release --bin roundtrip -- \
  --root "D:/git-clone/FairyGUI-Editor/ui/assets" \
  --root "D:/git-clone/future_lab/fgui_lab/assets" \
  --dump p0-roundtrip.json

# 2) 跨实现交叉验证（Rust ↔ Python ElementTree）
python scripts/oracle_check.py p0-roundtrip.json

# 3) 官方 Lua 插件零改动运行
cargo run --release --bin plugin-host -- \
  "D:/git-clone/FairyGUI-Editor/plugin/HelloWorld/main.lua" test
```

## 设计约束（P0 结论沉淀）

1. **XML 编解码必须自己实现**：FGUI 会在属性值里写裸换行，符合 XML 规范的解析器（浏览器 `DOMParser`、ElementTree）会把它们规整成空格，直接破坏 `tooltips` / `text`。590 个文件里 6 个踩坑。
2. **文档模型只有一份**，在 Rust；Vue 只能消费命令与补丁，不能自己解析 XML。
3. **语义比较忽略"自闭合风格"和"转义写法"**，只比较解码后的值与结构。
4. 规范化写盘的字节差异来自缩进（2/4 空格）与行尾（CRLF/LF），属可接受差异，不作为验收条件。

## MCP 工具

| 工具 | 作用 |
| --- | --- |
| `fgui_open` | 工程概览（包、资源统计、校验错误数） |
| `fgui_list_resources` | 资源清单（按包/类型过滤） |
| `fgui_read` | 读组件结构（元素 id/name/kind/attrs） |
| `fgui_find_refs` | 反查资源引用（`src` / `ui://`） |
| `fgui_validate` | 工程校验 |
| `fgui_set` | 改单元素属性（`dry_run` 零写盘） |
| `fgui_bulk` | 批量改（事务：引入新错误整批回滚） |
| `fgui_import_asset` | 导入 image/font/sound/misc |
| `fgui_import_psd` | 导入 PSD 合成图/图层/组件 |
| `fgui_import_spine` | 导入 Spine |
| `fgui_import_dragonbones` | 导入 DragonBones |
| `fgui_struct` | 结构编辑：add / remove / move / clone（带工程写锁） |
| `fgui_undo` | 撤销最近一次命令层编辑（文件哈希校验；返回的 inverse 可重做） |
| `fgui_publish` | 从 XML 发布 `*_fui.bytes`（默认从零；可借 baseline 做对照） |

在 pi 里注册（`~/.pi/agent/mcp.json`）：

```json
{
  "mcpServers": {
    "fgui": {
      "type": "stdio",
      "command": "D:/ai-work/rea/target/release/fgui-mcp.exe"
    }
  }
}
```

## 编辑命令层（P2 的地基）

`POST /api/commands` 提交一条或多条命令，返回**逆命令**（可直接撤销）；属性 / 结构 / 导入 / 撤销
共用一把工程写锁，成功后落 JSONL 编辑日志（`%USERPROFILE%/.rea/journal`），撤销前先校验文件哈希。
结构删除的逆操作用元素原文还原（含子节点与缩进），所以撤销是逐字节的。
契约见 [docs/commands.md](docs/commands.md)。

控制器分页是一等视图状态：查看器可切页，URL `?page=align:1` 可复现，`/api/component?page=`
按页计算 `gearDisplay` 可见性与组件尺寸；多页像素参考集 + `gearDisplay/gearColor` 的官方语义
oracle（`scripts/gear_oracle.mjs`，8/8 通过）见 [docs/pages.md](docs/pages.md)。

渲染后会生成场景快照（`window.__reaScene` / `__reaHitTestCss`），P2 的选中与拖拽直接命中；
查看器不再解析 XML（根级 relation 由 Rust 下发）。细则见 [docs/scene.md](docs/scene.md)。

## 资产导入

`fgui-import` 把外部素材复制进包并登记 `package.xml`：

```bash
cargo run -p fgui-import -- psd \
  --project D:/path/to/project --package Basic \
  --file D:/art/home.psd --path /psd/ --prefix home \
  --layers --component Home.xml --nested
```

- **PSD**：合成图/图层、嵌套组件、Button 三态、文本（字号/颜色/对齐/粗斜体/下划线/删除线/字距/行距/描边/alpha）、`@State/@Case`、`@List/@Item`、`@Page/@Panel/@Dialog`、9grid、gearColor、组透明度、clipping mask。
- **Spine**：`.json` / `.skel` 自动读取画布尺寸与版本。
- **DragonBones**：从 `armature[0].aabb` 自动读取尺寸。
- 所有 CLI/MCP 导入入口都会快照包目录并跑 `fgui_validate`；出现新增 error 自动回滚。

细则与约定见 [docs/asset-import.md](docs/asset-import.md)；回归：

```bash
cargo test -p fgui-import
```

## 运行编辑器

一条命令（推荐；会处理“端口被占用 / 旧实例占着程序文件”这类启动失败）：

```bash
node scripts/start-editor.mjs                                  # 默认 7878，自动开浏览器
npm start                                                      # 同上（根 package.json）
node scripts/start-editor.mjs --project D:/path/to/project      # 绑定工程
node scripts/start-editor.mjs --force                           # 关掉旧实例再起新的
```

或者用单文件入口 `rea.exe`（`cargo build --release --bin rea`）：

```bash
target\release\rea.exe                  # 自动找 fgui-http.exe 与 apps/viewer/dist
target\release\rea.exe --dry-run        # 只打印它会执行什么
```

Windows 下双击项目根目录的 `start-editor.cmd` 即可。

> `target\release` 里另有 `imgdiff` / `publish-*` / `roundtrip` / `plugin-host` 等**维护工具**，
> 它们无参数运行只会打印一行 usage 并以退出码 2 结束——那不是编辑器。

也可以手动起后端（内置静态托管；推荐绑定单工程 + 令牌）：

```bash
cargo run --release --bin fgui-http -- --port 7878 --static apps/viewer/dist \
  --project D:/path/to/project --token <random-token> --open

# 2) 浏览器打开（默认就是编辑器工作区：官方壳 + Library + 文档/层级/检查器/时间轴）
#    http://127.0.0.1:7878/?token=<random-token>
#    未绑定 --project 时用 ?project=<工程目录>
#    旧查看器调试入口：?shell=viewer 或 ?viewer=1

# 不带 --project 时沿用旧用法：每个请求自带 project 参数。
# 默认只接受同源请求；外部客户端用 --token 或 REA_HTTP_TOKEN 加令牌。
```

开发模式：

```bash
# Vite 5178 是跨源，必须显式 --dev 才会开放宽松 CORS
cargo run --release --bin fgui-http -- --port 7878 --dev
cd apps/viewer && pnpm install && pnpm dev   # http://127.0.0.1:5178，/api 已代理
```

## 发布 Windows 免安装包

```bash
# 构建 viewer + Rust（静态 CRT）+ 组装 + 冒烟 + zip
node scripts/release.mjs

# 打包前跑 Rust 测试
node scripts/release.mjs --test

# 只重新组装现有产物
node scripts/release.mjs --skip-build
```

产物在 `out/release/rea-<version>-<commit>[-dirty]-win64/`，同名 `.zip` 与 `.zip.sha256`。
包内 `start-viewer.cmd` 双击启动（本地 HTTP + 浏览器）；核心 exe 是 `fgui-http.exe`，
不是单文件桌面程序。没有代码签名，SmartScreen 可能提示未知发布者。

## 验收尺子

```bash
# 0) 一道门：指纹 + 九套结果 + 287 全量复算 + 基线自检（离线，不依赖官方编辑器）
node scripts/gate.mjs            # --full 追加 cargo test 与 Basic/Builder 发布字节对照

# 1) 发布产物对照（源工程 vs 官方发布的 *_fui.bytes）
cargo run --release --bin publish-check --   --project D:/path/to/project --published D:/path/to/project/ui_dist

# 2) 像素对照（我方渲染 vs 官方截图）
node scripts/baseline.mjs --components "Basic/Button.xml,Basic/WindowFrame.xml"   --outdir refs/ours --refdir refs/official
```

官方截图：`tools/editor-capture/`（编辑器插件，进程内抓图，无需人工截图）。
规范见 [refs/official/README.md](refs/official/README.md)。

运行时（TestView / Test Camera）那把尺子：`tools/editor-runtime-oracle/` +
`python scripts/runtime_oracle.py`（Canvas2D 6/6 过 0.5%；Pixi 6/6 过 0.5%，见 [docs/p3-clean-oracle.md](docs/p3-clean-oracle.md)）；
官方运行时画面里出现解释不了的常量色/常量 alpha 时，用 `tools/editor-runtime-probe/`
在进程内 dump 相机 + 运行时显示树 + 边缘像素取证。

## 下一步

完整清单与边界见 [docs/STATUS.md](docs/STATUS.md) §3；编辑器功能与官方 FairyGUI 的逐项对照见
[docs/editor-parity.md](docs/editor-parity.md)；概要：

- **Library 右键菜单（2026-11-06）**：Create Folder（空目录持久化）、Set Exported/Not、
  Update Resource、Copy URL/Name、Reveal in Explorer、Locate Current Document、
  Package Settings、Remove Package（跨包引用保护）、Favorites/Groups（`settings/Library.json`）；
  `node scripts/shell_library_menu_smoke.mjs` 36 项。
- **专用属性面板（2026-11-07）**：Graph/List/Group/Loader/MovieClip/Com + Text/Image
  主字段已按官方 `inspectors/*PropsPanel.xml` 映射到 XML 并写回（含下拉/复选/单选/
  颜色与重载预填）；`node scripts/shell_type_panels_smoke.mjs` 44 项。
- **Graph 多边形点编辑（2026-11-08）**：官方 `GraphPropsPanel` 的 polygonEdit /
  pointIndex / pointX/pointY / distance / shapeLocked / resetAll 接真实命令；画布顶点
  手柄拖拽、右键 Add/Delete Vertex、双击进出编辑，polygon 写 `points`、regular 写
  `distances`（Stage 同时补齐正多边形绘制，发布器解析 distances）；所有写盘可撤销。
  `node scripts/shell_graph_edit_smoke.mjs` + `cargo test -p fgui-publish --lib
  xml_graph_regular_distances`。
- **List 控制器 / 滚动条（2026-11-08）**：ListPropsPanel 的 selectionController /
  pageController 用真实下拉写盘；scrollEdit 复用官方 `ScrollBarSettingDialog`，把
  vt/hz 资源合并写 `scrollBarRes`；预填、取消不写盘、逐条撤销。
  `node scripts/shell_list_controller_smoke.mjs`。
- **MovieClip 帧编辑（2026-11-08）**：预览窗“编辑帧”/Library 右键进入独立 `.jta` 编辑器，
  支持增删/拖拽重排/替换图片帧、fps/speed/repeatDelay/swing/帧 delay/xy/size，保存走
  `POST /api/movieclip/save`（`expect` 哈希 + 原子写），对话框内可撤销/重做、保存后可
  “撤销保存”恢复保存前字节；`node scripts/shell_movieclip_edit_smoke.mjs` +
  `cargo test -p fgui-model --lib movieclipedit`。
- **已收口**：287/287 设计视图像素两档 100%；Basic/Builder 从 XML 从零发布逐字节一致；
  原子写/批次快照/撤销预期哈希；HTTP 同源+token+单工程绑定；MCP 写入口统一并补 undo/publish；
  fmt/clippy/test/gate --full/vue-tsc 门禁与 CI 工作流。
- **官方重发布**：进程内 `PublishHandler` 已跑通；改后官方 vs 我方 `--rotated-wh`
  同 52,527 B、**100.0000% 逐字节一致**（默认按旧基线 w/h 顺序）。
- **exotic 发布**：sound/misc、spine/dragonbones、font、像素命中 block3 已用合成包对齐官方字节
  （214/351/238/272/435/762 B 全等；font 的 `.fnt` 内嵌为大端 rawData）。
- **PixiJS 实验后端**：`?renderer=pixi` 逐 draw op 渲染图片/loader/9grid/字模文字/
  rect/ellipse/polygon/list（含内容裁剪与滚动条 chrome），WindowFrame、TextButton 与
  Canvas2D 0 差异；`node scripts/pixi_coverage.mjs` 批量复算：287 样本覆盖 287/287 **全部 0 差异**（30/61/93 子集亦然；SVG/缩放位图/SVG 九宫格/硬边与圆角 rect/椭圆/多边形/loader 图标/文字框裁剪均一致；整页 MainView 设计/运行时 0.004%、默认棋盘背景 0 差异），默认仍是 Canvas2D。
- **分支发布**：merged（469 B）/ separate（806 B）与官方 `PublishHandler` **逐字节一致**，
  双 atlas PNG 0 像素差；`--branch-mode merged --branch dev` / `--branch-mode separate`，
  HTTP/MCP 同名字段；`python scripts/branch_publish_smoke.py` 回归。
- **未完成**：多分支 atlas 命名与无主干 merged 分支资源（仅单分支 fixture 验证）；
  Pixi 完整替换渲染层（文字回退/椭圆精度）；过渡的官方逐帧等价
  （剩余动作已识别，Shake 用衰减近似、Animation 待 movieclip 画布、子过渡 autoPlay 未做）；
  list 运行时可 `?listItems=` / `__reaSetListItems` 预览动态项；
  远端 CI 首跑（本地干净工作树已按 CI 步骤全过）。
