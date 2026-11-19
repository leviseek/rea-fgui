# 编辑器功能对齐表（vs FairyGUI Editor）

> 2026-11-08 · 目的：把「rea 官方壳」与 FairyGUI Editor 的**可见功能**逐项对齐，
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
| File | Open Recent / Revert File / Import Package / Export Package / Import Standard Package | ✅/◐ | 2026-11-08 批次；Open Recent 动态二级菜单 + `settings/Recent.json`；Revert File 重载当前文档并清撤销栈；包级导入导出为整包 ZIP；Import Standard Package 复用同一 `.fairypackage` 流程（rea 不分发内置皮肤目录） |
| File | Close Window / Quit | ◐ | 浏览器壳只能请求 `window.close()`；主标签页被拒绝时给出明确边界提示，不冒充清页签/退出进程 |
| Edit | Undo / Redo / Cut / Copy / Paste / Preferences | ✅ | 命令层 + 剪贴板 + 文档撤销栈 |
| Edit | Delete / Select All / Unselect All / Arrange Top/Up/Down/Bottom / Group / Ungroup / Close Document/Others/Right/All / Find | ✅ | 2026-11-06 补齐；Arrange 用 `struct move` 重排根级 |
| Edit | Paste In Center/Place、Replace Element、Show In Library、Convert To Component/Bitmap、Align*、Same Width/Height、Grid layout、Uniform spacing、Exchange Position、Select Reversed | ✅ | 2026-11-06 第二批接入真实写盘命令；对齐按钮同时接到官方 DocumentView 的 AlignToolbar（n33..n41/n96/n97）。边界见 §6 |
| View | Zoom In/Out/Reset / Quick Find / Preview Components / AI Console / Preview Data / Settings JSON | ✅/◐ | Quick Find 打开 Library 过滤；Preview Components 打开 Builder/StartScene |
| View | Toggle grid / Toggle snap to grid / 面板显隐 / 大文本编辑 | ✅/◐ | 2026-11-08 补齐：文档画布网格与网格吸附（官方 `CanvasSettingsPanel` 的 showGrid/snapToGrid/gridSize）、Library/Favorites/Search/Console/Inspector/Timeline 显隐与 Reset Layout、官方 TextArea `textEdit` → `TextInputDialog.xml` 大文本编辑。富文本工具按钮/预览未接（§5.6） |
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
| Open with Default / Paste All / 文件夹重命名/删除 | ✅ | 2026-11-08 第十一批：`/api/open`（系统默认程序；`dry_run` 只解析路径）、`/api/resource/paste`（Copy → Paste All，可跨包、重名自动 `_copy`、失败按快照回滚）、`/api/resource/folder/rename`（改 `path` 前缀，资源 id 不变）、`/api/resource/folder/delete`（静态引用保护 + `dry_run` 预览；有引用需确认 `force`）；见 §5.11 |
| 复制文件夹（duplicate folder） | ✅ | 2026-11-08 第十二批：`/api/resource/folder/duplicate`（整目录递归复制到 `<名>_copy`，空目录也复制；每个资源分配新 id、`path` 前缀改写；失败按快照恢复 `package.xml` 并删掉新目录）；§5.12 |
| Branch：Tree/New Branch/切换/重命名/删除 | ✅/◐ | 新建/重命名/删除目录、包的 `Create Branch...`、分支副本清单（§5.17）、分支切换与分支内编辑（§5.18）已接；合并回主干 / 官方“直接打开主干组件仍显示主干”的语义未做，分支发布仍走发布参数 |

## 3. 文档与编辑

| 功能 | 状态 | 说明 |
|---|---|---|
| 多页签、拖动排序、关闭、浮动/停靠、浮窗内继续编辑 | ✅ | `docs/STATUS.md` P4.30；浮窗与停靠态共用编辑/Inspector |
| 选中/框选/多选/拖拽/吸附/方向键微移/resize/结构增删改/撤销重做 | ✅ | P2 能力 + 命令层 |
| 属性面板可直接输入 | ✅ | 2026-11-08 第十五批：检查器顶部新增 `.shell-quick`（真实 `<input>`）：组件根尺寸、元件名称/XY/宽高/旋转/透明度/缩放/可见·可触摸·变灰，全部走命令层写入（可撤销）；另有元件下拉，画布点不中也能选中。画布版官方 `basicProps`/类型面板仍只渲染不接输入（§5.13） |
| 控制器页、关系/齿轮、成组/解组、时间轴关键帧、MovieClip 帧编辑 | ✅/◐ | 控制器/关系/齿轮/时间轴已编辑；MovieClip 预览保留，另有 `.jta` 帧编辑器（增删/重排/替换图片/保存/撤销），Sprite 表导入与图片序列导出未接（§5.7） |
| 专用属性面板 | ✅/◐ | Text/Image/Graph/List/Group/Loader/MovieClip/Com 主字段已绑定并可写回；Graph 多边形点编辑、List 控制器下拉与滚动条资源已接（§5.8/§5.9）；Com 的 mask/hitTestSource/reversedMask/fitSize/extentionId 改到「组件属性」对话框写组件定义根（§5.12），Com `scrollEdit` 写组件根的 `vtScrollBarRes`/`hzScrollBarRes`（§5.15） |
| 图片编辑/字体编辑/大文本编辑/替换元素/转组件/转位图 | ✅/◐ | 大文本编辑已接（官方 TextArea `textEdit` → `TextInputDialog.xml`，2026-11-08）；替换元件/转组件/转位图已接（2026-11-06 第二批）；**图片编辑（九宫格/平铺）已接**：Library 右键 Image Editor…、类型面板“图片编辑…”，四条虚线可拖、右侧实时看九宫格拉伸，写 `scale`/`scale9grid` 并做越界校验（§5.14）；**位图字体编辑已接**：Library 字体右键 Edit Font…/双击，官方 `FontEditDialog.xml` 字形表（字符/偏移/占位）、字号/行高/默认占位/resizable/colored、UIBuilder 与 BMFont 两种 `.fnt`（§5.16）；TTF 字体信息对话框未接 |
| 网格/标尺/参考线/对齐工具 | ✅/◐ | 网格显示 + 网格吸附已接（View 菜单 + 官方 CanvasSettingsPanel，2026-11-08）；标尺/参考线仍未接；对齐/等宽高/均匀行距/列距/表格排列已接（官方 AlignToolbar + CustomArrangePanel） |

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

- Graph 的 `pointIndex/pointX/pointY/distance/shapeLocked/polygonEdit/resetAll`
  已在 2026-11-08 第八批接真实命令（见 §5.8）；不再需要在“更多属性”里手改 `points`。
- List 的 `selectionController/pageController` 已在第九批接真实下拉（§5.9），
  `scrollEdit` 写 `scrollBarRes`，`layoutEdit/treeOption/editItems` 已在第十批补齐
  （§5.10）；Com 的 `scrollEdit` 已在 §5.15 接上（写组件根，不是 list 的合写形式）。
- Com 的 `mask/hitTestSource`（ChildObjectInput）、`reversedMask`、`extentionId`、
  `fitSize` 见 2026-11-08 第十二批（§5.12）：它们是组件定义根属性，改在「组件属性」
  对话框里，不占用实例类型面板；`scrollEdit` 见 §5.15。
- 查看器不重排 Group 的 hz/vt 布局、不绘制 image/loader 的 fillMethod/Origin/Amount；
  这些字段已写进 XML，发布/运行时由 FGUI 消费。
- MovieClip/Loader 的 `color/brightness` 只写盘，当前查看器画布未套用颜色滤镜。
- Group 的 `name` 只改元素 `name` 属性，不追改按名字引用的 relation/gear `target`。
- Text 的 `font` 走 `FontInput` 内嵌 `ResourceInput`；当前 UI 工程没有字体资源，
  冒烟未覆盖真实字体选择。

