# GPUI 原生版与 FairyGUI Editor 功能对齐表

[原子审计、证据与复验队列](parity/README.md) · 下面的 70 行保留作历史索引，不能直接按行统计通过率。

基线：2026-12-16，REA `eddf45c`，Windows，加载本机 Builder / Basic 皮肤。适用于 [rea-gpui-editor](../apps/gpui-viewer/Cargo.toml)。[浏览器版对齐表](editor-parity.md) 与 [共享内核记录](STATUS.md) 分开维护。

**P0 官方重开**：6.1.4 已读回两层组移动、旋转对象平移、百分比位置切页和跨包图片，见末尾复验。表中“过（P0 样本）”仅指该样本中的子操作。原生骨骼预览（A06）已覆盖基础 JSON 骨架；嵌套动效严格对照（T06）仍有差异。

## 怎么读

- 官方参照：本机 `FairyGUI-Editor_Data/StreamingAssets/Locales/en/strings2.xml`（Main View 等段落）及官方 UI 工程 `assets/Builder` 下的 MainView、Toolbar、ObjectToolbar、LibraryView 和各属性面板。文案只用于识别功能，不能证明操作语义。不同版本的增量菜单尚未逐项盘点。
- **GPUI 入口**列给出实际路径或快捷键；“未定位”表示尚未在所查入口找到。“操作”列的 **有** 限于本行场景，**部分** 有已知限制，**缺** 有明确不支持的证据，**待查** 暂无充分证据。一个官方功能可以通过不同的原生入口实现。
- **保存**列记录写入路径：文档＝进入组件草稿，保存后写 XML；资源＝独立写登记或文件；设置＝本机选项；产物＝导出文件；—＝无需保存；?＝未核实。写入路径不代表已做官方兼容验证。
- **官方重开**：待＝需官方重新打开 GPUI 保存的副本并核对字段与表现；过／差＝附样本和结果；—＝无工程写入。原生重载、SDK 对照、历史 Web 重开均不能替代此项。
- 证据中的函数名指向[工作区测试](../apps/gpui-viewer/src/workspace/tests.rs)或各节所链模块。单测验证指定行为，菜单分发只证明接线；连同窗口实测范围见文末。不同粒度的行不折算完成功能百分比。

## 1. 工程、文件、工作台

入口依据：[菜单与工具栏](../apps/gpui-viewer/src/desktop/official.rs)、[工程操作](../apps/gpui-viewer/src/desktop/project.rs)、[保存与关闭](../apps/gpui-viewer/src/desktop/drafts.rs)、[冲突处理](../apps/gpui-viewer/src/workspace/buffers.rs)。

| ID | 官方功能 | GPUI 入口 | 操作 | 保存 | 官方重开 | 证据与边界 |
|---|---|---|---|---|---|---|
| F01 | 新建 / 打开工程 | 启动窗口、文件 → 新建工程 / 打开工程 | 部分 | 资源 | 待 | 新建 Unity 工程，打开目录用新窗口；其他工程模板待查。`native_project_flow` |
| F02 | 新建包 / 组件 | 文件 → 新建包 / 新建组件、资源 → 目标包 | 有 | 资源 | 待 | 跟随文档目录或指定包根。`create_component_preserves_resource_indices_and_history` |
| F03 | 创建扩展组件 | 顶部按钮、标签、下拉框、进度条、滑动条 | 部分 | 资源 | 待 | `CREATE_COMPONENTS` 建空扩展组件；默认子结构与官方模板待比。 |
| F04 | 创建 ScrollBar / PopupMenu / Window Frame | 上述创建列表未定位 | 待查 | ? | 待 | 分别核对模板、默认子项和发布类型。 |
| F05 | 保存 / 全部保存 | 文件 → 保存 / 全部保存 | 有 | 文档 | 过（P0 样本） | `save_tabs`；外部变更时拒绝覆盖。`buffered_failed_batch_keeps_prior_edits_and_journal` |
| F06 | 撤销 / 重做 | 编辑 → 撤销 / 重做 | 有 | 文档 | 过（P0 样本） | 各标签独立，资源操作另计。`independent_history_and_redo_invalidation` |
| F07 | 还原文件 / 关闭文档 | 文件 → 还原文件、关闭当前 | 部分 | 窗口 | — | 单文档关闭的保存、放弃、取消结果与官方一致；还原有修改的文档时先确认，读盘失败保留草稿。批量关闭只询问待关的已修改文档；右侧按右键位置，其他保留激活标签。 |
| F08 | 外部修改冲突 | 查看差异 → 逐字段选择 | 部分 | 文档 | 待 | 顶层普通属性合并，结构变化不自动合并。`conflict_merge_rebases_without_overwriting_disk` |
| F09 | 最近工程 / 关闭工程 / 新建空窗口 | 文件菜单未定位 | 待查 | — | — | 打开另一工程不等同于这些命令。 |
| F10 | 项目设置 / 偏好设置 | 文件、编辑菜单未定位 | 待查 | ? | 待 | 逐页核对适配、通用、快捷键、分支等；发布设置另列。 |
| F11 | 面板布局与显示 | 视图 → 专注画布 / 显示面板，工具 → 重载界面 | 部分 | — | — | 可收起和恢复；独立浮动、停靠和布局恢复待查。 |
| F12 | 关于 / 文档 / 反馈 / 更新 | 帮助 → 关于工作台 | 部分 | — | — | 显示版本状态；其余未在帮助菜单定位。 |
| F13 | 插件面板与插件 API | Builder 检查器 → 插件 → 加载插件 | 部分 | — | — | [Lua 菜单插件](../apps/gpui-viewer/src/desktop/plugins.rs)：手动加载、菜单回调、控制台、卸载与窗口释放。[工程和文档 API](../apps/gpui-viewer/src/workspace/plugin.rs) 支持查包、打开组件、选区、批量增删复制对象、控制器分页、Gear、样式、调层与网格排布。未接 CS、发布钩子或脚本写盘。 |

## 2. 资源库与资源操作

