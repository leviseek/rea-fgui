# 编辑器功能对齐表（vs FairyGUI Editor）

> 2026-11-06 · 目的：把「rea 官方壳」与 FairyGUI Editor 的**可见功能**逐项对齐，
> 不再只按 P4 编号补洞。菜单/文案取自本机官方编辑器：
> `C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/StreamingAssets/Locales/en/strings2.xml`；
> 结构取自 `D:/ai-work/fgui-agent/FairyGUI-Editor/ui/assets/Builder/{MainView,Toolbar,MenuBar}.xml`。
>
> 图例：✅ 已接真实命令 · ◐ 只做了入口/子集 · ❌ 未做。
> 本表只描述**编辑器壳**；内核/发布/像素基线见 `docs/STATUS.md`。

## 1. 顶层菜单

| 菜单 | 官方项 | 状态 | 落点/说明 |
|---|---|---|---|
| File | New Project / Open Project / Publish / Project Settings | ✅ | `menu.file.*`；新建/打开有模态与后端 |
| File | New Window / Close Project / Save / Save All / Publish Settings / Import Resource | ◐ | 已进菜单并接命令；Close Project 目前只清页签，New Window 开同一 URL，Save All 只保存当前脏文档 |
| File | Open Recent / Import Package / Export Package / Import Standard Package / Quit | ❌ | 最近工程、包级导入导出、退出未做 |
| Edit | Undo / Redo / Cut / Copy / Paste / Preferences | ✅ | 命令层 + 剪贴板 + 文档撤销栈 |
| Edit | Delete / Select All / Unselect All / Arrange Top/Up/Down/Bottom / Group / Ungroup / Close Document/Others/Right/All / Find | ✅ | 2026-11-06 补齐；Arrange 用 `struct move` 重排根级 |
| Edit | Paste In Center/Place、Replace Element、Show In Library、Convert To Component/Bitmap、Align*、Same Width/Height、Grid layout、Uniform spacing、Exchange Position、Select Reversed | ✅ | 2026-11-06 第二批接入真实写盘命令；对齐按钮同时接到官方 DocumentView 的 AlignToolbar（n33..n41/n96/n97）。边界见 §6 |
| View | Zoom In/Out/Reset / Quick Find / Preview Components / AI Console / Preview Data / Settings JSON | ✅/◐ | Quick Find 打开 Library 过滤；Preview Components 打开 Builder/StartScene |
| View | Toggle grid / Toggle snap to grid / 面板显隐 / 大文本编辑 | ❌ | 查看器有拖拽吸附，但没有网格显示/吸附开关；面板显隐未做 |
| Tool | Create Package/Component/Button/Label/ComboBox/ProgressBar/Slider/ScrollBar/Bitmap Font/MovieClip、Import Resource、Test、Canvas Settings、Publish Settings、Branch、Language | ✅/◐ | `menu.tool.*` 归一化到工具栏命令；Test 现在打开 `runtime=1` 的独立预览窗；Create PopupMenu/Window Frame 需要模板，暂未列 |
| Tool | Dependent Query、Strings Export/Import、Publish Desc Only、Import/Export Resource Package | ❌ | 依赖查询/字符串导出/包级导入导出未做；Publish Desc Only 目前只进 Publish 设置 |
| Help | About / Documentation / Report Issue | ✅ | Docs/Issue 用默认浏览器打开 |

## 2. 资源与 Library

| 功能 | 状态 | 说明 |
|---|---|---|
| 真实资源树、折叠/展开、刷新、过滤、选中、双击打开 | ✅ | `/api/resources` + 官方 LibraryView |
| 重命名 / 移动 / 复制 / 删除 | ✅ | `/api/resource/*`，同步 `package.xml` |
| 拖到文档新增 image/component | ✅ | `struct add`，跨包补 `pkg` |
| Create Folder、Set Exported/Not、Update Resource、Copy URL/Name、Reveal in Explorer | ✅ | 2026-11-06 第三批；`/api/resource/folder|exported|replace` + `/api/reveal`，空目录来自磁盘扫描 |
| Package Settings / Remove Package / Favorites / Groups | ✅/◐ | Package Settings 写 package.xml 根属性；Remove Package 先查跨包引用；Favorites/Groups 存 `settings/Library.json` |
| Open with Default / Paste All / 复制文件夹 / 文件夹重命名/删除 | ❌ | Open/Paste All 与文件夹复制/删除未接 |
| Branch：Tree/New Branch/切换/重命名/删除 | ✅/◐ | 新建/重命名/删除目录已接；分支切换/合并策略仍靠发布参数 |

## 3. 文档与编辑