### 5.5 第五批（2026-11-08）：File 剩余项与 `.fairypackage`

- **菜单落点**：官方把 Import/Export Package 放在 Assets/Tool 菜单，Close Window/Quit 在
  File/Help；rea 本轮按“File 剩余项”把它们收进 File，复用官方对话框与同一套后端命令。
- **官方语义取证**：`MainView` 的 File 菜单由代码添加（`strings2.xml` text432 `Open Recent`、
  text475 `Revert File`、text226 `Close Window`、text83 `Quit`）；Open Recent 是二级菜单，
  官方 `RecentItem.xml`（600×30，title/path/delete）和 `MenuBar.xml` 证实这一点。
  官方 `ImportPackageDialog.xml`（432×507）默认“导入到新包”，可切“导入位置”；
  `ExportPackageDialog.xml`（432×453）列出资源/依赖后导出。FairyGUI 的 `.fairypackage`
  是 ZIP（根目录 `package.xml` + 资源文件；psd2fgui 源码用 `archiver('zip')` 生成同名文件），
  不是目录或二进制发布包。
- **Open Recent**：官方 File 菜单项点击后打开动态二级菜单；rea 用官方 `Basic/PopupMenu.xml`
  打开 Recent 子菜单，条目来自工程 `settings/Recent.json`（走 `/api/settings`）与浏览器
  localStorage 合并，当前工程置顶，最多 20 条。打开前用 `/api/info` 校验路径/包并复用
  Open Project 的选包/选组件逻辑；失效路径返回错误而不是静默删除。`Clear Recent` 同时清
  工程镜像与 localStorage。
- **Revert File**：重新请求 `/api/component`，保留仍存在的选中项，清空当前文档 undo/redo
  与动效草稿；无文档时返回 `{reverted:false, reason:'no-document'}` 并写状态栏；有未应用
  的属性/动效草稿时先确认。验收里先成组制造一条撤销记录（`undoBefore=1`），Revert 后
  `undoAfter=0`。
- **Close Window / Quit**：官方关闭编辑器窗口/进程；浏览器壳只能请求 `window.close()`。
  `requestWindowClose(kind, dryRun)` 返回 `{closed:false, reason:'浏览器...'}`，菜单调用
  会真实尝试关闭并提示边界；不执行“清空页签/假装退出”。冒烟用 dryRun 验证语义。
- **Import Package**：官方 `ImportPackageDialog.xml`；可拖入/选择 `.fairypackage`，也可填
  服务器路径读取。预览列出 `package.xml` 与资源清单、缺失文件；OK 调
  `POST /api/package/import`。支持两种模式：
  - `new`：校验包名、生成新包；包 id 冲突时生成新 id 并改写包内 `ui://<旧 id>`；
  - `existing`：目标包 + 包内路径；为每个资源生成新 id 并改写 `src`/`ui://`，
    写入目标 `package.xml`，同名资源/文件在写盘前拒绝。
- **Export Package**：官方 `ExportPackageDialog.xml` 列表选择包，OK 调
  `POST /api/package/export`，把 `assets/<包>/` 全部文件打成 `.fairypackage` ZIP（默认
  `out/<包>.fairypackage`，输出路径必须在工程目录内）；勾选/多资源子集暂未接。
- **Import Standard Package**：官方是“导入内置资源包”（BlueSkin 等）；rea 不分发这些
  内置皮肤，因此复用 `.fairypackage` 导入对话框并在提示里明确说明，不伪造内置列表。
- **后端**：`crates/fgui-model/src/packagebundle.rs` + `zip`；ZIP 条目拒绝绝对路径/`..`/
  盘符；清单缺失文件写盘前拒绝；新包/已有包都先落临时状态，失败清理已写文件；
  `cargo test -p fgui-model --test packagebundle` 3 项（导出→导入新包、导入已有包并
  改写 `src`、zip-slip）。
- 验收：`node scripts/shell_file_menu_smoke.mjs` —— 真实 File 菜单 → Open Recent 二级菜单、
  Clear Recent、Revert 清撤销栈、Import 新包 + 已有包、Export ZIP、Close/Quit dry-run、
  最终 `validate.errors=0`；`shell_window_smoke` 的固定 y 坐标改为按 “Project Settings”
  标题命中，避免 File 菜单增项后误点。

**边界（已知）**：

- 导出只支持整包；官方可勾选资源/文件夹并自动带依赖，rea 暂无多选树与依赖闭包。
- 导入已有包把资源文件扁平放到目标路径，不复制原文件夹层级；同名冲突直接拒绝。
- 新包 id 冲突只改写包内 `ui://<旧包 id>` 与 `pkg="旧 id"`；外部包对旧 id 的引用不会更新。
- 已有包会为资源分配新 id，因此外部包/代码里硬编码的旧资源 id 不会跟随。
- Import Standard Package 没有内置皮肤目录；必须由用户提供 `.fairypackage`。
- Open Recent 的工程设置是当前工程镜像；跨工程即时列表靠 localStorage，清理浏览器存储会丢。
- Close Window/Quit 无法结束浏览器进程；Revert File 不可撤销（撤销栈已清空）。

### 5.6 第六批（2026-11-08）：View 网格 / 面板显隐 / 大文本编辑

- **官方证据**：`strings2.xml` 的 `text471 Toggle show grid`、`text472 Toggle snap to grid`；
  官方 `MainMenu.__beforeViewMenuPopup` 每次打开 View 菜单时按 `ViewManager.viewIds` 动态
  生成面板显隐项，最后加 `Reset Layout`（`text89`，官方文案为 “Revert Factory Settings”）。
  `CanvasSettingsPanel.xml` 暴露 `showGrid` / `gridSize`（默认 30）/ `snapToGrid` /
  `gridColor`；官方 `TextArea.OnClickEditText` 打开 `TextInputDialog.xml`（871×453，含
  `Input/TextArea.xml` 大文本框与 OK/Cancel）。
- **网格**：`Stage` 新增 `showGrid` / `snapToGrid` / `gridSize` / `gridColor` 四个 prop；
  网格画在 overlay canvas（先画网格，再画选中框/参考线），`?flat=1` 抓图不画，287 门禁
  不受影响。Shell 的文档 Stage/浮动 Stage 接 `show-grid` 等 prop；官方 MainView 壳不接；
  独立查看器支持 `?viewer=1&grid=1&snapGrid=1&gridSize=30`（默认关闭）。
- **吸附**：开启 `snapToGrid` 后拖拽按并集左上角取最近 `gridSize` 倍数；resize 只吸附被拖
  的边（e/w/n/s）；Alt 临时关闭；网格吸附与对齐参考线互斥（开启后不再画参考线），多选
  resize 不吸附。网格大小/亮度存 workspace `localStorage`（按工程 key），不写工程文件。
- **面板显隐**：View 菜单补 `Library` / `Favorites` / `Search` / `Console` / `Inspector` /
  `Timeline`，菜单标题带 `✓` 状态；Library 四页共用一个左栏，切页时显示左栏并切换 tab。
  面板用 `v-show` 而不是 `v-if`，隐藏再显示不会丢 Library 树（779 行）和类型面板预填；
  `Reset Layout` 恢复左栏/右栏/时间轴、左栏 tab 与 Library 宽度（280）。
- **Canvas Settings 面板**：`CanvasSettingsPanel.xml` 原先是只读；现在 `showGrid` /
  `snapToGrid` 复选点击即时切换，`gridSize` / `gridColor` 数字输入在失焦/回车时写回
  workspace；重新打开面板会按当前状态预填。