依据：[资源操作](../apps/gpui-viewer/src/workspace/catalog.rs)、[原生皮肤事件](../apps/gpui-viewer/src/desktop/official.rs)、[测试窗口](../apps/gpui-viewer/src/desktop/stage/window_tests.rs)。

| ID | 官方功能 | GPUI 入口 | 操作 | 保存 | 官方重开 | 证据与边界 |
|---|---|---|---|---|---|---|
| L01 | 目录树 / 搜索 / 包筛选 | 资源 → 搜索资源、资源库 → 所有包 | 有 | — | — | 资源树、拆分列表、图层与属性检查器共用可拖动滑块，点击轨道翻页，越界松手结束（`layer_scroll_window`、`library_rail_window`，仅原生）。名称、路径、ID；定位可清除筛选。`package_scope_keeps_empty_packages_and_locate_reveals_other_packages` |
| L02 | 折叠 / 刷新 / 定位 / 跟随文档 | 资源库顶部按钮 | 有 | — | — | 左下角预览随资源单击切换；图片可切换 1:1、查看原图坐标和 RGBA、九宫格线与非零透明度外框（`image_sample_edges`、`resource_dock_window`，仅原生）。支持滚轮锚点缩放（适配的 1–16 倍）、拖动、双击复位、深色/棋盘/浅色背景和 JTA 暂停、前后逐帧（`resource_dock_window`，仅原生验证）。图片、JTA 循环、字体样张、WAV 波形与悬浮卡片共用内容；字体和动画双击打开专用页，音频单击试听。树形和拆分视图悬浮按住 Shift 放大，不展示 URL（`resource_dock_window`）；右键菜单打开时停用预览（`resource_component_hover_window`、`image_hover_window`，仅原生验证）。双击进入组件或沿面包屑返回时清除搜索、展开目录并选中目标 XML；普通标签切换按“跟随文档”开关联动。跨包导航仅原生验证。`component_path_window`。保留草稿，拒绝外部移动冲突。`library_refresh_preserves_open_drafts_and_refuses_external_moves` |
| L03 | 双栏与缩略图 | 两栏显示 → 右下角尺寸 | 部分 | — | — | 列表及小中大图片网格；非图片缩略图待核。`split_library_keeps_direct_files_and_reveals_folded_targets` |
| L04 | 多选与批量导出标记 | 右栏 Ctrl / Shift / Ctrl+Shift、底栏；资源 → 导出标记 | 部分 | 资源 | 过（P0 样本） | 主干同包，改 `package.xml`，不进组件撤销栈。`library_mouse`、`batch_export_is_atomic_and_preserves_drafts` |
| L05 | 导入素材 | 资源 → 导入素材 | 部分 | 资源 | 待 | 图片、字体、音频、JTA；重名拒绝。PSD 分层导入的原生入口待查。`native_project_flow` |
| L06 | 重命名 / 移动 / 复制 / 跨包迁移 | 资源 → 对应命令 | 部分 | 资源 | 待 | 检查冲突、引用和相关文档状态。`catalog_transfer_preserves_references_and_identity` |
| L07 | 目录管理 | 资源 → 新建目录 / 移动所在目录 | 部分 | 资源 | 待 | 输入新路径可改名；递归复制、删除空目录待查。 |
| L08 | 删除和还原 | 资源 → 移入回收站 / 回收站 | 部分 | 资源 | 待 | 关闭文档后确认；备份在 `.rea-trash`，冲突不覆盖。`resource_edits_preserve_ids_protect_refs_and_check_image_bounds` |
| L09 | 收藏、资源组、包设置、移除包 | 资源菜单未定位 | 待查 | ? | 待 | 分别核对右键入口、持久化与依赖保护。 |
| L10 | 依赖查询、复制 URL、更新资源 | 资源菜单未定位 | 待查 | ? | 待 | 内部引用校验不能替代用户可操作的查询和替换。 |
| L11 | 导入 / 导出资源包、标准包 | 文件及资源菜单未定位 | 待查 | ? | 待 | 按 `.fairypackage` 往返验证，单资源导入另计。 |

## 3. 画布、显示列表和快捷键

依据：[画布按键及手势](../apps/gpui-viewer/src/desktop/stage.rs)、[画布模型](../apps/gpui-viewer/src/workspace/canvas.rs)、[组](../apps/gpui-viewer/src/workspace/groups.rs)、[结构命令](../apps/gpui-viewer/src/workspace/structure.rs)。快捷键要求画布有焦点，输入框与运行预览单独处理。

