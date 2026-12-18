# 已给判断的逐项证据

仅展示有状态判断的条目。匹配仅指列出的同样本查询、插件调用或发布轴；缺失包括明确限制的插件接口。来源 ID 需在 data 目录相应索引查找，路径相对于本目录或仓库根。

编号 | 操作 | 判断 | 依据 官/原生 | 官方证据 | 原生证据 | 适用范围
--- | --- | --- | --- | --- | --- | ---
CMD-351 | 保存文档 | MATCH | E4/E4 | evidence/menus-official.tsv | evidence/menus-native.tsv | 仅正常菜单操作，外改与文件锁见 SAVE-API 和 FLOW-F08
CMD-352 | 保存所有文档 | MATCH | E4/E4 | evidence/menus-official.tsv | evidence/menus-native.tsv | 仅正常菜单操作，外改与文件锁见 SAVE-API 和 FLOW-F08
CMD-13 | 关闭 | MATCH | E4/E4 | evidence/menus-official.tsv | evidence/menus-native.tsv | 仅正常菜单操作，外改与文件锁见 SAVE-API 和 FLOW-F08
CMD-14 | 关闭其他文档 | MATCH | E4/E4 | evidence/tabs-official.tsv | evidence/tabs-native.tsv | 逐项核对确认清单、标签、激活项和磁盘文本；不含保存失败时的官方行为
CMD-15 | 关闭所有文档 | MATCH | E4/E4 | evidence/tabs-official.tsv | evidence/tabs-native.tsv | 逐项核对确认清单、标签、激活项和磁盘文本；不含保存失败时的官方行为
CMD-353 | 关闭当前文档 | MATCH | E4/E4 | evidence/documents.tsv | evidence/documents-native.tsv | 官方 QueryToCloseDocument 与原生文件菜单；三种选择逐项比较
CMD-428 | 关闭右侧文档 | MATCH | E4/E4 | evidence/tabs-official.tsv | evidence/tabs-native.tsv | 逐项核对确认清单、标签、激活项和磁盘文本；不含保存失败时的官方行为
CMD-475 | 还原文件 | DIFFERENT | E4/E4 | evidence/documents.tsv | evidence/documents-native.tsv | 还原后模型和磁盘结果一致；原生保留二次确认，损坏 XML 不清除草稿
CMD-25 | 删除 | DIFFERENT | E4/E4 | evidence/menus-official.tsv | evidence/menus-native.tsv | 仅主干隔离样本，不代表分支与运行时
CMD-5 | 全选 | PARTIAL | E4/E3 | evidence/clipboard-menu-official.tsv | progress.md | 仅比较成员集合与坐标；不含副本命名和历史合并
CMD-6 | 移至顶层 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-7 | 上移一层 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-8 | 下移一层 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-9 | 移至底层 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-2 | 复制 | PARTIAL | E4/E3 | evidence/clipboard-menu-official.tsv | progress.md | 仅比较成员集合与坐标；不含副本命名和历史合并
CMD-3 | 粘贴 | PARTIAL | E4/E3 | evidence/clipboard-menu-official.tsv | progress.md | 仅比较成员集合与坐标；不含副本命名和历史合并
CMD-104 | 粘贴到中心位置 | PARTIAL | E4/E4 | evidence/clipboard-official.tsv | apps/gpui-viewer/src/workspace/canvas.rs:969 | 仅比较两矩形的坐标和副本选区，不含新名称及多次粘贴的撤销合并
CMD-139 | 均匀列距 | MATCH | E4/E4 | evidence/spacing-official.tsv | evidence/spacing-native.tsv | 官方对齐工具栏进程内点击，原生工作区命令。固定间距与保留两端的等距分布为不同入口。
CMD-310 | 表格排列 | MATCH | E4/E4 | evidence/table-official.tsv | evidence/table-native.tsv | 官方工具栏进程内点击，另见 evidence/table-touching.tsv。原生工作区回放及窗口预览、取消和确认。
CMD-364 | 左对齐 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-365 | 左右居中对齐 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-366 | 右对齐 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-367 | 上对齐 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-368 | 上下居中对齐 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-369 | 下对齐 | DIFFERENT | E4/E4 | evidence/mixed-layout-official.tsv | evidence/mixed-layout-native.tsv | 普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、evidence/layout-native.tsv。三选见 evidence/triple-layout-official.tsv、evidence/triple-layout-native.tsv。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。
CMD-370 | 相同宽度 | MATCH | E4/E4 | evidence/spacing-official.tsv | evidence/spacing-native.tsv | 官方对齐工具栏进程内点击，原生工作区命令。固定间距与保留两端的等距分布为不同入口。 限制样本见 evidence/bounds-official.tsv 和 evidence/bounds-native.tsv，只比同宽同高，不含拖拽。 连续操作及撤销顺序见 evidence/follow-up-official.tsv 和 evidence/follow-up-native.tsv。
CMD-371 | 相同高度 | MATCH | E4/E4 | evidence/spacing-official.tsv | evidence/spacing-native.tsv | 官方对齐工具栏进程内点击，原生工作区命令。固定间距与保留两端的等距分布为不同入口。 限制样本见 evidence/bounds-official.tsv 和 evidence/bounds-native.tsv，只比同宽同高，不含拖拽。 连续操作及撤销顺序见 evidence/follow-up-official.tsv 和 evidence/follow-up-native.tsv。
CMD-382 | 交换位置 | PARTIAL | E4/E4 | evidence/bounds-official.tsv | evidence/bounds-native.tsv | 原生工作区回放；双选菜单实点和重开见 POINTER-EXCHANGE。 连续操作及撤销顺序见 evidence/follow-up-official.tsv 和 evidence/follow-up-native.tsv。
CMD-436 | 均匀行距 | MATCH | E4/E4 | evidence/spacing-official.tsv | evidence/spacing-native.tsv | 官方对齐工具栏进程内点击，原生工作区命令。固定间距与保留两端的等距分布为不同入口。
MENU-assets | GetSubMenu(assets) | MATCH | E4/E4 | evidence/assets-menu.tsv | evidence/assets-menu.tsv | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
MENU-resource | GetSubMenu(resource) | DIFFERENT | E3/E2 | evidence/official.tsv | crates/plugin-host/src/lib.rs | 本条对比子菜单内部名称查询，不涉及菜单点击
DOC-INIT | 首次打开的默认选区 | DIFFERENT | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
DOC-SELECT | SelectObject 单选字号对象 | MATCH | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
DOC-ADDCTL | View.Document:AddController | DIFFERENT | E1/E2 | PLUGIN-API-b4cbc51bf00395 | crates/plugin-host/src/editor.lua:164 | 状态仅针对所列操作和证据范围
DOC-PASTE | View.Document:Paste | DIFFERENT | E1/E2 | PLUGIN-API-900b2be5926b41 | crates/plugin-host/src/editor.lua:258 | 状态仅针对所列操作和证据范围
DOC-SAVE | View.Document:Save | MISSING | E1/E2 | PLUGIN-API-4b421c4f54798b | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
DOC-CLOSE | View.DocumentView:CloseDocument | MISSING | E1/E2 | PLUGIN-API-c26491d50fc580 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
DOC-SAVEALL | View.DocumentView:SaveAllDocuments | MISSING | E1/E2 | PLUGIN-API-5ab0cbb385d8c7 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
DOC-MULTI | View.Document:SetSelection | MISSING | E1/E2 | PLUGIN-API-1ef24a837f6e8f | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
DOC-UNSELECT | View.Document:UnselectAll | MISSING | E1/E2 | PLUGIN-API-2dac1ab7672b8f | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
DOC-MOVE | View.Document:MoveSelection | MISSING | E1/E2 | PLUGIN-API-dac2592ba8b9e9 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
DOC-COPY | View.Document:CopySelection | PARTIAL | E1/E2 | PLUGIN-API-8d2df5158ef0fe | crates/plugin-host/src/editor.lua:257 | 状态仅针对所列操作和证据范围
DOC-REMOVE | View.Document:RemoveObject | PARTIAL | E1/E2 | PLUGIN-API-761b229c320e68 | crates/plugin-host/src/editor.lua:256 | 状态仅针对所列操作和证据范围
DOC-SWITCH | View.Document:SwitchPage | PARTIAL | E1/E2 | PLUGIN-API-45c88149787fca | crates/plugin-host/src/editor.lua:170 | 状态仅针对所列操作和证据范围
DOC-OPEN | View.DocumentView:OpenDocument | PARTIAL | E1/E2 | PLUGIN-API-09771b72574676 | crates/plugin-host/src/editor.lua:280 | 状态仅针对所列操作和证据范围
OBJ-SIZE | FObject:SetSize | DIFFERENT | E1/E2 | PLUGIN-API-1c6d79f77e9076 | crates/plugin-host/src/editor.lua:75 | 状态仅针对所列操作和证据范围
OBJ-SET | FObject:SetProperty | PARTIAL | E1/E2 | PLUGIN-API-f37129c6cb0f5b | crates/plugin-host/src/editor.lua:69 | 状态仅针对所列操作和证据范围
OBJ-ADD | FComponent:AddChild | MISSING | E1/E2 | PLUGIN-API-be9506a9b98298 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
OBJ-INSERT | FComponent:AddChildAt | MISSING | E1/E2 | PLUGIN-API-d05c724535e738 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
OBJ-PATH | FComponent:GetChildByPath | MISSING | E1/E2 | PLUGIN-API-9cea02d0eb5dc2 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
OBJ-DELETE | FComponent:RemoveChildren | MISSING | E1/E2 | PLUGIN-API-bcd1e12db863a1 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
CTL-SWAP | FController:SwapPage | MISSING | E1/E2 | PLUGIN-API-76567f14c0cf47 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
CTL-ADD | FController:AddPageAt | MISSING | E1/E2 | PLUGIN-API-33af3113212992 | crates/plugin-host/src/editor.lua:46 | 状态仅针对所列操作和证据范围
FLOW-F08-01 | 两个进程依次改同一属性后保存，检查是否提示冲突 | DIFFERENT | E4/E3 | evidence/documents.tsv | evidence/save.tsv | 官方真实双进程；原生使用隔离外写模拟，未对比窗口焦点
FLOW-F08-02 | 修改互不重叠字段后合并，检查是否保留双方改动 | DIFFERENT | E4/E3 | evidence/documents.tsv | evidence/save.tsv | 官方真实双进程；原生使用隔离外写模拟，未对比窗口焦点
FLOW-F08-03 | 解决冲突后撤销一次，核对磁盘基线 | DIFFERENT | E4/E4 | evidence/undo-official.tsv | evidence/undo-native.tsv | 比较同字段竞争保存后撤销结果；官方双进程，原生两个独立工作区。未验证官方手选冲突解决
FLOW-T06-01 | 混合帧率第二子实例逐帧坐标 | DIFFERENT | E3/E3 | evidence/strict.md | crates/fgui-render/tests/nested_testview.rs:174 | 状态仅针对所列操作和证据范围
FLOW-P05-01 | Unity 发布时比较定义字节 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；Basic_fui.bytes，52516 B，SHA-256
FLOW-P05-02 | CocosCreator 发布旋转图集比较 RGBA | MATCH | E4/E4 | evidence/p0-artifacts.tsv | evidence/p0-artifacts.tsv | 沿用官方产物，原生重跑；见 methodology.md
FLOW-P05-03 | 仅发布定义时核对旧图集时间戳 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；仅检查上一次完整输出，目录策略另计
FLOW-P06-01 | 合并分支发布核对覆盖优先级 | MATCH | E4/E4 | evidence/p0-artifacts.tsv | evidence/p0-artifacts.tsv | 沿用官方产物，原生重跑；见 methodology.md
FLOW-P06-02 | 独立分支发布检查主干引用 | MATCH | E4/E4 | evidence/p0-artifacts.tsv | evidence/p0-artifacts.tsv | 只判定产物；基准版本未重新采集
FLOW-P07-01 | 启用代码生成并核对输出文件与类名 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
FLOW-P07-02 | 修改组件名后检查旧代码处理策略 | MATCH | E4/E4 | evidence/rename.json | evidence/incremental.json | 仅 Unity Basic 发布产物；仅主干固定更新模式；XYInput → XYRenamed，旧类未经外部修改
BIND-0005 | CTRL+A 全选 | PARTIAL | E3/E3 | evidence/official.tsv | evidence/focus-keys-native.tsv | evidence/focus-keys-official.tsv 仅为修饰键诊断，不作为快捷键结果
BIND-0006 | CTRL+SHIFT+A 取消全选 | PARTIAL | E3/E3 | evidence/official.tsv | evidence/focus-keys-native.tsv | evidence/focus-keys-official.tsv 仅为修饰键诊断，不作为快捷键结果
PAIR-COUNT | 子项数 | MATCH | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
PAIR-SIZE | 设计尺寸 | MATCH | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
PAIR-DIRTY | 初始脏标记 | MATCH | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
PAIR-ORDER | 子项 ID 顺序 | MATCH | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
PAIR-NAME | 子项名称 | MATCH | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
PAIR-XY | 设计坐标 | MATCH | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
PAIR-WH | 子项宽高 | DIFFERENT | E4/E4 | evidence/official.tsv | evidence/native.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
SWEEP-SELECTION | 首次同步选区数量 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-open.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
SWEEP-DIRTY | 初始脏标记 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-open.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
SWEEP-ROOT | 根组件宽高 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-open.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
SWEEP-ORDER | 子对象 ID 顺序 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-open.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
SWEEP-XY | 子对象坐标 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-open.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
SWEEP-WH | 子对象宽高 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-open.tsv | 仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数
SIZE-COMPONENT-WIDTH | 组件省略尺寸：宽度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-inherited.tsv | SWEEP-WH 子项，样本可交叠；不计作新增差异对象
SIZE-COMPONENT-HEIGHT | 组件省略尺寸：高度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-inherited.tsv | SWEEP-WH 子项，样本可交叠；不计作新增差异对象
SIZE-PNG-WIDTH | 位图省略尺寸：宽度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-inherited.tsv | SWEEP-WH 子项，样本可交叠；不计作新增差异对象
SIZE-PNG-HEIGHT | 位图省略尺寸：高度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-inherited.tsv | SWEEP-WH 子项，样本可交叠；不计作新增差异对象
SIZE-SVG-WIDTH | 矢量图省略尺寸：宽度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-inherited.tsv | SWEEP-WH 子项，样本可交叠；不计作新增差异对象
SIZE-SVG-HEIGHT | 矢量图省略尺寸：高度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-inherited.tsv | SWEEP-WH 子项，样本可交叠；不计作新增差异对象
SIZE-EXPLICIT-COMPONENT-WIDTH | 显式尺寸组件：宽度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-relations.tsv | 按 URL 和子项 ID 比对本轮回读，含原已一致的轴，未回写 XML
SIZE-EXPLICIT-TEXT-WIDTH | 显式尺寸普通文本：宽度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-pages.tsv | TimelineView.n30 读取 status 首个页面，见 evidence/controller-pages.tsv
SIZE-EXPLICIT-TEXT-HEIGHT | 显式尺寸普通文本：高度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-pages.tsv | TimelineView.n30 读取 status 首个页面，见 evidence/controller-pages.tsv
SIZE-EXPLICIT-RICH-WIDTH | 显式尺寸富文本：宽度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-relations.tsv | 按 URL 和子项 ID 比对本轮回读，含原已一致的轴，未回写 XML
SIZE-EXPLICIT-RICH-HEIGHT | 显式尺寸富文本：高度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-relations.tsv | 按 URL 和子项 ID 比对本轮回读，含原已一致的轴，未回写 XML
SIZE-EXPLICIT-GRAPH-WIDTH | 显式尺寸图形：宽度 | MATCH | E4/E4 | evidence/sweep-official.tsv | evidence/sweep-relations.tsv | 按 URL 和子项 ID 比对本轮回读，含原已一致的轴，未回写 XML
BASIC-RENAME-SERIAL | 多选名称 # 自动编号 | MATCH | E4/E4 | evidence/serial-official.tsv | evidence/serial-native.tsv | 官方固定图层与位置，变更选择顺序后复测 item_# 并检查 XML。Shift+F2 仍支持图层和空间排序。
PUB-DESC-BYTES | 仅定义发布字节 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；仅定义模式也与完整定义相同
PUB-ATLAS-RGBA | 完整图集 RGBA 摘要 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；1024×512，PNG 解码后逐通道 SHA-256
PUB-ATLAS-PNG | PNG 文件字节 | DIFFERENT | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；仅文件编码不同，不推断像素损失
PUB-DESC-DIR | 仅定义发布目录策略 | MATCH | E4/E4 | evidence/publish.json | evidence/incremental.json | 仅 Unity Basic 发布产物；仅主干固定更新模式；默认仍每次新建
PUB-CS-NS | 命名空间 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
PUB-CS-BASE | 扩展组件继承 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
PUB-CS-URL | 组件 URL | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
PUB-CS-FACTORY | 组件创建工厂 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
PUB-CS-CONTROLLER | 控制器索引 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
PUB-CS-CHILD | 跳过匿名成员后保留子项索引 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
PUB-CS-BINDER | Binder 注册完整性 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
PUB-CS-DESC | 仅定义模式重生成代码 | DIFFERENT | E4/E4 | evidence/publish.json | evidence/incremental.json | 仅 Unity Basic 发布产物；有意跳过内容相同的代码，避免触发重新编译
PUB-CS-ORDER | Binder 注册顺序 | MATCH | E4/E4 | evidence/publish.json | evidence/publish.json | 仅 Unity Basic 发布产物；Basic 39 项，完整与仅定义均逐行一致；未验运行时
PUB-RENAME-URL | 改名后 URL | MATCH | E4/E4 | evidence/rename.json | evidence/rename.json | 仅 Unity Basic 发布产物；仅 Basic 同包改名；不代表跨包移动
PUB-RENAME-HASH | 改名后定义 SHA-256 | MATCH | E4/E4 | evidence/rename.json | evidence/rename.json | 仅 Unity Basic 发布产物；仅 Basic 同包改名；不代表跨包移动
REF-CROSS-SRC | 反查跨包 src | MATCH | E4/E4 | evidence/cross-refs.tsv | evidence/cross-refs.tsv | 仅验证 n72 关联方向；其余 14 项按 XML 校验
SAVE-API-SAME | Save 同字段 | DIFFERENT | E4/E4 | evidence/save.tsv | evidence/save.tsv | 覆盖 remote；原生：拒绝写入；未决定时磁盘与草稿均保留。仅同回调直接调用
SAVE-API-SPLIT | Save 不同字段 | DIFFERENT | E4/E4 | evidence/save.tsv | evidence/save.tsv | 覆盖 xy=14,6，恢复 4,6；原生：拒绝直接写；显式合并后保留 14,6 和本地文本。仅同回调直接调用
SAVE-API-ALL | SaveAll 第二标签冲突 | DIFFERENT | E4/E4 | evidence/save.tsv | evidence/save.tsv | 两份均写入，第二份覆盖 remote；原生：拒绝整批，两份仍脏。仅同回调直接调用
SAVE-API-LOCK | SaveAll 第二文件锁定 | DIFFERENT | E4/E4 | evidence/save.tsv | evidence/save.tsv | 第一份已保存，第二份仍脏；原生：回滚第一份，两份仍脏。仅同回调直接调用
SAVE-API-DELAY | 外改 3 秒后直接保存 | DIFFERENT | E4/E4 | evidence/save-delayed.tsv | evidence/save-delayed.tsv |
PUB-BUILDER-CROSS | 跨包扩展类型 | MATCH | E4/E4 | evidence/builder.json | evidence/builder.json |
PUB-BUILDER-SUFFIX | 控制器与子项重名 | MATCH | E4/E4 | evidence/builder.json | evidence/builder.json |
PUB-BUILDER-NAME | 按名字绑定 | MATCH | E4/E4 | evidence/builder.json | evidence/builder.json |
PUB-BUILDER-ATLAS | 多图集像素 | MATCH | E4/E4 | evidence/builder.json | evidence/builder.json |
PUB-SDK-COMPILE | 真实 Unity SDK 编译全部类 | MATCH | E4/E4 | evidence/unity-compile.json | evidence/unity-compile.json |
PUB-SDK-RUNTIME | BindAll 后创建组件并逐成员回读 | PARTIAL | E4/E4 | evidence/unity-bindings.json | evidence/unity-bindings.json | 仅 .NET 8 托管注册，UnityEngine 内部调用不可用；不计为 Unity 实例化通过
POINTER-CANVAS | 画布右键命令 | PARTIAL | E3/E3 | evidence/pointer-official.tsv | evidence/pointer-native.txt |
POINTER-TAB | 标签页右键关闭 | PARTIAL | E3/E3 | evidence/pointer-official.tsv | evidence/pointer-native.txt |
POINTER-HINT | 工具栏悬浮提示 | PARTIAL | E3/E3 | evidence/pointer-official.tsv | evidence/pointer-native.txt |
POINTER-REVEAL | 跨包实例右键在库中显示 | PARTIAL | E3/E3 | evidence/reveal-official.tsv | evidence/reveal-native.txt |
POINTER-TEXT-EXIT | 文本工具悬停及移出 | PARTIAL | E3/E3 | evidence/reveal-official.tsv | evidence/reveal-native.txt |
POINTER-LIB-FILE | 组件右键重命名 | PARTIAL | E3/E3 | evidence/library-official.tsv | evidence/library-native.txt |
POINTER-LIB-IMAGE | 图片右键重命名 | PARTIAL | E3/E3 | evidence/library-official.tsv | evidence/library-native.txt |
POINTER-LIB-FOLDER | 目录右键新建组件 | PARTIAL | E3/E3 | evidence/library-official.tsv | evidence/library-native.txt |
POINTER-LIB-PACKAGE | 包右键新建文件夹 | PARTIAL | E3/E3 | evidence/library-official.tsv | evidence/library-native.txt |
POINTER-LIB-HOVER | 图片悬停切换及移出 | PARTIAL | E3/E3 | evidence/hover-official.tsv | evidence/hover-native.txt |
POINTER-STAGE-HOVER | 画布与图层双向悬停 | PARTIAL | E3/E3 | evidence/stage-hover-official.tsv | evidence/stage-hover-native.txt |
POINTER-RESIZE | 八向缩放手柄悬停与拖动 | PARTIAL | E3/E3 | evidence/handles-official.tsv | evidence/handles-native.txt |
POINTER-RESIZE-INHERITED | 跨包组件缺省尺寸缩放 | PARTIAL | E3/E3 | evidence/resize-inherited-official.tsv | evidence/resize-inherited-native.txt |
POINTER-CONTEXT-LOCK | 锁定层下的画布命中 | MATCH | E4/E4 | evidence/overlap-clicks.tsv | evidence/overlap-native.tsv | 官方用 Stage.HitTest 确定事件目标，右键按下仍保留旧选区，最终选区在派发后读取。按下瞬间未作双端比对。
POINTER-CONTEXT-GROUP | 组合成员鼠标命中 | MATCH | E4/E4 | evidence/group-clicks-official.tsv | evidence/group-clicks-native.tsv | 两种多选顺序均覆盖，官方记录按下与最终状态；原生选区按图层顺序列出。
POINTER-CONTEXT-STATE | 锁定对象菜单动态置灰 | DIFFERENT | E4/E4 | evidence/canvas-menu-official.tsv | evidence/canvas-menu-native.tsv | 位序：剪切、复制、粘贴、删除、全选、取消全选。1 为可用；两端初始粘贴均不可用。 编辑菜单混选复制后粘贴两个未锁定副本，剪切或删除同时移除两层，撤销恢复原锁定状态。原生拒绝三项操作并保留旧剪贴板。见 evidence/mixed-edits-official.tsv 和 evidence/mixed-edits-native.tsv 混选移动、对齐、调层另见 evidence/mixed-layout-official.tsv 和 evidence/mixed-layout-native.tsv
SAVE-FAULTS | 全部保存遇到外部更改或写入失败 | DIFFERENT | E4/E4 | evidence/save-faults-official.tsv | evidence/save-faults-native.tsv |
CLOSE-FAULTS | 关闭全部遇到外部更改或写入失败 | DIFFERENT | E4/E4 | evidence/save-faults-official.tsv | evidence/save-faults-native.tsv |
SAVEPOINT-CLOSEOTHERS | 返回保存点后关闭其他 | DIFFERENT | E4/E4 | evidence/batch-actions-official.tsv | evidence/batch-actions-native.tsv | 七组均只改写真正修改的文档内容。时间戳差异见 progress.md。
SAVEPOINT-CLOSERIGHT | 返回保存点后关闭右侧 | DIFFERENT | E4/E4 | evidence/batch-actions-official.tsv | evidence/batch-actions-native.tsv | 七组均只改写真正修改的文档内容。时间戳差异见 progress.md。
SAVEPOINT-SAVEALL | 返回保存点后全部保存 | DIFFERENT | E4/E4 | evidence/batch-actions-official.tsv | evidence/batch-actions-native.tsv | 七组均只改写真正修改的文档内容。时间戳差异见 progress.md。
SAVEPOINT-BATCH | 返回保存点后关闭全部文档 | DIFFERENT | E4/E4 | evidence/batch-point-official.tsv | evidence/batch-point-native.tsv | 取消后均保留三页，磁盘不变。另见 SAVEPOINT-CLOSE。
SAVEPOINT-CLOSE | 返回保存点后的关闭提示 | DIFFERENT | E4/E4 | evidence/close-point-official.tsv | evidence/close-point-native.tsv | 对应 SAVEPOINT-HISTORY 的七个标记差异；另有两个对照。官方选是后七次字节相同但修改时间更新，选否均不变，见 evidence/close-choice-official.tsv
SAVEPOINT-HISTORY | 跨保存点的撤销与重做 | DIFFERENT | E4/E4 | evidence/savepoints-official.tsv | evidence/savepoints-native.tsv | 逐轮场景和差异见 progress.md。
NESTED-SAVE | 嵌套组保存与重开 | MATCH | E4/E4 | evidence/nested-save-official.tsv | evidence/nested-save-native.tsv |
LAYOUT-HISTORY | 改选与跨组连续撤销 | PARTIAL | E4/E4 | evidence/history-official.tsv | evidence/history-native.tsv | 另验两层嵌套与相邻组 46 步。选区与历史一致，14 步组边界时机不同。见 evidence/nested-official.tsv 和 evidence/nested-native.tsv。
POINTER-EXCHANGE | 双选右键交换位置 | PARTIAL | E3/E3 | evidence/exchange-official.tsv | evidence/exchange-native.txt |
POINTER-REPLACE | 右键替换组件实例 | PARTIAL | E3/E3 | evidence/replace-official.tsv | evidence/replace-native.txt |
POINTER-REPLACE-PACKAGE | 替换元件时切换包引用 | PARTIAL | E3/E3 | evidence/replace-official.tsv | evidence/replace-native.txt |
POINTER-REPLACE-BUTTON | 替换带标题和关联的按钮 | PARTIAL | E3/E3 | evidence/button-official.tsv | evidence/button-native.txt |
POINTER-REPLACE-BINDINGS | 按钮图标与控制器替换保护 | PARTIAL | E3/E3 | evidence/bindings-official.tsv | evidence/bindings-native.txt |
POINTER-EXTRACT | 右键转换为组件 | PARTIAL | E3/E3 | evidence/confirm-component-official.tsv | evidence/extract-native.txt |
POINTER-EXTRACT-INHERITED | 转换含继承尺寸实例的选区 | PARTIAL | E3/E3 | evidence/extract-inherited-official.tsv | evidence/extract-inherited-native.txt |
POINTER-EXTRACT-INTERNAL | 转换组件：选区内部关联 | PARTIAL | E3/E3 | evidence/extract-relations-official.tsv | evidence/extract-relations-native.txt |
POINTER-EXTRACT-INCOMING | 转换组件：外部对象引用选区 | PARTIAL | E3/E3 | evidence/extract-relations-official.tsv | evidence/extract-relations-native.txt |
POINTER-EXTRACT-OUTGOING | 转换组件：选区引用外部对象 | PARTIAL | E3/E3 | evidence/extract-relations-official.tsv | evidence/extract-relations-native.txt |
POINTER-EXTRACT-LAYOUT | 提取后右边缘关联联动 | PARTIAL | E3/E3 | evidence/extract-layout-official.tsv | evidence/extract-layout-native.txt |
POINTER-EXTRACT-GROUP | 整组转换为组件 | PARTIAL | E3/E3 | evidence/extract-group-official.tsv | evidence/extract-group-native.txt |
POINTER-EXTRACT-NESTED | 嵌套组转换为组件 | PARTIAL | E3/E3 | evidence/extract-advanced-official.tsv | evidence/extract-advanced-native.txt |
POINTER-EXTRACT-HORIZONTAL | 横向布局组转换为组件 | PARTIAL | E3/E3 | evidence/extract-advanced-official.tsv | evidence/extract-advanced-native.txt |
POINTER-EXTRACT-VERTICAL | 纵向布局组转换为组件 | PARTIAL | E3/E3 | evidence/extract-advanced-official.tsv | evidence/extract-advanced-native.txt |
POINTER-EXTRACT-ROTATE | 旋转实例转换为组件 | PARTIAL | E3/E3 | evidence/extract-advanced-official.tsv | evidence/extract-advanced-native.txt |
POINTER-EXTRACT-SCALE | 缩放实例转换为组件 | PARTIAL | E3/E3 | evidence/extract-advanced-official.tsv | evidence/extract-advanced-native.txt |
MENU-assets-ADD | 注册资源命令 | MATCH | E4/E4 | evidence/assets-menu.tsv | evidence/assets-menu.tsv | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
MENU-assets-ARG | 菜单回调参数 | MATCH | E4/E4 | evidence/assets-menu.tsv | evidence/assets-menu.tsv | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
MENU-assets-REMOVE | 撤销菜单注册 | MATCH | E4/E4 | evidence/assets-menu.tsv | evidence/assets-menu.tsv | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
REOPEN-ICON | 跨包按钮图标与内部装载器 | MATCH | E4/E4 | evidence/resources-official.tsv | evidence/resources-native.xml | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
REOPEN-ITEM | 列表默认模板和无独立 URL 条目的实例化 | MATCH | E4/E4 | evidence/resources-official.tsv | evidence/resources-native.xml | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
REOPEN-MODE | 列表多选模式 | MATCH | E4/E4 | evidence/resources-official.tsv | evidence/resources-native.xml | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
REOPEN-SIZE | 关闭列表项自动尺寸 | MATCH | E4/E4 | evidence/resources-official.tsv | evidence/resources-native.xml | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