- **大文本编辑**：TextPropsPanel 的 `text` 是官方 `Input/TextArea.xml`，其 `textEdit`
  图标（`showEditButton=1`）命中后由 `Stage` 发 `edit-text`（不再打开行内单行输入）。
  Shell 打开官方 `TextInputDialog.xml`，自动预填并聚焦 `input`；Stage 的 TextArea 实例
  改用多行 `<textarea>` 输入层（保留换行）。OK 通过 `/api/commands` 写 `text` 属性并
  记入撤销栈，Cancel 不写盘；文档已切换时拒绝写盘；View → `Big Text Edit...` 是额外的
  菜单入口（官方入口是 TextArea 图标）。
- 验收：`node scripts/shell_view_menu_smoke.mjs`（View 菜单项、真实菜单点击开关网格、
  overlay alpha 0→11691→0、吸附落点 210,30 对 gridSize 取整、面板显隐/Reset、
  大文本 OK/Cancel/Undo、CanvasSettings showGrid/gridSize、最终 validate.errors=0）。

**边界（已知）**：

- 网格/吸附只作用于文档 Stage；`?flat=1` 不画网格。网格偏好存 localStorage，不写工程
  `settings/`；换浏览器/清存储会丢。
- 网格吸附与对齐参考线互斥；多选 resize 不吸附；旋转元素的吸附仍按 XML 左上角，不按旋转后 AABB。
- 面板显隐只改 shell 布局，不写工程文件；`Reset Layout` 不重置网格设置。
- 大文本编辑只写纯文本 `text`（可含换行）；官方对话框的粗体/斜体/下划线/颜色/链接/图片/
  字号按钮与右侧富文本预览未接。
- `Quick Find` / `Preview Components` 仍是原来的入口边界（未在本批扩展）。

### 5.7 第七批（2026-11-08）：MovieClip `.jta` 帧编辑

- **官方证据**：`Builder/dialogs/MovieClipEditDialog.xml`（770×506）暴露
  `fps`（24/30/60）、`speed`、`repeatDelay`、`frameDelay`、`swing`、`smoothing`、
  `atlas`、`container`（ImageContainer）、`btnImport`/`btnImport2`（导入图片序列/
  Sprite 表）、`btnExport`、`play`/`currentFrame`/`prevFrame`/`nextFrame`、
  `btnSave`/`btnClose`。`FairyEditor.AniAsset` 有 `smoothing`/`atlas` 资源设置与
  `animation: AniData`；`AniData` 有 `version/boundsRect/fps/speed/repeatDelay/swing/
  frameList/spriteList` 与 `Load/Save/CalculateBoundsRect/ImportImages`。
- **`.jta` 布局**：沿用 `parseJta`：`u16 markLen + "yytou" + i32 version + i8 fps +
  skip3`；`version>=102` 有 `4B 保留 + u16 boundsW/H`；`u8 speed + u8 repeatDelay +
  i8 swing + i16 frameCount`；每帧 `i16 delay,x,y,w,h,textureIndex`；`i16 textureCount`
  + 每纹理 `i32 len + bytes`；`version==101` 尾部另有 `4B 保留 + u16 w/h`。
  `loading.jta`（v102，6 帧/6 JPEG 纹理/21×19）无编辑往返**逐字节相同**。
- **后端**：`crates/fgui-model/src/movieclipedit.rs` 保真解析/写回（不认识的头尾字节
  原样保留），校验 fps/speed/repeatDelay/帧字段 i16 范围、纹理必须是可解码 PNG/JPEG、
  帧引用不越界；`Project::save_movieclip` 走工程锁 + `write_atomic`，`expect` 是
  `/api/movieclip/state` 返回的 FNV 哈希，外部改过则拒绝覆盖。
  `GET /api/movieclip/state` 返回版本/fps/fpsRaw/speed/repeatDelay/swing/bounds/帧表/
  纹理（mime + base64）/hash；`POST /api/movieclip/save` 接收完整帧文档与纹理 base64。
- **前端**：预览窗新增“编辑帧...”按钮，Library 右键新增 `Edit MovieClip...`；独立
  编辑器显示边界内当前帧、缩略帧条、播放/逐帧、fps/speed/repeatDelay/swing/bounds、
  当前帧 delay/xy/宽高；支持复制帧、从 PNG/JPEG 添加图片帧（可多选）、替换当前帧图片、
  删除帧、按钮前移/后移与拖拽重排。所有草稿修改有对话框内撤销/重做（Ctrl+Z/Ctrl+Y），
  关闭时未保存会确认。
- **保存与撤销保存**：保存记录保存前的完整文档快照（最多 20 条）；“撤销保存”把该
  快照重新写入 `.jta`（同样带 `expect`），因此可恢复到保存前字节（冒烟用 SHA1 验证）。
  关闭编辑器后保存历史不保留。
- **验收**：`node scripts/shell_movieclip_edit_smoke.mjs` —— 预览入口、6 帧初始、
  复制/删除、重排与撤销/重做、替换 1×1 PNG、改 fps=30/speed=2/repeatDelay=1/swing、
  frame delay=3、保存后 `/api/movieclip/state` 与 `/api/movieclip` 一致、撤销保存后
  `.jta` SHA1 复原、保存后 Builder 从零发布、`validate.errors=0`。
  `cargo test -p fgui-model --lib movieclipedit` 4 项（逐字节往返、帧/纹理编辑、
  越界引用拒绝、非 `.jta` 拒绝）。

**边界（已知）**：

- 只写 `.jta`；`AniAsset.smoothing`/`atlas` 住在 package.xml，未接。
- 添加图片帧是一图一帧；官方“导入 Sprite 表”与“导出图片序列”未接。
- 替换图片追加新纹理并只改当前帧引用；不清理旧纹理。
- 新增图片只自动扩大 bounds，不自动收缩；负坐标帧不重算 bounds 原点。
- 撤销保存只覆盖当前对话框会话；关闭后不能撤销已写盘保存。
- 预览播放器保留原样（Library 双击仍是预览）；编辑器是额外入口。

### 5.8 第八批（2026-11-08）：Graph 多边形点编辑

- **官方证据**：`Builder/inspectors/GraphPropsPanel.xml`（270×114）暴露
  `type`、`polygonEdit`（IconButton，gearDisplay shape=4,5）、`lineSize/lineColor/
  fillColor/cornerRadius`、`pointIndex`（Text，`vars`）、`distance`（NumericInput）、
  `resetAll`（Button “全部重置”）、`pointX/pointY`（XYInput）、`shapeLocked`
  （Checkbox_as “锁定形状”）、`sides/startAngle`；控制器 `shape`（0 blank / 1 rect /
  2 ellipse / 4 polygon / 5 regular_polygon）与 `verticesEditing`。点字段所在 group n82
  同时挂 `gearDisplay(shape=4,5)` 和 `gearDisplay2(verticesEditing=1)`，因此只在顶点
  编辑模式显示。官方文档（Graph / Edit polygon）说明：拖顶点、点选后改坐标、右键
  Add Vertex/Delete Vertex、Lock Shape 时其他顶点整体平移、正多边形顶点只能沿轴移动、
  双击空白退出；`EditingVerticesBar.xml` 文案为“正在编辑路径，双击空白处可退出”。
- **几何**：新增 `apps/viewer/src/render/polygon.ts`，统一解析/序列化：
  - polygon：`points="x0,y0,x1,y1,..."`（相对元素 `xy` 的局部坐标，最多 4 位小数）；
  - regular：`sides` / `startAngle` / `distances`（每个顶点 0..1 半径倍率）；
    按官方 Unity `RegularPolygonMesh`：半径 `min(w,h)/2`、圆心 `(radius,radius)`、
    角度 `startAngle + i*2π/sides`，线宽向内收（外圈 lineColor、内圈 fillColor）；
  - `distances` 缺省/不足补 1；全 1 时写回删除属性，保持官方省略习惯。