| ID | 官方功能 | GPUI 入口 | 操作 | 保存 | 官方重开 | 证据与边界 |
|---|---|---|---|---|---|---|
| C01 | 点选、框选、多选、全选 | 拖框（相交选择、实时轮廓预览）、Shift 追加、Ctrl 起框、Ctrl+A；双击组件实例进入子组件，点击面包屑跳转或用 Alt+← 返回上级、双击组进入组内编辑；Ctrl+Alt+左键轮选、Alt+右键列出重叠对象；显示列表右键在画布中居中（F）；I 隔离/退出、Shift+I 仅显示/淡化、Esc 退出隔离 | 有 | — | — | 框选选中与选框相交的根级对象；全选可见对象，嵌套内容命中所属实例；进入组后仅命中/显示该组直接成员，Esc 返回上级。`marquee_layout_keyboard_and_clipboard_round_trip`、`marquee_selects_intersecting_roots_and_shift_adds`、组件返回恢复原选区、画布缩放与平移；导航仅原生验证。`component_path_window`、`mouse_ux_window`、`group_context_window`、`overlap_window`、`isolation_window`。隔离固定当前选区或整组，按标签保存；范围外不命中，结构变更自动退出，原生验证，官方待复验。 |
| C02 | 平移、缩放、适合画布 | 比例下拉与精确输入（12.5%–1600%）；Ctrl+0 适合画布、Ctrl+1 实际尺寸、Ctrl+2 适合选区；空格加左键或中键平移；视图 → 导航缩略图（Ctrl+M） | 有 | — | 待 | 舞台右侧、底部滑块支持分轴拖动、轨道翻页及轨道外松手（`stage_rail_window`，仅原生验证）。滚轮以光标为锚点，输入和预设保持视口中心，适合选区按可见成员外框居中。右下缩略图可点击定位、拖动视口、Esc 还原，跟随预览与缩放。原生窗口 `zoom_navigation_window`、`minimap_navigation_window`，官方待复验。 |
| C03 | 拖动与微调、吸附、间距测量 | 边缘/中心对齐、水平/垂直等距吸附和像素标注、Shift 拖动锁轴、方向键 1 / Shift 10、按住 Alt 起拖复制，移动途中按 Alt 暂停吸附、Esc 取消；拖拽/框选近画布边缘自动滚动 | 部分 | 文档 | 过（P0 样本） | 按住 M 悬停测量两轴外框间距，空白处显示到组件或当前组的四边距（仅原生验证，`measurement_window`）；多选右键「精确间距」或 Shift+G，水平固定最左、垂直固定最上；支持负值和一步撤销（`exact_gap_window`，仅原生验证）。多选右键「矩阵排列」或 Shift+M，可设列数、行数、列距和行距，按选区最大宽高定格，逐行或逐列填充，水平和垂直分别对齐；实时预览，Enter 一次提交、Esc 取消（`matrix_layout_window`，仅原生验证，待官方复验）。等距支持居中插入或延续两侧间隔，吸附距离小于 5 屏幕像素；多选和封闭组按外框计算。Alt 拖对象以原件为参照吸附并预览副本，松手一次提交，Esc 取消，保留剪贴板（仅原生验证）。不安全选区拒绝移动；Shift 点击已/未选中项仍切换多选，拖动时锁定主轴；选框锚在设计坐标，平移/自动滚动时跟随画布。`canvas_selects_after_nested_metadata_and_blocks_unsafe_moves`、`auto_scroll_pans_view_and_tracks_marquee_in_design_space`、`mouse_ux_window`、`group_context_window`、`stage::guides::tests` |
| C04 | 尺寸、旋转、轴心 | 八向手柄、Shift 拖角等比缩放、R、Alt+Shift 拖动 | 部分 | 文档 | 过（P0 样本） | 单选、多选按初始选框等比缩放，固定对角并暂停吸附；边中点仅改一轴。已验旋转对象平移；旋转后尺寸编辑仍受限。Shift 行为仅原生验证，待官方复验。`multi_resize_and_external_review`、`mouse_ux_window`、`resize_inherited_window` |
| C05 | 插入对象 / 拖资源入画布 | 对象工具栏，图片与组件拖入 | 有 | 文档 | 待 | 跨包写 pkg，检查间接循环。`object_toolbar_insertions_round_trip`、`structure_image_cross_package_and_indirect_cycle` |
| C06 | 图层选取 / 排序 / 删除 | 显示列表、拖拽行排序（行间插入线、多选整批、列表边缘自动滚动）、编辑 → 上移 / 下移 / 删除、Delete、双击组件行进入子组件、组内编辑上下文 | 部分 | 文档 | 待 | 多选右键「批量重命名」或 Shift+F2，前后缀、起始编号与位数可调；按位置或图层顺序预览，冲突拒绝、一次撤销（`batch_rename_checks_final_names_order_and_history`、`batch_rename_window`，仅原生验证）。拖拽支持目标行上/下半区插入、多选整块移动、列表边缘自动滚动，一步撤销；组内编辑时列表与命中只作用于该组直接成员，重排只替换成员槽位、组外顺序不变。锁定/成员外/搜索筛选时不可拖拽。`structure_rejects_referenced_and_locked_targets`、`layer_drag_reorder_moves_selected_element_and_undoes_cleanly`、`layer_drag_reorders_multi_selection_block_and_undoes`、`layer_scroll_window`、`mouse_ux_window`、`group_context_scopes_canvas_layers_and_reorders_member_slots`、`group_context_window` |
| C07 | 成组 / 解组 / 组布局 | Ctrl+G、Ctrl+Shift+G、双击组进入组内编辑（Esc / 返回上级） | 部分 | 文档 | 过（P0 样本） | 普通组可布局和复制；顶层拖动成员移动两层组，进入组后单选直接成员，在属性面板输入位置（X,Y）或尺寸（宽,高）可预览，取消恢复原状。属性提交与画布移动、缩放、微调均逐层更新普通父组，固定尺寸组停止联动；一次撤销恢复成员与组。`group_property_draft_merges_geometry_and_undoes_once`、`group_context_window`。锁定成员阻止整批移动。联动仅原生验证，待官方复验。`nested_group_bounds_follow_transform_preview_and_history`、`group_operations_layout_and_history`、`group_context_scopes_canvas_layers_and_reorders_member_slots` |
| C08 | 剪贴板 | Ctrl+C / Ctrl+V / Ctrl+Shift+V | 部分 | 文档 | 待 | 同一工程跨组件、跨包复制，保留组与选区内关联；普通粘贴按目标组件逐次偏移 10px，原位粘贴不计次。跨组件拒绝循环引用、缺失的关联目标和源控制器绑定。`clipboard_cross_package_checks_cycles_and_preserves_resource_and_relation`、`component_path_window`。`group_copy_paste_keeps_members_together` 画布与显示列表右键支持剪切（Ctrl+X）、复制副本（Ctrl+D，保留原剪贴板）、阵列复制（Shift+D，原件占首格，多选或闭合组整体复制，逐行或逐列、支持负间距，独立重映射组和关联；最多新增 512 个对象，组内编辑时禁用，实时预览、一步撤销；`array_copy_window`、`array_copy_keeps_group_and_relation_local_to_each_cell`）、批量锁定/解锁、隐藏/显示、进入组件及定位源资源；新增操作仅原生验证。`mouse_ux_window`、`selection_flags_restore_mixed_values_and_keep_gear_protection` |
| C09 | 对齐 / 等距 / 同宽高 / 排列 | 对象工具栏 | 有 | 文档 | 待 | 单选相对组件，等距需至少三个对象。`same_size_and_grid_one_step` |
| C10 | 网格显示、网格吸附、标尺、持久参考线 | 视图 → 网格设置（Ctrl+Alt+G）、显示网格、网格吸附、标尺与参考线（Ctrl+R） | 部分 | — | 待 | 网格间距 1–1024 设计像素，显示与吸附独立，移动按选框左上角、缩放按拖动边吸附。小于 5 屏幕像素时取最近目标，等距时参考线、对象/画布对齐、等间距、网格依次优先。网格按工程与分支保存，参考线再按包与组件隔离（`~/.rea/gpui-canvas-v1/`）；从上/左标尺拖出，拖回原标尺删除，隐藏后暂停参考线吸附。仅原生验证，官方待复验。 |
| C11 | 替换元素 / 转组件 / 转位图 | 组件实例右键 → 替换元件 | 部分 | 文档 | 待 | 共用资源选择器（见 I06），排除自身和原来源，校验循环、按钮覆盖和控制器绑定。右键转换为组件已覆盖嵌套组、布局组和变换样本（见 [提取记录](parity/progress.md)）；转位图待查。 |