| 功能 | 状态 | 说明 |
|---|---|---|
| 多页签、拖动排序、关闭、浮动/停靠、浮窗内继续编辑 | ✅ | `docs/STATUS.md` P4.30；浮窗与停靠态共用编辑/Inspector |
| 选中/框选/多选/拖拽/吸附/方向键微移/resize/结构增删改/撤销重做 | ✅ | P2 能力 + 命令层 |
| 控制器页、关系/齿轮、成组/解组、时间轴关键帧、MovieClip 预览 | ✅/◐ | 控制器/关系/齿轮/时间轴已编辑；MovieClip 仍是预览，不是帧编辑器 |
| 专用属性面板 | ✅/◐ | Text/Image/Graph/List/Group/Loader/MovieClip/Com 主字段已绑定并可写回；多边形点编辑、List 控制器字段、Com mask/hitTest/extention 仍缺（§5.4） |
| 图片编辑/字体编辑/大文本编辑/替换元素/转组件/转位图 | ◐ | 替换元件/转组件/转位图已接（2026-11-06 第二批）；图片编辑/字体编辑/大文本编辑未接 |
| 网格/标尺/参考线/对齐工具 | ◐ | 对齐/等宽高/均匀行距/列距/表格排列已接（官方 AlignToolbar + CustomArrangePanel）；网格显示/标尺/参考线未接 |

## 4. 工程/发布/预览

| 功能 | 状态 | 说明 |
|---|---|---|
| Project Settings 全页签（Basic/Common/Quick/Adaptation/Branch/i18n/CustomProperties） | ✅ | 官方 ProjectSettingsDialog |
| Publish Settings（输出/格式/图集/分支） | ✅ | `settings/Publish.json` |
| 真实发布 Basic/Builder 字节一致 | ✅ | `docs/STATUS.md` |
| Publish Desc Only / 代码生成 | ❌ | 发布参数可写，desc-only/代码生成未接 |
| Test（运行时预览） | ◐ | 2026-11-06 改为打开独立 `runtime=1` 预览窗；不是官方 TestView 的完整运行时 |
| PreviewData 数据源、ComboBox/List 注入 | ✅ | `settings/PreviewData.json` + `window.__reaRuntime` |

## 5. 本轮已补

### 5.1 第一批（2026-11-06）：菜单与 Test

- 顶层菜单从 4 个补到 5 个（新增 Tool），File/Edit/View/Help 的可见命令扩到官方常用项。
- Edit 新增 Delete/Select All/Unselect All/Arrange ×4/Group/Ungroup/Close ×4/Find。
- File 新增 New Window/Close Project/Save/Save All/Publish Settings/Import。
- Tool 接 Create ScrollBar/Bitmap Font/MovieClip/Import/Test/Canvas/Publish Settings/Branch/Language。
- Test 不再只 validate，改为打开当前组件的独立运行时预览窗；Stop Test 关闭。
- 旧冒烟脚本里“按固定行号点菜单”的写法改成按标题/命令直接触发，避免菜单增项后误点。

### 5.2 第二批（2026-11-06）：文档操作/对齐工具

- **官方 AlignToolbar 真实可点**：DocumentView 左侧的 `AlignToolbar.xml` 按钮
  （n33..n41/n96/n97）经 `owner` 名映射到命令；不是 HTML 假按钮。
- **Align ×6 / Same Width/Height**：多选按彼此包围盒；只选一个时按容器组件
  （与官方文档一致）。组按一个单元移动，成员同步位移。
- **Uniform Row/Column spacing / Grid layout**：打开官方 `CustomArrangePanel.xml`
  （均匀行距 / 均匀列距 / 表格三页），预填当前中位间距与列数；`ok` 按钮写回。
  表格用全部选中单元的 `max(w),max(h)` 作单元格，按显示顺序填充。
- **Exchange Position**：正好两个单元交换 xy。
- **Paste In Center / Paste In Place**：Center 把整组剪贴包围盒中心对到组件中心；
  Place 保持原坐标。同组件克隆时用第二批 `set xy`，两次写入合并成一条撤销记录。
- **Replace Element**：同类型 image/component 用 `set` 改 `src/fileName/pkg`，几何属性原样；
  跨类型用 `struct remove + add`，保留公共几何/外观属性并把 `new_id` 固定回原 id。
- **Show In Library**：按 `src` 或 loader 的 `ui://` 解析包 id/资源 id，切到 Library、
  选中并滚动到树行（`Stage.scrollListTo`）。
- **Convert To Component**：`/api/create-component` 建新组件，`struct add` 写入选中内容，
  原位置替换成组件实例；Undo 恢复原元件（新组件资源保留）。
- **Convert To Bitmap**：`Stage.captureRect` 从当前文档画布截取选中包围盒 → `/api/import`
  生成图片资源 → 原位置换成 image 元件；Undo 恢复原元件（图片资源保留）。