- **画布**：`Stage` 在 scene 快照里附带每个 graph 的局部矩阵和顶点；`drawEditorOverlay`
  画顶点连线与手柄（当前点橙色）。进入编辑后，顶点手柄优先于 8 向 resize 手柄；
  拖动用逆矩阵换算回局部坐标；`shapeLocked` 时把单点位移加到所有顶点。
  regular 顶点拖动投影到半径方向，只改 `distances[index]`，不改角度。
  双击 polygon/regular graph 进入编辑，双击空白发出退出事件。
- **面板**：Shell 在 `typePanelPages` 里按当前编辑态设置 `verticesEditing=1/0`；
  进入编辑后 `pointIndex` 显示“点N”，`pointX/pointY` 预填/写回 `points` 的当前点，
  `distance` 预填/写回 `distances` 的当前点，`shapeLocked` 只切编辑器瞬态。
  `polygonEdit` 按钮切换编辑；`resetAll` 删除 `distances`（全 1）；`type` 切到
  polygon 时若没有 `points` 自动写元素矩形四角，切到 regular 时自动进入点字段页。
- **增删顶点**：`polygonEdit` 模式下右键画布，顶点上出现 Delete Vertex（≥3 点），
  边上出现 Add Vertex（插入该边投影点）；菜单项走 `graphAddVertex/graphDeleteVertex`，
  写盘后可撤销。regular 不提供增删（顶点数由 `sides` 决定）。
- **发布**：`crates/fgui-publish/src/xmlcomponent.rs` 的 `parse_graph` 补读
  `distances`，`rawdata` 对 `graph_type=4` 写 `sides/startAngle/distances`；
  新增单测 `xml_graph_regular_distances`。
- **验收**：`node scripts/shell_graph_edit_smoke.mjs` —— polygon 面板预填、进入编辑、
  拖顶点写 `points` + 撤销、pointX/pointY 数值应用、shapeLocked 全员平移、
  右键 Add/Delete Vertex、regular distance 写 `distances`、resetAll 删除、
  拖 regular 顶点改距离 + 撤销、双击空白退出、`validate.errors=0`；
  `cargo test -p fgui-publish --lib xml_graph_regular_distances`。

**边界（已知）**：

- 编辑的是当前组件根级（depth=1）graph；顶点局部坐标变化不重算元素 `xy/size`，
  选中框仍是元素矩形；负坐标/超出 size 的顶点允许。
- `shapeLocked` 不写 XML；进入/退出编辑或切换选中会复位。
- `resetAll` 只删 `distances`（回到全 1），不改 `sides/startAngle`；改 `sides`
  后应用会按新边数补齐/截断 `distances`，不按比例重采样。
- 顶点拖拽支持元素旋转/缩放矩阵，但对齐/吸附仍按 XML `xy`，不做旋转后 AABB。
- 官方 `EditingVerticesBar` 依赖当前工程有 `Builder/EditingVerticesBar.xml`；
  没有该组件时只显示画布手柄，编辑/写盘不受影响。
- Pixi 后端尚未录制 `type=regular` 的 draw op，会回退 Canvas2D；287 语料无 regular，
  不影响设计像素门禁。regular 的发布字节尚未与官方 golden 对照（语料无 regular）。
- 自交多边形的填充沿用 Canvas 非零环绕规则，未复刻官方耳切三角化；普通简单多边形一致。

### 5.9 第九批（2026-11-08）：List 控制器与滚动条设置

- **官方证据**：`ListPropsPanel.xml` 的 `selectionController` / `pageController` 是
  `basic/ControllerInput.xml`（152×20，内部 `DropdownButton`），`scrollEdit` 是
  IconButton（245,110）；`ScrollBarSettingDialog.xml`（319×135）有 `vtScrollBar` /
  `hzScrollBar` 两个 ResourceInput 与确定/取消。XML 里 list 的两个控制器字段是
  controller 名（空表示无），滚动条资源是 `scrollBarRes="vt,hz"`（示例
  `DocumentView` 的 `scrollBarRes=",ui://..."`）。
- **控制器下拉**：Shell 在 List 面板上为 `selectionController`/`pageController` 放一个
  原生 `<select>` 覆盖（位置由 `Stage.toClientAt` 换算，随 inspector 滚动/显隐刷新）；
  选项来自当前组件的 `controllers`，额外保留当前值，空项为“（无）”。变更走
  `/api/commands` 的 `set`：有值写属性，空值删除；写盘后可撤销。
- **滚动条设置**：List 面板 `scrollEdit` 打开官方 `ScrollBarSettingDialog.xml`，预填
  `scrollBarRes` 的 vt/hz 两项；确定时合并为 `vt,hz`（只有 hz 时 `,hz`，只有 vt 时
  `vt`），两项都空则删除 `scrollBarRes`；取消/点外/Escape 不写盘。Stage 每次 render
  都会发 `rendered`，预填只做一次，避免输入中的值被空属性覆盖。
- **验收**：`node scripts/shell_list_controller_smoke.mjs` —— 真实改两个下拉写
  `selectionController="sel"` / `pageController="page"`；打开滚动条对话框、输入 hz 资源、
  确定后 `scrollBarRes=",ui://..."`；重新打开预填、取消保持、逐条撤销回干净 list、
  `validate.errors=0`。

**边界（已知）**：

- 控制器下拉用原生 select 覆盖官方 DropdownButton，不是官方 PopupMenu 的逐像素复刻；
  但写盘/撤销/预填与真实属性一致。
- `scrollEdit` 本批只接 List（`scrollBarRes`）；Com 面板的 `scrollEdit`（组件根/实例
  滚动设置）未接。
- `layoutEdit`/`treeOption`/`editItems` 已在第十批补齐（§5.10）。

### 5.10 第十批（2026-11-08）：List 布局 / 树 / 列表项编辑

- **官方证据**：`Builder/inspectors/popup/ListLayoutPropsPanel.xml`（293×103）的
  `autoResizeItem` / `foldInvisibleItems` / `scrollItemToViewOnClick` 三个 Checkbox；
  `Builder/inspectors/popup/TreeSettingsPanel.xml`（293×83）的 `indent`
  （NumericInput）与 `clickToExpand`（ComboBox：否/单击/双击）；
  `Builder/dialogs/ListItemsEditDialog.xml`（688×500）的标题栏、工具条
  `addItem/insertItem/removeItem/moveUp/moveDown`、`clearOnPublish`、
  save/apply/cancel 与 665×374 的 `list`；`Builder/dialogs/ListItemsEdit_item.xml`
  （650×21）的 `url/title/icon/name/level` 五列与 `index` 列。XML 侧 canonical
  `autoItemSize`（alias `autoResizeItem`）默认随布局：单列/单行 true，
  flow/pagination false；`foldInvisibleItems` 默认 false，
  `scrollItemToViewOnClick` 默认 true；`indent` 默认 15，`clickToExpand` 为 0/1/2。
  `<item>` 可写 `url/title/icon/name/level/selectedTitle/selectedIcon/controllers/isFolder`，
  `clearOnPublish` 是 list 属性（发布时清空静态项）。
- **layoutEdit**：List 面板的 `layoutEdit` 打开官方 `ListLayoutPropsPanel`，三个
  开关即时写盘：
  - `autoResizeItem` → canonical `autoItemSize`；等于当前布局默认值时删除
    `autoItemSize`/`autoResizeItem`，否则写 `autoItemSize="true|false"` 并清掉旧别名；
  - `foldInvisibleItems` → true 时写 `"true"`，false 删除；
  - `scrollItemToViewOnClick` → false 时写 `"false"`，true 删除。
  读回时兼容 `autoItemSize` / `autoResizeItem`，并严格按 XML 默认值预填。
