# 工程与工作台、插件

编号 | 旧项 | 操作 | 我方观察 | 差异或待查 | 状态 | 证据 官/原生 | 源码
--- | --- | --- | --- | --- | --- | --- | ---
CMD-34 | F01 | 新建项目 | 文件 → 新建工程 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-35 | F01 | 打开项目 | 文件 → 打开工程 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-38 | F02 | 新建包 | 文件 → 新建包 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-174 | F02 | 新建组件 | 文件 → 新建组件 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-175 | F03 | 新建按钮 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-176 | F03 | 新建标签 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-177 | F03 | 新建下拉框 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-179 | F03 | 新建进度条 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-180 | F03 | 新建滑动条 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-178 | F04 | 新建滚动条 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-240 | F04 | 新建弹出菜单 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-381 | F04 | 新建窗口框架 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-351 | F05 | 保存文档 | 仅保存激活的第二页，其余三份仍脏 | 仅五标签样本；外部冲突单列 | MATCH | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:406
CMD-352 | F05 | 保存所有文档 | 四份修改全部保存，仍激活第二页 | 仅五标签样本；外部冲突单列 | MATCH | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:406
CMD-107 | F06 | 撤销 | 编辑 → 撤销 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-108 | F06 | 重做 | 编辑 → 重做 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-13 | F07 | 关闭 | 右键第二页，关闭激活页；取消保留，确认后回到第一页 | 仅五标签样本；外部冲突单列 | MATCH | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:406
CMD-14 | F07 | 关闭其他文档 | 保留当前激活的第五页，询问前四页 | 仅五标签三种选择；外改拒写为原生专项 | MATCH | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:406
CMD-15 | F07 | 关闭所有文档 | 关闭全部，询问前四页 | 仅五标签三种选择；外改拒写为原生专项 | MATCH | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:406
CMD-353 | F07 | 关闭当前文档 | 取消保留脏标签；放弃关闭不写盘；保存写盘后关闭 | 仅单标签关闭结果；不含多标签、未提交输入和按钮文案 | MATCH | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:1072
CMD-428 | F07 | 关闭右侧文档 | 以右键第二页为界，仅询问右侧的第三、四页 | 仅五标签三种选择；外改拒写为原生专项 | MATCH | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:406
CMD-475 | F07 | 还原文件 | 有修改时先确认；取消保留输入，确认后恢复原文并清除脏标记 | 原生有意增加放弃修改确认 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:1072
CMD-36 | F09 | 关闭项目 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-311 | F09 | 新建窗口 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-432 | F09 | 最近打开项目 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-226 | F09 | 关闭窗口 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-37 | F10 | 项目设置 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-42 | F10 | 首选项 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-89 | F10 | 恢复默认布局 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-44 | F12 | 关于 | 帮助 → 关于工作台 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-67 | F12 | 检查更新 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-373 | F12 | 教程 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-374 | F12 | 技术支持 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-479 | F12 | 发行说明 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
MENU-assets | F13 | GetSubMenu(assets) | 返回 assets 子菜单 | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观 | MATCH | E4/E4 | crates/plugin-host/src/lib.rs:29
MENU-edit | F13 | GetSubMenu(edit) | 返回子菜单 | 检查同一 Lua 脚本的注册与回调 | UNKNOWN | E3/E2 | crates/plugin-host/src/lib.rs
MENU-file | F13 | GetSubMenu(file) | 返回子菜单 | 检查同一 Lua 脚本的注册与回调 | UNKNOWN | E3/E2 | crates/plugin-host/src/lib.rs
MENU-help | F13 | GetSubMenu(help) | 返回子菜单 | 检查同一 Lua 脚本的注册与回调 | UNKNOWN | E3/E2 | crates/plugin-host/src/lib.rs
MENU-resource | F13 | GetSubMenu(resource) | 返回子菜单 | 检查同一 Lua 脚本的注册与回调 | DIFFERENT | E3/E2 | crates/plugin-host/src/lib.rs
MENU-tool | F13 | GetSubMenu(tool) | 返回子菜单 | 检查同一 Lua 脚本的注册与回调 | UNKNOWN | E3/E2 | crates/plugin-host/src/lib.rs
MENU-view | F13 | GetSubMenu(view) | 返回子菜单 | 检查同一 Lua 脚本的注册与回调 | UNKNOWN | E3/E2 | crates/plugin-host/src/lib.rs
DOC-INIT | F13 | 首次打开的默认选区 | 1 | 仅对比该样本的查询值；不推断其他状态 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
DOC-SELECT | F13 | SelectObject 单选字号对象 | n55 / 1 / n55 / false | 仅对比该样本的查询值；不推断其他状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
DOC-ADDCTL | F13 | View.Document:AddController | GPUI 仅接收控制器名称字符串 | 声明兼容性；不据此推断可视化入口 | DIFFERENT | E1/E2 | crates/plugin-host/src/editor.lua:164
DOC-PASTE | F13 | View.Document:Paste | 断言拒绝 center；仅允许普通粘贴 | 声明兼容性；不据此推断可视化入口 | DIFFERENT | E1/E2 | crates/plugin-host/src/editor.lua:258
DOC-SAVE | F13 | View.Document:Save | 宿主要求人工保存，未暴露 Save | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
DOC-CLOSE | F13 | View.DocumentView:CloseDocument | view 表未注册该方法 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
DOC-SAVEALL | F13 | View.DocumentView:SaveAllDocuments | view 表未注册该方法 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
DOC-MULTI | F13 | View.Document:SetSelection | 只提供 SelectObject | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
DOC-UNSELECT | F13 | View.Document:UnselectAll | doc 表未注册该方法 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
DOC-MOVE | F13 | View.Document:MoveSelection | 只提供单对象 SetXY | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
DOC-COPY | F13 | View.Document:CopySelection | 依赖已有文档剪贴板；跨文档未验 | 声明兼容性；不据此推断可视化入口 | PARTIAL | E1/E2 | crates/plugin-host/src/editor.lua:257
DOC-REMOVE | F13 | View.Document:RemoveObject | 转为单选后删除；引用保护需对照 | 声明兼容性；不据此推断可视化入口 | PARTIAL | E1/E2 | crates/plugin-host/src/editor.lua:256
DOC-SWITCH | F13 | View.Document:SwitchPage | 可切页，联动动作待对照 | 声明兼容性；不据此推断可视化入口 | PARTIAL | E1/E2 | crates/plugin-host/src/editor.lua:170
DOC-OPEN | F13 | View.DocumentView:OpenDocument | 仅组件资源，最多新开 16 个 | 声明兼容性；不据此推断可视化入口 | PARTIAL | E1/E2 | crates/plugin-host/src/editor.lua:280
OBJ-SIZE | F13 | FObject:SetSize | 明确拒绝绕过锁定 | 声明兼容性；不据此推断可视化入口 | DIFFERENT | E1/E2 | crates/plugin-host/src/editor.lua:75
OBJ-SET | F13 | FObject:SetProperty | 白名单和类型校验，字段覆盖不完整 | 声明兼容性；不据此推断可视化入口 | PARTIAL | E1/E2 | crates/plugin-host/src/editor.lua:69
OBJ-ADD | F13 | FComponent:AddChild | 只有从资源创建新对象的入口 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
OBJ-INSERT | F13 | FComponent:AddChildAt | root 表无该方法 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
OBJ-PATH | F13 | FComponent:GetChildByPath | 仅支持直接子项 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
OBJ-DELETE | F13 | FComponent:RemoveChildren | root 表无范围删除 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
CTL-SWAP | F13 | FController:SwapPage | 控制器表无此方法 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
CTL-ADD | F13 | FController:AddPageAt | 仅支持末尾新增 | 声明兼容性；不据此推断可视化入口 | MISSING | E1/E2 | crates/plugin-host/src/editor.lua:46
FLOW-F08-01 | F08 | 两个进程依次改同一属性后保存，检查是否提示冲突 | 同字段外改后拒写，磁盘与本地输入均保留 | 官方后写覆盖；原生拒写保护并提供显式合并 | DIFFERENT | E4/E3 | apps/gpui-viewer/src/workspace/tests.rs:4045
FLOW-F08-02 | F08 | 修改互不重叠字段后合并，检查是否保留双方改动 | 显式合并保留本地文本和磁盘坐标，保存前不改磁盘 | 官方后写覆盖；原生拒写保护并提供显式合并 | DIFFERENT | E4/E3 | apps/gpui-viewer/src/workspace/tests.rs:4045
FLOW-F08-03 | F08 | 解决冲突后撤销一次，核对磁盘基线 | 原生先拒写，选择本地后保存，撤销到 x=14；磁盘和重开均为 24 | 撤销基线不同；官方样本没有显式解决对话框 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:4010
FLOW-F11-01 | F11 | 重启后检查面板宽度 | 视图 → 专注画布 / 显示面板，工具 → 重载界面 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:33
FLOW-F11-02 | F11 | 切换专注模式后还原选区 | 视图 → 专注画布 / 显示面板，工具 → 重载界面 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:33
FLOW-F11-03 | F11 | 切换 125% DPI 检查拖拽命中 | 视图 → 专注画布 / 显示面板，工具 → 重载界面 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:33
PAIR-COUNT | F13 | 子项数 | 32 | 仅对比该样本的查询值；不推断其他状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
PAIR-SIZE | F13 | 设计尺寸 | 270 / 255 | 仅对比该样本的查询值；不推断其他状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
PAIR-DIRTY | F13 | 初始脏标记 | false | 仅对比该样本的查询值；不推断其他状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
PAIR-ORDER | F13 | 子项 ID 顺序 | n17 / n33 / n35 / n42 / n44 / n46 / n113_uebo / n60 / n91_jp7y / n94_jp7y / n92_jp7y / n97_r1st / n98_r1st / n99_r1st / n96_jp7y / n93_jp7y / n63 / n55 / n56 / n58 / n59 / n45 / n114_fnb6 / n100_r1st / n101_r1st / n102_r1st / n103_r1st / n110_r1st / n104_r1st / n105_r1st / n115_l97l / n116_ef64 | 仅对比该样本的查询值；不推断其他状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
PAIR-NAME | F13 | 子项名称 | n17 / n33 / n35 / n42 / n44 / n46 / n113 / text / ubbEnabled / varsEnabled / singleLine / bold / italic / underline / n96 / clearOnPublish / font / fontSize / color / leading / letterSpacing / autoSize / strike / align / btnAlignCenter / btnAlignRight / verticalAlign / n110 / btnAlignMiddle / btnAlignBottom / n115 / inputEdit | 仅对比该样本的查询值；不推断其他状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
PAIR-XY | F13 | 设计坐标 | 4 / 97 / 4 / 123 / 4 / 149 / 4 / 175 / 126 / 175 / 4 / 201 / 4 / 227 / 5 / 4 / 5 / 68 / 29 / 68 / 53 / 68 / 77 / 68 / 101 / 68 / 125 / 68 / 175 / 69 / 180 / 68 / 87 / 95 / 87 / 122 / 87 / 148 / 87 / 173 / 209 / 173 / 87 / 200 / 149 / 68 / 87 / 226 / 111 / 226 / 135 / 226 / 170 / 226 / 162 / 228 / 194 / 226 / 218 / 226 / 87 / 226 / 243 / 69 | 仅对比该样本的查询值；不推断其他状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
PAIR-WH | F13 | 子项宽高 | 80 / 19 / 80 / 19 / 80 / 19 / 80 / 19 / 80 / 19 / 80 / 19 / 80 / 19 / 260 / 60 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 1 / 20 / 22 / 22 / 175 / 22 / nil / nil / nil / nil / 34 / 20 / 34 / 20 / 122 / 20 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 22 / 1 / 20 / 22 / 22 / 22 / 22 / 153 / 22 / 20 / 20 | 仅对比该样本的查询值；不推断其他状态 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1309
SWEEP-SELECTION | F13 | 首次同步选区数量 | 本轮 288 个文档逐项一致，历史基线 282 项不同 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1342
SWEEP-DIRTY | F13 | 初始脏标记 | 本轮 288 个文档逐项一致，历史基线 0 项不同 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1342
SWEEP-ROOT | F13 | 根组件宽高 | 本轮 288 个文档逐项一致，历史基线 1 项不同 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1342
SWEEP-ORDER | F13 | 子对象 ID 顺序 | 本轮 288 个文档逐项一致，历史基线 0 项不同 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1342
SWEEP-XY | F13 | 子对象坐标 | 本轮 2687 个直接子项逐项一致，历史基线 15 项不同 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1342
SWEEP-WH | F13 | 子对象宽高 | 本轮 2687 个直接子项逐项一致，历史基线 404 项不同 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:1342
SIZE-COMPONENT-WIDTH | F13 | 组件省略尺寸：宽度 | 原 219 个差异轴全部与官方同步读值一致 | 只验同步查询；未验稳定帧和渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:408
SIZE-COMPONENT-HEIGHT | F13 | 组件省略尺寸：高度 | 原 219 个差异轴全部与官方同步读值一致 | 只验同步查询；未验稳定帧和渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:408
SIZE-PNG-WIDTH | F13 | 位图省略尺寸：宽度 | 原 40 个差异轴全部与官方同步读值一致 | 只验同步查询；未验稳定帧和渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:408
SIZE-PNG-HEIGHT | F13 | 位图省略尺寸：高度 | 原 40 个差异轴全部与官方同步读值一致 | 只验同步查询；未验稳定帧和渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:408
SIZE-SVG-WIDTH | F13 | 矢量图省略尺寸：宽度 | 原 20 个差异轴全部与官方同步读值一致 | 只验同步查询；未验稳定帧和渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:408
SIZE-SVG-HEIGHT | F13 | 矢量图省略尺寸：高度 | 原 20 个差异轴全部与官方同步读值一致 | 只验同步查询；未验稳定帧和渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:408
SIZE-EXPLICIT-COMPONENT-WIDTH | F13 | 显式尺寸组件：宽度 | 原 59 个宽度差异全部与官方同步读值一致 | 限本批同步回读；不外推多级关联、复杂富文本或渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:360
SIZE-EXPLICIT-TEXT-WIDTH | F13 | 显式尺寸普通文本：宽度 | 原 47 个宽度差异全部与官方同步读值一致 | 限本批首次打开的普通文本尺寸读回，不外推运行时或像素渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:232
SIZE-EXPLICIT-TEXT-HEIGHT | F13 | 显式尺寸普通文本：高度 | 原 58 个高度差异全部与官方同步读值一致 | 限本批首次打开的普通文本尺寸读回，不外推运行时或像素渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:232
SIZE-EXPLICIT-RICH-WIDTH | F13 | 显式尺寸富文本：宽度 | 原 1 个宽度差异全部与官方同步读值一致 | 限本批同步回读；不外推多级关联、复杂富文本或渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:360
SIZE-EXPLICIT-RICH-HEIGHT | F13 | 显式尺寸富文本：高度 | 原 1 个高度差异全部与官方同步读值一致 | 限本批同步回读；不外推多级关联、复杂富文本或渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:360
SIZE-EXPLICIT-GRAPH-WIDTH | F13 | 显式尺寸图形：宽度 | 原 1 个宽度差异全部与官方同步读值一致 | 限本批同步回读；不外推多级关联、复杂富文本或渲染 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/plugin.rs:360
CMD-354 | F07 | 打开前一个文档 | 待查原生独立触发路径 | 快捷键管理器确认功能登记；需实际操作 | UNKNOWN | E1/E0 | apps/gpui-viewer/src/desktop/official.rs:768
SAVE-API-SAME | F08 | Save 同字段 | 拒绝写入；未决定时磁盘与草稿均保留 | 仅进程内直接保存；菜单、文件监听及取消按钮未验 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/buffers.rs:201
SAVE-API-SPLIT | F08 | Save 不同字段 | 拒绝直接写；显式合并后保留 14,6 和本地文本 | 仅进程内直接保存；菜单、文件监听及取消按钮未验 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/buffers.rs:201
SAVE-API-ALL | F08 | SaveAll 第二标签冲突 | 拒绝整批，两份仍脏 | 仅进程内直接保存；菜单、文件监听及取消按钮未验 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/buffers.rs:201
SAVE-API-LOCK | F08 | SaveAll 第二文件锁定 | 回滚第一份，两份仍脏 | 仅进程内直接保存；菜单、文件监听及取消按钮未验 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/buffers.rs:201
SAVE-API-DELAY | F08 | 外改 3 秒后直接保存 | 拒写；取消保留草稿和磁盘，选择本地重试后撤销回 remote | 有意保护；未证明监听器触发或菜单弹窗 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/buffers.rs:201
POINTER-TAB | F07 | 标签页右键关闭 | 四项有入口；批量关闭确认清单和三种选择见 CMD-14、15、428 | 单标签关闭右侧原生置灰；右键单关见 CMD-13 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/pointer.rs:624
SAVE-FAULTS | F05 | 全部保存遇到外部更改或写入失败 | 官方覆盖外部更改，写失败保留单页可重试；原生保留三份草稿及磁盘原文，解除故障后可重试 | 仅 Windows 隔离工程，保存前注入故障，未覆盖崩溃或并发竞态 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/drafts.rs:598
CLOSE-FAULTS | F07 | 关闭全部遇到外部更改或写入失败 | 官方覆盖外部更改，写失败仍关页，重开只见原文；原生保留三份草稿及磁盘原文，解除故障后可重试 | 仅 Windows 隔离工程，保存前注入故障，未覆盖崩溃或并发竞态 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/drafts.rs:598
SAVEPOINT-CLOSEOTHERS | F07 | 返回保存点后关闭其他 | 关闭目标两页；官方列两项，原生仅列实际修改项。官方更新返回保存点文件的修改时间，原生保留 | 有意保留按内容判断的差异；限三页混合样本 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/drafts.rs:275
SAVEPOINT-CLOSERIGHT | F07 | 返回保存点后关闭右侧 | 关闭目标两页；官方列两项，原生仅列实际修改项。官方更新返回保存点文件的修改时间，原生保留 | 有意保留按内容判断的差异；限三页混合样本 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/drafts.rs:275
SAVEPOINT-SAVEALL | F05 | 返回保存点后全部保存 | 保留三页。官方更新返回保存点文件的修改时间，原生保留 | 有意保留按内容判断的差异；限三页混合样本 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/drafts.rs:598
SAVEPOINT-BATCH | F07 | 返回保存点后关闭全部文档 | 官方七次均列入返回保存点的文档，保存时更新其修改时间；原生仅列出并写入实际修改的文档 | 按内容判断是已确认的有意差异；限关闭全部，取消仅验第 1 组 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/drafts.rs:275
SAVEPOINT-CLOSE | F07 | 返回保存点后的关闭提示 | 七处官方提示保存，取消后保留标签；原生直接关闭。干净和未保存对照一致，磁盘字节均不变 | 限单文档关闭；另验官方是与否，原生七处直接关闭。未验证关闭整个窗口 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/drafts.rs:338
SAVEPOINT-HISTORY | F06 | 跨保存点的撤销与重做 | 108 步磁盘几何、选区和历史可用性一致；7 步官方保留未保存标记，原生已清除 | 编辑中打开组的边界刷新时机另有差异；仅核对所测矩形及组，不外推任意 XML | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/buffers.rs:201
NESTED-SAVE | F05 | 嵌套组保存与重开 | 三组均写入内组 100×84、外组 130×94；保存保留编辑层级和历史，重开清空历史 | 限普通自动组及所测几何字段，不比较 XML 字节、重开焦点或编辑中边界刷新时机 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/buffers.rs:201
LAYOUT-HISTORY | F06 | 改选与跨组连续撤销 | 49 步选区、当前组、历史状态及成员几何一致；关闭组后保留外部选区 | 组内第 11、12、14 步原生组宽实时为 80，官方暂为 72，关组后均为 80 | PARTIAL | E4/E4 | apps/gpui-viewer/src/workspace.rs:1890
MENU-assets-ADD | F13 | 注册资源命令 | AddItem 成功，注册命令可派发 | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观 | MATCH | E4/E4 | crates/plugin-host/src/lib.rs:29
MENU-assets-ARG | F13 | 菜单回调参数 | string:rea_parity_asset | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观 | MATCH | E4/E4 | crates/plugin-host/src/lib.rs:29
MENU-assets-REMOVE | F13 | 撤销菜单注册 | RemoveItem 调用正常返回 | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观 | MATCH | E4/E4 | crates/plugin-host/src/lib.rs:29
