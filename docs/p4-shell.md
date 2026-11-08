# P4.0 官方 MainView 壳

> 目标：先把官方编辑器 UI 的**外壳**跑起来，形成“官方 UI → 命令总线 → Rust Kernel”的闭环，
> 再逐层补齐 runtime UI 与编辑器功能；不是把 287 张设计图拼成静态海报。

## 1. 入口

`apps/viewer/src/main.ts` 按 `?shell=official` 切换到 `apps/viewer/src/Shell.vue`：

```text
/?shell=official&project=D:/ai-work/fgui-agent/FairyGUI-Editor/ui&package=Builder&component=MainView.xml
```

Shell 不显示当前 Vue 侧栏，只渲染官方 `Builder/MainView`（1200×800），并强制
`scale=1&runtime=1&bg=383838`；官方 UI 的 `menu/start` 控制器、toolbar、StartScene、
DocContainer 等按设计态/运行时页渲染。

## 2. P4.0 验收

`node scripts/shell_smoke.mjs`：

- 画布 **1200×800**；
- 与官方运行时 MainView 参考图 `refs/runtime/ref/Builder__MainView.png`：
  **82px / 0.0085%**（过 0.5%）；
- `window.__reaShell.dispatch('validate')` 可用；
- 模拟点击 Toolbar 保存按钮（坐标 316,35）落到 **`toolbar.save`**；
- 冒烟输出 `ready/last/hit/diffPixels/ratio`。

## 3. 命令总线

`window.__reaShell` 暴露：

```text
dispatch(name, payload?)   // validate / info / open / save / saveAll / publish / test / toolbar.*
lastCommand
lastHit
hits
```

已接：

- `validate` / `info` → 现有 HTTP API；
- `toolbar.save/saveAll/publish/test/import/newPackage/...` → 命令事件（目前 stub，等 P4.2 接真实编辑/发布）；
- **P4.1 nested UI hit**：Stage 的 `hit` 事件给出 `raw`（如 FlatIconButton 的 icon）
  和最近的 `depth=1` 组件 `owner`（如 `tbSave`）；Shell 按 `owner.name` 映射命令，
  **不再使用坐标硬编码热点**；
- Ctrl+S / F9 / F5 快捷键。

`node scripts/shell_smoke.mjs` 当前断言：点击保存 → `owner=tbSave`、`raw=icon`、
命令 `toolbar.save`。

MenuBar 仍是官方 `list`，运行时 item 需要 P4.1 的 List/事件层；当前只保证壳的视觉与总线骨架。

## 4. P4.2 MenuBar runtime list

- `MenuBar` 的 `list` 由 Shell 在 Stage ready 后注入官方顶层菜单名：
  `File / Edit / View / Help`（来源：编辑器 `StreamingAssets/Locales/en/strings2.xml`）；
- 菜单项通过 Stage 的 list runtime 实例化 `Basic/MenuBarItem`，实测 4 项出现在 y=1、
  x=10/59/108/160；
- 点击 File 命中 `title` → `menu.file`，`__reaShell.lastMenu` 记录 label/command；
- 命令目前只进总线（PopupMenu 展开留给 P4.3）。

加上菜单后，MainView 与 TestView 官方运行时参考图差异为 **608px / 0.063%**
（TestView 不填充编辑器菜单，真实编辑器有菜单；仍远低于 0.5%）。

## 5. P4.3 PopupMenu

- 点击 MenuBar `File` 打开官方 `Basic/PopupMenu.xml`（200×60）的第二个 take：
  Shell 用独立 `Stage`（`:transparent="true"`）渲染 popup，并注入
  `New Project / Open Project... / Save`；
- 点击第一项命中 `Basic/PopupMenuItem.xml` 的 title，按 y 行映射到
  `menu.file.newProject`，随后关闭 popup；
- Stage 新增 `transparent` prop：popup 不铺背景，主 MainView 仍 #383838；
- 验证：`node scripts/shell_smoke.mjs` 现在断言
  `menu.file` → popup 打开 → `menu.file.newProject` → popup 关闭 → `toolbar.save`；
- MainView 主截图仍是 **608px / 0.063%**（TestView ref 不含菜单/popup）。

## 6. P4.4 Window/Dialog：About

- Help → About 打开官方 `Builder/dialogs/AboutDialog.xml`（494×351），用透明 Stage 叠加在
  `.shell-modal` 遮罩上；
- 关闭按钮（坐标 392,310 / 按钮实例）与 `Escape` 均可关闭；
- `node scripts/shell_smoke.mjs` 现在巡检：
  File popup → `menu.file.newProject`；Help popup → About 打开/关闭；Toolbar → `toolbar.save`；
- 主 MainView 主截图仍 **608px / 0.063%**（TestView ref 不含菜单/popup/modal）。

## 7. P4.5 真实 Publish 命令

- Toolbar Publish / File → Publish 不再走 stub：Shell 调 `POST /api/publish`；
- 在 `C:/Temp/fgui-baseline2` 上用官方 UI 壳发布 Basic：
  `bytes=52516`、`from_scratch=true`，输出
  `_rea-shell-publish/Basic.bytes`，与官方 Basic 字节数一致；
- `scripts/shell_publish_smoke.mjs` 覆盖并在 finally 清理临时输出；
- 这是 P4 的第一个完整闭环：官方 MainView UI → command bus → Rust publish。

## 8. P4.6 List 运行时滚动

- `Stage` 增加列表滚动：内容超出可视区时可滚轮滚动（纵向/横向），裁剪仍在
  列表 margin 内框；滚轮只作用于指针命中的那个 List；
- PopupMenu 通过 `:list-scroll="true"` 强制列表可滚（官方设计态 200×60 只放
  3 项，运行时菜单需要滚动）；
- 点中滚动后的项：`__reaListScroll()` 暴露偏移，`Shell` 用它把 raw.y 映射回
  菜单索引，而不是固定 `(raw.y-1)/22`；
- `scripts/shell_scroll_smoke.mjs`：
  File → 滚轮（偏移 **44**）→ 点 Publish → 真实发布 **52516 B**，弹出层关闭；
- 主 MainView 截图仍 **608px / 0.063%**。

## 9. P4.7 TextInput 焦点 + PreferencesDialog

- Stage 对 `Basic/Input/TextInput.xml` 的命中打开 HTML 输入层（位置/尺寸跟随 zoom）；
  输入写回 `textInputValues` 并重绘 TextInput 的 title；
- 失焦 / Escape 关闭输入层；
- Edit → Preferences 打开官方 `PreferencesDialog.xml`（587×465）模态；
- `scripts/shell_prefs_smoke.mjs`：
  Edit popup → 滚动 → Preferences；
  点 TextInput（293,149）→ 输入 `Hello` → `__reaTextInputs()` 得到
  `[["n72_oqea","Hello"]]` → Escape 关闭窗口；
- 只做运行时 UI，不回写工程设置。

## 10. P4.8 GTree 展开/折叠

- Stage 的 treeView 列表按 `level` 建立父子关系，维护每个列表的折叠集合；
- 折叠父项后整棵子树不绘制；展开恢复；
- 点击树项时给场景项标注 `listKey/listIndex`，由 `toggleTreeItem` 翻转折叠；
- 用官方 `Builder/LibraryView.xml`（`Basic/EditableTreeItem.xml`）验证：
  注入 Root/ChildA/ChildB/Grand（0/1/1/2），点击根节点 **4 行 → 1 行**，
  再点 **恢复 4 行**；`scripts/tree_smoke.mjs`；
- Tree 控件本身已在运行时可用，但还没有接进 Shell 的 Library 面板。

## 11. P4.9 ProjectSettingsDialog + 真实 Undo

- File → Project Settings 打开官方 `ProjectSettingsDialog.xml`（600×500）模态；
- Edit → Undo / `menu.edit.undo` 调 `POST /api/undo`，不再走 stub；
- `scripts/shell_settings_smoke.mjs` 复制一份临时工程：
  `undo=false`（无历史）→ File 滚动 → Project Settings（600）→ Escape 关闭；
  副本在 finally 清理，不触碰正式工程与基线。

## 12. P4.10 LibraryView 左侧面板

- `?shell=official&library=1` 时加载官方 `Builder/LibraryView.xml`，放在 Shell 左侧
  300×640 面板；
- Stage 暴露自己的 `canvas.__scene`，避免多 Stage 时 `window.__reaScene` 互相覆盖；
- Shell 通过 `Stage.setListItems('treeView', ...)` 注入演示树
  Assets / Basic / Builder / Images（0/1/1/2）；
- `scripts/shell_library_smoke.mjs`：树 4 行 → 点根 1 行 → 再点 4 行；
- 默认 `?shell=official` 不显示 Library，MainView 主截图仍 608px。

## 13. P4.11 真实 Library 树

- Shell 调 `/api/resources`（当前工程 746 个资源），按包 → 目录聚合为
  `Basic` / `Builder` 两棵真实目录树，共 33 行；