- **treeOption**：只在 `treeView="true"` 时显示/可用（官方 `c1` 控制器 page 1）。
  打开官方 `TreeSettingsPanel`；`indent` 输入框回车/失焦写 `indent`（0–200，默认 15），
  ComboBox 选择写 `clickToExpand`（0 否 / 1 单击 / 2 双击）；两项都即时写盘。
- **editItems**：打开官方 `ListItemsEditDialog` 壳，列表区叠一层与官方列位置一致的
  HTML 输入层（官方列位置来自 `ListItemsEdit_item.xml`：url 29–191、title 196–322、
  icon 327–498、name 502–603、level 608–648）。工具条操作只改草稿：
  `addItem` 追加，`insertItem` 插到当前项之前，`removeItem` 删除当前项，
  `moveUp/moveDown` 交换相邻项；行输入写 url/title/icon/name/level；
  `clearOnPublish` 复选框切 list 属性。
  - `apply`：把结构差异（insert/remove/move）、字段差异（set）与
    `clearOnPublish` 合并成一批 `list_item` + `set` 命令，一次写入、一条撤销记录；
  - `save`：同样写入并关闭；`cancel` 丢弃未应用的草稿，但不回滚已经 Apply 的结果；
  - 打开期间文档或选中列表变化时拒绝写盘；非法 `ui://` 仍由工程校验整批回滚。
- **后端命令**：新增 `crates/fgui-model/src/listedit.rs` 的 `list_item` 命令：
  `insert | remove | move | set | restore`，目标为 `<list>`/`<tree>` 的
  `<item>` 直接子级，下标 0 起；不依赖 `<item>` 没有的 id。结构编辑沿用组件的
  缩进/行尾风格，支持自闭合 `<list .../>` 展开与撤销回原字节；`set` 只改给定属性
  并保留未暴露的 item 子节点/属性。逆命令与其它命令一样进入 journal，可逐条撤销。
- **发布器**：`crates/fgui-publish/src/xmlcomponent.rs` 的 `parse_list` 在
  `clearOnPublish="true"` 时不再输出静态 `<item>`（与 `autoClearItems` 同口径）。
- **验收**：`node scripts/shell_list_items_smoke.mjs` —— 官方 `ListPropsPanel` 的
  `layoutEdit/treeOption/editItems` 入口、layout 三个开关写盘/预填、treeView 后
  `indent=22` + `clickToExpand=2` 预填、列表项工具条增/插/移/删、行字段与
  `clearOnPublish`、Apply 保持打开、Save 关闭、Cancel 不写盘、逐条撤销回种子字节、
  `validate.errors=0`。`cargo test -p fgui-model --test list_items` 3 项；
  `cargo test -p fgui-publish --lib xml_list_clear_on_publish_drops_items` 1 项。

**边界（已知）**：

- 两个小面板是居中模态承载官方组件，不是官方贴按钮弹出的 popover；字段变更即时写盘，
  没有额外的 OK/Cancel；`treeOption` 只在 `treeView=true` 时开放。
- `editItems` 的行输入是自建 HTML 层（列位置按官方 item 组件），不是官方
  `ListItemInput` / `ListItemResourceInput` 的逐像素复刻；对话框壳、工具条、复选框与
  底部按钮仍是官方组件。
- 行字段只暴露 url/title/icon/name/level；已有项的 `selectedTitle`/`selectedIcon`/
  `controllers`/`isFolder`/`<property>` 在 `set` 时原样保留，新增项不写这些字段。
- `add` 追加到末尾、`insert` 插到当前项之前；`moveUp/moveDown` 只交换相邻项。
  删除全部项会留下 `<list ...></list>`（不自闭合）；撤销 add 可恢复自闭合原样。
- 一次 Apply/Save 的所有 List 项变更是一条撤销记录；Apply 后再 Cancel 不会回滚已写内容。
- 发布器 `clearOnPublish` 没有单独的官方字节 golden，以官方字段语义与本地校验为准；
  `autoClearItems` 既有行为不变。

### 5.11 第十一批（2026-11-08）：Library 文件夹操作 / Paste All / Open with Default

- **官方入口**：§2 表里此前的 ❌ 组——`Open with Default`（资源右键）、`Paste All`
  （文件夹/包/资源右键）、`Rename Folder...` / `Delete Folder...`（文件夹右键）。
  菜单文案沿用 §1 记录的官方英文条目；文件夹改名/删除的具体语义是按 FGUI 工程的
  文件结构**推断**的（`path` 前缀 + 目录），没有单独的官方字节 golden。
- **后端**：
  - `POST /api/resource/folder/rename` → `Project::rename_folder`：目录改名 + 同事务
    重写 `package.xml` 里 `path` 前缀；id 不变所以 `src` 引用不受影响；失败回滚目录名。
  - `POST /api/resource/folder/delete` → `Project::delete_folder(dry_run, force)`：
    先静态扫描全工程组件的 `src="<id>"` / `ui://<包 id><id>` 找引用；`dry_run` 只出清单，
    有引用时拒绝，`force` 才继续；真删先写 `package.xml` 再删文件/目录。
  - `POST /api/resource/paste` → `Project::paste_resources`：剪贴板项复制到目标目录，
    按模板分配新 id、重名 `a.png` → `a_copy.png` → `a_copy2.png`，粘到 `/` 不写 `path`；
    任一项失败按快照恢复 `package.xml` 原字节并删掉已复制的文件。
  - `POST /api/open` → `open_external`：复用 `/api/reveal` 的工程根/`..` 约束，文件交给
    系统默认程序、目录交给资源管理器；`dry_run` 只返回解析后的绝对路径。
- **前端**：资源右键 `Copy` / `Paste All` / `Open with Default`；文件夹右键 `Paste All` /
  `Rename Folder...` / `Delete Folder...`；包右键 `Paste All`。剪贴板是
  `libraryClipboard`（`{package,id,name}`，可跨包），删除先用 `dry_run` 取清单再
  `confirm`，有引用时提示引用会失效。
- **验收**：`cargo test -p fgui-model --lib resourceedit` 新增 3 项（改名改前缀并保留
  其它字节；删除的引用保护/`dry_run`/`force` 与 XML 解析；Paste All 重名改名、子目录、
  失败回滚）。`node scripts/shell_library_folder_smoke.mjs` 25 项检查覆盖真实右键点击，
  但**本轮未在本机执行**（需要先起 `fgui-http` 与无头 Chrome），只做了语法检查。

**边界（已知）**：

- 整文件夹复制未接；`Paste All` 只能把剪贴板里的资源落到目标目录。
- 文件夹改名只动主干 `assets/<包>/`；分支副本目录不跟随。
- 引用扫描是静态文本匹配：运行时 `UIPackage.AddPackage` 之类、以及不同包里同名资源 id
  的误命中都区分不了，因此宁可多报（拒绝删除）。
- `Paste All` 跨包复制组件时不会重写组件内部对源包资源 id 的引用，发布前需人工确认。
- `Open with Default` 需要本机桌面会话；无头/远程环境只能用 `dry_run` 验证路径解析。

### 5.12 第十二批（2026-11-08）：复制文件夹 + 组件定义属性（Com 剩余字段）

面向「第一版与官方完全一致」补两块：§2 最后一个 ❌ 与 §6 第 1 项的 Com 字段。

- **复制文件夹**：`POST /api/resource/folder/duplicate`
  （`Project::duplicate_folder(package, path)`）。
  - 递归复制整个目录（含空目录与子目录）到同级的 `<名>_copy`；已存在则 `<名>_copy2`…
  - 目录下每个资源在 `package.xml` 里保留原属性顺序，只改 `id`（新分配，不撞现有 id）
    与 `path` 前缀；磁盘文件按原相对结构复制，所以子目录里的资源也跟着搬。
  - 事务：任一步失败按快照恢复 `package.xml` 原字节并删掉新目录，不留半成品。
  - 前端：文件夹右键新增 `Duplicate Folder`；成功后刷新 Library 并在状态栏给出新路径。