## 4. 检查器、控制器与关联

依据：[属性](../apps/gpui-viewer/src/workspace/attributes.rs)、[控制器](../apps/gpui-viewer/src/workspace/controllers.rs)、[关联](../apps/gpui-viewer/src/workspace/relations.rs)、[列表](../apps/gpui-viewer/src/workspace/lists.rs)、[面板](../apps/gpui-viewer/src/desktop/docks.rs)。

| ID | 官方功能 | GPUI 入口 | 操作 | 保存 | 官方重开 | 证据与边界 |
|---|---|---|---|---|---|---|
| I01 | 基本属性 / 多选批改 | 检查器 → 基本 | 部分 | 文档 | 待 | 文本可原位切换单行/多行、选择自动宽高、自动高度、固定尺寸或缩小适应，描边与阴影支持开关、调色、线宽和偏移（`inspector_text_effects_window`，原生图集预览，待官方复验）。基本面板支持九点轴心和单选显式尺寸的检查器比例锁，文字可选择系统/工程字体及预设字号，列表/树可分开改行列间距和流式布局数量（`inspector_special_window`，仅原生验证）。单选基础参数在检查器原位编辑，保留轴标签，支持 Tab 切换、方向键/聚焦滚轮步进、拖拽轴标签、Enter 应用和 Esc 取消。文字样式、图形和图片属性可直接调节，色块直达调色板，图片枚举及列表布局下拉选择；多选按共同属性原位输入（`inline_properties_window`、`batch_properties_window`，仅原生验证）。样式预设库（Shift+P）按工程和分支保存在本机；保存格式刷勾选项、编辑名称和数值、跨组件应用或载入格式刷，应用可一步撤销（`style_presets_window`，仅原生验证）。单选右键「格式刷」或 Shift+B 拾取，勾选颜色、字号、填充、描边和不透明度，点击连续应用或 Shift 多选后应用到选区；Esc 退出，不兼容时整批拒绝（`style_brush_window`、`style_brush_selective_atomic_and_reversible`，仅原生验证，待官方复验）。多选显示共同可编辑属性与混合值；有显式 size 时可单改宽或高并保留另一轴，按类型提供字号、颜色、图形样式及变换等，受控字段排除。无暂存属性时输入可实时预览，整批一步撤销（仅原生验证）。`batch_properties_window`、`batch_properties_merge_axes_and_protect_controlled_fields`、`multi_selection_attributes_are_one_history_step` |
| I02 | 文本与颜色 | 文字样式、颜色选择器 | 部分 | 文档 | 待 | Shift+C 或右键「组件配色」按显式 color / fillColor / lineColor 统计、定位、筛选；资源库右键「批量换肤」支持拆分视图多选及目录递归扫描（最多 256 个组件），逐项勾选、全选或全不选，换肤前后可并排或拖动分隔线对比，父组件预览同步反映子组件勾选状态；滚轮以指针为锚点放大至适配的 16 倍、拖动平移、双击适配；并排、滑动和差异预览共享观察位置，切换组件复位；悬停对照原始像素坐标、前后 HEX、RGBA 及透明度，右键固定后点击复制色值，方向键按原图移动 1 像素、Shift 加方向键移动 10 像素，边缘停靠并同步双放大镜与色值；取样放大镜支持 8×、16×、32× 前后双网格、中心描框和透明棋盘格；差异区域清单显示左上角、外框尺寸与实际变化像素数，支持按位置或像素数升降序、细小 ≤512 / 大块 ≥1024 筛选、分页与点击定位，列表悬停时在预览中显示区域外框；单击变化像素定位到列表对应页和行，命中隐藏项时恢复全部筛选并保留排序；Tab / Shift+Tab 在筛选后的八邻接差异区域间循环，固定首个变化像素、打开双放大镜并在放大时居中（`skin_regions_diagonals_holes_row_edges_and_wrap`、`batch_skin_window`，仅原生验证）。区域对象溯源逐项还原已勾选颜色属性并复验区域像素，显示来源组件、对象名/ID、属性、规则作用域及像素数，支持嵌套引用与分批核对；可逐项排除、恢复来源对象的颜色属性，点「保存例外」按工程、分支、主题及包/组件/对象 ID 与属性在本机持久化；方案库「例外管理」跨主题检索、筛选失效项、确认后批量恢复，组件读错或标识重复列为待核对（`theme_exception_manager_window`，仅原生验证），批量和单组件载入均跳过已保存项，重算父子组件预览和有效数量，全排除组件不生成草稿（`skin_property_exclusion_window`，仅原生验证）（`batch_skin_window`，仅原生验证）；支持高亮变化、只看差异、三档强度和当前组件变化像素占比（忽略全透明 RGB）；仅勾选项生成草稿、按组件撤销；跳过已有草稿、暂存、组内或隔离编辑及无匹配项（`batch_skin_window`，仅原生验证）。跨工程导入按包内路径、对象名称、类型及属性推荐映射，逐条确认，提交前复核；旧文件兼容原 ID 匹配（`theme_mapping_window`，仅原生验证）。「导出 JSON」打包单套规则与例外；导入先预览、同名需改名，可选仅规则，缺失或待核对的例外跳过（`theme_transfer_window`，仅原生验证）。方案库按工程和分支在本机保存命名规则，跨组件载入前显示匹配处数，载入后预览、确认应用或取消（`theme_library_window`，仅原生验证）。「加入主题」保留多条原色到目标色的规则，指定属性优先于全部；整套预览、编辑、移除及一步撤销，支持互换（`color_theme_window`，仅原生验证）。同色按 RGBA 合并，按当前组和隔离范围显示，只替换可编辑项，支持调色板实时预览、Esc 取消及一步撤销（`color_scan_window`，仅原生验证）。调色板提供 HSV 色板、色相及透明度滑块和原色/新色对比。检查器无暂存属性时拖动实时预览，取消还原，使用颜色后再提交属性（`palette_hsv_window`，仅原生验证）。支持 #RRGGBB、#AARRGGBB 和 RGBA（0–255）输入、画布吸色、按工程分支保存收藏和最近使用，可从检查器、格式刷和预设编辑器打开；多选统一换色可一步撤销（`palette_window`、`palette_channels_roundtrip`，仅原生验证）。字号、行距、对齐等；富文本工具和大文本编辑待查。`text_fields_are_validated_and_reversible` |
| I03 | 图片翻转、填充与九宫格 | 图片属性；资源 → 图片缩放 | 有 | 文档、资源 | 待 | 实例填充与源图九宫格分别保存。单图、逐图微调和批量共用本地九宫格预设库；预设并排绘制原图切线与横向两倍拉伸，结合透明边距、低对比带、切线邻域和尺寸适用数提示推荐；批量以首张勾选、可读、未微调图片为参考，推荐须手动载入（仅原生验证）；批量「逐图匹配预设」按图独立评分，相同切线合并判断，异切线分差 ≤12、无可靠候选或全透明时仅供复核，未确认跳过；待复核页并排展示最多三组去重切线及横向两倍拉伸，大图对比共用宽高，支持任一栏拖角同步拉伸、适配及 2/4/8 倍缩放、同步平移、Esc 返回微调，沿分片边界对比原图与目标像素的透明度和预乘色变化，粉/黄标记可疑接缝，点击同步放大定位，支持隐藏标记（采样估算，非 GPU 回读），点击应用后仅跳到下一张勾选待复核图片，保护未应用切线；支持仅待复核、连续微调、保存前检查预设库快照（`batch_grid_matching_window`，仅原生验证）；支持改名、用当前参数更新、二次确认删除、单预设 JSON 导入导出和重名另存（`nine_preset_management_window`、`nine_preset_json_roundtrip`，原生文件选择框待实测）；固定像素保留四边，比例预设按源宽高逐轴换算，越界跳过，已微调优先（`nine_preset_exact_axes_and_rounding`、`nine_slice_window`、`batch_grid_window`，仅原生验证）。主干同包图片多选或目录右键 → 批量九宫格：本地暂存按工程、分支、包和图片 ID 集合隔离，批量参数变化停顿 1.5 秒后写独立自动恢复点，重启资源库提示，正常取消或保存清理本次自动恢复点，保留手动草稿（`batch_grid_autosave_window`，仅原生验证），资源库「九宫格草稿」列出暂存任务、勾选及微调进度、冲突原因，支持命名、修改时间（UTC）、多关键词搜索和类型/冲突筛选，清理自动恢复点需二次确认并校验快照，可刷新和一键恢复原批次（`grid_draft_manager_window`，仅原生验证），处理冲突时按同包唯一 ID 核对，尺寸变化时对照新图切线与三向拉伸，可批量评估三种切法的三向接缝，零接缝且无歧义或同比例优先的方案可一键纳入，保护原微调，支持仅待复核（`grid_bulk_migration_window`，仅原生验证），选择固定边距、等比例或重新推荐后才纳入恢复（`grid_migration_window`，仅原生验证），默认纳入未变化项，移动、换图或切线变化需逐张确认，缺失、歧义和越界跳过，保留原草稿（`grid_draft_partial_window`，仅原生验证），重选同一批可恢复勾选、模式、微调与逐图匹配，替换需确认，清单或源图冲突整批拒绝，恢复可撤销（`batch_grid_draft_window`，仅原生验证）；批量列表、质量检查、智能修复支持 Ctrl+Z / Ctrl+Y（或 Ctrl+Shift+Z）撤销重做，最近 100 步会话历史，连续输入合并，恢复时返回列表，关闭清空（`batch_grid_history_window`、`batch_grid_repair_window`，仅原生验证）；质量检查覆盖勾选项（含配置相同），智能修复在各边内移 1–3 px 范围搜索，三向前后对比，单张或批量采用只更新预览，批量跳过已微调项（原生验证）；按横/纵/双向两倍拉伸的疑似接缝数排序，支持只看异常、连续修正、套用后复查，未检测单列（`batch_grid_quality_window`，仅原生验证）；统一固定边距或逐图推荐，点击原图或横向两倍拉伸图可逐图微调，应用后保留勾选及列表位置，单图设置优先，可恢复跟随批量；微调支持 PgUp/PgDn 循环切换已勾选图片、Ctrl+Enter 应用并继续、仅待处理和进度计数；复核源图后一次写入勾选项。上限 128 张、预览合计 32 Mi 像素（`batch_grid_window`，仅原生验证）。左下角「编辑九宫格」支持拖动四边、中心区精确输入、横向/纵向/双向实时拉伸预览、右图固定对角自由调宽高、预览尺寸输入、透明边距和低对比度切线建议、对称拖线及跨图复制固定边距，取消或保存到资源清单（`nine_slice_window`，仅原生验证）。`radial_image_history_and_reload`、`resource_edits_preserve_ids_protect_refs_and_check_image_bounds` |
| I04 | 图形、描边、独立圆角 | 图形检查器 | 有 | 文档 | 待 | 多选批量描边保留透明度。`batch_shape_strokes_preserve_alpha_and_undo_together` |
| I05 | 多边形顶点与半径 | 图形 → 顶点编辑 / R | 部分 | 文档 | 待 | 拖动、增删、分轴输入、重置；锁定仅当前会话。`polygon_lock_and_axis_history`、`regular_graph_edit_render_and_undo` |
| I06 | Loader 与组件实例 | 装载器来源、实例初始页 | 有 | 文档 | 待 | 图片填充、对齐、实例局部覆盖。实例初始页下拉、按钮标题与图片覆盖在检查器原位编辑。点击「按钮图标」「默认模板」、装载器「图片来源」或 3D 装载器「骨骼来源」打开资源选择器，定位当前值；可按包名、路径、ID 或 URL 搜索（空格分词），悬停或 ↑ ↓ 预览，单击或 Enter 选用，Esc 取消。装载器可解除绑定，按钮图标可恢复「跟随源组件」（`instance_controls_window`）。跨包图标重开见 I06a。`loader_source_options_history_save_and_reload`、`instance_initial_page_is_local_and_preserves_other_overrides` |
| I06a | 按钮实例覆盖图标 | 检查器 → 按钮图标 | 有 | 文档 | 过（资源样本） | 官方按钮与内部 `icon` 装载器均指向跨包图片。 |
| I07 | 列表与树 | 视图 → 列表项 | 部分 | 文档 | 待 | 选择模式、条目、层级、分页；选中条目后可用同一选择器设置或解除条目图标、选中图标。默认模板可跨包搜索并预览组件（见 I06），排除当前组件；选择模式与项目自动尺寸在检查器直接修改（`instance_controls_window`，重开见 I07a）；提升子树有限制。`tree_nesting_keeps_descendants_and_undo`、`paging_binding_persists_renames_and_protects_references` |
| I07a | 跨包列表模板、多选、关闭自动尺寸 | 检查器 → 默认模板、选择模式、自动调整项目尺寸 | 有 | 文档 | 过（资源样本） | 官方实例化一条未单独指定 URL 的列表项；不含树。 |
| I08 | 控制器、页和动作 | 视图 → 控制器 → 管理 | 部分 | 文档 | 待 | 页增删、联动、播放动效；同目标歧义动作拒绝覆盖。`controller_lifecycle_roundtrip`、`action_drafts_validate_children_and_preserve_sibling_actions` |
| I09 | Gear 绑定、编辑、解绑 | 视图 → 属性控制 | 部分 | 文档 | 过（P0 样本） | 单选绝对或百分比位置按页编辑；未覆盖多选受控对象。`gear_bind_edit_drag_unbind_round_trip`、`extended_gears_are_page_local_and_reversible` |
| I10 | 关联与尺寸联动 | 视图 → 关联 | 部分 | 文档 | 待 | 双锚点与百分比传递、冲突拒绝；全组合待验。`dual_anchors_propagate_and_reject_conflicts` |
| I11 | 组件根高级属性 | 组件尺寸、视图 → 原始属性 | 待查 | ? | 待 | 分别检查 mask、hitTestSource、滚动条等可写性；显示 XML 不算可编辑。 |