- 目录标题带资源计数；资源叶暂不展开（下一阶段补）；
- `scripts/shell_library_smoke.mjs`：33 行 → 点 Basic 折叠 14 行 → 再展开 33 行；
- 去掉 P4.10 的演示树。

## 14. P4.12 真实 Redo

- `menu.edit.undo` 保存 `/api/undo` 返回的 `report.inverse`；
- `menu.edit.redo` 用 `/api/commands` 应用 inverse，形成真正的 Undo → Redo；
- 临时副本上 `set Button.title.text=RedoProbe`，undo 后 redo，文件回到
  `text="RedoProbe"`；
- `scripts/shell_redo_smoke.mjs` 覆盖并在 finally 清理。

## 15. P4.13 真实资源叶

- Library 树现在包含真实资源叶：746 个资源 + 包/目录，总计 **779 行**；
- 仍按包 → 目录 → 资源排序；目录标题保留资源计数；
- `scripts/shell_library_smoke.mjs`：779 行 → 点 Basic 折叠 **595 行** → 再展开 **779 行**；
- 面板仍为 300×640，树滚动/折叠复用 P4.8/P4.6 的运行时能力。

## 16. P4.14 资源叶双击打开组件

- Library 资源叶双击（450ms 内同一 listIndex）→ `api.component` 载入官方组件；
- 在 `.shell-doc` 覆盖区显示，带标题与关闭按钮；Escape 关闭；
- `scripts/shell_library_open_smoke.mjs`：真实 Library 树双击 `Basic/Button.xml`，
  打开 **85×25** 的 Button 文档，Escape 后关闭；
- 这是文档打开的最小切片，还不是官方多页签 DocumentView。

## 17. P4.15 多页签文档

- `.shell-doc` 头部改成标签页：双击不同 Library 资源会追加 tab，重复打开只激活已有 tab；
- 关闭 active tab 后自动切到相邻 tab；全部关闭后 `.shell-doc` 消失；
- `scripts/shell_tabs_smoke.mjs`：Button + Checkbox 两个 tab（active Checkbox）→
  关闭 active 剩 Button → 关闭全部 `doc=false`；
- 文档区仍是自定义覆盖层，不是官方 DocumentView 的完整拖拽/停靠。

## 18. P4.16 Reload / Save 语义

- Toolbar Reload → 重新 `api.component` 载入 MainView，并清空文档页签；
- Toolbar Save → 当前查看器没有未落盘的编辑缓冲，改为 `/api/validate` 校验
  （编辑命令本身即时写 XML），返回 `{saved:true, errors:0, total:190}`；
- 快捷键：Ctrl/Cmd+S、Ctrl/Cmd+Z、Ctrl/Cmd+Shift+Z / Y；
- `scripts/shell_commands_smoke.mjs` 覆盖 reload/save 和 1200×800。

## 19. P4.17 Library 选中态

- Library 资源单击只选中，不打开；双击才打开文档；
- Stage 新增 `treeSelected`，给对应树项的 `EditableTreeItem` 注入
  `button,3`（官方 selectedOver 页）；
- `scripts/shell_library_select_smoke.mjs`：
  单击 Button.xml → `selectedLibraryIndex=7`、`doc=false`；
  双击 → 文档打开 85×25；
- 选中态在关闭文档后仍保留。

## 20. P4.18 Library 顶部按钮

- Stage 的 hit 事件带根级组件 `comp`，解决按钮 icon（loader）没有 depth-1 owner 的问题；
- `btnCollapseAll` → 把所有有子节点的树项加入折叠集合：**779 行 → 2 行**（Basic/Builder）；
- `btnRefresh` → 重新 `/api/resources` 构建并 `setListItems`，rows 仍 **779**；
- `scripts/shell_library_toolbar_smoke.mjs` 覆盖。

## 21. P4.19 settings JSON 读写

- 新后端 `GET/POST /api/settings`，白名单：Adaptation / Common / CustomProperties / Publish / i18n；
- Shell 命令 `settings.read` / `settings.write` 走该 API；
- `scripts/shell_settings_json_smoke.mjs` 在临时工程上：
  读 Adaptation（designResolutionX=0）→ 写 777 → 读回 777 → 恢复 0；
- 官方 ProjectSettingsDialog 的字段绑定见 §27（Adaptation/Common 两页）。

## 22. P4.20 Settings JSON 编辑器

- View → Settings JSON... 打开 `.shell-json` 模态（Adaptation）；
- textarea 读写 `/api/settings`，Save 直接写回工程 `settings/Adaptation.json`；
- `scripts/shell_settings_editor_smoke.mjs`：临时工程把 `designResolutionX`
  改成 **888**，Save 后文件确认 888，Escape 关闭；
- 这是通用 JSON 编辑器；官方对话框的 Adaptation/Common 字段绑定见 §27，其余页签仍走 JSON。

## 23. P4.21 Library 过滤

- Ctrl+F 打开 Filter Library 模态，按资源名子串过滤；
- Apply：**779 行 → 59 行**（Button 相关）；Clear 恢复 779；
- 过滤后包/目录按结果重建，空包不显示；
- `scripts/shell_library_filter_smoke.mjs` 覆盖。

## 24. P4.22 Tooltip + 输入控件泛化

- Stage 从场景项的 `tooltips` 属性生成 hover 事件；Shell 用官方
  `Basic/Tooltips/TooltipsWin.xml` 渲染提示（标题换行、宽度按文本测量、右下越界回夹），
  悬停 **450 ms** 后显示，移开/点击即隐藏；
- 输入控件从只认 `Basic/Input/TextInput.xml` 扩展为所有 `input="true"` 文本 +
  `/Input/*.xml` 控件（XYInput / NumericInput / TextArea / ResourceInput 等）；
  输入值挂在**最近的输入控件实例**上（此前挂到文档根，多个输入框会串值）；
- `scripts/shell_tooltip_smoke.mjs`：悬停 `tbSave` 显示「保存(Ctrl+S)」，移开为 `null`。

## 25. P4.23 新建包 / 新建组件

- 后端新增 `POST /api/create-package`、`POST /api/create-component`，模型层
  `Project::create_package` / `create_component` 走同一把工程写锁与原子写；
- `package.xml` 保留原 CRLF/LF 与缩进；新组件生成
  `<component size="W,H">` 模板，可带官方扩展（Button/Label/ComboBox/ProgressBar/Slider/ScrollBar）；
- 官方 `CreatePackageDialog.xml` / `CreateComDialog.xml` 直接作为模态；
  Toolbar 新建包、新建组件、新建标签/按钮/下拉框/进度条/滑动条均接真实命令；
- `scripts/shell_create_smoke.mjs`：临时工程建 `P4Pack` 与 `Builder/P4Com.xml`，
  校验文件、XML 与资源登记。

## 26. P4.24 导入素材

- 后端新增 `POST /api/import`，复用 `fgui-import`；支持服务器本地 `source` 或浏览器
  `data_base64` 上传（临时文件导入后删除）；kind：image/font/sound/movieclip/misc；
- 导入仍走原有的快照 + 新增 error 回滚；文件复制、`package.xml` 登记与组件生成都是
  原子写；
- Shell Import 模态支持选择包/类型、文件选择或源路径、目标名与包内路径；
  Toolbar 导入素材、新建位图字体、新建动画分别打开对应 kind；
- `scripts/shell_import_smoke.mjs`：导入 `Builder//p4/p4icon.svg` 并确认登记。

## 27. P4.25 ProjectSettings 字段绑定

- Stage 运行时支持 List 的 `selectionController`：点击页签第 N 项 → 宿主控制器切到
  `pages[2N]`，并把控制器名/pages 随 hit 事件交给 Shell；
- 官方 `ProjectSettingsDialog.xml` 的页签现在可切换； Adaptation 绑定设计分辨率
  X/Y，Common 绑定字体大小/字体名；`ok`/`apply`/`cancel` 分别写回并关闭/留开；
- 其余页签仍按官方 UI 显示，但不逐个字段绑定（见 §32）；
- `scripts/shell_settings_fields_smoke.mjs`：Adaptation X=888、Common fontSize=14。

## 28. P4.26 窗口管理

- 对话框标题栏可拖动（`.shell-drag`，按对话框记录偏移，打开期间保持）；
- Library 面板右缘可拖宽（220–620 px），文档覆盖区随宽度移动；
- `scripts/shell_window_smoke.mjs`：设置窗拖动 (40,30)，Library 300→380。
- 官方 `CanvasSettingsPanel.xml` 也接成可拖动模态（Toolbar 显示设置）。

## 29. P4.27 AI 命令台

- View → AI Console... 打开 JSON 命令台，直接 `POST /api/commands`；
  支持命令数组或 `{commands, expect, dry_run}`，输出完整 `CommandReport`；
- 这是与 MCP 共用的**命令层**（`fgui-model` 的 set/struct + 逆命令 + 日志），
  不是另起一套编辑 API；面板本身不是 LLM 对话，不执行模型调用；
- `scripts/shell_ai_smoke.mjs`：dry-run 一条 set，`applied=1 / written=false`。

## 30. P4.28 Library → 文档 Drag/Drop + 多 Stage 隔离