- **组件属性（Com 剩余字段）**：`mask`、`hitTest`（点击测试子元件）、`reversedMask`、
  `fitSize`、`extentionId` 这五个都是**组件定义根 `<component>` 上的属性**，对所有实例
  生效，不是元件实例属性。因此新增「Component Properties」对话框（实例类型面板的
  「组件属性…」按钮 + Library 组件右键 `Component Properties...`），字段用：
  - `mask` / `hitTest`：下拉选组件定义里的直接子元件 id（可置空）；
  - `reversedMask` / `fitSize`：复选（写 `true`，取消时删除属性）；
  - `extentionId`：文本（空值删除属性）。
  - 写盘复用命令层的 `set`，`element` 传空字符串表示组件根（该语义原本就支持），
    所以进入同一套撤销栈，能逐字节撤销；失败整批回滚。
- **验收**：
  - `cargo test -p fgui-model --lib resourceedit` 新增 `duplicate_folder_copies_tree_with_new_ids`
    （空目录/子目录复制、新 id 不冲突、`_copy2` 递进、包根拒绝）。
  - `cargo test -p fgui-model --test commands` 新增
    `component_root_attrs_roundtrip_and_undo`（五个根属性写盘 → 逆命令撤销回原字节 →
    删除属性路径，XML 仍可解析）。
  - `node scripts/shell_library_folder_smoke.mjs` 扩到 43 项（`Duplicate Folder` 右键、
    新目录/新 id/清理、组件属性打开→写入→清回、`validate.errors=0`），同样**本轮未在
    本机执行**（需先起 `fgui-http` 与无头 Chrome），只做了 `node --check`。

**边界（已知）**：

- 复制文件夹不解析资源内容：组件副本内部引用**同包资源 id** 时仍指向原资源（复制整个
  包才是官方“新 id 全套”的做法），跨包引用同理。
- 官方面板里 mask/hitTestSource 用的是 `ChildObjectInput`（子元件 picker），这里用下拉
  覆盖，选的是显示列表直接子元件的 id，不是逐像素复刻控件。
- `mask`/`reversedMask`/`fitSize` 目前只写进 XML：`rawdata` 发布仍写固定 `mask=-1`，
  查看器也不裁剪，运行时遮罩/自适应由 FGUI 侧消费前需要核对。
- `extentionId` 不会自动挂上扩展子元素（Button/Label 等 `extention` 结构），只写属性。

### 5.13 第十五批（2026-11-08）：属性可直接输入（修“打开组件后改不动”）

用户反馈：编辑器能启动，但打开组件后属性改不了。原因（已确认）：属性区的两个官方面板是
画在 canvas 上的虚拟控件，`basicProps` 没有接指针/键盘事件，点 X/Y/宽高不会出现输入框；
“更多属性”又藏在折叠区且要求先选中元件，“组件属性…”按钮被 `v-if="typePanel"` 挡住。

做法：检查器顶部新增 `.shell-quick`（真实 DOM 输入框，不依赖画布命中）——
组件根尺寸 + 元件名称/XY/宽高/旋转/透明度/缩放/可见·可触摸·变灰，写入仍走命令层
（`set`，可撤销）；另加元件下拉，画布点不中也能选中；Library 右键“组件属性…”会在
需要时自动先打开那个组件。

验收（真实浏览器 + 真实写盘）：新增 `scripts/shell_quick_props_smoke.mjs` **19/19**；
`scripts/shell_library_folder_smoke.mjs` 修好自身三个问题后 **38/38**；
Rust 侧新增 `element_quick_props_write_pair_attrs_and_undo` 覆盖 `xy/size/rotation/
alpha/scale/visible/grayed` 的写入与删除路径。详见 p4-shell §55。

**边界**：画布版官方面板仍不接收输入（要接 Stage 事件映射，未做）；新面板只覆盖常用
几何/可见性字段，类型专有字段仍走类型面板与 JSON 属性编辑。

### 5.14 第十六批（2026-11-08）：图片编辑对话框（九宫格 / 平铺）

官方「图片编辑」改的是**资源**而不是元件：`package.xml` 里 `<image>` 的
`scale="9grid"` + `scale9grid="x,y,w,h"`（平铺是 `scale="tile"`），发布与查看器都从这两个
属性算九宫格。

- **后端**：`Project::set_image_scale(package, key, mode, grid)`（`crates/fgui-model/src/
  resourceedit.rs`）——`normal` 删掉两个属性、`tile` 写 `scale="tile"` 并清 `scale9grid`、
  `9grid` 写两个属性；九宫格必须为正且落在图片像素内（PNG 读 IHDR 的真实宽高，其它格式
  退回 `package.xml` 的 `width`/`height`，都没有就不做范围校验）；非图片资源直接拒绝；
  写入前取工程锁、原子写，`package.xml` 其余字节不变。端点 `POST /api/resource/scale9`
  （body：`project/package/id/mode/scale9grid:"x,y,w,h"`）。
- **资源列表**：`/api/resources` 现在带上 `scale`/`scale9`，前端不再需要额外请求。
- **前端**：`Shell.vue` 新增 Image Editor 对话框（`.shell-image-editor`）——左边图片按 300px
  等比缩放，四条黄色虚线可拖（改动即时换算回像素，左右线改 `x`/`宽`，上下线改 `y`/`高`），
  中间蓝框是中心区、外围半透明是被拉伸的边角；右边是缩放方式下拉（正常/九宫格/平铺）、
  X/Y/宽/高 四个输入框、以及用 CSS `border-image` 画的**拉伸预览**（220×140，改一条线就能
  看到效果）；底部「清除九宫格 / 取消 / 确定」。打开时如果图片还没在 `package.xml` 里记
  尺寸，图片 load 后按真实像素重算一次四等分默认值。
- **入口**：Library 图片右键 `Image Editor...`；选中图片元件时类型面板上的“图片编辑…”
  （从 `src`/`pkg`/`ui://` 反查资源）。保存后刷新资源树 + 重载当前文档，舞台按新的
  `nine` 重画九宫格。
- **验收**：`cargo test -p fgui-model --lib resourceedit::tests::image_scale9_writes_attrs_and_validates`
  （写入/越界拒绝/平铺/清除/非图片拒绝 + `resources_json` 带 `scale`/`scale9`）；
  `cargo test -p fgui-http --bins`（`image_editor_is_wired_to_the_scale9_endpoint`、
  `grid4_parser_rejects_junk`）；`node scripts/shell_image_editor_smoke.mjs` **26/26**
  （脚本自己现造 24×16 PNG 工程，真浏览器 + 真写盘：右键入口、对话框、拖线、写盘、
  `/api/component` 的 `nine` 跟着变、越界拒绝不写盘、平铺、清除、从选中元件打开）。

**边界（已知）**：

- 九宫格越界校验只能拦住有像素尺寸的图片；`.svg` 且 `package.xml` 没写 `width`/`height`
  时不做范围校验（后端会放过）。
- 官方图片编辑对话框是画布控件并带“平铺”预览图；这里用 DOM + CSS `border-image`，
  交互等价但像素级外观不同。没有 9 宫格外的其它图片设置（pivot、duplicatePadding 等）。
- 资源级设置不进文档撤销栈：撤销栈只管元件，改图片后要回退得再打开对话框改回去。

### 5.15 第十七批（2026-11-08）：Com `scrollEdit`（组件根滚动条资源）