## 5. 动效、运行预览和专用资源编辑器

依据：[时间轴](../apps/gpui-viewer/src/desktop/timeline.rs)、[关键帧操作](../apps/gpui-viewer/src/workspace/motion.rs)、[运行预览](../apps/gpui-viewer/src/desktop/runtime.rs)、[序列帧](../apps/gpui-viewer/src/desktop/movieclip/draft.rs)、[字体](../apps/gpui-viewer/src/desktop/bitmap_font.rs)、[骨骼信息](../crates/fgui-import/src/skeleton.rs)。

| ID | 官方功能 | GPUI 入口 | 操作 | 保存 | 官方重开 | 证据与边界 |
|---|---|---|---|---|---|---|
| T01 | 新建动效 / 关键帧编辑 | 动效 → 时间轴 → 保存动效 | 有 | 文档 | 待 | 应用后仍需保存文档。`motion_edit_draft_and_history` |
| T02 | 录制、补间与循环 | 时间轴 → 录制 / 循环与标签 | 部分 | 文档 | 待 | 位置、尺寸、透明度、旋转、缩放；复杂接点需表单。`timing_labels_repeat_yoyo_survive_reload` |
| T03 | 跨轨批量移动、缩放、复制 | Shift 多选、拖动、复制与粘贴 | 部分 | 文档 | 待 | 路径帧不能批移；循环、标签、嵌套触发等不能直接复制。`key_clip_offsets_and_conflict_are_atomic` |
| T04 | 路径和贝塞尔 | XY 补间 → 添加 / 编辑路径 | 部分 | 文档 | 待 | 要求显式起止坐标；转帧会丢失路径元数据。`native_path_save_reopen_reedit_and_clear` |
| T05 | 子动效和声音触发 | 子动效触发、添加音效 | 部分 | 文档 | 待 | 可设停止点；声音依赖 Windows 解码，递归引用跳过。 |
| T06 | 嵌套动效播放精度 | 时间轴定位、运行预览 | 部分 | — | — | [严格测试](../crates/fgui-render/tests/nested_testview.rs) 两组各 2 帧偏 1px；SDK 坐标测试通过。 |
| V01 | 按钮、下拉框、滑块、分页、输入 | 工具 → 运行预览 | 部分 | — | — | 按实例隔离；列表行、变换层内输入覆盖待补。退出丢弃试填值。 |
| V02 | 列表、树、嵌套滚动 | 运行预览 → 滚轮、拖动、选择 | 部分 | — | — | 已实现区间选择、惯性、内外容器接管；官方同手势对照待做。 |
| V03 | MovieClip 时钟和音效 | 运行预览 → 暂停 / 静音 | 部分 | — | — | 序列帧时钟可单独暂停；Windows 最多 16 路声音。 |
| A01 | MovieClip 帧编辑 | 打开 JTA → 编辑帧 | 部分 | 资源 | 待 | 101/102 可编辑；旧版只预览，帧草稿历史 64 步。`movie_draft_preview_save_undo_and_conflict` |
| A02 | 序列导入、网格切帧、PNG 导出 | 新建动画、序列帧 → 素材 | 有 | 资源、产物 | 待 | 网格校验，按完整画布输出。`sprite_sheet_preview_import_and_single_undo`、`movie_export_roundtrip_preserves_canvas_and_unsaved_edits` |
| A03 | 序列帧资源设置 | 素材 → 资源设置 | 部分 | 资源 | 待 | 平滑和图集独立保存，不随帧历史撤销。见[设置](../apps/gpui-viewer/src/desktop/movieclip/settings.rs)。 |
| A04 | 位图字体与 TTF | 资源库 → 打开字体 | 部分 | 资源 | 待 | [位图字体](../apps/gpui-viewer/src/desktop/bitmap_font.rs) 支持单页 BMFont 偏移和步进、预览、撤销重做与保存；图集裁切和增删字形未开放。TTF / OTF / TTC 信息只读，集合仅首个字面。 |
| A05 | Loader3D 绑定、动画选取 | 对象工具栏 → 3D 装载器 | 部分 | 文档 | 待 | Spine / DragonBones JSON 可列动画；.skel 只读版本和尺寸，手填动画名。`loader3d_bind_and_reject_missing_dependencies` |
| A06 | 原生骨骼动画播放 | 运行预览 | 部分 | — | — | [骨骼测试](../crates/fgui-render/tests/skeleton.rs)：单页 PNG、Spine JSON region 与 DragonBones JSON image，平移、旋转、缩放、插槽换图与隐藏、按帧定位和循环。未覆盖二进制、网格、遮罩、IK、多页与完整曲线。 |