- Library 资源拖到已打开文档：拖动阈值 4 px，显示拖影；落点换算成设计坐标后，
  通过 `/api/commands` 的 `struct.add` 写入并重载当前文档；
- 支持 image（写 src/fileName/size）与 component（写 src/fileName）；跨包自动补
  `pkg="<包 id>"`；其他资源类型明确提示暂不支持；
- 同一轮修复多 Stage 的全局句柄冲突：主 Stage / popup Stage / Library Stage 各用
  ref 调 `setListItems` / `listScroll` / `getScene`，MenuBar 命中改用标题文本
  （`File/Edit/View/Help`）而不是 x 坐标区间；`?library=1` 下菜单不再失效；
- `scripts/shell_dragdrop_smoke.mjs`：Button 文档拖入 Checkbox 组件，新元素落盘并重载。

## 31. P4 验收脚本汇总

```bash
node scripts/shell_smoke.mjs                 # P4.0~P4.4
node scripts/shell_publish_smoke.mjs         # P4.5
node scripts/shell_scroll_smoke.mjs          # P4.6
node scripts/shell_prefs_smoke.mjs           # P4.7
node scripts/tree_smoke.mjs                  # P4.8
node scripts/shell_settings_smoke.mjs        # P4.9
node scripts/shell_library_smoke.mjs         # P4.10/P4.11/P4.13
node scripts/shell_redo_smoke.mjs            # P4.12
node scripts/shell_library_open_smoke.mjs    # P4.14
node scripts/shell_tabs_smoke.mjs            # P4.15
node scripts/shell_commands_smoke.mjs        # P4.16
node scripts/shell_library_select_smoke.mjs  # P4.17
node scripts/shell_library_toolbar_smoke.mjs # P4.18
node scripts/shell_settings_json_smoke.mjs   # P4.19
node scripts/shell_settings_editor_smoke.mjs # P4.20
node scripts/shell_library_filter_smoke.mjs  # P4.21
node scripts/shell_tooltip_smoke.mjs         # P4.22
node scripts/shell_create_smoke.mjs          # P4.23
node scripts/shell_import_smoke.mjs          # P4.24
node scripts/shell_settings_fields_smoke.mjs # P4.25
node scripts/shell_window_smoke.mjs          # P4.26
node scripts/shell_ai_smoke.mjs              # P4.27
node scripts/shell_dragdrop_smoke.mjs        # P4.28
node scripts/shell_remaining_smoke.mjs       # P4.29 剩余项（ComboBox/滚动条/剪贴板/控制器/页签）
node scripts/preview_data_smoke.mjs          # P4.30 PreviewData → List/ComboBox 注入
node scripts/shell_layout_smoke.mjs          # §42 文档操作/对齐工具
node scripts/shell_library_menu_smoke.mjs    # §43 Library 右键菜单
node scripts/shell_type_panels_smoke.mjs     # §44 专用属性面板主字段
node scripts/shell_file_menu_smoke.mjs       # §45 File 剩余项 / .fairypackage
node scripts/shell_view_menu_smoke.mjs       # §46 View 网格/面板显隐/大文本编辑
node scripts/shell_movieclip_edit_smoke.mjs  # §47 MovieClip .jta 帧编辑
node scripts/shell_graph_edit_smoke.mjs      # §48 Graph 多边形点编辑
node scripts/shell_list_controller_smoke.mjs # §49 List 控制器/滚动条设置
node scripts/shell_list_items_smoke.mjs      # §50 List 布局/树/列表项
```

## 32. 明确边界（P4 目标内已收口，以下不在本轮）

- Runtime UI：ComboBox 下拉/选择、List/树 ScrollBar 拇指拖动、Tab/Shift+Tab
  输入焦点遍历已补（§40）；List 滚轮滚动、Tree 展开/折叠、TextInput、Drag/Drop、
  Tooltip、Popup/Window/Dialog 已可用。
- 编辑器内核：属性检查器、控制器/关系/动效时间轴编辑、控制器增删改/改页、
  New/Open Project、Cut/Copy/Paste、菜单缩放已补（§40）；DocumentView 页签拖动排序、
  浮动/停靠、浮窗内继续编辑已补（§41）。未实现的命令总线动作返回
  `{unsupported:true,command}`，不再伪装成 stub。
- ProjectSettings 已绑定 Basic/Common/Quick/Adaptation/Branch 列表/i18n/
  CustomProperties；Branch 页已接新建/重命名/删除目录（`POST /api/branches`）。
- AI Console 是命令台，不是聊天/模型调用；MCP 与本面板共用 `fgui-model` 命令层，
  但没有在浏览器里启动 MCP 进程。
- Pixi/渲染/发布/过渡的既有边界见 `docs/STATUS.md` §3，本文不重复。


## 33. 编辑器工作区（官方 UI 面板）

- 文档区不再用自绘 tab/画布：官方 `Builder/DocumentView.xml` 作为框，`tabs` 列表注入
  当前打开文档，`docContainer` 位置叠真实 Stage；点击 tab 切换、关闭按钮/Inspector × 关闭。
- 右侧 Inspector 使用官方 `Builder/HierarchyView.xml`、`inspectors/BasicPropsPanel.xml`；
  层级点击选中、双击进入子组件；BasicPropsPanel 绑定 x/y/width/height/alpha/rotation
  以及可见/变灰/不可触摸复选框；未覆盖的属性保留在「更多属性」通用表。
- 文档下方使用官方 `timeline/TimelineView.xml`，`nameList` 注入 transition 名称，
  点击播放；transition 的 time/type/target/value/duration 仍在 Inspector 表格编辑，
  保存走 `POST /api/transitions`（整体重建 `<transition>`，保留 displayList）。
- 布局：Library 从 `y=54`（工具栏下）起，文档从 DocumentView 的 `docContainer`
  (37,61,672,619) 起，不再覆盖顶部菜单/工具栏；文档框按 0.9 缩放以容纳右侧 Inspector。
- `scripts/shell_editor_smoke.mjs` 验收：官方 tabs、HierarchyView、BasicPropsPanel、
  TimelineView 均存在；BasicProps 改 X=20 写回；层级选 title、改 text、拖拽、增删撤销；
  MainView transition time 0→7 保存。


## 34. 专用属性面板注册表

- 选中元素按 `kind` 加载官方面板：text→`TextPropsPanel`、image→`ImagePropsPanel`、
  graph→`GraphPropsPanel`、component→`ComPropsPanel`、list→`ListPropsPanel`、
  group→`GroupPropsPanel`、loader→`LoaderPropsPanel`、movieclip→`MovieClipPropsPanel`；
  面板加载失败时保留 BasicPropsPanel + 「更多属性」通用表。
- BasicPropsPanel 始终显示位置/尺寸/透明度/旋转/可见/变灰/不可触摸；
  类型面板在其下方。
- TextPropsPanel 已绑定：text（TextArea）、fontSize、leading、letterSpacing、
  bold/italic/underline/strike/ubb/vars/singleLine 的 button 页、
  align/verticalAlign 控制器页；「应用类型属性」写回。
- ImagePropsPanel 已绑定 brightness、fillAmount、flipHZ/flipVT/fillClockwise；
  Graph/List/Com/Group/Loader/MovieClip 面板已加载并预填同名数值字段，
  其余字段继续按同一注册表补。
- `scripts/shell_editor_smoke.mjs` 新增：官方 TextPropsPanel 存在（270×255）、
  改 text=EditorProbe 写回；BasicPropsPanel 改 X=20 写回；tabs/hierarchy/timeline 同时验收。


## 35. 关系 / 齿轮 / 分组

- Inspector 的「关系/齿轮」区列出选中元件的 relation/gear* 子节点；可改属性、删除；
  下拉添加 relation / gearDisplay / gearXY / gearSize / gearColor / gearLook /
  gearText / gearIcon。
- 写入走 `POST /api/node`（`fgui-model` 的 `Project::edit_node`）：只改指定父元件的
  子节点，保留 displayList 及其它字节；`cargo test -p fgui-model nodeedit` 覆盖
  relation 增改删与 gearDisplay 添加。暂未并入逆命令栈。
- 「成组/解组」走现有命令层：`struct add` 生成 `<group advanced="true">` +
  `set group=<id>` 批量写入，逆命令可撤销；解组清 `group` 并在成员全选时删除 group 节点。
- `scripts/shell_node_smoke.mjs`：Button 的 n5/n6 成组→解组；n5 添加 relation、
  改 target=n6、删除；添加/删除 gearDisplay；全部通过。


## 36. 关键帧时间轴与 MovieClip

- Inspector 新增「关键帧时间轴」：选择 transition，标尺点击/拖动 scrub，
  调用 `Stage.freezeTransition` 定格；「+帧」「删帧」；关键帧拖动改 `time`
  （右缘手柄改 `duration`）；「保存」走 `/api/transitions`。
- 时间轴状态与 Table 编辑共用 `docTransitions`；当前帧按 transition.fps 换算成秒。
- Library 双击 `.jta` 打开 MovieClip 预览：帧图、播放/暂停、前后帧、滑杆、
  0.5×/1×/2×/4×、loop；导入模态已支持 `movieclip` kind。