官方 Com 面板的 `scrollEdit`（`ComPropsPanel.xml` 的 `n80`，紧邻 `overflow2`）打开
`ScrollBarSettingDialog.xml`。与 List 不同的是：**组件定义根用两个独立属性**
`vtScrollBarRes` / `hzScrollBarRes`（官方 `FComponent.vtScrollBarRes`/`hzScrollBarRes`；
`fgui-publish` 的 `parse_component` 也从根上读这两个），没有 `scrollBarRes="vt,hz"`
的合写形式；合写只属于 `<list>` 元件。

- **前端**（`apps/viewer/src/Shell.vue`）：把 `scrollEdit` 的对话框目标扩成两类：
  - `kind='list'`：原行为，写元件的 `scrollBarRes`（`vt,hz`，仅 hz 时前导逗号）；
  - `kind='component'`：写组件根（`element: ''`）的 `vtScrollBarRes` / `hzScrollBarRes`，
    预填读 `doc.root_attrs`，空值删除属性；两项都没变时不写盘并提示“没有变化”。
  Com 面板命中 `scrollEdit` 时传 `kind='component'`；组件根设置与 `mask`/`fitSize` 等
  同属组件定义，走同一套命令层与撤销栈（可逐字节撤销）。
- **验收**：新增 `node scripts/shell_com_scroll_smoke.mjs` —— 复制官方 UI 工程到临时目录，
  打开 `Builder/ConsoleView.xml`、选中一个组件实例，真实点 Com 面板的 `scrollEdit`；
  输入 `ui://nk9ejx23xual0`（ScrollBar_VT）/ `ui://nk9ejx23xualf`（ScrollBar_HZ）并确定；
  核对 `/api/component` 的 `root_attrs` 与 XML 根标签只有 `vtScrollBarRes`/`hzScrollBarRes`、
  没有 `scrollBarRes`；重新打开预填、取消不写盘、撤销后文件回到原字节、`validate.errors=0`。
  **16/16 通过**。

**边界（已知）**：

- 组件根滚动条资源只写 XML；`overflow`/`scroll`/`scrollBar`/`scrollBarMargin` 等
  ScrollPropsPanel 字段（合并在官方「滚动条设置」外）仍未提供输入，本次只补 `scrollEdit` 的两个资源位。
- 面板仍按“选中 Com 实例”出现，写的是**整份组件定义**的滚动条资源（与官方
  FComponent 口径一致，但与“只改这个实例”的直觉不同）。
- 没有检查 `overflow` 是否为 `scroll`：官方按钮也不置灰，写了资源但 `overflow` 不是
  `scroll` 时运行时不使用。

### 5.16 第十八批（2026-11-08）：位图字体字形表编辑

官方入口：Library 双击字体资源（位图 `.fnt`）或右键 `Edit Font...`；对话框是
`Builder/FontEditDialog.xml`（650×522），行模板 `FontEdit_item.xml` 的列位置：
图片 1–181、字符 184–244、偏移X 245–305、偏移Y 307–367、占位 370–430；
右侧 `imageInfo` + `ImageContainer` 预览；底部 `size`（字体大小）、`xadvance`
（默认占位）、`resizable`（允许动态改变字号）、`colored`（允许动态改变颜色）、
`fontTexture`（纹理集，只读）与删除/保存/应用/取消。

**`.fnt` 两种来源**（都在官方 demo 工程里有实证）：

- **UIBuilder 格式**（编辑器自己创建的字体，每字符一张图片资源）：
  `info creator=UIBuilder` / `common lineHeight=0` /
  `char id=48 img=duef6n xoffset=0 yoffset=0 xadvance=33`；
- **BMFont 格式**（BMFont/ShoeBox 导入，字符在纹理集上）：
  `info face="…" size=32 …` / `common lineHeight=32 base=… scaleW=… …` /
  `page id=0 file="11_0.png"` / `chars count=15` /
  `char id=0 x=… y=… width=… height=… xoffset=… yoffset=… xadvance=… page=0 chnl=15`。

实现（`crates/fgui-model/src/fontedit.rs` + `Shell.vue`）：

- **按行保真解析/写回**：只改 `info`/`common`/`chars`/`char` 里被编辑的属性，
  其它行（注释、`kernings`、未知属性）原样保留；没有修改时输出与输入**逐字节相同**
  （含 CRLF、行尾对齐、BMFont 的列空格）。新增字形插在最后一个 `char` 行之后；
  删除字形删对应行；`chars count` 跟随数量。
- **可编辑字段**：字符（单字符，写回 `char id=` 码位）、偏移 X/Y、占位；
  字体大小 `info size=`；行高 `common lineHeight=`；默认占位 `common xadvance=`；
  `info resizable=` / `info colored=`。数值范围与重复码位在写盘前拒绝；
  UIBuilder 格式还要求 `img=` 是包内真实图片资源。
- **端点**：`GET /api/font/state`（`format`/`face`/`size`/`lineHeight`/`defaultAdvance`/
  `resizable`/`colored`/`atlas`/`atlasImage`/`glyphs` + 文件 `hash`）；
  `POST /api/font/save`（完整字形表 + `expect` 哈希；工程锁 + 原子写）。
  `.fnt` 在读取后又被改过时拒绝覆盖。
- **前端**：官方对话框壳 + 与官方列位置一致的 HTML 行输入层（照 ListItemsEditDialog 的
  做法）；点行选中、右侧预览图（UIBuilder 用 `img=`，BMFont 用 `page file=` 对应的
  图片资源）、`imageInfo` 显示图片名/纹理集；`Apply` 不关窗、`Save` 写盘后关窗、
  `Cancel` 丢弃草稿；`deleteChar` 删当前行。
  因为浏览器壳的模态层会挡住 Library，额外加了一个“选择图片资源… + 添加字符”的下拉
  （官方是直接从 Library 拖图；拖拽入口也接了，模态外可用时同样能加行）。

**验收**：`cargo test -p fgui-model --lib fontedit` 6 项（UIBuilder/BMFont 逐字节往返、
改字号/行高/默认占位/开关/字形、删字符并改 `chars count`、保留未知行、CRLF）；
新增 `node scripts/shell_font_editor_smoke.mjs`（真实浏览器 + 真写盘）**24/24 通过**：
Library 右键/对话框/行数/预览、图片下拉加行、加/删字符、Apply 不关窗、
字号 50/行高 48/默认占位 30/resizable/colored、A 与 B 行写对、C 删除、关闭后重开
仍是 50（未应用的 64 没写盘）、`.fnt` 文本格式、BMFont 打开/行高写盘/其它行保留、
`validate.errors=0`。

**边界（已知）**：

- `info size=` / `resizable=` / `colored=` 与 `common xadvance=` 的**落位是从新版本
  `.fnt` 样例（`info size=50 colored=true`）与 FGUI 字段推断的**，没有官方写盘 golden；
  读写自洽、官方解析器可接受，但跨版本编辑器是否逐字节一致未证。
- 只接位图 `.fnt`；TTF 字体信息对话框（`TTFFontInfoDialog.xml`：系列/采样字号/渲染方式/
  SDFAA/斜体/粗体）未接，双击 `.ttf` 只给提示。
- BMFont 格式可以有字符度量编辑，但新增字形只写 `x=0 y=0 width=0 height=0`，不会往
  纹理集里画图；UIBuilder 新增行必须有 `img=`。
- 资源级写入不进文档撤销栈；回退要重新打开字体编辑器改回去。
- 对话框是居中模态，Library 拖拽被遮住；用下拉入口代替（拖拽代码保留，非模态时可
  用）。
- 预览只显示单张字形图片或 BMFont 纹理集，不合成整段文本。

### 5.17 第十九批（2026-11-08）：包的分支副本（Create Branch）