## 6. 分支、多语言与发布

依据：[分支对照](../apps/gpui-viewer/src/workspace/branch_review.rs)、[工程与发布设置](../apps/gpui-viewer/src/desktop/project.rs)、[工作区](../apps/gpui-viewer/src/workspace.rs)。

| ID | 官方功能 | GPUI 入口 | 操作 | 保存 | 官方重开 | 证据与边界 |
|---|---|---|---|---|---|---|
| P01 | 分支创建、切换、编辑 | 文件 → 工程分支 | 部分 | 资源、文档 | 待 | 新窗口打开，继承项只读，创建副本后可编辑。`branch_buffer_history_registration_and_external_conflicts` |
| P02 | 主干差异与合并 | 工程分支 → 对照主干文件 | 部分 | 文档 | 待 | 主干普通属性和受限独立对象可同步至分支；反向整包合并待验。`branch_append_independent_leaves_and_undo_mixed_batch` |
| P03 | 语言表、XML 导入导出与预览 | 文件 → 多语言 | 部分 | 资源、产物 | 待 | 主干导入，译文存 `.rea-locales`，单独导出，不随发布输出。`repeated_child_locale_is_scoped_to_runtime_and_roundtrips` |
| P04 | 发布设置 | 文件 → 发布设置 | 部分 | 设置 | — | 范围和内容可记入 `.rea-publish-options`；官方设置全页签待核。`publish_options_reload_and_protect_changes` |
| P05 | 发布当前包 / 全部包 / 仅定义 | 文件菜单；顶栏当前包定义 | 有 | 产物 | — | 先保存文档；从磁盘生成并读回定义。`p1_official_ui_packages` 覆盖 Unity / CocosCreator 两种工程的单包、全部包、完整和仅定义。 |
| P06 | 活跃分支发布 | 文件 → 发布设置 → 分支 | 部分 | 产物 | — | 覆盖主干但不修改主干文件；多分支无主干资源需官方样本。`p1_branch_matches_official_definition_and_atlas` 对照 dev 合并发布基准；`separate_branch_official_outputs` 对照单、双分支独立定义和图集。 |
| P07 | 发布时生成代码 | 主干 Unity 发布 | 部分 | 产物 | — | [发布对照](parity/modules/P.md)：支持 C# 生成、SDK 编译及 BindAll 注册验证；主干可选固定目录更新，跳过相同文件并清理未外改的旧生成类，Unity 实例化待验。 |