- 2026-11-08 起预览窗另有“编辑帧...”入口，打开独立 `.jta` 帧编辑器（§47）；
  双击仍是预览，不改变原有播放器行为。
- `scripts/shell_timeline_smoke.mjs` / `scripts/shell_movieclip_smoke.mjs` /
  `scripts/shell_movieclip_edit_smoke.mjs` 覆盖。


## 37. 资源管理 / 发布设置

- Library 底部操作条：重命名、移动、复制、删除；重命名/移动用模态输入，
  删除带确认。后端 `/api/resource/{rename,move,copy,delete}` 同步文件与
  `package.xml`；资源 id 不变，组件里的 `src` 引用继续有效。
- 复制自动生成 `<name>_copy.<ext>`，保留原资源属性（scale9grid 等）。
- 发布设置：Toolbar 发布设置 → 表单（输出路径、扩展名、binaryFormat、
  compressDesc/PNG、JPEG 质量、高清倍数、分支处理、图集 maxSize/paging/
  forceSquare/allowRotation/trimImage/尺寸选项），保存写回 `settings/Publish.json`。
- `scripts/shell_resource_smoke.mjs`、`scripts/shell_publish_settings_smoke.mjs` 覆盖。


## 38. DocumentView ControllerPanel

- 官方 `Builder/controller/ControllerPanel.xml` 覆盖在 DocumentView 的 controllerPanel 位置
  (37,28,672×32)，按当前组件 controllers 注入「控制器名 + 页项」列表。
- 点击页项写 `docPages`，Stage 重绘；Inspector 控制器按钮与官方条同步高亮。
- 资源管理、发布设置见 §37；`controllers` 仍不支持新建/删除/重命名（只切页）。
- `shell_editor_smoke` 覆盖官方条存在与 Button down 页切换。


## 39. 左栏 Search / Console

- 左栏改为 Library / Search / Console 三个官方面板切换（官方 `LibraryView.xml`、
  `SearchView.xml`、`ConsoleView.xml`），保持 283×580 宽。
- Search：keyword 输入 + find；按资源名子串过滤全工程，结果写入官方 list；
  双击结果打开组件/`.jta`；result 文本用 `Stage.setText` 显示结果数。
- Console：`dispatch` 的每条命令、`applyDocCommands`/资源操作的错误进入官方
  `ConsoleView` list；btnClear 清空、btnCopy 复制。
- 边界：Console 只记录编辑器命令/通知，不接游戏运行日志；Search 只按资源名匹配，
  不做全文/引用搜索。
- `scripts/shell_search_console_smoke.mjs` 覆盖。


## 40. P4.29 剩余项收口

- **ComboBox 运行时**：Shell 加载官方 `Basic/ComboBoxPopup.xml`，按实例的
  `<item title>`（或 Stage 注入的选项）实例化下拉列表；选中后由
  `Stage.setComboTitle` 覆盖显示项，并关闭 popup。ProjectSettings 的项目类型
  ComboBox 没有 XML item，用 `Stage.setComboBoxItems` 注入
  Unity/CocosCreator/Egret/Laya/Other；保存时写回 `.fairy` 的 type。
- **ScrollBar 拇指拖动**：Stage 绘制 List/树滚动条时记录轨道/拇指的场景矩形
  （`canvasRect` 走当前 DPR×zoom 变换），pointerdown 命中拇指或轨道后拖动，
  按 `track - grip` 的行程映射到 `scrollOffsets`；Library 779 行树可用。
  轨道仍遵循 `scrollBarFlags` bit2 的隐藏语义。
