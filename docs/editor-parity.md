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
| Edit | Paste In Center/Place、Replace Element、Show In Library、Convert To Component/Bitmap、Align*、Same Width/Height、Grid layout、Uniform spacing、Exchange Position、Select Reversed | ❌ | 文档操作/对齐工具的主要剩余缺口 |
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
| 新建/复制文件夹、Set Exported/Not、Update Resource、Copy URL/Name、Reveal in Explorer、Open with Default | ❌ | 资源右键菜单剩余项；部分需要新后端 |
| Package Settings / Remove Package / Favorites / Paste All / Groups | ❌ | 包级操作与收藏/分组未做 |
| Branch：Tree/New Branch/切换/重命名/删除 | ✅/◐ | 新建/重命名/删除目录已接；分支切换/合并策略仍靠发布参数 |

## 3. 文档与编辑

| 功能 | 状态 | 说明 |
|---|---|---|
| 多页签、拖动排序、关闭、浮动/停靠、浮窗内继续编辑 | ✅ | `docs/STATUS.md` P4.30；浮窗与停靠态共用编辑/Inspector |
| 选中/框选/多选/拖拽/吸附/方向键微移/resize/结构增删改/撤销重做 | ✅ | P2 能力 + 命令层 |
| 控制器页、关系/齿轮、成组/解组、时间轴关键帧、MovieClip 预览 | ✅/◐ | 控制器/关系/齿轮/时间轴已编辑；MovieClip 仍是预览，不是帧编辑器 |
| 专用属性面板 | ◐ | Text/Image 字段已绑定；Graph/List/Com/Group/Loader/MovieClip 仅预填部分字段 |
| 图片编辑/字体编辑/大文本编辑/替换元素/转组件/转位图 | ❌ | 官方对应 ImageEditDialog/FontEditDialog 等未接 |
| 网格/标尺/参考线/对齐工具 | ❌ | 查看器有吸附线，无网格/标尺/对齐工具栏 |

## 4. 工程/发布/预览

| 功能 | 状态 | 说明 |
|---|---|---|
| Project Settings 全页签（Basic/Common/Quick/Adaptation/Branch/i18n/CustomProperties） | ✅ | 官方 ProjectSettingsDialog |
| Publish Settings（输出/格式/图集/分支） | ✅ | `settings/Publish.json` |
| 真实发布 Basic/Builder 字节一致 | ✅ | `docs/STATUS.md` |
| Publish Desc Only / 代码生成 | ❌ | 发布参数可写，desc-only/代码生成未接 |
| Test（运行时预览） | ◐ | 2026-11-06 改为打开独立 `runtime=1` 预览窗；不是官方 TestView 的完整运行时 |
| PreviewData 数据源、ComboBox/List 注入 | ✅ | `settings/PreviewData.json` + `window.__reaRuntime` |

## 5. 本轮已补（2026-11-06）

- 顶层菜单从 4 个补到 5 个（新增 Tool），File/Edit/View/Help 的可见命令扩到官方常用项。
- Edit 新增 Delete/Select All/Unselect All/Arrange ×4/Group/Ungroup/Close ×4/Find。
- File 新增 New Window/Close Project/Save/Save All/Publish Settings/Import。
- Tool 接 Create ScrollBar/Bitmap Font/MovieClip/Import/Test/Canvas/Publish Settings/Branch/Language。
- Test 不再只 validate，改为打开当前组件的独立运行时预览窗；Stop Test 关闭。
- 旧冒烟脚本里“按固定行号点菜单”的写法改成按标题/命令直接触发，避免菜单增项后误点。

## 6. 下一步优先级

1. **对齐工具/文档操作**：Align ×6、Same Width/Height、Grid layout、Uniform spacing、Exchange、Paste In Place/Center、Replace Element。
2. **Library 右键菜单**：Folder/Exported/Update/Copy URL/Reveal/Remove Package/Groups/Favorites。
3. **专用属性面板字段补全**：Graph/List/Com/Group/Loader/MovieClip。
4. **包级导入导出 / 最近工程 / 退出**：File 菜单剩余项。
5. **网格/标尺/面板显隐**：View 菜单剩余项。