## 7. 复验与更新

以下是本机基线记录，未纳入版本控制的 out 文件仅供本机追溯。仓库根目录运行，窗口测试需 Windows 图形会话及 Builder 皮肤，使用 GPUI 进程内事件。

```bash
cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml
cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml library_mouse -- --ignored
cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml native_canvas_window -- --ignored --test-threads=1
cargo test --locked --offline -p fgui-render --test motion_testview --test nested_testview
# 已知差异 T06，单独执行，当前预期失败
cargo test --locked --offline -p fgui-render --test nested_testview mixed_fps_strict_parity -- --ignored --nocapture
```

- GPUI 常规测试 125 过、8 跳过（含独立官方重开准备程序和外部发布对照）；另单跑上述两个窗口测试均通过，覆盖资源多选与导出、焦点、微调、预览、拖放、粘贴、删除和撤销。动效常规 5 过、1 跳过，严格项见 T06。
- 原生静态渲染：[复算工具](../crates/fgui-render/examples/sweep.rs)，本机 `out/audit-eddf45c-s_il2y63/results.json`。按预乘合成后通道容差 12、超差像素占比 ≤0.5%，287/287 通过；251 张无超差像素，61 张最大差值为零。
- 窗口：`out/window-parity/round29-report.json` 仅同一 Card 场景，1320×800 / 1600×900 的 RGB 完全一致率 99.5467% / 99.6653%。发布：`out/gpui-g4ah/results.json` 对应的 6 对已有文件字节相同，只证明这些样本，不计作原生界面发布或官方重开的验收。

### P0 实测（2026-12-16，0532995 后工作树）

运行 [官方重开脚本](../scripts/gpui_p0_reopen.py)：

```bash
python scripts/gpui_p0_reopen.py D:/ai-work/fgui-agent/FairyGUI-Editor/ui
```