- **Select Reversed**：根级选择取反。
- 右键菜单：交换位置/替换元件/转组件/转位图/在库中显示。

**边界（已知）**：

- 对齐/排列按 XML 的 `xy`/`size` 计算，不做旋转后的 AABB；旋转元件请先复位再对齐。
- 组的“相同宽/高”缩放未接（会明确提示），避免只改组节点尺寸而成员不变。
- 跨类型替换不保留子节点（Button 的 title/icon 扩展、relation/gear 等）。
- 转组件只复制元素属性，不复制子节点/关系；转换前请先确认元件没有需要保留的
  relation/gear/Button 扩展。
- 转位图截取的是画布像素，包围盒内其它重叠元件会一起进图；不处理旋转/半透明合成
  之外的特殊渲染。
- Show In Library / Locate Current Document 会自动展开折叠父级并滚动；资源被分组/过滤隐藏时先回到 All Packages（2026-11-06 第三批）。

### 5.3 第三批（2026-11-06）：Library 右键菜单与包级操作

- **真实右键菜单**：官方 LibraryView 画布 `contextmenu` → `hitAt` 行 → 菜单层；
  资源/文件夹/包三类菜单项不同，全部走真实后端或剪贴板。
- **Create Folder**：`POST /api/resource/folder` 在包目录下 `create_dir_all`；FGUI 不把
  文件夹写进 package.xml，因此 `/api/resources` 新增 `folders`（递归扫描磁盘目录），
  Library 树把资源路径与磁盘目录取并集，空文件夹以 `name (0)` 显示。
- **Set Exported/Not**：`POST /api/resource/exported` 改 package.xml 资源的
  `exported` 属性（取消时删除该属性），其余属性/行尾保持。
- **Update Resource**：`POST /api/resource/replace` 覆盖资源实体文件，保留 id/name/path；
  支持服务器源路径或浏览器 base64 上传；扩展名必须一致，组件替换后先解析
  `<component>`，失败恢复旧文件。
- **Copy URL/Name**：URL 用官方 `ui://<packageId><resourceId>`；剪贴板失败时仍记录
  `__reaShell.clipboardText`（冒烟可核验）。
- **Reveal in Explorer**：`POST /api/reveal` 解析资源/文件夹/包路径并做工程根目录
  约束，Windows 用 `explorer /select,`；`dry_run=true` 只返回路径不启动进程。
- **Package Settings**：`GET /api/package` / `POST /api/package/settings` 读写
  package.xml 根节点 `jpegQuality` / `compressPNG`（留空/继承即删除属性）。
- **Remove Package**：`POST /api/package/remove` 先扫描其它包组件里的
  `ui://<pkgId|dir>` 与 `pkg="<pkgId>"`；有引用拒绝删除，无引用才移除
  `assets/<pkg>`。分支目录 `assets_<branch>/<pkg>` 只提示、不随主干删除。
- **Locate Current Document**：`Stage.expandTreeTo(index)` 展开折叠祖先 + 滚动/选中；
  Library 顶部 `btnLocate` 与右键菜单都接同一函数；被分组/过滤隐藏时先回到
  All Packages。
- **Favorites / Groups**：项目内 `settings/Library.json`
  `{favorites:[{package,id}], groups:[{name,packages}], activeGroup}`；左栏新增官方
  `Builder/FavoritesView.xml` 页签，双击打开、可移除收藏；Library 顶部官方 ComboBox
  读取分组并在树里按组过滤；Edit Groups 模态可增删组、勾选包。
- 验收：`node scripts/shell_library_menu_smoke.mjs`（36 项：菜单/Copy URL/导出切换/
  空目录/替换文件/定位/收藏/分组/包设置/删除保护/Reveal dry-run）。

**边界（已知）**：

- 空文件夹只存在于磁盘；不会写 `<folder>` 节点。复制/移动整个工程时需保留目录。
- Remove Package 不可撤销；跨包引用只做静态 `ui://` / `pkg=` 扫描，不解析代码侧
  `UIPackage.AddPackage` 之类运行时引用；分支副本需单独处理。
- Package Settings 的 `jpegQuality`/`compressPNG` 是 FGUI 包级属性，但当前发布器仍用
  `settings/Publish.json` 的全局图集/压缩参数，尚未按包覆盖。
- Update Resource 只替换字节，不重新推断 SVG 的 package.xml `width/height`；
  图片解码合法性交给后续使用方。
- Reveal 依赖本机桌面会话；无头/远程环境只能 `dry_run`。
- Favorites 目前只收藏资源叶（组件/图片/动画等），不含包或文件夹；分组只过滤 Library 树，
  不改变 package.xml 或发布结果。

### 5.4 第四批（2026-11-07）：专用属性面板主字段