官方流程（`https://fairygui.com/docs/editor/branch/`）：项目设置里建分支 →
主工具栏切到分支 → 资源库右键包「创建分支」。分支目录 `assets_<branch>` 初始为空；
给包建分支后得到 `assets_<branch>/<包>/package_branch.xml`，**只放与主干有差别的内容**，
不复制主干资源。空文件的骨架取自 OpenFairyGUI `ProjectWriter._renderBranchDescriptionXml`：

```xml
<?xml version="1.0" encoding="utf-8"?>
<branchDescription>
  <resources>
  </resources>
</branchDescription>
```

- **后端**（`crates/fgui-model/src/branchedit.rs`）：
  - `Project::create_package_branch(branch, package, dry_run)`：校验分支目录已存在、
    包存在、目标 `package_branch.xml` 不存在；创建 `<branch>/<pkg>/`，原子写空骨架；
    失败时如果目录是这次新建的则清掉。`dry_run` 只报告。
  - `Project::list_package_branches(package)`：扫描所有 `assets_*`，返回
    `branch/package/dir/file/resources`（`resources` 是 `branchDescription > resources`
    的直接子资源数）。
  - 端点：`GET /api/branch/package?project&package`、`POST /api/branch/package`
    （`project/branch/package/dry_run`）。
- **前端**：Library 包右键 `Create Branch...` 打开对话框：
  - 下拉列出已有分支（已建副本的标“（已存在）”并禁用）；
  - “或新建分支名”输入：创建时先 `POST /api/branches` 建目录，再建分支包；
  - 对话框下半部列出该包已有的分支副本（分支/资源数/文件路径）；
  - 重复创建在本地先拒绝，后端也拒绝；成功后留在对话框可继续建其它分支。
- **验收**：
  - `cargo test -p fgui-model --lib branchedit` 中分支包相关 4 项（当前共 7 项；
    含空骨架/清单 + 分支或包缺失/`dry_run` 不写盘）。
  - 新增 `node scripts/shell_branch_package_smoke.mjs`（真实浏览器 + 真写盘）
    **12/12 通过**：包右键入口、对话框、已有分支 dev、空骨架字节、重复拒绝、
    新分支名同时建目录+包、清单 dev/qa、关闭、`validate.errors=0`。

**边界（已知）**：

- 本批只做“建分支包 + 列清单”；**分支切换与分支内编辑**见 §5.18。
- 不复制主干资源（官方分支只放差异；复制会变成全量覆盖）。
- 不提供删除分支包/分支资源；分支目录的删除仍走项目设置（会把整个分支目录删掉）。
- 空 `package_branch.xml` 的字节来自 OpenFairyGUI 的写回格式，未与官方编辑器写盘
  逐字节对照；后续加资源时需要沿用 `branchDescription > resources`。
- 分支包创建是目录/文件级操作，不进文档撤销栈。

### 5.18 第二十批（2026-11-19）：分支切换与分支内编辑

官方分支是主干的**部分替换**：分支包只放与主干有差异的资源，按 **类型 + path + name**
与主干建立弱映射。rea 打开工程时把活跃分支叠成统一视图，而不是另开一套工程：

- **后端**（`crates/fgui-model/src/lib.rs`）：
  - `Project::open_branch(root, Some(branch))` / `open()`；`Package::apply_branch`
    读 `assets_<branch>/<pkg>/package_branch.xml`，按类型+path+name 覆盖主干资源。
  - 被覆盖的资源**继续使用主干 id**（组件里的 `src` 不用改写），分支包里的新 id
    作为别名保留；`ResourceInfo.branch_owned/branch_id/file_override` 记录分支态。
  - 分支视图下 `resource_file`/`load_component`/`asset` 读分支文件；`folders()` 合并
    主干与分支目录；未出现在分支包的资源继续回退主干。
  - `copy_resource_to_branch` 把主干资源实体文件复制到分支，并往
    `package_branch.xml` 写一条带新 5 位 id、保留主干原始属性（含 exported/width/
    scale9grid 等）的资源；`dry_run` 只报告。包还没有分支数据库时自动补空骨架。
  - 分支内 `create_component` 直接写 `assets_<branch>/<pkg>/...` 并登记到
    `package_branch.xml`，主干 `package.xml` 不变。
  - `set_resource_exported` / `set_image_scale` 对分支资源改写分支登记文件；分支资源的
    重命名/移动/删除/复制暂拒（返回明确错误，避免误改主干）。
  - 端点：`GET/POST /api/branch/active`（活跃分支）、`POST /api/branch/resource`
    （Copy to Branch）。活跃分支按工程根路径存在进程内，`GET /api/info` 同时返回
    `branch`/`branches`，`/api/resources` 的资源带 `branchOwned`/`branchId`。
- **前端**：
  - 底栏 `Branch` 选择器（主干 / 各分支）+ `Manage...` 弹窗（切换、新建）；工具栏
    Tool → Branch 也打开同一弹窗。切换会重载主画布、Library 与已打开文档，并清空
    文档撤销栈（避免逆命令写回错误分支）。
  - Library 行带 `branchOwned`；分支内资源右键 `Copy to Branch`（已分支化的不重复）。
  - 分支内打开组件读分支文件；保存/结构编辑/撤销全部走分支路径。新建组件在分支里
    自动建分支包并只写分支。Stage 的图片/嵌套组件/资源映射缓存键带 branch，资源 URL
    带 `branch` 查询参数，切分支不会吃旧图。
- **验收**：
  - `cargo test -p fgui-model --lib branchedit` **7 项**（叠加/别名/分支目录、复制字节、
    dry-run 等）、`projectedit` **3 项**（分支内新建组件不碰主干）。
  - `cargo test -p fgui-http --bins` **10 项**（含 `branch_switch_is_wired...`）。
  - 新增 `node scripts/shell_branch_switch_smoke.mjs`（复制官方 UI、真实浏览器 + 真写盘）
    **16/16 通过**：选择器、切 dev、Library `branchOwned`、打开分支文件、分支内写入、
    切回主干重载、主干字节不变、Copy to Branch、管理弹窗、`validate.errors=0`。

**边界（已知）**：

- rea 的统一视图在分支下**直接打开主干组件会显示分支覆盖版**；官方文档里的
  “直接打开主干组件仍显示主干内容”语义没有复刻（我们优先让分支所见即所得）。
- 分支资源暂不支持重命名/移动/删除/复制到其它路径；删除分支仍走项目设置（整目录删）。
- 分支里新建的图片/字体/Spine 等资源不会自动复制依赖文件（如 atlas/纹理）；组件与
  普通图片已覆盖，复杂资源后续补。
- 分支切换是进程内状态，多标签页同时切不同分支会互相覆盖；分支发布仍需显式传
  `branch`/`branch_mode`，不会自动取当前活跃分支。
- 分支包外部编辑产生的未知属性在编辑器视图里只解析常用字段（导出/尺寸/九宫格等），
  发布器仍按自己的 `branch.rs` 解析。

## 6. 下一步优先级

1. **分支后续**：合并回主干；发布时自动带入活跃分支；分支资源的重命名/删除与复杂
   资源依赖复制。分支切换与分支内编辑已完成（§5.18）。
2. **Library 剩余项**：Open with Default 之后的“编辑器内联预览”。
   复制文件夹 / Paste All / 文件夹重命名 / 文件夹删除已补齐（§5.11/§5.12）；
   分支包创建已补齐（§5.17）。
3. **MovieClip 帧编辑后续**：Sprite 表导入、图片序列导出、`smoothing`/`atlas` 资源设置。
4. **字体后续**：TTF 字体信息对话框（`TTFFontInfoDialog.xml`）、BMFont 导入/导出
   与纹理集重排；位图字形表编辑已补齐（§5.16）。
5. **网格后续**：标尺/参考线；官方富文本工具按钮与右侧预览。