资源样本（I06a、I07a）：上方命令加 `--resources`。2026-12-18，REA `92bfaea` 工作树，`p0_prepare_resources` 在独立副本的 Builder/RefreshButton 中通过工作区保存按钮图标和列表模板。FairyGUI 6.1.4 重开读回符合预期：Basic/IconButton 的图标和内部装载器均为 `ui://nk9ejx23gcza19`，列表默认模板和唯一实例均为 `ui://nk9ejx23au3n6q`，标题 `Sample`、多选、自动尺寸关闭。证据：`out/gpui-p0-xocvhcle/official.tsv`。仅验官方对象读回，未比对像素。`fgui validate --package Builder --component RefreshButton --strict` 另报原包 `dialogs/HotKeyDefinePanel.xml` 未登记，以及项目约定只允许跨包模板指向 Common（此官方样本使用 Basic）。

默认脚本新建隔离副本，借用 Builder/RefreshButton 资源槽，运行 GPUI 工作区的 `p0_prepare_official_reopen`，再通过官方 Lua 插件读取两页对象。官方 6.1.4 通过，记录：`out/gpui-p0-h4vg9wl8/official.tsv`。此为工作区调用和官方模型读回，未模拟官方鼠标拖动。

- F05/F06/L04：组移动撤销、重做后草稿恢复；单项导出标记即时保存，组件 XML 在显式保存前未变。官方读到 exported=true，图片 URL 为 `ui://nk9ejx23gcza19`。未覆盖全部保存或批量标记的官方重开。
- C03/C04/C07：旋转 30° 的对象移动到 (14,14)，角度不变；内外组及成员整体偏移 (5,3)，官方 groupId 链为 n3 → n4 → n6、n5 → n6。
- I09：200×100 组件的第一页保留 (50,30)，第二页从 (100,75) 移至 (110,70)，保存为 `110,70,0.55,0.7`。锁定成员、循环组和坏比例拒绝写入见 `p0_invalid_drag_never_partially_writes`。

### P1 复验（ca27181 后工作树）

- P05：官方 PublishHandler 在隔离工程发布 Basic 与 Builder。以同一目录下的 project、published 分别设置 FGUI_UI、REA_P1_REFERENCE，运行上面的 GPUI 测试命令，追加 `p1_official_ui_packages -- --ignored`。Unity 记录在 `out/gpui-p1-6lyemibu`，CocosCreator 在 `out/gpui-p1-7up1be_r`。检查这两包的文件清单、定义字节和所有图集 RGBA。P06 用仓库内 dev 合并发布官方基准，未重采分支。
- A06：运行 `cargo test --locked --offline -p fgui-render --test skeleton`；7 项通过：含 Spine 纯换图动画计时、皮肤回退、空附件隐藏，DragonBones 换图及隐藏的帧边界，两种格式的缩放插值。MiniSpine 单区域静态图与官方 TestView 16×16 参考图逐像素一致。运行预览的帧动画按钮共用序列帧和骨骼时钟。
- T06：同一时刻两套参考坐标不同。第二实例 Mixed 第 14、18 帧，Control 第 14、16 帧，TestView 的左边界依次为 8、8、8、24，SDK 为 9、9、9、25。按子轨道速度 192 px/s 计算，这四个采样点分别比半像素取整边界晚 4.463、4.596、4.763、4.729 ms（按记录时间计算，非实测延迟）。保留 SDK 采样和独立严格断言，待补采子实例实际时钟。

### P2 字体与插件（acb5b46 后工作树）

- A04：`single_page_atlas_metrics_roundtrip_and_conflicts` 检查单页字形度量保存重读、撤销重做、图集缩小、额外字段和外部冲突。官方重开另验。
- F13：[每周活动面板](../tools/gpui-weekly-panel/main.lua) 从数据生成 16 个直接子对象。`lua_weekly_panel_roundtrip` 核对样式、层级、渲染、撤销重做及原生保存重开；`lua_grid_style_and_layer_identity` 覆盖异尺寸网格与调层后的对象引用；`lua_invalid_panel_style_restores_draft` 覆盖无效样式和 Gear 约束。布局为一次性坐标计算，未验证官方实机重开。
- F13：[三行状态标签](../tools/gpui-batch-labels/main.lua) 使用 GPUI 简化接口创建控制器并为复制出的三行绑定 gearText。`lua_batch_labels_undo_save_and_reopen` 验证单步撤销、重做、保存和原生重开；`lua_batch_rollback_and_identity` 检查插入、删除后对象引用以及失败时恢复已有草稿和重做栈。官方 XML 形参和 Unity 向量未接入，未做本例官方实机重开。
- F13：`lua_project_and_document_transaction` 覆盖后台打开、选区、批量改字和坐标、撤销重做、显式保存、脚本失败回滚和旧对象失效；`native_canvas_window` 在窗口插件中读取当前文档。`official_hello_world` 用官方原版插件核对注册、回调输出、卸载；`duplicate_menu_ids_are_local_and_changed_manifest_needs_refresh` 覆盖同名菜单与清单变更。`plugin_scan_distinguishes_missing_and_unsafe_entries_without_running_code` 在隔离目录检查有效、缺失、越界和错误清单，刷新后重新读取。

### 下一批验收（真实业务样本与官方同手势）

1. **P0 写盘与重开**（F05、F06、L04、C03、I08、I09）：复制含跨包图片、两页控制器的业务工程。原生改图层位置和第二页 Gear，撤销再重做，标记资源导出。核对保存前后组件 XML 与包登记；官方打开同一副本，分别检查两页、引用与导出标记。
2. **P0 编辑边界**（C04、C07、I09）：分别用旋转对象、两层组、百分比坐标测试拖动；记下官方操作与结果。原生拒绝时确认草稿和磁盘均无部分写入。
3. **P1 发布与预览**（P05、P06、T06、A06）：相同设置分别发布到独立目录，比对定义、图集和附属文件；动画按相同实例、时间、皮肤与循环状态比较，区分 SDK 和官方 TestView。

更新时保留 ID；每次补证记录“日期、REA 提交、官方版本、样本、操作、预期与实际、证据路径”。同一行内子功能结论不同时拆行；只有实际完成官方重开才将“待”改为“过”或“差”。
