# 项目状态（单一事实源）

> 2026-11-08 · 本表是当前进度的唯一事实源；README / HANDOFF 的“下一步/现状”若与本表冲突，以本表为准。
> 数字来自本机最后一次 `node scripts/gate.mjs --full` 与 `cargo test --release`。

> 2026-11-01 基线切换：canonical 编辑器 UI（`D:/ai-work/fgui-agent/FairyGUI-Editor/ui`，Unity，287 组件）取代 `fgui_lab`；291→287（去掉 Test 4），218→217（去掉 Test 1）。下文**历史**段落里的 291/218 指旧 lab 副本。

## 0. 一句话

内核（保真 XML / 事务编辑 / 发布）与“可编辑的查看器”已达到可本地生产试用的水平；
距离“替代官方编辑器”仍缺动画/运行时预览与一部分发布字节对照，未宣称全量完成。

## 1. 门禁与实测

| 门禁 | 结果 | 证据 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 通过 | CI + 本机 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过 | CI + 本机 |
| `cargo test --release` | **148 passed / 0 failed** | 本机 |
| `pnpm -C apps/viewer typecheck` | 通过（vue-tsc） | CI + 本机 |
| `node scripts/gate.mjs --full` | **PASS**：9 套 / 1146 行；287 复算逐张一致；Basic 52516 B、Builder 337744 B 发布字节一致 | 本机 |
| 像素 | 287/287 @0.5% 与 @1.0%；247 逐像素一致；最差 GroupPathBar 13 px / 0.490% | `refs/sweep287` |
| 分页 | 5/5 全部 0.000% | `refs/pages` |
| P4.0 官方 MainView 壳 | 1200×800；与官方运行时 MainView **82px / 0.0085%**；命令总线 validate + toolbar.save 通过 | `node scripts/shell_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.1 nested UI hit | 点击保存命中 `raw=icon`、`owner=tbSave`，命令 `toolbar.save`；不再用坐标硬编码 | 同上 |
| P4.2 MenuBar runtime | 注入 File/Edit/View/Help；点击 File → `menu.file`；MainView + 菜单对 TestView ref **731px / 0.0761%** | `node scripts/shell_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.3 PopupMenu | File 打开官方 `PopupMenu.xml`（transparent Stage）；首项 → `menu.file.newProject` 并关闭 | 同上 |
| P4.4 About Dialog | Help → 官方 `AboutDialog.xml`（494×351）modal；关闭按钮/Escape；shell smoke 覆盖开关 | 同上 |
| P4.5 真实 Publish | 官方壳 Toolbar Publish → `/api/publish`；Basic **52516 B**，from-scratch；临时输出自动清理 | `node scripts/shell_publish_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.6 List 运行时滚动 | 内容超出可视区时滚轮滚动；PopupMenu 强制可滚；滚动后点击命中正确菜单项（偏移 22 → Publish 52516 B） | `node scripts/shell_scroll_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.7 TextInput + Preferences | 官方 PreferencesDialog（587×465）；TextInput 焦点/输入 `Hello`；Escape 关闭 | `node scripts/shell_prefs_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.8 GTree 展开/折叠 | treeView 按 level 折叠子树；官方 LibraryView 注入 4 节点，点击根 4→1→4 | `node scripts/tree_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.9 ProjectSettings + Undo | File → 官方 ProjectSettingsDialog（600×500）；`menu.edit.undo` → `/api/undo`；临时副本 `undo=false` | `node scripts/shell_settings_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.10 LibraryView 面板 | `?library=1` 左侧 300×640 官方 LibraryView；注入演示树；Tree 4→1→4 | `node scripts/shell_library_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.11 真实 Library 树 | `/api/resources` 746 → Basic/Builder 目录树 33 行；Basic 折叠 14，展开 33 | `node scripts/shell_library_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.12 真实 Redo | Undo 保存 inverse；Redo 经 `/api/commands` 应用；临时副本回到 `RedoProbe` | `node scripts/shell_redo_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.13 真实资源叶 | Library 树含 746 资源叶，779 行；Basic 折叠 595，展开 779 | `node scripts/shell_library_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.14 资源叶双击打开 | 双击 `Basic/Button.xml` 打开 85×25 文档覆盖区；Escape 关闭 | `node scripts/shell_library_open_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.15 多页签文档 | Button + Checkbox 两个 tab；关闭 active 剩 1；全部关闭 `doc=false` | `node scripts/shell_tabs_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.16 Reload / Save | Reload 重载 MainView 并清文档；Save 走 validate（无编辑缓冲）；Undo/Redo 快捷键 | `node scripts/shell_commands_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.17 Library 选中态 | 单击选中（button,3），双击打开 Button 85×25；`selectedLibraryIndex=7` | `node scripts/shell_library_select_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.18 Library 顶部按钮 | btnCollapseAll 779→2；btnRefresh 重新拉取 resources（779） | `node scripts/shell_library_toolbar_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.19 settings JSON | `/api/settings` 白名单读写；Shell `settings.read/write`；Adaptation 0→777→0 | `node scripts/shell_settings_json_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.20 Settings JSON 编辑器 | View → Settings JSON；textarea Save 写回；Adaptation designResolutionX=888 | `node scripts/shell_settings_editor_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.21 Library 过滤 | Ctrl+F 按资源名过滤；779→59（Button）；Clear 恢复 779 | `node scripts/shell_library_filter_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.22 Tooltip + 输入控件 | 官方 TooltipsWin 悬停 `tbSave` →「保存(Ctrl+S)」；XYInput/NumericInput/TextArea 等 input 文本可编辑，值挂最近输入实例 | `node scripts/shell_tooltip_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.23 新建包/组件 | 官方 CreatePackage/CreateCom 对话框；临时工程建 P4Pack + Builder/P4Com.xml（100×100 模板） | `node scripts/shell_create_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.24 导入素材 | `/api/import`（source 或 base64）→ Builder//p4/p4icon.svg 落盘并登记；image/font/sound/movieclip/misc | `node scripts/shell_import_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.25 ProjectSettings 字段 | 页签点击切控制器；Adaptation X=888、Common fontSize=14 写回 JSON | `node scripts/shell_settings_fields_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.26 窗口管理 | 对话框标题栏拖动 (40,30)；Library 300→380；官方 CanvasSettingsPanel 可拖动 | `node scripts/shell_window_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.27 AI 命令台 | View → AI Console；`/api/commands` dry-run set → applied=1/written=false | `node scripts/shell_ai_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| P4.28 Drag/Drop | Library 拖 Checkbox 到 Button 文档 → struct.add 落盘并重载；多 Stage ref 隔离，`?library=1` 菜单按标题文本命中 | `node scripts/shell_dragdrop_smoke.mjs`；见 [p4-shell.md](p4-shell.md) |
| 编辑器工作区（官方 UI） | 官方 DocumentView/HierarchyView/BasicPropsPanel/TimelineView 接入；Library 从 y=54 起、文档落在 DocumentView 的 docContainer；tabs 切换/关闭、层级选中、基本属性应用、动效列表/播放；自绘面板只作 fallback/「更多属性」 | `node scripts/shell_editor_smoke.mjs`；见 [p4-shell.md](p4-shell.md) §33 |
| 动效编辑 | Inspector 表格式 time/type/target/value/duration 编辑，`/api/transitions` 整体重建 `<transition>`；官方 TimelineView 显示 transition 名称并可点击播放 | `shell_editor_smoke`（newVersionShow time 0→7）；`cargo test -p fgui-model transitionedit` |
| 专用属性面板 | 按选中 kind 加载官方 Text/Image/Graph/Com/List/Group/Loader/MovieClip PropsPanel；8 个面板的主字段已建立“控件名→XML 属性”显式映射：Graph（type/lineSize/corner/lineColor/fillColor/sides/startAngle）、List（layout/overflow/renderOrder/selectionMode/align/vAlign/treeView/lineGap/colGap/margin/apexIndex/defaultItem/lineItemCount）、Group（name/xy/size/visible/advanced/layout/gaps/excludeInvisibles/autoSizeDisabled/mainGridIndex）、Loader（url/fill/shrinkOnly/autoSize/align/vAlign/frame/playing/color/fillMethod/fillOrigin/fillClockwise/fillAmount）、Com（size/restrictSize/pivot/anchor/initName/overflow/margin/opaque/bgColorEnabled/bgColor）、MovieClip（frame/playing/color/brightness）、Text（text/font/fontSize/leading/letterSpacing/autoSize/color/bold 等）、Image（color/brightness/flip/fillMethod/fillOrigin/fillClockwise/fillAmount）；输入框批量应用，下拉/复选/单选/颜色即时写盘；重新选中后面板预填仍为新值 | `node scripts/shell_type_panels_smoke.mjs`（44 项 + advanced 原文检查）；见 [p4-shell.md](p4-shell.md) §44 / [editor-parity.md](editor-parity.md) §5.4 |
| 关系/齿轮/分组 | relation/gear* 子节点增删改（`/api/node`，保留其它字节）；成组/解组走 struct+set 批次；Inspector 有官方条目编辑 | `node scripts/shell_node_smoke.mjs`（2 元件成组/解组、relation 增改删、gearDisplay 增删）；`cargo test -p fgui-model nodeedit` |
| 关键帧时间轴 | Inspector 时间轴有播放头/标尺；点击标尺 scrub 预览；添加/删除关键帧；拖动改 time、拖右缘改 duration；保存走 `/api/transitions` | `node scripts/shell_timeline_smoke.mjs`（2→3 帧、frame 28、拖到 35、写回） |
| MovieClip 预览 | Library 双击 `.jta` 打开帧浏览：播放/暂停、前后帧、滑杆、0.5–4×、loop；导入入口支持 movieclip kind | `node scripts/shell_movieclip_smoke.mjs`（loading.jta 6 帧，1→3） |
| 资源管理 | Library 操作条：重命名/移动/复制/删除；文件 + package.xml 同步，id 不变；`/api/resource/*` | `node scripts/shell_resource_smoke.mjs`（Button.xml 重命名、复制、移动、删除；validate 0 错误）；`cargo test -p fgui-model resourceedit` |
| 发布设置 | Toolbar 发布设置打开表单：输出路径/扩展名/binary/compress/JPEG/高清/分支/图集 maxSize/paging/rotation/trim，写回 `settings/Publish.json` | `node scripts/shell_publish_settings_smoke.mjs`（path=&lt;../Out/UI&gt;、atlas.maxSize=1024） |
| DocumentView ControllerPanel | 官方 `ControllerPanel.xml` 覆盖 DocumentView 顶部（672×32），控制器名/页项来自当前组件；点击页项切换 `docPages`，Inspector 同步高亮 | `shell_editor_smoke`（Button down 页点击后 on=down,0） |
| 左栏 Search/Console | 左栏 Library/Search/Console 三个官方面板切换；Search 关键字过滤全工程资源，结果列表双击打开；Console 记录命令/错误，支持清空/复制 | `node scripts/shell_search_console_smoke.mjs`（Button 搜索命中、validate 进 Console） |
| P4.29 Runtime UI 收口 | ComboBox 用官方 `Basic/ComboBoxPopup.xml` 下拉/选中（含无 XML item 的注入项）；List/树 ScrollBar 拇指拖动；Tab/Shift+Tab 在输入控件间遍历；空 item 的 ComboBox 可注入选项（ProjectSettings 项目类型） | `node scripts/shell_remaining_smoke.mjs`；`cargo test --release` |
| P4.29 编辑器命令收口 | View Zoom In/Out/Reset（Ctrl+=/-/0）接文档 Stage 缩放；Edit Cut/Copy/Paste（同组件 clone、跨组件 add）；New Project 建 `.fairy`+settings+Package1/Main；Open Project 选包/组件后重载；控制器 add/remove/rename/改页（同步 controller/selectionController/controllers 引用）；DocumentView 页签拖动排序 + 浮动/停靠 | `node scripts/shell_remaining_smoke.mjs`；`cargo test -p fgui-model controlleredit`；`node scripts/shell_settings_fields_smoke.mjs` |
| P4.30 浮动文档编辑 | 拖出 DocumentView 的文档独立成窗；浮窗就是当前文档，选中/拖拽/resize/结构编辑/Inspector/保存/撤销全部复用停靠态；其余页签仍可见，点「停靠」回原位 | `node scripts/shell_remaining_smoke.mjs`（floatingDock + 浮窗画布） |
| 编辑器功能对齐 | 见 [editor-parity.md](editor-parity.md)：顶层菜单补 Tool，File/Edit/View/Help 常用命令、Test 独立运行时预览窗、Library/文档/属性面板缺口逐项标注 | `node scripts/shell_smoke.mjs` / `shell_remaining_smoke` |
| 文档操作/对齐工具 | 官方 AlignToolbar 11 个按钮真实可点；Align ×6、Same Width/Height、Uniform Row/Column、Grid layout（官方 CustomArrangePanel）、Exchange、Paste In Center/Place、Replace Element、Show In Library、Convert To Component/Bitmap、Select Reversed 全部走 `/api/commands` 写盘；右键菜单含交换/替换/转组件/转位图/在库中显示 | `node scripts/shell_layout_smoke.mjs`（27 项）；见 [p4-shell.md](p4-shell.md) §42 / [editor-parity.md](editor-parity.md) §5.2 |
| Library 右键菜单 | Create Folder（空目录持久化）/ Set Exported/Not / Update Resource / Copy URL/Name / Reveal in Explorer / Locate Current Document / Favorites / Groups / Package Settings / Remove Package（跨包引用保护）；`settings/Library.json` 保存收藏与分组 | `node scripts/shell_library_menu_smoke.mjs`（36 项）；见 [p4-shell.md](p4-shell.md) §43 / [editor-parity.md](editor-parity.md) §5.3 |
| Library 文件夹操作 / Paste All / Open with Default | `Rename Folder...`（目录改名 + `package.xml` 的 `path` 前缀重写，id 不变）/ `Delete Folder...`（静态引用扫描 + `dry_run` 预览，有引用需 `force`）/ `Copy` → `Paste All`（可跨包、重名 `_copy`、失败回滚）/ `Open with Default`（系统默认程序，`dry_run` 只解析路径） | `cargo test -p fgui-model --lib resourceedit`（+3 项，本机通过）；`node scripts/shell_library_folder_smoke.mjs`（43 项，**本轮未跑**：需先起 `fgui-http` + 无头 Chrome，只做了 `node --check`）；见 [p4-shell.md](p4-shell.md) §51 / [editor-parity.md](editor-parity.md) §5.11 |
| 复制文件夹 / 组件定义属性 | `Duplicate Folder`（整目录递归复制到 `<名>_copy`，空目录也复制、资源新 id、`path` 前缀改写、失败回滚）；`Component Properties...`（组件根 `mask`/`hitTest`/`reversedMask`/`fitSize`/`extentionId`，走 `element=""` 的 set 命令，可撤销） | `cargo test -p fgui-model --lib resourceedit`（+1 项）、`cargo test -p fgui-model --test commands`（+1 项）本机通过；浏览器冒烟见上一条（43 项，未跑）；见 [p4-shell.md](p4-shell.md) §52 / [editor-parity.md](editor-parity.md) §5.12 |
| 启动链路（“无法启动”） | 先绑定再打印地址（不再谎报 listening）；端口被占自动顺延 `+1…+20`；占端口的就是 fgui-http 时直接报 `already running` 并退出；`--open` 打开真实地址；`POST /api/shutdown` 优雅退出；新增 `scripts/start-editor.mjs`（探测/让位/编译/启动/健康检查）与 `start-viewer.cmd` 的 `--open`+`pause` | `cargo test -p fgui-http --bins`（5 项含端口顺延/占用两个新测）本机通过；`node scripts/start-editor.mjs --keep` 实测起服务并打开地址；见 [p4-shell.md](p4-shell.md) §53 |
| 启动器跑错程序（exit 2 = `roundtrip` 的 usage） | 新增 `rea.exe`（`crates/fgui-http/src/bin/rea.rs`）= 编辑器唯一入口：自动定位 `fgui-http.exe` 与 `viewer`/`apps/viewer/dist` 并带正确参数启动；`--dry-run` 只打印解析结果。根 `package.json`（`npm start`/`play`/`build`/`test`）、根 `start-editor.cmd`；`roundtrip` 无参数时多两行指路；`fgui-http --open` 在已有实例时也打开地址；打包把 `rea.exe` 放包根、`start-viewer.cmd` 改调 `rea.exe` | `cargo test -p fgui-http --bins`（8 项：5 + rea 3）本机通过；`target\release\rea.exe --dry-run` 路径正确；见 [p4-shell.md](p4-shell.md) §54 |
| 打开组件后属性改不动（画布面板不接收输入） | 新增「可直接输入」属性面板 `.shell-quick`：组件根尺寸、元件名称/位置/尺寸/旋转/透明度/缩放/可见·可触摸·变灰，全部真实 `<input>` + 走命令层写入（可撤销）；另有元件下拉，画布点不中也能选中；Library 右键“组件属性…”会自动先打开该组件再弹窗 | 新增 `scripts/shell_quick_props_smoke.mjs`：真实浏览器 + 真实写盘 **19/19 通过**（含撤销、组件 size、mask）；`scripts/shell_library_folder_smoke.mjs` 修好后 **38/38 通过**；`cargo test --release` 含新测 `element_quick_props_write_pair_attrs_and_undo`；见 [p4-shell.md](p4-shell.md) §55 |
| 图片编辑（九宫格 / 平铺） | Library 图片右键 `Image Editor...` + 类型面板“图片编辑…”：四条可拖虚线、X/Y/宽/高 输入、CSS `border-image` 实时拉伸预览、正常/九宫格/平铺三态、清除九宫格；写 `package.xml` 的 `scale`/`scale9grid`（`POST /api/resource/scale9`），越界拒绝；`/api/resources` 补 `scale`/`scale9`，舞台按 `nine` 重画 | `cargo test --release` 含新测 `image_scale9_writes_attrs_and_validates` / `image_editor_is_wired_to_the_scale9_endpoint` / `grid4_parser_rejects_junk`；新增 `scripts/shell_image_editor_smoke.mjs`（自造 24×16 PNG 工程）真实浏览器 + 真实写盘 **26/26 通过**；见 [p4-shell.md](p4-shell.md) §56 / [editor-parity.md](editor-parity.md) §5.14 |
| 位图字体编辑（字形表） | Library 字体右键 `Edit Font...` / 双击 `.fnt`：官方 `FontEditDialog.xml` 行层（字符/偏移X/Y/占位）、字号/行高/默认占位/resizable/colored、图片或纹理集预览、加/删字符、Apply/Save/Cancel；支持 UIBuilder 与 BMFont 两种 `.fnt`，按行保真、未改时逐字节不变；`GET /api/font/state` + `POST /api/font/save`（expect 哈希 + 原子写） | `cargo test -p fgui-model --lib fontedit`（6 项）；新增 `scripts/shell_font_editor_smoke.mjs`：真实浏览器 + 真写盘 **24/24 通过**；见 [p4-shell.md](p4-shell.md) §58 / [editor-parity.md](editor-parity.md) §5.16 |
| Com 面板 scrollEdit | 官方 `ComPropsPanel.xml` 的 `scrollEdit` 复用 `ScrollBarSettingDialog.xml`，写**组件定义根**的 `vtScrollBarRes` / `hzScrollBarRes`（两个独立属性；list 的 `scrollBarRes="vt,hz"` 合写形式不适用）；预填/取消/撤销，走 `element=""` 的 set 命令 | 新增 `node scripts/shell_com_scroll_smoke.mjs`：真实浏览器 + 真实写盘 **16/16 通过**（含取消不写盘、撤销后文件回到原字节、`validate.errors=0`）；见 [p4-shell.md](p4-shell.md) §57 / [editor-parity.md](editor-parity.md) §5.15 |
| 分支包副本（Create Branch） | Library 包右键 `Create Branch...`：对话框列出已有分支/已有副本，可建 `assets_<branch>/<pkg>/package_branch.xml`（空 `branchDescription > resources` 骨架，不复制主干）；也可输入新分支名，先建 `assets_<branch>` 再建包；`GET/POST /api/branch/package` | `cargo test -p fgui-model --lib branchedit`（4 项）；新增 `scripts/shell_branch_package_smoke.mjs`：真实浏览器 + 真写盘 **12/12 通过**；见 [p4-shell.md](p4-shell.md) §59 / [editor-parity.md](editor-parity.md) §5.17 |
| 分支切换 / 分支内编辑 | 底栏 `Branch` 选择器（main/各分支）+ `Manage...` 弹窗；`GET/POST /api/branch/active`；分支视图按 类型+path+name 叠加 `package_branch.xml`（被覆盖资源保留主干 id，分支 id 作别名），分支文件优先；Library 标 `branchOwned`；`Copy to Branch`（`POST /api/branch/resource`）复制实体文件+新 id 到分支；分支内组件/元数据写入只改 `assets_<branch>`，新建组件自动补分支包；切分支重载文档并清撤销栈 | `cargo test -p fgui-model --lib branchedit`（7 项）/`projectedit`（3 项）；`cargo test -p fgui-http --bins`（10 项）；新增 `scripts/shell_branch_switch_smoke.mjs`：真实浏览器 + 真写盘 **16/16 通过**；见 [p4-shell.md](p4-shell.md) §60 / [editor-parity.md](editor-parity.md) §5.18 |
| P4.32 File 菜单剩余项 | Open Recent（官方 PopupMenu 二级菜单；工程 `settings/Recent.json` + localStorage 合并，最多 20 条）；Revert File 从磁盘重载当前文档并清空 undo/redo；Close Window/Quit 请求 `window.close()` 并返回浏览器边界；Import/Export Package 走官方 `ImportPackageDialog.xml` / `ExportPackageDialog.xml` | `node scripts/shell_file_menu_smoke.mjs`；见 [p4-shell.md](p4-shell.md) §45 |
| `.fairypackage` 后端 | ZIP（`package.xml` + 资源文件）；整包导出；导入新包/已有包；包 id 冲突重映射并改写 `ui://`；已有包资源 id 重映射并改写 `src`/`ui://`；zip-slip 拒绝；写盘前校验清单文件 | `cargo test -p fgui-model --test packagebundle`（3 项）；`/api/package/export` / `/api/package/import` |
| P4.33 View 网格 / 吸附 | View 菜单官方 `Toggle show grid` / `Toggle snap to grid`；文档 Stage 画布网格（`gridSize` / `gridColor`）；官方 `CanvasSettingsPanel` 的 showGrid/snapToGrid/gridSize 即时写回；拖拽/resize 吸附网格，Alt 临时关闭；`?flat=1` 不画网格 | `node scripts/shell_view_menu_smoke.mjs`；见 [p4-shell.md](p4-shell.md) §46 |
| P4.34 面板显隐 / Reset Layout | View 菜单 Library/Favorites/Search/Console/Inspector/Timeline 真实显隐；`v-show` 保留面板内 Stage（Library 779 行、类型面板预填不丢）；Reset Layout 恢复默认布局；workspace 存 localStorage | 同上 |
| P4.35 大文本编辑 | 官方 TextArea `textEdit` 图标 → `TextInputDialog.xml`（871×453）；Stage TextArea 多行输入；OK 走命令层可撤销、Cancel 不写盘 | 同上 |
| P4.36 MovieClip 帧编辑 | Library 预览窗“编辑帧”/右键 Edit MovieClip；真实 `.jta` 帧列表（增帧/删帧/拖拽或按钮重排/替换图片/改 delay/xy/size）、fps/speed/repeatDelay/swing/bounds 写盘；帧编辑内撤销/重做；保存走 `POST /api/movieclip/save`（带 `expect` 哈希），`撤销保存` 可把 `.jta` 恢复到保存前字节；保存后跑一次 Builder 从零发布 | `node scripts/shell_movieclip_edit_smoke.mjs`；`cargo test -p fgui-model --lib movieclipedit`（4 项）；见 [p4-shell.md](p4-shell.md) §47 |
| P4.37 Graph 多边形点编辑 | 官方 `GraphPropsPanel` 的 polygonEdit/pointIndex/pointX/pointY/distance/shapeLocked/resetAll 接真实命令；画布顶点手柄拖拽、右键 Add/Delete Vertex、双击进出编辑；polygon 写 `points`，regular 写 `distances`；所有写盘走 `/api/commands` 可撤销；Stage 新增 regular 图形绘制，发布器解析 `distances` | `node scripts/shell_graph_edit_smoke.mjs`；`cargo test -p fgui-publish --lib xml_graph_regular_distances`；见 [p4-shell.md](p4-shell.md) §48 / [editor-parity.md](editor-parity.md) §5.8 |
| P4.38 List 控制器 / 滚动条 | ListPropsPanel 的 `selectionController`/`pageController` 用真实下拉写盘；`scrollEdit` 打开官方 `ScrollBarSettingDialog`，vt/hz 资源合并写 `scrollBarRes`；预填、取消不写盘、逐条撤销 | `node scripts/shell_list_controller_smoke.mjs`；见 [p4-shell.md](p4-shell.md) §49 / [editor-parity.md](editor-parity.md) §5.9 |
| 全量 shell 冒烟 | **38/38 PASS**（含新增 `shell_list_items_smoke`） | 2026-11-08 本机 |
| P4.39 List 布局 / 树 / 列表项 | `layoutEdit` 打开官方 `ListLayoutPropsPanel` 写 `autoItemSize/foldInvisibleItems/scrollItemToViewOnClick`；`treeOption` 打开官方 `TreeSettingsPanel` 写 `indent/clickToExpand`；`editItems` 打开官方 `ListItemsEditDialog`，工具栏 add/insert/remove/moveUp/moveDown、行字段 url/title/icon/name/level、`clearOnPublish` 全部走新 `list_item` 命令；save/apply/cancel、逐批撤销 | `node scripts/shell_list_items_smoke.mjs`；`cargo test -p fgui-model --test list_items`；见 [p4-shell.md](p4-shell.md) §50 / [editor-parity.md](editor-parity.md) §5.10 |
| P4.31 运行时数据源协议 | `window.__reaRuntime.setListItems/setComboBoxItems/setComboTitle/clear`（同 `__reaShell`）；对主 Stage 与当前文档 Stage 同时生效；`settings/PreviewData.json` 仍作文件型预置 | `node scripts/preview_data_smoke.mjs`；`node scripts/shell_remaining_smoke.mjs` |
| ProjectSettings 全页签 | Basic 项目名/类型；Common 字体/字号；Quick 三套 scheme；Adaptation；Branch 目录新建/重命名/删除 + 清单；i18n 语言文件增删；CustomProperties 键值增删；底部按钮在页面内容溢出时仍可命中 | `node scripts/shell_remaining_smoke.mjs`（Quick/Custom/i18n/ComboBox/项目类型/分支） |
| PreviewData 数据源 | `settings/PreviewData.json` 按包/组件注入 List 项与 ComboBox 选项；View → Preview Data 编辑 JSON；主 Stage/文档 Stage 就绪后应用 | `node scripts/preview_data_smoke.mjs`（PopupMenu 列表 Alpha/Beta、适配页 ComboBox One/Two） |
| 基线 | 762 个文件与 manifest 一致 | `C:/Temp/fgui-baseline2` |
| MCP smoke | `node scripts/editor_ui_parity.mjs
python scripts/editor_ui_publish_smoke.py
python scripts/mcp_smoke.py` PASS | 14 工具 |
| MCP undo/publish | `python scripts/mcp_advanced_smoke.py` PASS；Basic 52516 B 逐字节一致 | 本机 |
| HTTP 安全 | evil Origin→403、缺 token→401、绑定工程不一致→403、`--dev` 放行并带 CORS | 本机 curl |
| HTTP 发布 | `POST /api/publish` 从 XML 发布 Basic：52,516 B 与官方逐字节一致；`out` 越出工程目录→400 且不落盘 | 本机 curl |
| 官方重发布 | 改 XML 后官方 `PublishHandler` vs 我方 `--rotated-wh` 从零发布：同 52,527 B，**100.0000% 一致** | `scripts/official_republish_smoke.py` |
| 编辑器 UI 闭环 | 官方编辑器 UI 工程 `D:/ai-work/fgui-agent/FairyGUI-Editor/ui`（Unity，287 组件，LF）由编辑器自身发布：Basic **52,516 B** / Builder **337,744 B**，我方默认从零发布 **100.0000%**；`fgui_lab` 是同一套 UI 的 CocosCreator fork（CRLF，Builder 的属性值裸换行多 11 个 CR = 337,755 B），Basic/Builder 748 文件归一化后逐字节相同 | `node scripts/editor_ui_parity.mjs`；`python scripts/editor_ui_publish_smoke.py` |
| exotic 发布 | 合成包官方对照：Probe sound/misc 214 B、Probe2 spine+dragonbones+font 351 B、Probe3 font 238 B、Probe5 font 多页/非 BMP 272 B，全部 **100.0000%** | `C:/Temp/rea-exotic2` + `font::tests` / `spine_dragonbones_and_font_descriptor_fields` |
| branch 发布接线 | merged 469 B / separate 806 B 与官方 **逐字节一致**；merged 用主干 id + 分支内容、`item.branches` 写分支 id、单 atlas；separate 双 item（`branch=dev`）+ 双 atlas（`atlas100/atlas0_dev.png`、`atlas0/atlas0.png`）+ block0 `dev`；**两分支**（dev/prod，1143 B）也已与官方逐字节一致，atlas id `atlas100`/`atlas101`，三张 PNG 0 像素差 | `cargo test -p fgui-publish --test branch_publish`；`python scripts/branch_publish_smoke.py`；CLI `--branch-mode merged --branch dev` / `--branch-mode separate` |
| id 重映射 | Probe18 `msk00081→nmsk0081`：item id/sprite id/字符串表全变；CLI 与 HTTP `id_map` 均产出 451 B、dump 为新 id；`idmap` 单测 2 个；旧 id 不再出现在表内 | `cargo test -p fgui-publish idmap`；`publish-encode from-xml --id-map` |
| 像素命中 block3 | Probe11 双掩码 762 B、Probe16 带偏移 435 B 整包 **100.0000%**；Probe18 SVG 掩码的 block3 29 B 逐字节一致（整包 435 vs 451 B，差异在 atlas SVG trim 元数据，不在 block3）；Probe12/13/15 定采样/位序/alpha 阈值 | `hittest::tests` + `C:/Temp/rea-exotic2` |
| Pixi 实验后端 | 图片/loader/字模文字/9grid/polygon/list 可渲染（列表内容裁剪走 Pixi mask，空列表与滚动条 chrome 同步录制）；WindowFrame、TextButton vs Canvas2D **0 差异**；StartScene/MainView 设计/运行时 0.004%、默认棋盘背景 0 差异；**287/287 样本全部走 Pixi 且逐像素一致（0 差异）**，30/61/93 子集亦全 0；SVG/缩放位图/SVG 九宫格/硬边与圆角 rect/椭圆/多边形/loader 图标/文字框裁剪均与 Canvas2D 一致 | `node scripts/pixi_smoke.mjs`；`node scripts/pixi_coverage.mjs --keys scripts/sets/287.txt`（均需起 viewer） |
| 运行时 oracle（Pixi） | 6/6 @1.0% 与 @0.5%；Button/ComboBox/WindowFrame/ProgressBar 0%，MainView 0.009%、StartScene 0.004% | `python scripts/runtime_oracle.py --skip-editor --renderer pixi` |
| 过渡定格 oracle | RefreshButton t0（Rotation）t=0/0.25/0.5/0.75s **4/4 @0.000%**；MainView newVersionShow 0.2/0.5 **0.009%/0.158%**；hideProbe（hide fixture）0.25/0.5 **0.009%/0.009%**；共 **8/8** | `node scripts/transition_fixture.mjs` + `python scripts/runtime_oracle.py --keys scripts/sets/runtime-trans.txt`（`refs/runtime-trans`） |
| movieclip 帧 oracle | McProbe 的 6 帧（loading.jta，21×19）**6/6 @0.000%（0px）**；官方渲染对象是 `FairyEditor.AniSprite`（不是设计 FMovieClip） | `node scripts/movieclip_fixture.mjs` + `python scripts/runtime_oracle.py --keys scripts/sets/runtime-mc.txt
node scripts/spine_mini_fixture.mjs
python scripts/runtime_oracle.py --project C:/Temp/rea-spine --keys scripts/sets/runtime-spine.txt
node scripts/movieclip_playback_smoke.mjs`（`refs/runtime-mc`） |
| movieclip 时序 | `mcTime` 0/50/100/250 → f0/f1/f2/f0（循环），与官方帧 **0px**；显式 `mc` 优先；实时播放帧号推进 | `node scripts/movieclip_playback_smoke.mjs` |
| Spine loader3D | 单 region `MiniSpine` **0.000%（0px）**；复杂 `alien` 软件光栅器 **0.215%**（官方 straight+One；默认 anchor/官方组件固定裁剪，`--search 0`；已过 0.5%） | `node scripts/spine_mini_fixture.mjs` + `python scripts/runtime_oracle.py --project C:/Temp/rea-spine --keys scripts/sets/runtime-spine.txt`（`refs/runtime-spine`）；复杂样本只作文档证据 |
| DragonBones 4.0/5.5 | 4.0 setup pose **913px / 0.190%**、`stand` 单帧 **922px / 0.192%**；5.5 mesh / 5.5 分时间轴 / FFD **3/3 @0.000%（0px）**（资源 width/height/anchor 取 mesh 顶点包围盒 + `align=center/vAlign=middle`；查看器已按 `skeletonAnchor` 平移）；实时播放已接；IK 约束数据尚未求值（idle/walk 实测 0.002%，因目标与链骨同步动画） | `node scripts/dragon_fixture.mjs` + `scripts/dragon_mesh_fixture.mjs`；`python scripts/runtime_oracle.py --project C:/Temp/rea-dragon --keys scripts/sets/runtime-dragon.txt` / `runtime-dragon-mesh.txt`（`refs/runtime-dragon`、`refs/runtime-dragon-mesh`） |
| list 运行时预览 | `listItems=list:5` 渲染 5 项；`__reaSetListItems` 注入 3 项；未给参数/设计态为 0；Pixi/Canvas 0 差异 | `node scripts/list_runtime_smoke.mjs` |
| 五界面验收 | 5/5 PASS：9grid resize/文案/撤销、拖动+新增实例、resize+标题、进子组件改文案、克隆/删除；validation 0/190，10.2 s；官方编辑器重开 code=0、5/5，改后像素 5/5 ≤0.5%（3 个 0，MainView 0.057%、StartScene 0.059%） | `node scripts/p2_5ui_accept.mjs --project C:/Temp/rea-p2-5ui2 --base http://127.0.0.1:7880`；`pick_components --project C:/Temp/rea-p2-5ui2 --capture-official/--capture-ours --diff`（证据在 `C:/Temp/rea-accept5-verify`） |
| 查看器交互 | p2 multi/resize/snap/struct/add/enter 冒烟全 PASS；enter 冒烟的 busy 竞态与 Esc「先清选中再返回」已按现行语义修正 | `scripts/p2_*_smoke.mjs` |
| 过渡 Sound | plays=1、volume=0.5、`/api/asset` URL、停止时 pause | `node scripts/transition_sound_smoke.mjs` |
| movieclip 预览 | Builder/loading.jta 6 帧：播放前进、暂停停住、逐帧、2× 调速、关闭 | `node scripts/movieclip_smoke.mjs` |
| 过渡嵌套 | Transition 动作播放子组件过渡，支持两层递归：Leaf alpha 255→0→停止恢复 255；子过渡 Sound 0.3 只播一次；外层时长不足时自动延长 | `node scripts/transition_nested_smoke.mjs` |
| 过渡动作全集 | Text/Icon 像素变化、停止恢复；Pivot+Rotation 改变 AABB 后归位；Shake 位移后归位；`dataset.transitionActions` 识别 animation/colorfilter/icon/pivot/rotation/shake/skew/text 八类 | `node scripts/transition_actions_smoke.mjs` |
| CI | `.github/workflows/ci.yml` 已配置 fmt/clippy/test/gate --full/vue-tsc | 2026-11-06 用远端同款 Rust **1.99.1** 本地复跑 fmt/clippy/test/gate --full 全过；远端 Actions 待推送后确认 |

`gate --full` 在无 `C:/Temp/fgui-baseline2` / `D:/git-clone/future_lab` 的机器上会明确
warn 并跳过基线/发布字节；已提交的 287 ours 图仍会逐张复算。CI 使用 `--no-baseline`。

> 2026-11-08 List 布局/树/列表项批次门禁指纹：dist **6e508cb6983b8d2e**（50 files / 1,797,754 B）· 后端源码 **9a4573b39e8eb647**（21 files / 388,326 B）· 本机 fgui-http **e8f36c40dd377e98**（10,081,792 B）。
> 287 复算：247 张逐像素一致，最差 GroupPathBar **0.490%**（13 px）；pages 5/5 @0.000%。

## 2. 能力状态

- **P0 XML**：590/590 字节一致；590/590 规范化语义一致；全量 6.9 ms。
- **P1 编辑**：单元素/批量/结构/List `<item>` 编辑；写锁 + 事务 + 回滚；MCP 14 工具。
- **数据完整性**：XML/package.xml/生成组件/manifest 走临时文件 + fsync + rename；
  批次开始前快照，失败/校验新增 error 整批恢复；命令返回 `files` 哈希，客户端撤销带
  `expect`，外部改动时拒绝覆盖；写锁每 60 秒心跳续租，10 分钟无刷新才回收。
  查看器的撤销/重做栈按工程存 localStorage（每工程最多 100 条），刷新后恢复，
  恢复的每条命令仍带原 `expect` 哈希。
- **HTTP**：默认同源；`--token`（X-Rea-Token/Bearer）；`--project` 绑定单工程；
  `--dev` 才开 permissive CORS。静态查看器同源使用无需 CORS。
  `POST /api/publish` 与 MCP `fgui_publish` 共用同一套 from-xml 发布；输出限定工程目录内，
  实测 Basic 52516 B 与官方逐字节一致。
- **MCP**：`set/bulk/struct` 统一走命令层（有 inverse/journal）；新增 `fgui_undo`、
  `fgui_publish`（默认从零发布，可借 baseline 对照）。
- **P2 查看器**：选中/框选/拖拽/吸附/多选/resize/结构编辑/新增元素/进入子组件/撤销栈；
  快捷键：方向键 1px、Shift+方向键 10px、Delete/Backspace 删除、Ctrl+D 克隆、Ctrl+A 全选、
  Esc 清选择（再按返回上级）、Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y；五界面全流程验收 5/5（当前 HEAD 复跑：0 校验错误，10.2 s；官方编辑器重开 5/5、改后像素 5/5 ≤0.5%）。
- **渲染器拆分**：`apps/viewer/src/render/{geometry,text,layout,hit,atlas,transition,overlay,pixi}.ts`；
  文本度量、图集、九宫格、布局/关系、命中、overlay 绘制、过渡数学与 Pixi 后端均已外置；
  `Stage.vue` 保留场景遍历与 pointer 状态机（4815 行，含后续过渡/时间轴/op 记录新增）。
- **过渡预览**：模型 JSON 下发 `<transition>`；查看器“动效”面板可播放
  XY/Rotation/Alpha/Scale/Size/Visible/Color、Pivot/Skew、Text/Icon（组件目标同步标题/图标）、
  Animation（写 `frame`/`playing`，需 movieclip 画布才可见）、Shake（按幅度衰减抖动后归位）、
  Sound（`sound`+`volume`，仅音效的过渡也能播）
  与 Transition（播放目标子组件的另一条过渡；外层时长不足时按子过渡延长），
  支持 ease 名称（Penner 曲线，未知按 Linear）、单项 repeat/yoyo、过渡级 repeat 整轮回绕、
  颜色插值与 autoPlay/autoPlayRepeat；旋转/缩放围绕 `pivot`（缺省 0.5,0.5，`anchor=true` 用原点）；
  ColorFilter/Skew 只写属性——官方 CC 运行时同样不生效（`applyValue` 中 Skew 被注释、ColorFilter 留 TODO）。
  停止后恢复原属性并 pause 音效。`scripts/transition_sound_smoke.mjs` 验收播放一次/音量/停止暂停；
  `scripts/transition_nested_smoke.mjs` 验收两层嵌套：Leaf 的 alpha 255→0→停止恢复 255，
  子过渡 Sound 只播一次；`scripts/transition_actions_smoke.mjs` 验收剩余动作（Text/Icon 可见、
  Pivot+Rotation 与 Shake 改变 AABB 后归位、八类动作被识别）。嵌套覆盖属性动画与 Sound，
  支持递归（深度上限 8）；子过渡 autoPlay 选项未做。Shake 用线性衰减近似官方随机抖动，
  Animation 写 `frame`/`playing`，画布上的 movieclip 会按 `frame` 定格；这是设计态预览，不是官方运行时逐帧复刻。
  纯数学部分在 `apps/viewer/src/render/transition.ts`，由 `scripts/transition_check.mjs` 离线验收
  （已进 `gate --full` 与 CI）。`?flat=1` 抓图不触发 autoPlay，287 门禁不受影响；
  ease 参数为近似值。
- **movieclip 预览 / 帧编辑**：`/api/movieclip` 解 `.jta` 帧与间隔；侧栏“动效资源”
  点击弹窗播放（`loading.jta` 实测 6 帧 / 41ms / 21×19）。画布：运行时按 delay 以 30fps
  循环重绘，`?mcTime=<ms>` 定格到播放时刻、`?mc=<name|id>:<frame>` 定格到帧；纯设计视图画第 0 帧。
  带播放/暂停、上一帧/下一帧、
  帧滑杆、循环开关、0.5×/1×/2× 倍速、按帧间隔计时与总时长；空格播放/暂停，←→ 切帧，
  Esc 关闭。弹窗关闭/切换资源会清计时器。
  预览窗的“编辑帧”进入独立帧编辑器：`GET /api/movieclip/state` 返回帧表 + 纹理字节（base64）+ 文件 hash，
  可复制/删除/拖拽重排/替换图片帧，改 fps/speed/repeatDelay/swing/帧 delay/xy/size；
  对话框内 Ctrl+Z/Ctrl+Y 撤销/重做，保存走 `POST /api/movieclip/save`，`expect` 校验文件未被外部改动；
  `undoSave` 记录保存前的 `.jta` 文档，可把文件恢复到保存前（字节级一致）。
  `cargo test -p fgui-model --lib movieclipedit` 覆盖 loading.jta 无编辑往返逐字节相同、帧/纹理编辑与错误纹理引用；
  `node scripts/shell_movieclip_edit_smoke.mjs` 覆盖预览入口、增删/重排/替换/撤销、保存、撤销保存与 `.jta` SHA1 复原。
- **Graph 多边形 / 正多边形编辑（2026-11-08）**：`apps/viewer/src/render/polygon.ts` 统一
  `points` / `distances` / `sides` / `startAngle` 的解析、默认值与几何；Stage 记录每个 graph
  的局部矩阵与顶点，overlay 画顶点手柄并支持拖拽（`shapeLocked` 时整体平移），
  双击 graph 进入 / 双击空白退出；Shell 的官方 `GraphPropsPanel` 只在
  `verticesEditing=1` 时显示 pointIndex/pointX/pointY/distance/shapeLocked（与官方
  group n82 的 gearDisplay2 语义一致），右键菜单提供 Add Vertex / Delete Vertex。
  polygon 写 `points`；regular 写 `distances`（0..1 半径倍率），`resetAll` 删除
  `distances`。Stage 按官方 `RegularPolygonMesh` 公式绘制正多边形（圆心
  `(min(w,h)/2, min(w,h)/2)`，线宽向内收）；`fgui-publish` 的 graph 解析补上
  `distances`，发布 rawData 不再丢顶点距离。所有编辑走 `/api/commands`，可撤销。
  验收：`node scripts/shell_graph_edit_smoke.mjs`；`cargo test -p fgui-publish --lib xml_graph_regular_distances`。
- **List 控制器 / 滚动条（2026-11-08）**：List 面板的 `selectionController` /
  `pageController` 用原生 select 覆盖官方 `ControllerInput`，选项来自当前组件的
  controllers，空值删除属性；`scrollEdit` 复用官方 `ScrollBarSettingDialog.xml`，
  将 vt/hz 资源合并写 `scrollBarRes`（仅 hz 时 `,hz`、仅 vt 时 `vt`），取消/点外/
  Escape 不写盘。所有写盘走 `/api/commands` 可撤销；预填只做一次，避免输入被空值覆盖。
  验收：`node scripts/shell_list_controller_smoke.mjs`。
- **List 布局 / 树 / 列表项（2026-11-08）**：List 面板的 `layoutEdit` 打开官方
  `Builder/inspectors/popup/ListLayoutPropsPanel.xml`，`autoResizeItem` 写 canonical
  `autoItemSize`（单列/单行默认 true，flow/pagination 默认 false，回默认值删除属性；
  读入兼容 `autoResizeItem` 别名），`foldInvisibleItems` 默认 false、
  `scrollItemToViewOnClick` 默认 true；`treeOption` 在 `treeView=true` 时打开官方
  `TreeSettingsPanel.xml`，`indent` 默认 15、`clickToExpand` 为 0/1/2（否/单击/双击）。
  两个小面板是官方组件原样加载，字段变更即时走 `/api/commands`，每项一条撤销记录。
  `editItems` 打开官方 `ListItemsEditDialog.xml`（688×500）并用与官方行同列的 HTML
  输入层编辑 url/title/icon/name/level；工具栏 add/insert/remove/moveUp/moveDown 只改
  草稿，Apply 一次性提交、Save 提交并关闭、Cancel 丢弃。后端新增 `list_item` 命令
  （insert/remove/move/set/restore，按下标操作 `<list>` 的 `<item>`，无需 id），
  结构/字段/`clearOnPublish` 同一批写入、一条撤销回原字节；发布器同步支持
  `clearOnPublish` 清空列表项。验收：`node scripts/shell_list_items_smoke.mjs`；
  `cargo test -p fgui-model --test list_items`（3 项）；`cargo test -p fgui-publish
  --lib xml_list_clear_on_publish_drops_items`。
- **Spine loader3D**：`@esotericsoftware/spine-canvas@4.2.22` + 官方
  `SpineLoader.cs` 语义（`localPosition=(anchor.x,-anchor.y)`、`scale=1/asset.scale`、
  `frame` 是 0..100 百分比）；JSON/二进制都走 `loader3D`。单 region `MiniSpine`
  **0.000%**；复杂 `alien`（19 slots/20 bones）改用 `render/spineRaster.ts` 的软件
  三角形光栅器（像素中心 + 重心 UV + 双线性 + PMA）后 **0.215%**（官方 straight+One；默认 anchor，`runtime_oracle --search 0` 固定裁剪），
  残差全在纹理 alpha 边缘；旧 0.816/374 是 `choose_crop` 搜索裁剪的测量假象。
  复杂骨架已过 0.5%。DragonBones 4.0 setup pose **0.190%**、`stand` 单帧 **0.192%** 已接；
  5.5 mesh / FFD / 分时间轴 / displayIndex 动画 **3/3 @0.000%**；实时播放已接；
  IK 约束数据尚未求值（idle/walk 0.002%，目标与链骨同步动画时无可见差）。
  细则见 [p3-spine-dragonbones.md](p3-spine-dragonbones.md)。
- **编辑器 UI 闭环**：官方编辑器的界面就是 `D:/ai-work/fgui-agent/FairyGUI-Editor/ui`
  这个 FGUI 工程（`fairygui/FairyGUI-Editor`，Unity，Publish 到
  `../UnityProject/Assets/Resources/UI`）——编辑器发布自己的 UI、再加载它。测试语料
  `fgui_lab` 是同一套 UI 的 **CocosCreator fork**：Basic/Builder 归一化后 748/748 相同
  （CRLF；Builder 多 11 个裸换行 CR），额外带 Test（4 个 lab fixture）/翻译/plugins/ui_dist。
  所以 287 个 Basic/Builder 全部就是编辑器自己的界面；canonical 发布闭环
  Basic 52,516 / Builder 337,744，我方默认从零发布 100.0000%。
- **发布**：decode/encode/atlas/rawData；Basic/Builder 从 XML 从零逐字节一致；
  raw deflate（官方同款）往返测试；sound/misc、spine/dragonbones、font、block3 均有官方字节对照
  （合成包 214/351/238/272/435/762 B 全等）；font 的 `.fnt` 编码成官方大端 rawData；
  block3 按命中掩码生成（2× 降采样、alpha>10、LSB-first）；
  branch 自动发现（`branch-plan`）+ merged/separate 发布（与官方逐字节一致）；压缩往返；
  “改 XML → 从零发布 → 改回 → 与官方字节一致”融合回归（`publish_after_edit_smoke.py`）。
- **导入**：PSD/Spine/DragonBones；导入事务 + 新增 error 回滚；写入原子化。
- **PixiJS 后端（实验，`?renderer=pixi`）**：在 `drawElement`/`drawAtlasText` 绘制时逐 op
  记录（图片含 9grid/tile、loader 的图片、字模图集 drawImage、文字回退、rect/ellipse/polygon、
  list 内容与 chrome），带 Canvas 变换矩阵，所以嵌套组件与旋转也能画。list 按 XML `<item>`
  实例化 defaultItem，内容用 Pixi mask 复刻 Canvas2D 的 margin 裁剪；空列表、设计态占位字、
  纵向/横向滚动条与 grip 走同一份录制（占位字仅设计态）。运行时可用
  `?runtime=1&listItems=<name|id>:<count>` 用 defaultItem 复刻 N 项，或用
  `window.__reaSetListItems(name, [{title,icon,url}])` 注入任意 item 属性（`__reaClearListItems` 清除）；
  这是查看器的数据预览（模拟代码 AddItem），不执行游戏代码、不接真实数据源，设计态忽略。
  `scripts/list_runtime_smoke.mjs` 验收 5 项预览、注入 3 项、设计态忽略、Pixi/Canvas 0 差异。
  验收 `node scripts/pixi_smoke.mjs`：图片、WindowFrame、TextButton 均与 Canvas2D **0 差异**，
  StartScene 的 list 与嵌套整页 Builder/MainView 设计/运行时均 **0.004%**（list 228/227 op，
  MainView 51/50 op）。默认视图（`?flat` 外）的 8px 棋盘背景也由 Pixi 重画，冒烟 **0 差异**；
  `?bg=` 底色同样 **0 差异**。287 组件样本覆盖 **287/287**，**全部逐像素一致（0 差异）**；
  30/61/93 子集同样全 0，287 里已没有 Canvas2D 回退。空组件会生成空 plan，按背景/透明正确落屏。
  批量复算：`node scripts/pixi_coverage.mjs --keys scripts/sets/287.txt --base <viewer>`。
  带 `fileName` 的 SVG、缩放位图与 loader 图标录制 Canvas2D 实际使用的栅格/调色画布，
  硬边 rect 用 1x1 tint 逐条复刻，圆角 rect/椭圆复用 Canvas2D 硬光栅，多边形复用 Canvas2D
  AA 光栅；文字按文本框裁剪，组件根 `overflow="scroll"` 也录 Pixi mask；冒烟中
  SVG 16/24px 两档、WindowFrame/TextButton、椭圆/多边形、裁剪文字均 **0 差异**，
  仅 movieclip 等未覆盖类型回退（冒烟 fixture 验证）。`runtime=1&renderer=pixi`
  也能用：WindowFrame 运行时截图与 Canvas2D 0 差异；官方 runtime oracle（Pixi）在补齐棋盘/
  底色与缩放位图后 **6/6 @1.0% 与 @0.5%**（Button/ComboBox/WindowFrame/ProgressBar 0%，
  MainView 0.009%，StartScene 0.004%）。默认仍 Canvas2D，不参与 287 门禁。

- **View 网格 / 面板 / 大文本（2026-11-08）**：View 菜单补 `Toggle show grid`、`Toggle snap to grid`、
  Library/Favorites/Search/Console/Inspector/Timeline、Reset Layout、Big Text Edit。网格画在
  document overlay（`?flat=1` 不画），大小/亮度来自官方 `CanvasSettingsPanel`，与吸附设置一起存
  workspace localStorage；吸附在拖拽/resize 时按 `gridSize` 取整（Alt 临时关闭，多选 resize 不吸附）。
  面板用 `v-show` 保留内部 Stage，Library 树/类型面板预填在隐藏再显示后仍有效。大文本编辑
  从官方 TextArea 的 `textEdit` 图标打开 `TextInputDialog.xml`，Stage 的 TextArea 改为多行
  textarea；保存走 `/api/commands` 写盘并可撤销，取消不写盘。详见 [p4-shell.md](p4-shell.md) §46。
- **File 菜单剩余项（2026-11-08）**：Open Recent 用官方 `Basic/PopupMenu.xml` 打开动态二级菜单，
  路径来自工程 `settings/Recent.json`（经 `/api/settings`）与浏览器 localStorage 合并；当前工程自动
  置顶，最多 20 条。Revert File 重新请求 `/api/component`，保留仍存在的选中项、清空当前文档
  undo/redo 与动效草稿；无文档时返回 `no-document` 并提示。Import/Export Package 使用官方
  `ImportPackageDialog.xml`（432×507）/ `ExportPackageDialog.xml`（432×453），后端读写
  `.fairypackage` ZIP；导入支持新包与已有包两种模式。Close Window/Quit 只请求 `window.close()`，
  浏览器拒绝时给出明确边界提示，不清空页签冒充关闭（见 §3.9）。

## 3. 未完成 / 明确边界

1. **官方编辑器重新发布对照**：已用进程内 `PublishHandler` 跑通（不依赖 batch 付费功能）。
   改 XML 后官方 vs 我方 `--rotated-wh` 同 52,527 B、**100.0000% 逐字节一致**。
   `--rotated-wh` 对应的是 **`fgui_lab`（CocosCreator fork）当前重发布** 把 rotated sprite
   写成 `(x,y,h,w)`；canonical 编辑器 UI（`ui/`，Unity）用默认 `(x,y,w,h)`，闭环冒烟同样
   **100.0000%**（`scripts/editor_ui_publish_smoke.py`）。`gate --full` 的 Basic/Builder
   继续走 lab 的旧 `ui_dist` + 默认口径。
2. **发布格式**：branch 自动发现已实现：分支名来自 `assets_<branch>/`，分支资源清单在
   `<branch>/<pkg>/package_branch.xml`（`branchDescription`），按 类型+path+name 匹配主干；
   `publish-encode branch-plan` 输出 branches 与 branch id→main id（fixture 验证 `dev`、
   kn7w3→kn7w0、kn7w2→kn7w1）。官方两种发布模式已实测：merged（`branchProcessing=1`）469 B
   （主干 id + 分支内容/尺寸 + item.branches + 单 atlas，item 分支表为空）；separate（=0）806 B
   （主干/分支双 item、branch=dev、双 atlas，item block 的 ver2 分支表含 ["dev"]）。
   **发布接线已完成且逐字节一致**：`--branch-mode merged --branch dev` / `--branch-mode separate`
   （HTTP `branch_mode`/`branch`、MCP 同名字段）；双模式 atlas PNG 均 0 像素差，
   `cargo test -p fgui-publish --test branch_publish` 与 `scripts/branch_publish_smoke.py` 用官方基准回归。
   边界：separate 按 `seperatedAtlasForBranch=true` 生成双 atlas；多分支 atlas 命名只验证了单分支 fixture；
   无主干的 merged 分支资源按自身 id 输出；分支 movieclip/font、`package_branch.xml` 的
   gridTile/duplicatePadding 未与官方对照。现有 `--branches` 仍是显式 block5，不等同这两种模式。
   id 重映射支持显式 map：`publish-encode from-xml --id-map old=new,...`、
   HTTP `id_map` / MCP `id_map`（语义同 OpenFairyGUI `effectiveResourceIds.get(id) ?? id`）。
   构建后重写字符串表及 item/sprite/file 字段，rawData/block3 的字符串下标自动跟随；目标 id 必须唯一
   且为 8 位字母数字；movieclip 帧 id 不重映射。font 的纹理页资源仍依赖工程内图片（rawData 已对齐）；block3 的 SVG 掩码按 package.xml 宽高光栅化（vips 优先、resvg 回退），Probe18 的 block3 29 B 与官方一致；含 SVG 的整包在 atlas trim 元数据上仍可能与官方不同（不影响 block3）。
3. **动效/运行时**：过渡预览（含 Sound、嵌套 Transition 与 Text/Icon/Pivot/Shake/Animation 等剩余动作）、movieclip 逐帧播放已做；
   嵌套 Transition 覆盖属性动画与 Sound，支持递归（深度上限 8）；运行时 oracle 覆盖 6 个组件
   （Canvas2D 6/6 @0.5%；Pixi 6/6 @0.5%）。
   **过渡定格 oracle（2026-11-01）**：`scripts/sets/runtime-trans.txt` 对 RefreshButton t0 的
   0/0.25/0.5/0.75s 四点全部 **0.000%**；MainView `newVersionShow`（Visible true + XY
   y=-34→21）在 0.2/0.5s 为 **0.009%/0.158%**（0.2 等于 MainView 基线文字残差 82px，
   0.5 是 banner 文字/按钮 AA）——位置、尺寸、可见性一致（`refs/runtime-trans`）。
   **hide 的边界**：`newVersionHide` 的目标设计态 `visible=false` 且没有 `Visible true` 项，
   官方 `PlayTransition` 每次从设计态起播，直接播 hide 永远不可见（实测 4.957%/隐藏）。
   用 fixture `hideProbe`（hide + 首帧 `Visible true`，`scripts/transition_fixture.mjs` 注入
   oracle 副本）对照同一组动作：0.25 滑出中途 **0.009%**（banner 上半被 menuBar 遮住）、
   0.5 末帧隐藏 **0.009%**。方法：官方 `TestView:PlayTransition(name)` + `Time.timeScale=0.05`
   慢放（一帧抖动 16ms → 0.8ms，24fps 下约 0.02°）+ 插件实测 elapsed；查看器
   `?runtime=1&trans=<name>&at=<秒>` 定格。顺带修正：预览此前按 60fps 计时，24fps 过渡会快
   2.5 倍（1s 动画只播 0.4s）；定格在 t=end 时也不能按循环回绕到 0（newVersionShow 到位的
   y=21 曾被打回 y=-34）。
   仍非逐帧等价：中间帧靠实时采样（定格已对齐），Shake 用线性衰减近似随机抖动、
   Animation 只写属性、子过渡 autoPlay 未做。
   文档操作/对齐工具（2026-11-06 第二批）：官方 `AlignToolbar` 的 11 个按钮按 owner
   名接到 `menu.edit.*`；多选按包围盒、单选按容器；组按单元移动。`CustomArrangePanel`
   三页（均匀行距/列距/表格）打开即预填当前中位间距；Paste In Center/Place、Replace、
   Show In Library、Convert To Component/Bitmap 均已有写盘与撤销路径。边界（旋转 AABB、
   组尺寸缩放、跨类型替换子节点、转组件的 relation/gear、转位图重叠）见
   [editor-parity.md](editor-parity.md) §5.2。
   **movieclip 画布帧/时序**：`Stage` 已能画 `<movieclip>` 并按 `.jta` delay 在运行时循环播放
   （30fps 重绘）；`?mcTime=<ms>` 定格播放时刻、`?mc=<name>:<frame>` 定格帧。官方渲染对象是
   display tree 里的 `FairyEditor.AniSprite`（改设计 `FMovieClip` 的 frame 不生效；早先 6 张
   refs 全同、oracle 空过，2026-11-01 已修正）；`McProbe` 的 6 帧 **6/6 @0.000%**，
   `mcTime` 0/50/100/250 → f0/f1/f2/f0 与官方帧 **0px**（`refs/runtime-mc`，
   `scripts/movieclip_playback_smoke.mjs`）。侧栏弹窗播放器保留。
   PixiJS 后端已有实验切片（见 §2，287/287 覆盖、全部 0 差异），距替换渲染层仍缺：
   运行时组件覆盖（当前 6 个）、设计态之外的交互语义；List/ComboBox 已可通过
   `window.__reaRuntime` 注入游戏数据（`setListItems/setComboBoxItems/setComboTitle/clear`，
   `PreviewData.json` 作文件型预置），但查看器本身不执行游戏脚本。
   设计视图 287 像素不等于运行时动画覆盖，预览也不等于官方运行时逐帧复刻。
4. **查看器边界**（沿用 `docs/p2.md`）：单选/多选 resize（多选按并集比例缩放，限无旋转/无缩放的根元素；
   单选旋转后仍按 AABB 命中）、嵌套编辑用“进入子组件”。
   撤销/重做栈已按工程持久化，刷新不丢；多选拖动按并集包围盒吸附
   （`p2_multi_smoke.mjs` 覆盖，Alt 仍可临时关闭）；新增图片/组件可选全工程资源，
   跨包写 `pkg="<包 id>"`（实测 Builder 资源插入 Basic 文档后渲染无占位）。
5. **token 与查看器**：已打通——浏览器首次用 `/?token=<token>` 打开后存 localStorage，
   后续 API 走 `X-Rea-Token`、`/api/asset` 走 `?token=`；外部客户端也可用 header/query。
   query token 会出现在访问日志/URL 历史里，生产可优先用 header。
6. **CI**：工作流已提交；远端 Windows runner 已实际运行过，暴露出 Rust 1.99 的
   `clippy::chunks_exact_to_as_chunks`（本地 1.95 不报），已改为 `as_chunks::<2>()`；
   修复后以远端 Actions 结果为准（见 §5.3）。
7. **P4 官方壳边界**：P4.0–P4.39 的官方壳/运行时/命令层已收口；文档操作/对齐工具
   （Align/Same/Uniform/Grid/Exchange/Paste In/Replace/Show In Library/Convert）已于
   2026-11-06 第二批接入真实命令（`shell_layout_smoke`）。ComboBox 下拉、
   ScrollBar 拇指拖动、Tab 焦点遍历、New/Open Project、Cut/Copy/Paste、菜单缩放、
   控制器增删改、浮动文档编辑、Branch 目录增删改都已接真实编辑/写盘命令。
   运行时 List/ComboBox 数据由 `window.__reaRuntime` 注入（游戏侧可调用），
   `PreviewData.json` 仍作文件型预置；查看器不执行游戏脚本。
   2026-11-06 第三批补齐 Library 右键菜单：空文件夹由磁盘目录表达、Set Exported、
   Update Resource、Copy URL/Name、Reveal、Locate Current Document、Package Settings、
   Remove Package（跨包引用保护）、Favorites/Groups（`settings/Library.json`）。
   未实现动作仍返回 `{unsupported:true}`；详见 [p4-shell.md](p4-shell.md) §32/§40/§41/§43。
   2026-11-07 第四批补齐专用属性面板主字段（`shell_type_panels_smoke`）：面板控件名与
   XML 属性名不一致的字段（`cornerRadius→corner`、`columnGap→colGap`、
   `overflow2→overflow`、`treeViewEnabled→treeView`、`repeatX/Y→lineItemCount`、
   `x/y→xy`、`width/height→size`、`pivotX/Y→pivot`、min/max→`restrictSize`）已显式
   映射；下拉/复选/单选/颜色即时写盘，颜色用原生 `input[type=color]` 覆盖官方
   `ColorInputWithPreset`（保留 `#AARRGGBB` alpha）。同时修了三个真实渲染/交互缺口：
   面板切换时 `comboTitle` 覆盖遇到无扩展宿主会抛异常（Group 面板）、复合输入
   `FontSizeInput` 与零尺寸输入宿主（Loader/MovieClip 的 frame）取不到真实输入值、
   高面板缩放后点击/颜色框落点偏移（新增 `Stage.toClientAt` + 面板渲染事件）。
   边界：Com mask/hitTestSource/extentionId、查看器对 Group 布局/图片 fill 的视觉重排
   仍未做；写盘与发布语义不受影响。Graph 多边形点编辑见 §3.11；List 控制器/滚动条、
   布局/树/列表项已在第九/十批补齐（§3.12/§3.13）。
   2026-11-08 第五批补齐 File 剩余项（`shell_file_menu_smoke`）：Open Recent 动态二级菜单
   （`settings/Recent.json` + localStorage）、Revert File 重载并清撤销栈、官方
   Import/Export Package 对话框与 `.fairypackage` ZIP 后端（新包/已有包导入、id 重映射、
   zip-slip 拒绝）、Close Window/Quit 的浏览器边界；详见 [p4-shell.md](p4-shell.md) §45。
   2026-11-08 第六批补齐 View 网格/吸附、面板显隐（Library/Favorites/Search/Console/
   Inspector/Timeline + Reset Layout）、官方 TextArea `textEdit` 大文本编辑与 Canvas Settings
   的 showGrid/snapToGrid/gridSize；详见 §3.9 与 [p4-shell.md](p4-shell.md) §46。
   2026-11-08 第七批补 MovieClip 帧编辑（`shell_movieclip_edit_smoke`）：官方
   `MovieClipEditDialog.xml` 的 fps/speed/repeatDelay/frameDelay/swing 语义、`AniData`
   的 `Load/Save/boundsRect/frameList/spriteList` 与 `.jta` 二进制布局；新增
   `crates/fgui-model/src/movieclipedit.rs`、`GET /api/movieclip/state`、
   `POST /api/movieclip/save`（`expect` 哈希 + 原子写）；详见 §3.8 与
   [p4-shell.md](p4-shell.md) §47。
   2026-11-08 第八批补 Graph 多边形点编辑（`shell_graph_edit_smoke`）：官方
   `GraphPropsPanel` 的 polygonEdit/pointIndex/pointX/pointY/distance/shapeLocked/
   resetAll 接真实命令，画布顶点手柄拖拽与右键 Add/Delete Vertex，polygon 写
   `points`、regular 写 `distances`；`Stage` 补正多边形绘制，发布器补读
   `distances`；详见 §3.11 与 [p4-shell.md](p4-shell.md) §48。
   2026-11-08 第九批补 List 控制器下拉与滚动条资源（`shell_list_controller_smoke`）：
   `selectionController`/`pageController` 原生下拉写盘，`scrollEdit` 打开官方
   `ScrollBarSettingDialog` 写 `scrollBarRes`；详见 §3.12 与 [p4-shell.md](p4-shell.md) §49。
   2026-11-08 第十批补 List 布局/树/列表项（`shell_list_items_smoke`）：
   `layoutEdit` 写 autoItemSize/foldInvisibleItems/scrollItemToViewOnClick，`treeOption`
   写 indent/clickToExpand，`editItems` 用官方对话框壳编辑 `<item>` 的
   url/title/icon/name/level 与 `clearOnPublish`；新增后端 `list_item` 命令与发布器
   `clearOnPublish` 清空语义；详见 §3.13 与 [p4-shell.md](p4-shell.md) §50。

8. **MovieClip 帧编辑边界**：
   - 只编辑 `.jta` 的帧表/纹理表/version 102 头部（version 100 不写；101 保留尾部 bounds）。
     不写 `AniAsset.smoothing/atlas`，这两个是 package.xml 资源设置，不是 `.jta` 字段。
   - 添加图片帧 = 一张图片一帧；未接官方“导入 Sprite 表”（单张 sprite sheet 切多帧）与“导出图片序列”。
   - 替换图片会把新纹理追加到纹理表并只改当前帧引用；旧纹理仍保留在文件里（不做引用计数清理）。
   - 边界宽/高由编辑器字段维护；新增图片只自动扩大，不自动收缩；负坐标帧不重算 bounds 原点。
   - 撤销保存只保留当前会话最近 20 次保存前的文档；关闭对话框后不再可撤销。
   - Library 双击仍是预览（不是直接进编辑器）；编辑器入口是预览窗“编辑帧”或 Library 右键
     “Edit MovieClip...”。

9. **View 网格 / 面板 / 大文本边界**：
   - 网格/吸附只作用于文档 Stage；`?flat=1` 抓图不画网格，287 设计像素门禁不受影响。网格大小/亮度是
     workspace 偏好（localStorage，按工程 key），不写进工程 `settings/`，换浏览器/清存储会丢。
   - 吸附到网格与对齐参考线互斥：开启网格吸附时只按网格取整，不再显示对齐参考线；拖拽吸附并集左上角，
     resize 只吸附被拖的边；多选 resize 不吸附；Alt 仍可临时关闭。
   - 面板显隐只改 shell 布局（`v-show`），不改变工程文件；`Reset Layout` 恢复左栏/右栏/时间轴与
     Library 宽度，不重置网格设置。View 的 Quick Find / Preview Components 仍是原边界。
   - 大文本编辑只编辑当前选中文本/富文本元素的 `text` 纯文本，支持换行；官方对话框里的
     粗体/斜体/下划线/颜色/链接/图片/字号按钮和右侧富文本预览未接，编辑仍是纯文本。
   - 大文本保存会清空当前类型面板的未应用草稿并重新预填；当前文档切换后对话框拒绝写盘。

10. **File 菜单 / 资源包边界**：
   - Export Package 当前导出**整个包**（`assets/<包>/` 全部文件 + package.xml），不做资源/文件夹子集或依赖闭包选择；官方 `ExportPackageDialog` 的树可点选包，但不会只导选中资源。
   - Import Package 的“导入到已有包”会把资源文件扁平放到目标路径（`assets/<包>/<目标路径>/<name>`），不做原文件夹层级复制；同名冲突在写盘前拒绝。导入新包遇到包 id 冲突会生成新 id 并改写包内 `ui://<旧 id>`；导入已有包会为每个资源生成新 id 并改写 `src`/`ui://`，因此不保留外部包对旧 id 的引用。
   - `.fairypackage` 按 ZIP 读取：根目录（或唯一顶层目录）必须有 `package.xml`；预览会列出清单资源与缺失文件，缺失时拒绝导入；条目路径拒绝绝对路径/`..`/盘符。
   - Import Standard Package 目前复用同一 `.fairypackage` 导入流程；rea 不随仓库分发官方内置 BlueSkin 等皮肤包，因此没有“内置包目录”可直接列出。
   - Open Recent 的工程设置是**当前工程的镜像**（用于跨浏览器/跨机器保留），跨工程即时记忆靠 localStorage；打开前会用 `/api/info` 校验路径与包，失效路径会报错而不是静默删除。
   - Close Window / Quit 是浏览器壳边界：只能请求 `window.close()`，无法结束浏览器进程；主标签页通常会被浏览器拒绝，界面明确提示手动关闭。
   - Revert File 只作用于当前文档，且不可撤销（撤销栈已清空）。

11. **Graph 多边形 / 正多边形编辑边界**：
   - 编辑的是当前组件根级（depth=1）graph；顶点坐标是相对元素 `xy` 的局部坐标。
     拖动顶点不会重算元素 `xy/size`，选中框仍是元素矩形；负坐标/超出 size 的顶点允许。
   - `shapeLocked` 是编辑器瞬态（官方 Checkbox），不写 XML；进入/退出编辑或切换选中会复位。
   - `resetAll` 只把 regular 的 `distances` 删回全 1（不是重置 sides/startAngle）；
     改 `sides` 后应用会按新边数补齐/截断 `distances`。
   - Add Vertex 插在右键命中的最近边（没有命中边时插在最后一条边的中点）；Delete Vertex
     最少保留 3 个点；regular 的顶点数由 `sides` 决定，增删按钮不可用。
   - regular 顶点拖拽只能沿半径方向改变 `distances`（0..1）；不支持拖动改变角度
     （角度由 `startAngle`/边数决定）。
   - 顶点编辑的撤销是“一次拖拽/一次增删 = 一条命令”；拖动过程中没有逐帧撤销。
   - 画布顶点手柄支持旋转/缩放矩阵（局部坐标↔画布坐标用逆矩阵），但元素对齐/吸附仍按
     XML `xy`，不做旋转后 AABB。
   - 官方 `EditingVerticesBar` 从当前工程的 `Builder/EditingVerticesBar.xml` 加载；工程没有
     该组件时只显示画布手柄，不影响编辑/写盘。
   - Pixi 后端对 `type=regular` 尚未录制 draw op，会回退 Canvas2D；287 语料没有 regular，
     不影响设计像素门禁。regular 的发布字节尚未与官方 golden 对照（语料无 regular），
     writer 已按 FGUI rawData 格式写 `distances`。
   - 自交多边形的填充沿用 Canvas 非零环绕规则，未复刻官方耳切三角化；普通简单多边形一致。

12. **List 控制器字段 / 滚动条设置边界**：
   - 控制器下拉是原生 `<select>` 覆盖官方 `ControllerInput`，不是官方 PopupMenu 的
     逐像素复刻；只列当前组件 controllers，不提供“新建控制器”；空项删除属性。
   - `scrollEdit` 本批只接 List；写的是 list 的 `scrollBarRes="vt,hz"`（仅 hz `,hz`、
     仅 vt `vt`，都空删除）。Com 面板的滚动设置仍未接。
   - 滚动条对话框预填只执行一次（Stage 每次 render 都会发 rendered）；取消/点外/
     Escape 不写盘，确定后一条撤销记录。

13. **List 布局 / 树 / 列表项编辑边界**：
   - `layoutEdit` 与 `treeOption` 是居中模态承载官方 `ListLayoutPropsPanel` /
     `TreeSettingsPanel` 组件，不是官方贴着按钮弹出的 popover；字段变更即时写盘（面板
     本身没有 OK/Cancel），每项单独一条撤销记录。`treeOption` 只在 `treeView=true` 时
     可用（官方 gearDisplay 同语义）。
   - `autoResizeItem` 写 canonical `autoItemSize`；与布局默认值相同时删除属性，读入仍
     兼容 `autoResizeItem` 别名。`foldInvisibleItems` 只在 true 时写，`scrollItemToViewOnClick`
     只在 false 时写。`indent`/`clickToExpand` 写真实属性（indent 默认 15）。
   - `editItems` 的行输入是自建 HTML 层，叠在官方 `ListItemsEditDialog` 的列表区
     （列位置按官方 `ListItemsEdit_item.xml`：url/title/icon/name/level），不是官方
     `ListItemInput` 控件的逐像素复刻；对话框壳、标题栏、工具条、`clearOnPublish`
     复选框与底部 save/apply/cancel 仍是官方组件。
   - 行字段只覆盖 url/title/icon/name/level；已有项的 `selectedTitle`/`selectedIcon`/
     `controllers`/`isFolder`/`<property>` 等未暴露字段在 `set` 时原样保留。新增项只写
     这五个字段。`add` 追加到末尾，`insert` 插到当前选中项之前；移动/删除只改草稿，
     Apply/Save 才写盘。
   - `save` = 写入并关闭，`apply` = 写入但保持打开，`cancel` 丢弃未应用的草稿；已经
     Apply 过的写入不会因随后 Cancel 而回滚（与官方 Apply 语义一致）。一次 Apply/Save
     的所有结构/字段/`clearOnPublish` 变更是**一条**撤销记录。
   - 后端 `list_item` 的下标是 `<list>`/`<tree>` 直接子级中 `<item>` 的顺序（0 起）；
     不编辑 `<item>` 内部的 `<property>`，也不自动把空列表折回自闭合形态（删除全部项会
     留下 `<list ...></list>`；撤销 add 时可恢复自闭合原样）。
   - 写盘前仍走工程校验：非法 `url`（`ui://` 包 id/资源不存在）会让整批回滚；文档或
     选中列表在对话框打开期间被切换时，Apply 拒绝写入。
   - 发布器新增 `clearOnPublish` 清空 `<item>` 的语义；`autoClearItems` 既有行为不变。
     官方发布字节没有单独的 `clearOnPublish` golden，本批以官方字段语义与本地校验为准。

## 4. 复现

```bash
cargo build --release
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --release
pnpm -C apps/viewer install --frozen-lockfile
pnpm -C apps/viewer typecheck
pnpm -C apps/viewer build
node scripts/gate.mjs --full
node scripts/shell_file_menu_smoke.mjs
node scripts/shell_view_menu_smoke.mjs
node scripts/shell_movieclip_edit_smoke.mjs
node scripts/shell_graph_edit_smoke.mjs
node scripts/shell_list_controller_smoke.mjs
node scripts/shell_list_items_smoke.mjs
cargo test -p fgui-model --test list_items
cargo test -p fgui-model --test packagebundle
cargo test -p fgui-model --lib movieclipedit
cargo test -p fgui-publish --lib xml_graph_regular_distances
# 运行时 oracle（需官方编辑器 + C:/Temp/rea-oracle2）
python scripts/runtime_oracle.py
node scripts/transition_fixture.mjs
python scripts/runtime_oracle.py --keys scripts/sets/runtime-trans.txt
node scripts/movieclip_fixture.mjs
python scripts/runtime_oracle.py --keys scripts/sets/runtime-mc.txt
node scripts/movieclip_playback_smoke.mjs
python scripts/mcp_smoke.py
python scripts/mcp_advanced_smoke.py
python scripts/publish_after_edit_smoke.py
```

## 5. 仍建议优先处理

1. branch merged/separate 发布已接线并与官方 469/806 B 逐字节一致；2026-11-05 已补
   「两分支（dev/prod）」官方 golden：**1143 B 逐字节一致**，atlas id `atlas100`/`atlas101`，
   三张 PNG 0 像素差；并加「两分支 + 无主干资源」`discover` 测试（branches/main_id=None/尺寸）。
   多分支无主干 merged 的官方字节仍只有单分支 fixture。
2. Spine loader3D 已接（`spine-canvas@4.2.22`；对拍临时 4.0.31）：单 region `MiniSpine` **0.000%**；复杂 `alien` 软件光栅器 **0.215%**（已过 0.5%，暂不进门禁）；DragonBones 4.0 setup pose **0.190%**、`stand` 单帧 **0.192%**；5.5 mesh/FFD/分时间轴 **3/3 @0.000%**；实时播放已接，IK 仍未求值。见 [p3-spine-dragonbones.md](p3-spine-dragonbones.md)。
   过渡的 Sound 与 Transition（播放子组件另一条过渡）已实现；嵌套覆盖属性动画与 Sound，支持递归（深度上限 8）；剩余动作类型（Text/Icon/Pivot/Shake/Animation 等）已补齐，Shake 为近似、Animation 写 frame/playing，画布 movieclip 可定格；movieclip 已补画布播放/循环/倍速。
   过渡定格 oracle 已对 RefreshButton t0 四点 **0.000%**（fps/方向/轴心/循环）；下一步可把 `runtime-trans` 扩到
   带 XY/Alpha/Visible 的 MainView 过渡（需先让 TestView 能切页/触发），以及给 movieclip 做官方帧对照。
   **2026-11-05 续**：loader3D 的 `playing="true"` 已接 runtime 循环播放（Spine AnimationState
   时长取模；DragonBones 按 frameRate 推进 bone 帧），`?spineTime` / `?dragonTime` 可定格；
   DragonBones 已补 5.5 mesh / FFD / translate-rotate-scale 分时间轴 / displayIndex 动画
   （`refs/runtime-dragon-mesh` 3/3 0px）；IK 约束仍未求值（见 §3.3 / p3 文档）。
   PixiJS 已按 draw op 渲染（含嵌套、list 裁剪/chrome、SVG/硬边 rect/loader 图标），
   287 样本已全部逐像素一致；下一步补 list 真实数据源接入与运行时覆盖；不要与设计视图门禁混用。
3. 远端 CI：已修掉 Rust 1.99 的 `chunks_exact_to_as_chunks`（fgui-model + fgui-import psd），
   Rust 1.99.1 本地 fmt/clippy/test/gate --full 全过；推送后以 Actions 结论为准。
4. **编辑剩余**：MovieClip 帧编辑的 Sprite 表导入/图片序列导出/`smoothing`/`atlas` 资源设置；
   TTF 字体信息对话框（`TTFFontInfoDialog.xml`）与 BMFont 导入/导出；分支合并回主干/发布时
   自动带入活跃分支（分支切换与分支内编辑已补齐，见 §60）。Library `Open with Default`/`Paste All`/文件夹复制/重命名/删除
   与 Com 的 `mask`/`hitTestSource`/`reversedMask`/`fitSize`/`extentionId` 已补齐
   （`element=""` 的组件根 set 命令 + 文件夹重复/改名/删除 API）；Com `scrollEdit`
   也已补齐（组件根 `vtScrollBarRes`/`hzScrollBarRes`，见 [editor-parity.md](editor-parity.md) §5.15）。List 的
   `layoutEdit`/`treeOption`/`editItems` 已于 2026-11-08 第十批补齐；View 的网格/吸附、
   面板显隐、大文本编辑已于同日补齐；富文本工具按钮与官方富文本预览仍缺。顺序与落点见
   [editor-parity.md](editor-parity.md) §6。