- **Tab 焦点遍历**：Input/* 控件按场景顺序收集，Tab/Shift+Tab 移动；
  输入层内按 Tab 直接切到下一个输入框，Escape 关闭。
- **缩放**：View → Zoom In/Out/Reset（Ctrl+= / Ctrl+- / Ctrl+0）写 `viewZoom`，
  只作用于文档 Stage（不影响官方 MainView 壳的 1200×800 基线）。
- **Cut/Copy/Paste**：根级元素进剪贴板；同组件粘贴走 `struct clone`（保留子节点与
  extension），跨组件或源元素已删除时走 `struct add`（保留同名属性）。
  Ctrl+C/X/V 与 Edit 菜单共用一套命令。
- **New / Open Project**：官方 `CreateProjectDialog.xml` 收集名称/位置，后端
  `POST /api/create-project` 生成 `.fairy`、5 个 settings、`Package1/Main.xml`；
  Open Project 是路径模态，先 `/api/info` + `/api/resources` 选第一个包/组件再重载。
- **控制器编辑**：`POST /api/controller`（`fgui-model` 的 `edit_controller`）
  支持 add/remove/rename/set；rename 会同步 `controller`/`selectionController`/
  `controllers` 引用。Inspector 控制器条目提供「改名 / 页 / 删除」，底部可新建。
- **ProjectSettings 全页签**：Basic 名称/类型、Common 字体、Quick 三套 scheme、
  Adaptation、Branch 目录清单、i18n、CustomProperties 都有预填/保存；
  Quick 页内容溢出会盖住底部按钮，Shell 在 `.shell-settings` 的 footer 区域
  用 capture 处理「确定/应用/取消」，避免命中被 134px 的 colorScheme 输入框抢走。
- **DocumentView 页签拖动 / 浮动**：Stage 的 hit 事件带 clientX/clientY；Shell 在
  pointerup 时用 `hitAt` 找目标 tab，移动 `docs` 数组实现排序；拖出 DocumentView
  进入浮动窗（可拖动标题栏、停靠回页签；浮窗内仍是同一个文档，选中/拖拽/resize/
  结构编辑/Inspector/保存/撤销全部可用，详见 §41）。
- **项目分支目录**：Branch 页可新建 / 重命名 / 删除 `assets_<branch>` 目录
  （`POST /api/branches`，走工程锁）；新建得到空分支目录，分支包内容仍由
  `package_branch.xml` / 官方编辑器维护。
- **PreviewData 数据源协议**：工程 `settings/PreviewData.json` 按
  `<package>/<component.xml>` 分组，`lists.<name>` 与 `combos.<name>` 注入
  List / ComboBox；View → Preview Data 复用 Settings JSON 编辑器。Shell 在主 Stage
  和文档 Stage 就绪后应用，停止把 MenuBar 的 File/Edit 菜单误注入非 MainView 组件。
  `scripts/preview_data_smoke.mjs` 用 PopupMenu 列表 + ProjectSettings 适配页
  ComboBox 验收。
- **多分支发布命名**：`separate` 的分支 atlas id 改为官方
  `atlas{页+1}{分支序号:02}`（dev=`atlas100`、prod=`atlas101`，原实现误为 `atlas200`）。
  `branch2` fixture（两分支 + 无主干资源）与官方 1143 B 逐字节一致，三张 atlas PNG 0 像素差。
- **Spine / DragonBones 实时播放**：loader3D 的 `playing="true"` 在 runtime 模式下
  按资源时长循环重绘（30fps，Spine 用 AnimationState track、DragonBones 用
  bone 帧时间）；`?spineTime=<ms>` / `?dragonTime=<ms>` 可定格。mesh / deform /
  IK 仍未接，DragonBones 仍是 JSON image display。
- **像素基线工具修正**：`capture_batch` / `page_sweep` 的像素抓图
  URL 显式带 `viewer=1`。默认入口已改成官方 Shell（强制 `runtime=1`），
  不带 viewer 会把运行时 ProgressBar 半格等语义混进设计态参考图。
- 验收：`node scripts/shell_remaining_smoke.mjs`（ComboBox、滚动条、焦点、缩放、
  剪贴板、控制器、页签排序、ProjectSettings 四页）；`node scripts/gate.mjs --full`
  （9 套 / 1146 行，287 复算逐张一致，130 个 Rust 测试，Basic/Builder 字节一致）。


## 41. 浮动文档编辑 / 运行时数据源 / DragonBones 5.5

- **浮动文档编辑**：`undockDoc` 把 activeDoc 指到浮窗本身，浮窗 Stage 使用与停靠态
  相同的 `comp/pages/selected/zoom` 和 `select/marquee/move/resize/enter` 事件；
  主 DocumentView 只隐藏画布、保留页签条，因此其余页签仍可见可切。点浮窗时
  `focusFloating` 把它设为当前文档；点其他页签会先停靠浮窗，避免两个入口同时编辑。
  `scripts/shell_remaining_smoke.mjs` 断言：拖出后 `floatingEditable=true`、浮窗画布存在、
  停靠后页签恢复 2 个。
- **运行时数据源协议**：`window.__reaRuntime.setListItems(name, items)` /
  `setComboBoxItems(name, titles)` / `setComboTitle(name, value)` / `clear()`；
  同时作用于主 Stage 与当前文档 Stage（浮窗也是 docStage）。`__reaShell` 暴露同名方法
  和 `floating/activeDocIndex/floatingEditable`。`settings/PreviewData.json` 继续作
  文件型预置；两者都只改查看器画布，不执行游戏代码。
- **DragonBones 5.5**：`render/dragonBones.ts` 新增 mesh display 的软件三角形光栅器
  （像素中心 + 双线性 + straight-alpha source-over）、FFD/deform 顶点偏移、
  `translateFrame/rotateFrame/scaleFrame` 分时间轴与 `slot.displayFrame` 的
  displayIndex 动画（-1 隐藏）；`frame` 到 duration 时钳到最后一个可播放帧。
  官方对照：`Loader/MeshProbe.xml`（mesh）、`MeshProbeAnim0.xml`（5.5 时间轴）、
  `MeshProbeFfd0.xml`（FFD）**3/3 @0.000% / 0px**（`refs/runtime-dragon-mesh`）。
  fixture 在 `package.xml` 写 mesh 顶点包围盒的 width/height/anchor，并用
  `align="center" vAlign="middle"` 居中；查看器按官方公式先 align（偏移 floor）再
  按 `skeletonAnchor` 平移，避免非 0 anchor 的资源整体偏到左上角、被预览裁掉。素材不入库，注入脚本 `scripts/dragon_mesh_fixture.mjs`；
  IK 约束仍未求值。


## 42. 文档操作 / 对齐工具（2026-11-06 第二批）

- **官方 AlignToolbar**：`Builder/DocumentView.xml` 左侧实例 `alignToolbar` 的按钮
  （`n33..n41/n96/n97`）按 `owner` 名映射到 `menu.edit.*`；命中 icon/text 时
  `uiOwnerAt` 取最近 `depth=1` 组件，所以 owner 是按钮实例而不是工具条本身。
  兜底按 `raw.y - owner.y` 的局部 y 匹配 11 个按钮。
- **命令**：`menu.edit.alignLeft/Center/Right/Top/Middle/Bottom`、
  `sameWidth/sameHeight`、`uniformRow/uniformColumn/gridLayout`、
  `exchange`、`pasteInCenter/pasteInPlace`、`replace`、`showInLibrary`、
  `convertComponent/convertBitmap`、`selectReversed`。
- **对齐语义**（官方文档）：多选按彼此包围盒；单选按容器组件。组按一个单元处理，
  `group` 节点与成员按同一位移写回。
- **CustomArrangePanel**：官方 `Builder/CustomArrangePanel.xml`（165×133，三页
  controller）作为模态；打开时按选中集预填 `lineSpacing/columnSpacing/columnCount`
  （中位间距、`ceil(sqrt(n))` 列），`ok` 按钮提交。首次渲染要等嵌套 NumericInput
  进 scene，`prefillArrange` 会重试。
- **Paste In Center/Place**：Center 取剪贴包围盒中心对齐组件中心；Place 保持原坐标。
  同组件克隆后需要第二次 `set xy`，两次写入合成一条 `DocUndoEntry`。
- **Replace Element**：同类型 image/component 用 `set`；跨类型 `struct remove + add`
  并用 `new_id` 固定回原 id，保留 `xy/size/alpha/...` 公共属性。
- **Convert To Component/Bitmap**：转组件走 `/api/create-component` + `struct add`；
  转位图走 `Stage.captureRect` + `/api/import`。两者都替换原选中内容为实例/图片，
  Undo 恢复原元件（新资源保留）。
- **Show In Library**：`src` 或 loader `ui://` URL → 包 id/资源 id；`Stage.scrollListTo`
  滚动官方 LibraryView 树。
- 验收：`node scripts/shell_layout_smoke.mjs`（27 项：align/right/bottom、same width/height、
  uniform row/column gap、grid、exchange、paste center+undo、show in library、官方
  CustomArrangePanel 点击、replace 同/跨类型+undo、转组件/转位图+undo、官方 AlignToolbar
  点击）。边界见 [editor-parity.md](editor-parity.md) §5.2。

**附带修复（同批）**：`ProjectSettingsDialog` 的预填重试从 12×120ms 提到 80×200ms。
本机冷启动时该对话框首帧约 3s，旧重试会在 scene 出现前耗光，表现为 Basic 页项目名/类型
为空、Quick 页不预填；`shell_remaining_smoke` / `shell_settings_fields_smoke` 已按
scene 就绪轮询，不再依赖固定 sleep。


## 43. Library 右键菜单 / 包级操作（2026-11-06 第三批）

- **右键入口**：`.shell-library` 捕获 `contextmenu`，用 `libraryStage.hitAt(clientX,
  clientY)` 取 `listIndex`；菜单按行类型分资源/文件夹/包三套，选中行同步
  `selectedLibraryIndex`。菜单不再只是占位：每项都落到 HTTP 写盘或剪贴板。
- **Create Folder**：`POST /api/resource/folder`；FGUI 的文件夹就是包目录下的磁盘目录，
  package.xml 不登记空目录。`/api/resources` 增加 `folders`（递归列目录），
  `buildLibraryItems` 把资源路径与磁盘目录取并集，空目录显示 `name (0)`。
  `?filter` 只会保留命中名字或有命中子资源的目录。
- **Set Exported/Not**：`POST /api/resource/exported` 写 package.xml 的
  `exported="true"`，取消时删属性；写后重新解析校验。
- **Update Resource**：`POST /api/resource/replace`；Shell 弹窗同时支持
  “服务器源路径”和浏览器 `<input type=file>`（FileReader → base64）。
  后端保留 id/name/path，要求扩展名一致；组件替换后先解析 `<component>`，
  解析失败恢复旧文件。成功后刷新 Library，若当前文档是被替换组件则 reload。
- **Copy URL/Name**：URL 是官方 `ui://<packageId><resourceId>`（packageId 来自
  `/api/info` 缓存）；`navigator.clipboard` 失败时走 textarea/execCommand，
  并始终记录 `__reaShell.clipboardText`。
- **Reveal in Explorer**：`POST /api/reveal`；资源/文件夹/包三种路径，canonicalize
  后必须位于工程根内。Windows 资源用 `explorer /select,`，文件夹/包直接打开；
  `dry_run` 仅返回路径，冒烟不弹窗。
- **Locate Current Document**：Library 顶部官方 `btnLocate` 和右键菜单共用
  `locateCurrentDocument()`；`Stage.expandTreeTo(index)` 清除目标行所有祖先的
  collapsed 标记，再 `scrollListTo`。若当前分组/过滤把文档藏起来，先回到
  All Packages / 清空过滤。
- **Favorites**：左栏新增官方 `Builder/FavoritesView.xml` 页签；收藏以
  `{package,id}` 存进 `settings/Library.json`，列表按包分组，双击打开、底部
  “移除收藏”。`btnCollapseAll/btnExpandAll` 复用 Stage 树能力。
- **Groups**：Library 顶部官方 ComboBox `group` 注入
  `All Packages` + 分组名；选中后树只显示该组的包。右键 Edit Groups 打开模态：
  新建/删除分组、勾选包、保存写回 `settings/Library.json`。分组只是编辑器视图状态，
  不改 package.xml。
- **Package Settings**：右键包 → 读 `GET /api/package`，改
  `jpegQuality` / `compressPNG` 后 `POST /api/package/settings`。这两个属性写在
  package.xml 根节点；**当前发布器仍用 settings/Publish.json 的全局参数**，文档明确
  标为未消费，避免误以为会改变发布字节。
- **Remove Package**：`POST /api/package/remove` 先 dry-run 扫描其它包组件的
  `ui://<pkgId>` / `ui://<dir>/` / `pkg="<pkgId>"`；有引用直接拒绝并列出组件，
  无引用才 `remove_dir_all`。删除后在 Shell 里关闭该包文档并刷新树；分支目录
  `assets_<branch>/<pkg>` 只提示、不删。没有撤销。
- 验收：`node scripts/shell_library_menu_smoke.mjs` 36 项，覆盖菜单文案、Copy URL、
  导出开关、空文件夹、替换文件、定位展开、收藏移除、分组保存/过滤/ComboBox 切回、
  包设置落盘、空包删除、Basic 删除保护、Reveal dry-run。


## 44. 专用属性面板主字段（2026-11-07 第四批）

- **映射表**：`apps/viewer/src/editor/typePanels.ts` 集中维护官方
  `Builder/inspectors/*PropsPanel.xml` 控件名 → XML 属性。面板名与属性名不一致的
  字段全部显式写死，不再靠“同名属性自动预填”的兜底：
  - `GraphPropsPanel`：`type`（无/矩形/椭圆/多边形/正多边形）、`lineSize`、
    `cornerRadius → corner`、`lineColor`、`fillColor`、`sides`、`startAngle`。
  - `ListPropsPanel`：`layout`、`overflow2 → overflow`、
    `childrenRenderOrder → renderOrder`、`selectionMode`、`align/vAlign`、
    `treeViewEnabled → treeView`、`lineGap`、`columnGap → colGap`、`margin`、
    `apexIndex`、`defaultItem`；`repeatY/repeatX → lineItemCount`（按 layout 取向）。
  - `GroupPropsPanel`：`name`、`x/y → xy`、`width/height → size`、`visible`、
    `advanced`、`layout`、`lineGap`、`columnGap → colGap`、`excludeInvisibles`、
    `autoSizeDisabled`、`hasMainGrid + mainGridIndex`（`>=0` 即勾选）。
  - `LoaderPropsPanel`：`url`、`fill`、`shrinkOnly`、`autoSize`、`align/vAlign`、
    `frame`、`playing`、`color`、`fillMethod`、`fillOrigin`、`fillClockwise`、
    `fillAmount`。
  - `ComPropsPanel`：`width/height → size`、`minWidth/maxWidth/minHeight/maxHeight →
    restrictSize`（顺序 minW,maxW,minH,maxH）、`pivotX/pivotY → pivot`、
    `anchor`、`initName`、`overflow2 → overflow`、`margin`、`opaque`、
    `bgColorEnabled`、`bgColor`。
  - `MovieClipPropsPanel`：`frame`、`playing`、`color`、`brightness`。
  - `TextPropsPanel`/`ImagePropsPanel`：补 `font/color/autoSize/clearOnPublish`、
    `fillMethod/fillOrigin/fillClockwise/color` 等。
- **写回方式**：输入框走“应用类型属性”批量 `set`；下拉/复选/单选/颜色在点击时即时
  `set`，失败仍由命令层整批回滚。默认项（List `column`、Group `none`、Graph 无类型、
  Loader `fill=none`、Text autoSize 自动等）写回时删除属性，保持官方 XML 习惯。
- **控制器联动**：`typePanelPages` 把当前属性换算成面板根控制器页
  （Graph `shape`、Group `advanced/layout`、List `c1`、Text/List/Loader
  `align/verticalAlign`），gearDisplay/gearXY 的依赖字段随官方面板显示。
- **颜色**：官方 `ColorInputWithPreset` 上覆盖原生 `<input type="color">`；预填
  把 `#AARRGGBB` 转 `#RRGGBB`，写回保留原 alpha（缺省补 `ff`）。颜色框是
  `.shell` 的绝对定位子元素，不随 inspector 的 offsetParent 漂移；滚出视口时隐藏。
- **面板就绪**：`Stage` 新增 `rendered` 事件；类型面板首次渲染后预填，慢面板
  （Group/Text 冷启动数秒）不再靠固定重试预算。高面板被 Stage 缩放到 300px 内时，
  用 `Stage.toClientAt` 把组件坐标换算到客户端坐标，点击/颜色框不再按组件像素硬点。
- **顺带修复的真实缺陷**：
  - 面板切换时旧 `comboTitle` 覆盖遇到无扩展宿主会抛
    `Cannot read properties of null (reading 'attrs')`（List→Group 必现）；已加
    空扩展保护。
  - `FontSizeInput` 等复合输入的真实输入在内部 Input；`findInput` 现在会查宿主子树。
  - Loader/MovieClip 的 `frame` 控件实例不写 size，scene 的 w/h 为 0，点击时
    `inputOwnerAt` 取不到宿主；零尺寸宿主改为按绘制顺序认最近的 Input。
  - 面板控件实例常无 size（`bgColorEnabled`、`frame`、颜色框）；自动化点击用
    “第一个有尺寸的子元素”作为可点区域。
  - `shell_library_menu_smoke` 三处时序：导出前等 shell 行状态同步、分组 ComboBox
    已打开时不再点一次（避免把弹层点关）、Locate 前等 `refreshLibrary` 稳定。
  - `shell_smoke` / `shell_create_smoke` 的固定 sleep 改为等待 UI 状态（Help 菜单
    项渲染后再点 About、create 对话框输入/OK 结果）；只改验收脚本，不改产品逻辑。
- 验收：`node scripts/shell_type_panels_smoke.mjs` —— 临时工程新建
  `Builder/TypePanelsProbe.xml`，覆盖 Graph/List/Group/Loader/MovieClip/Com/Text/
  Image 共 44 项；包含改输入框→应用、下拉/复选/颜色即时写盘、重新选中后的预填
  仍在，以及 Group advanced 关闭后的 XML 原文检查。
- 已知边界见 [editor-parity.md](editor-parity.md) §5.4：Com mask/hitTest/extention、
  查看器对 Group 布局与图片 fill 的视觉重排仍未做。Graph 多边形点编辑、List
  控制器下拉/`scrollEdit`、List 布局/树/列表项已在第八/九/十批补齐（§48/§49/§50）。

## 45. File 剩余项与 `.fairypackage`（2026-11-08 第五批）

- **菜单落点**：官方把包级 Import/Export Package 放在 Assets/Tool 菜单；rea 本轮按
  “File 剩余项”把它们收进 File，对话框与后端命令保持官方语义（不伪造新的包格式）。
- **官方菜单语义**：File 菜单由 `MainMenu` 代码添加（`strings2.xml` text432 `Open Recent`、
  text475 `Revert File`、text226 `Close Window`、text83 `Quit`）。Open Recent 是二级菜单
  （官方 `Builder/RecentItem.xml` 600×30，title/path/delete；`MenuBar.xml` 只放顶层 list）。
  `Close Window` 关闭当前编辑器窗口，`Quit` 关闭进程；不是“关文档”。
- **Open Recent**：Shell 的 File 菜单项点击后用官方 `Basic/PopupMenu.xml` 打开 Recent
  二级菜单；条目来自工程 `settings/Recent.json` + 浏览器 localStorage 合并（当前工程置顶，
  最多 20 条），点击后复用 Open Project 的 `/api/info` + `/api/resources` 选包/组件逻辑。
  `Clear Recent` 同时清 `settings/Recent.json` 与 localStorage。
- **Revert File**：当前文档重新请求 `/api/component`，保留仍存在的选中项，清空该文档
  `undo`/`redo` 与动效草稿；无文档时状态栏提示并返回 `{reverted:false,reason:'no-document'}`；
  有未应用草稿时先确认。冒烟先成组产生一条 undo（`undoBefore=1`），Revert 后 `undoAfter=0`。
- **Close Window / Quit**：`requestWindowClose(kind, dryRun)` 只请求 `window.close()`；
  主标签页通常被浏览器拒绝，菜单写状态栏“浏览器只允许脚本关闭由脚本打开的窗口”/
  “浏览器不允许脚本退出进程”。**不清空页签、不假装退出**。冒烟用 dryRun 检查边界语义。
- **Import Package**：官方 `Builder/dialogs/ImportPackageDialog.xml`（432×507，c1 两页：
  “导入到新包”/“导入位置”）。Shell 打开官方对话框；资源包通过文件选择或服务器路径读取，
  `POST /api/package/import?dry_run` 预览清单，OK 再导入：
  - `new`：校验包名，包 id 冲突时生成新 8 位 id，并改写包内 `ui://<旧包 id>`；
  - `existing`：目标包 + 包内路径，为每个资源生成新 5 位 id，改写 `src`/`ui://`，
    追加到目标 `package.xml`；同名资源/文件写盘前拒绝。
- **Export Package**：官方 `ExportPackageDialog.xml`（432×453）；列表点选包，OK 调
  `POST /api/package/export`，整包写成 `.fairypackage` ZIP（`package.xml` + 资源文件），
  默认 `out/<包>.fairypackage`，输出路径限定工程目录内。
- **`.fairypackage` 结构**：官方格式是 ZIP；`package.xml` 在根目录（或唯一顶层目录），
  资源条目按 `path/name` 排列。实现按此读取，兼容 `package.xml` 为根或 `pkg/package.xml`；
  条目路径拒绝绝对路径、`..`、盘符；清单缺失文件在写盘前拒绝。
- **Import Standard Package**：官方入口导入内置皮肤（BlueSkin 等）；rea 不分发这些
  内置包，因此复用 `.fairypackage` 导入对话框并在 footer 明确提示，不伪造内置列表。
- **验收**：`node scripts/shell_file_menu_smoke.mjs`：
  真实 File 菜单 → Open Recent 二级菜单/Clear、Revert 清 undo、Import 新包
  (`PkgImport`) + 已有包 (`Builder/existing_smoke/`)、Export `out/UiExport.fairypackage`、
  Close/Quit dryRun、最终 `validate.errors=0`。
  `cargo test -p fgui-model --test packagebundle` 3 项（导出→新包、已有包 `src` 重映射、
  zip-slip）。`shell_window_smoke` 的固定 y 坐标改为按 “Project Settings” 标题命中，
  避免 File 菜单增项后误点。
- **边界**：导出只能整包（无资源子集/依赖闭包）；已有包导入扁平化文件、冲突拒绝；
  新包 id 冲突不改外部包引用；已有包资源 id 重新分配后外部硬编码 id 不跟随；
  Open Recent 的工程设置只是镜像（跨工程靠 localStorage）；Close/Quit 不能结束浏览器进程；
  Revert 不可撤销。

## 46. View 网格 / 面板显隐 / 大文本编辑（2026-11-08 第六批）

- **官方证据**：`strings2.xml` 的 `text471 Toggle show grid` / `text472 Toggle snap to grid`；
  `MainMenu.__beforeViewMenuPopup` 在每次打开 View 菜单时按 `ViewManager.viewIds` 动态生成
  面板显隐项（`IsViewShowing` 决定勾选），末尾 `Reset Layout`（`text89`，官方英文文案
  “Revert Factory Settings”）。`Builder/CanvasSettingsPanel.xml` 的控件名是
  `showGrid` / `gridSize`（默认 30）/ `snapToGrid` / `gridColor`；
  `Builder/Input/TextArea.xml` 的 `textEdit` 图标（controller `showEditButton=1`）触发官方
  `TextArea.OnClickEditText`，打开 `Builder/dialogs/TextInputDialog.xml`（871×453）。
- **网格**：`Stage` 新增 `showGrid` / `snapToGrid` / `gridSize` / `gridColor` props。
  `render/overlay.ts` 的 `drawEditorOverlay` 先画网格再画选中框/参考线；step 用
  `gridSize × (canvas.width / rootCanvasW)` 换算成设备像素，`?flat=1` 时不画。Shell 只把
  这四个 prop 传给文档 Stage 和浮动文档 Stage，官方 MainView 壳/对话框不接；独立查看器
  可用 `?viewer=1&grid=1&snapGrid=1&gridSize=30` 复现（默认关闭，供抓图/调试）。
- **吸附**：`computeSnap` 在 `snapToGrid` 时按并集左上角取最近网格倍数，返回 `gx/gy=null`
  （不再画对齐参考线）；`updateResize` 只吸附被拖的边（`w/e/n/s`），多选 resize 跳过；
  按住 Alt 仍临时关闭。网格大小/亮度与 showGrid/snapToGrid 一起存 workspace localStorage
  （key `rea.workspace.v1:<project>`），不写工程 `settings/`。
- **面板显隐**：View 菜单新增 `Library` / `Favorites` / `Search` / `Console` / `Inspector` /
  `Timeline`，标题按状态加 `✓ `；左栏四页共用一个容器，切页时显示左栏并 `switchLeftTab`。
  面板用 `v-show` 保留内部 Stage：隐藏再显示后 Library 树仍 779 行、类型面板的预填仍在
  （`watch([inspectorVisible,leftPanelOpen])` 再补一次颜色框/分组 ComboBox 同步）。
  `Reset Layout` 恢复左栏/右栏/时间轴、左栏 tab 与 Library 宽度 280，不重置网格。
- **Canvas Settings 面板**：原先只读打开；现在 `showGrid` / `snapToGrid` 复选点击即时切换，
  `gridSize` / `gridColor` 数字输入的 `input-commit`（失焦/回车）写回 workspace；面板
  `rendered` 后按当前值预填（`setComponentPage` + `setInput`）。
- **大文本编辑**：`Stage` 的 TextArea 实例改用多行 `<textarea>`；`onPointerDown` 命中
  `textEdit` 时不再打开行内输入，改发 `edit-text`。Shell 用官方 `TextInputDialog.xml`
  打开模态，`rendered` 后 `setInput('input', 当前 text)` 并 `focusInputByName('input')`。
  OK 走 `/api/commands` 写 `text` 属性并 `rememberDoc` 进撤销栈；Cancel 不写盘；打开时
  记下文档 key，切换文档后拒绝写盘；`View → Big Text Edit...` 是额外入口（官方入口是
  TextArea 图标）。
- **验收**：`node scripts/shell_view_menu_smoke.mjs` —— 真实 View 菜单项与点击、网格
  overlay alpha 0→11691→0、吸附后 `210,30` 两轴都对 30 取整、Inspector/Timeline/左栏
  显隐与 Reset Layout（Library 恢复 779 行）、TextArea 图标打开大文本（预填/OK/撤销/
  Cancel）、CanvasSettings showGrid/gridSize、最终 `validate.errors=0`；`xmlRestored=true`。
- **边界**：网格/吸附只影响文档 Stage（`?flat=1` 不画）；网格偏好只在 workspace
  localStorage；吸附与参考线互斥、多选 resize 不吸附；面板显隐不写工程；大文本只写
  `text` 纯文本（可含换行），官方富文本工具按钮与右侧预览未接；`Quick Find` /
  `Preview Components` 仍是原入口边界。

## 47. MovieClip `.jta` 帧编辑（2026-11-08 第七批）

- **入口**：MovieClip 预览窗的“编辑帧...”按钮，或 Library 右键 `Edit MovieClip...`；
  Library 双击仍打开预览，不改变原播放器。编辑器是独立模态，和预览播放器共用同一份
  `.jta`，但状态分开。
- **官方对照**：`Builder/dialogs/MovieClipEditDialog.xml`（770×506）的字段
  `fps` / `speed` / `repeatDelay` / `frameDelay` / `swing` / `smoothing` / `atlas`、
  `container`、`btnImport/btnImport2/btnExport`、`play/currentFrame/prevFrame/nextFrame`、
  `btnSave/btnClose`；`FairyEditor.AniAsset.smoothing/atlas` 是 package.xml 资源设置，
  `AniData` 的 `boundsRect/fps/speed/repeatDelay/swing/frameList/spriteList` 对应 `.jta`
  内容。rea 接的是 `.jta` 部分，`smoothing/atlas` 与 Sprite 表导入/图片序列导出未接。
- **读取**：`GET /api/movieclip/state?project&package&id` 返回
  `version/fps/fpsRaw/speed/repeatDelay/swing/width/height/frames/textures/hash`；
  每个纹理是 `{mime,data(base64)}`，帧是 `{delay,x,y,width,height,texture}`。
  资源可传 id 或文件名；`/api/movieclip` 的原预览接口不变。
- **编辑**：帧条缩略图（拖拽/前移/后移/点击选中）、复制当前帧、从 PNG/JPEG 添加一帧或
  多帧、替换当前帧图片、删除帧；右侧改 fps、播放间隔、循环延迟、摆动播放、边界宽高、
  当前帧 delay/xy/宽高。边界只自动扩大不自动收缩。
- **保存**：`POST /api/movieclip/save` 提交完整帧文档 + 纹理 base64；
  `expect` 为读取时 hash，外部改动会拒绝覆盖。后端 `crates/fgui-model/src/movieclipedit.rs`
  解析/写回 `.jta`，保留未识别头尾字节，工程锁 + 原子写；未编辑往返逐字节相同。
- **撤销**：对话框内 Ctrl+Z/Ctrl+Y（或按钮）撤销/重做帧修改；保存后“撤销保存”把保存前
  的完整文档重新写盘（最多 20 条保存历史），冒烟验证 `.jta` SHA1 复原。关闭对话框后
  保存历史不保留。
- **验收**：`node scripts/shell_movieclip_edit_smoke.mjs` —— 预览入口、6 帧初始、
  复制/删除、重排/撤销/重做、替换 1×1 PNG、fps=30/speed=2/repeatDelay=1/swing、
  frame delay=3、保存后 state 与预览帧数、保存后 Builder 从零发布、撤销保存后
  `.jta` SHA1 复原、`validate.errors=0`。`cargo test -p fgui-model --lib movieclipedit` 4 项。
- **边界**：只写 `.jta`；`smoothing/atlas`（package.xml）未接；Sprite 表导入/图片序列
  导出未接；替换图片不清理旧纹理；负坐标帧不重算 bounds 原点；撤销保存只在当前会话。

## 48. Graph 多边形点编辑（2026-11-08 第八批）

- **官方对照**：`Builder/inspectors/GraphPropsPanel.xml` 的 `polygonEdit`
  （IconButton，shape=4,5）、`pointIndex`、`pointX/pointY`（XYInput）、`distance`
  （NumericInput）、`shapeLocked`（Checkbox_as）、`resetAll`（Button “全部重置”）、
  `sides/startAngle`；点字段组 n82 用 `gearDisplay(shape=4,5)` +
  `gearDisplay2(verticesEditing=1)` 双门控。官方 Graph 文档：拖点、点选后改坐标、
  右键 Add Vertex/Delete Vertex、Lock Shape 整体平移、正多边形只能沿轴移动、双击空白退出；
  `Builder/EditingVerticesBar.xml`（221×27）作为编辑提示条。
- **几何模块**：`apps/viewer/src/render/polygon.ts` 统一 points/distances 的解析、
  默认值、序列化与正则多边形顶点计算；regular 按官方 Unity `RegularPolygonMesh`
  （半径 `min(w,h)/2`、圆心 `(radius,radius)`、`startAngle`、`distances` 每点倍率、
  线宽向内收）绘制。Stage 在 scene 快照里为 graph 附带局部矩阵与画布顶点。
- **画布编辑**：进入编辑后 overlay 画顶点手柄；拖拽用逆矩阵回算局部坐标，
  `shapeLocked` 时单点位移作用于全部顶点；regular 拖拽投影到半径方向，只改
  `distances[index]`。双击 polygon/regular graph 进入编辑，双击空白退出。
  顶点手柄优先于 8 向 resize 手柄，右键菜单提供 Add Vertex / Delete Vertex
  （polygon 最少 3 点，regular 由 sides 决定，不提供增删）。
- **面板**：Shell 按编辑态设置 `verticesEditing=1/0`；进入编辑后 `pointIndex` 显示
  “点N”，`pointX/pointY` 预填/写回 `points` 当前点，`distance` 预填/写回
  `distances` 当前点，`shapeLocked` 只切编辑器瞬态，`resetAll` 删除 `distances`
  （回到全 1）。`polygonEdit` 按钮切换编辑；`type` 切到 polygon 且无 `points` 时
  自动写元素矩形四角；改 `sides` 后应用按新边数补齐/截断 `distances`。
- **写盘/撤销**：拖拽结束、增删顶点、数值应用、resetAll 都走 `/api/commands` 的
  `set`，一次操作一条撤销记录；`shapeLocked` 不写 XML。发布器
  `crates/fgui-publish/src/xmlcomponent.rs` 补读 `distances`，rawData 对 regular
  写 `sides/startAngle/distances`。
- **验收**：`node scripts/shell_graph_edit_smoke.mjs` —— polygon 面板预填、进入编辑、
  拖顶点写 points + 撤销、pointX/pointY 应用、shapeLocked 全员平移、右键 Add/Delete、
  regular distance 写 distances、resetAll 删除、拖 regular 顶点改距离 + 撤销、
  双击空白退出、`validate.errors=0`。`cargo test -p fgui-publish --lib
  xml_graph_regular_distances` 1 项。全量 shell 冒烟 36/36 PASS。
- **边界**：只编辑当前组件根级 graph；顶点局部坐标不重算 `xy/size`，选中框仍是元素
  矩形；`shapeLocked` 不持久化；`resetAll` 不改 sides/startAngle；改 sides 不按比例
  重采样 distances；对齐/吸附仍按 XML xy，不做旋转后 AABB；官方 EditingVerticesBar
  依赖当前工程组件，缺失时只显示手柄；Pixi 对 regular 回退 Canvas2D；regular 发布
  字节尚未与官方 golden 对照（语料无 regular）。

## 49. List 控制器与滚动条设置（2026-11-08 第九批）

- **官方对照**：`ListPropsPanel.xml` 的 `selectionController`/`pageController` 是
  `basic/ControllerInput.xml`（152×20，内部 DropdownButton），`scrollEdit` 是 IconButton；
  `ScrollBarSettingDialog.xml`（319×135）包含 `vtScrollBar`/`hzScrollBar` 两个
  ResourceInput 与确定/取消。list 的滚动条资源是 `scrollBarRes="vt,hz"`
  （示例 `DocumentView` 的 `scrollBarRes=",ui://..."`）。
- **控制器下拉**：Shell 在 List 面板的这两个控件上覆盖原生 `<select>`，位置用
  `Stage.toClientAt` 跟着面板滚动/缩放；选项来自当前文档 `controllers`，空项为
  “（无）”。变更通过 `/api/commands` 的 `set` 写 `selectionController`/`pageController`，
  空值删除；面板重载/切选中后重新预填。
- **滚动条设置**：List 面板 `scrollEdit` 打开官方 `ScrollBarSettingDialog.xml`；预填
  `scrollBarRes` 的 vt/hz；确定时合并为 `vt,hz`（仅 hz 时 `,hz`，仅 vt 时 `vt`），
  两项都空删除属性；取消/点外/Escape 不写盘。`rendered` 只触发一次预填，避免输入中的
  值被空属性覆盖。
- **写盘/撤销**：控制器与滚动条都走命令层 `set`，一次操作一条撤销记录；重新打开面板
  预填新值。
- **验收**：`node scripts/shell_list_controller_smoke.mjs` —— 真实改两个下拉、打开滚动条
  对话框输入 hz 资源、确定保存、重新打开预填、取消保持、逐条撤销回干净 list、
  `validate.errors=0`。全量 shell 冒烟 37/37 PASS。
- **边界**：控制器下拉是原生 select 覆盖官方 DropdownButton，不是官方 PopupMenu 的
  逐像素复刻，但属性/撤销语义一致；`scrollEdit` 本批只接 List（`scrollBarRes`），
  Com 的滚动设置未接。`layoutEdit/treeOption/editItems` 已在第十批补齐（§50）。

## 50. List 布局 / 树 / 列表项编辑（2026-11-08 第十批）

- **入口与官方组件**：`ListPropsPanel` 的 `layoutEdit`（IconButton，245,6）打开
  `Builder/inspectors/popup/ListLayoutPropsPanel.xml`（293×103）；
  `treeOption`（IconButton，151,267，gearDisplay `c1=1`）打开
  `Builder/inspectors/popup/TreeSettingsPanel.xml`（293×83）；
  `editItems`（Button，109,319）打开 `Builder/dialogs/ListItemsEditDialog.xml`
  （688×500），行组件是 `Builder/dialogs/ListItemsEdit_item.xml`（650×21）。
- **layoutEdit**：官方三开关直接映射 XML：
  - `autoResizeItem` → `autoItemSize`（canonical；读入兼容 `autoResizeItem` 别名）。
    单列/单行默认 true，flow/pagination 默认 false；等于默认值时删除属性，否则写
    `true/false`，并清掉旧别名。
  - `foldInvisibleItems`：true 写属性，false 删除（默认 false）。
  - `scrollItemToViewOnClick`：false 写属性，true 删除（默认 true）。
  面板打开时按当前 XML 预填（Stage page + 三个开关），切换即时 `/api/commands`
  写盘，每条一次撤销。面板是居中模态承载官方组件；取消/点外只关闭面板，不撤销
  已即时写入的开关（与官方 popover 的即时语义一致）。
- **treeOption**：仅在 `treeView="true"` 时按钮可见。预填 `indent`（默认 15）与
  `clickToExpand` 标题（否/单击/双击）；`indent` 回车/失焦写 `indent`（0–200），
  ComboBox 选择写 `clickToExpand`（0/1/2）。两项即时写盘、单独撤销。
- **editItems**：官方对话框壳 + 官方标题栏/工具条/`clearOnPublish`/底部按钮；
  列表区用与 `ListItemsEdit_item` 列位置一致的 HTML 输入层（url/title/icon/name/
  level，index 列只读）。工具条：
  - `addItem` 追加空项；`insertItem` 插到当前项之前；`removeItem` 删除当前项；
  - `moveUp/moveDown` 与相邻项交换；所有操作只改草稿。
  `apply` 把结构与字段差异合并成一批命令写入并保持打开；`save` 写入并关闭；
  `cancel` 丢弃草稿（已 Apply 的写入不回滚）。`clearOnPublish` 写 list 的
  `clearOnPublish="true"`（取消勾选删除）。一次 Apply/Save 的所有 List 项变更
  是一条撤销记录。
- **后端 `list_item` 命令**：`crates/fgui-model/src/listedit.rs`。字段
  `op`（insert/remove/move/set/restore）、`package/component`、`element`（list id/name）、
  `index`/`to`、`attrs/remove`、`raw`（restore）、`collapse_if_empty`。只操作
  `<list>`/`<tree>` 的 `<item>` 直接子级，0 起下标；不依赖 item 的 id。
  - 结构编辑沿用组件行尾/缩进；自闭合 `<list .../>` 首次插入会展开，撤销 add 回到
    自闭合原样；
  - `set` 只改给定属性/删除给定属性，item 的其它属性与 `<property>` 子节点原样保留；
  - `restore` 用 `write_raw_element` 保存的原文恢复删除项；所有逆命令进入 journal。
  - 命令层 `Command::ListItem` 与 `set/struct` 同批执行；失败/校验新增 error 整批回滚。
- **发布器**：`parse_list` 在 `clearOnPublish="true"` 时不再输出静态 `<item>`
  （与 `autoClearItems="true"` 同口径）。
- **验收**：`node scripts/shell_list_items_smoke.mjs` —— `layoutEdit/treeOption/editItems`
  三个入口真实点击；layout 默认预填、三开关写盘与重开预填；treeView 开关后
  `indent=22`/`clickToExpand=2` 与重开预填；列表项工具条增/插/移/删、行字段写
  url/title/level、`clearOnPublish`；Apply 保持打开、Save 关闭、Cancel 不写盘；
  逐条撤销回到种子 XML 字节；`validate.errors=0`。
  `cargo test -p fgui-model --test list_items` 3 项（结构/字段/自闭合列表与撤销字节）；
  `cargo test -p fgui-publish --lib xml_list_clear_on_publish_drops_items` 1 项。
  全量 `shell_*_smoke` 38/38 PASS。
- **边界**：小面板居中而非贴按钮 popover；行输入为 HTML 层，不是官方
  `ListItemInput` 像素复刻；只暴露五个行字段（已有项的 selectedTitle/selectedIcon/
  controllers/isFolder/property 保留，新增项不写）；`add` 末尾、`insert` 当前项前；
  删除全部项留下 `<list></list>`（不自闭合）；Apply 后 Cancel 不回滚；发布
  `clearOnPublish` 暂无独立官方字节 golden。Com 的 `scrollEdit` 仍未接。
