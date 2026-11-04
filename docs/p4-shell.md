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
- 尚未把官方 ProjectSettingsDialog 的输入框绑定到这些字段。

## 22. P4.20 Settings JSON 编辑器

- View → Settings JSON... 打开 `.shell-json` 模态（Adaptation）；
- textarea 读写 `/api/settings`，Save 直接写回工程 `settings/Adaptation.json`；
- `scripts/shell_settings_editor_smoke.mjs`：临时工程把 `designResolutionX`
  改成 **888**，Save 后文件确认 888，Escape 关闭；
- 这是通用 JSON 编辑器，尚未把官方 ProjectSettingsDialog 的字段逐个绑定。

## 23. 还缺什么（P4.1/P4.2）

- Runtime UI：Tree/List/ScrollPane、Popup/Window/Dialog、TextInput、焦点/键盘、Drag/Drop、Tooltip；
- 官方 MenuBar/Toolbar 的真实按钮事件与状态（不只是坐标热点）；
- 编辑器逻辑：包/组件/项目设置、导入、发布、撤销、窗口管理；
- 命令总线从 stub 切到真实 `POST /api/commands` / publish；
- AI 面板与 MCP 复用同一命令层。

P4.0/P4.5 的“闭环”是**官方壳 + 命令总线 + 真实 publish**；Tree/List/Scroll、
TextInput/焦点与编辑器功能仍在后续阶段补齐。