- **面板控件名 → XML 属性显式映射**（`apps/viewer/src/editor/typePanels.ts`）：
  - Graph：`type/lineSize/lineColor/fillColor/sides/startAngle`；面板 `cornerRadius`
    实际写 `<graph corner>`（渲染/发布都读 `corner`）。
  - List：`layout/overflow/renderOrder/selectionMode/align/vAlign/treeView/lineGap/
    colGap/margin/apexIndex/defaultItem/lineItemCount`；面板 `columnGap` 写 `colGap`，
    `childrenRenderOrder` 写 `renderOrder`，`repeatX/Y` 合并写 `lineItemCount`（flow_hz
    取 repeatX、flow_vt 取 repeatY）。
  - Group：`name/xy/size/visible/advanced/layout/lineGap/colGap/excludeInvisibles/
    autoSizeDisabled/mainGridIndex`；`hasMainGrid` 以 `mainGridIndex >= 0` 表达。
  - Loader：`url/fill/shrinkOnly/autoSize/align/vAlign/frame/playing/color/fillMethod/
    fillOrigin/fillClockwise/fillAmount`。
  - Com：`size/restrictSize/pivot/anchor/initName/overflow/margin/opaque/
    bgColorEnabled/bgColor`；min/max 四格合并为 `restrictSize="minW,maxW,minH,maxH"`。
  - MovieClip：`frame/playing/color/brightness`。
  - Text/Image：补 `font/color/autoSize/clearOnPublish` 与 `fillMethod/fillOrigin/
    fillClockwise/color`。
- **交互**：输入框“应用类型属性”批量写回；下拉（官方 ComboBox）、复选、单选、
  颜色即时写盘。颜色用原生 `input[type=color]` 覆盖官方 `ColorInputWithPreset`，
  保留原 `#AARRGGBB` alpha；下拉/单选同时驱动面板根控制器页（shape/layout/advanced/
  c1/align/vAlign），依赖字段随官方 gearDisplay 显示。
- **默认值省略**：选中默认项（如 List `column`、Group `none`、Graph 无类型、
  Loader `fill=none`、Text autoSize 自动）会删除属性，保持官方 XML 的省略习惯。
- **重载预填**：面板 Stage 首次 `rendered` 后预填；高面板（List/Com 等）被 Stage
  缩放到 300px 内时，用 `Stage.toClientAt` 换算点击/颜色框位置，不再按组件像素硬点。
- **顺带修复**：面板切换时旧 comboTitle 覆盖遇到无扩展宿主会抛
  `Cannot read properties of null (reading 'attrs')`；`FontSizeInput` 等复合输入
  和 Loader/MovieClip 的零尺寸 `frame` 宿主取不到真实输入值。前者已加空扩展保护，
  后者让 `findInput` 支持宿主子树、`inputOwnerAt` 接受零尺寸宿主。
- 验收：`node scripts/shell_type_panels_smoke.mjs`（Graph/List/Group/Loader/
  MovieClip/Com/Text/Image 共 44 项；含“改值→写盘→重新选中预填仍在”和 Group
  advanced 关闭后的原文检查）。

**边界（已知）**：

- Graph 的 `pointIndex/pointX/pointY/distance/shapeLocked/polygonEdit/resetAll` 未接；
  多边形点编辑仍要在“更多属性”里改 `points`。
- List 的 `selectionController/pageController` 是 `ControllerInput`，未接下拉；
  `layoutEdit/scrollEdit/treeOption/editItems` 对话框按钮未接。
- Com 的 `mask/hitTestSource`（ChildObjectInput）、`reversedMask`、`extentionId`、
  `fitSize` 未接；Com 面板当前编辑的是选中的组件实例元素，不是组件定义根。
- 查看器不重排 Group 的 hz/vt 布局、不绘制 image/loader 的 fillMethod/Origin/Amount；
  这些字段已写进 XML，发布/运行时由 FGUI 消费。
- MovieClip/Loader 的 `color/brightness` 只写盘，当前查看器画布未套用颜色滤镜。
- Group 的 `name` 只改元素 `name` 属性，不追改按名字引用的 relation/gear `target`。
- Text 的 `font` 走 `FontInput` 内嵌 `ResourceInput`；当前 UI 工程没有字体资源，
  冒烟未覆盖真实字体选择。

## 6. 下一步优先级

1. **补专用面板剩余交互**：Graph 多边形点编辑、List 控制器下拉、Com mask/hitTest/
   extention；再做图片/字体编辑与“大文本编辑”。
2. **包级导入导出 / 最近工程 / 退出**：File 菜单剩余项。
3. **网格/标尺/面板显隐**：View 菜单剩余项。
4. **MovieClip 帧编辑**：当前仍是预览/播放，不是 `.jta` 帧级编辑器。
5. **Library 剩余项**：Open with Default、Paste All、文件夹重命名/删除、分支包副本联动。
