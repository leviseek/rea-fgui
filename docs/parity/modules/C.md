# 画布与层级

编号 | 旧项 | 操作 | 我方观察 | 差异或待查 | 状态 | 证据 官/原生 | 源码
--- | --- | --- | --- | --- | --- | --- | ---
CMD-5 | C01 | 全选 | 7 层选中 5 项，包含隐藏和锁定对象，闭合组只选组本身 | 编辑菜单与原生工作区样本一致，未核对官方键盘焦点和其他选区 | PARTIAL | E4/E3 | apps/gpui-viewer/src/workspace/tests.rs:3457
CMD-23 | C01 | 取消全选 | 画布 Ctrl+Shift+A 清空选区，保留文档剪贴板 | 原生窗口已验，待官方同手势对照 | UNKNOWN | E1/E3 | apps/gpui-viewer/src/desktop/stage.rs:1795
CMD-356 | C02 | 放大舞台 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-357 | C02 | 缩小舞台 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-358 | C02 | 重置舞台比例 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-4 | C06 | 删除 | 编辑 → 删除 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-6 | C06 | 移至顶层 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/structure.rs:490
CMD-7 | C06 | 上移一层 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/structure.rs:490
CMD-8 | C06 | 下移一层 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/structure.rs:490
CMD-9 | C06 | 移至底层 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/structure.rs:490
CMD-362 | C07 | 组合 | Ctrl+G 成组 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/stage.rs:1609
CMD-363 | C07 | 取消组合 | Ctrl+Shift+G 解组 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/stage.rs:1609
CMD-1 | C08 | 剪切 | Ctrl+X 剪切选区，撤销恢复干净状态 | 原生样本已验证；待官方同操作对照 | UNKNOWN | E1/E3 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:6152
CMD-2 | C08 | 复制 | 反序选择的两个矩形均进入剪贴板，两次粘贴后相对位置不变 | 编辑菜单与原生工作区样本一致，未核对官方键盘焦点和其他选区 | PARTIAL | E4/E3 | apps/gpui-viewer/src/workspace/tests.rs:3457
CMD-3 | C08 | 粘贴 | 视口中心 106,66；两次粘贴各选中两个副本，均落在 66,46 与 106,66 | 编辑菜单与原生工作区样本一致，未核对官方键盘焦点和其他选区 | PARTIAL | E4/E3 | apps/gpui-viewer/src/workspace/tests.rs:3457
CMD-104 | C08 | 粘贴到中心位置 | 副本选中与坐标一致；支持视口平移、缩放 | 官方经 API 验证，菜单和快捷键未对照；原生限明确尺寸、无受控变换 | PARTIAL | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:969
CMD-105 | C08 | 粘贴到当前位置 | Ctrl+Shift+V 跨组件原位粘贴，缩放 1.5 下坐标仍为 0,0，撤销重做通过 | 原生样本已验证；待官方同操作对照 | UNKNOWN | E1/E3 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:6602
CMD-336 | C08 | 粘贴全部 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-139 | C09 | 均匀列距 | 按位置排序，列距默认 15、行距默认 6，默认值和指定 7 px 两组坐标均一致 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:657
CMD-310 | C09 | 表格排列 | 16 组预填值、逐对象坐标尺寸、干净撤销一致，原生另验重做 | 限所测普通矩形，不外推旋转、组、同位排序或弹窗外观 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:64
CMD-364 | C09 | 左对齐 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:673
CMD-365 | C09 | 左右居中对齐 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:673
CMD-366 | C09 | 右对齐 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:673
CMD-367 | C09 | 上对齐 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:673
CMD-368 | C09 | 上下居中对齐 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:673
CMD-369 | C09 | 下对齐 | 原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:673
CMD-370 | C09 | 相同宽度 | 无约束取首选尺寸；所测 restrictSize 上限按选择顺序向后传递，下限未抬高结果 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:561
CMD-371 | C09 | 相同高度 | 无约束取首选尺寸；所测 restrictSize 上限按选择顺序向后传递，下限未抬高结果 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:561
CMD-382 | C09 | 交换位置 | 双选到四选的 7 组坐标、尺寸及一次撤销一致，单选均不修改 | 单选官方可点但无修改，原生置灰；撤销顺序另验四组普通矩形 | PARTIAL | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:812
CMD-436 | C09 | 均匀行距 | 按位置排序，列距默认 15、行距默认 6，默认值和指定 7 px 两组坐标均一致 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/canvas.rs:657
CMD-471 | C10 | 切换显示网格 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-472 | C10 | 切换贴近到网格 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-10 | C11 | 替换元件 | 组件右键 → 替换元件，搜索预览后 Enter 确认；覆盖保护另见 POINTER-REPLACE 系列 | 原生样本已验证；待官方同操作对照 | UNKNOWN | E1/E3 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:8776
CMD-238 | C11 | 转换为组件 | 画布右键 → 转换为组件；层级、变换和关联边界见 POINTER-EXTRACT 系列 | 原生样本已验证；待官方同操作对照 | UNKNOWN | E1/E3 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:9267
CMD-325 | C11 | 转换为位图 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
FIELD-e8fd1e970e1861 | C07 | GroupPropsPanel · advanced | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-75b264893aac38 | C07 | GroupPropsPanel · name | 通用属性允许 name；需核对专用控件 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-2ffe0701c963b6 | C07 | GroupPropsPanel · x | 通用属性允许 xy；需核对专用控件 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-f904e215acfdd4 | C07 | GroupPropsPanel · y | 通用属性允许 xy；需核对专用控件 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-3dad0346b140e6 | C07 | GroupPropsPanel · width | 通用属性允许 size；需核对专用控件 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-6aba454fbd91aa | C07 | GroupPropsPanel · height | 通用属性允许 size；需核对专用控件 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-19f0f90524e5ed | C07 | GroupPropsPanel · visible | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-5359a74d3ec108 | C07 | GroupPropsPanel · layout | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-5205b222712e80 | C07 | GroupPropsPanel · lineGap | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-f685781dce53f3 | C07 | GroupPropsPanel · columnGap | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-4b0e0bcf449938 | C07 | GroupPropsPanel · excludeInvisibles | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-ac03cf05c346c0 | C07 | GroupPropsPanel · autoSizeDisabled | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-4e085bb96ad05a | C07 | GroupPropsPanel · hasMainGrid | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FIELD-98d90ed7a9d420 | C07 | GroupPropsPanel · mainGridIndex | 通用 editable 未列同名键；专用面板待查 | 核对默认值、联动条件与实际提交路径 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/workspace.rs:2085
FLOW-C03-01 | C03 | 方向键微调 1 像素并撤销 | 原生画布方向键非 Shift 步长为 1，撤销与焦点待核对 | 原生相邻行为有证据，需按该步骤单独对照 | UNKNOWN | E0/E2 | apps/gpui-viewer/src/workspace/tests.rs:3529
FLOW-C03-02 | C03 | Shift 方向键比较步长 | 原生画布 Shift 步长为 10，官方步长待核对 | 原生相邻行为有证据，需按该步骤单独对照 | UNKNOWN | E0/E2 | apps/gpui-viewer/src/workspace/tests.rs:3529
FLOW-C03-03 | C03 | 拖动中按 Esc 确认不记历史 | 边缘/中心对齐、水平/垂直等距吸附和像素标注、Shift 拖动锁轴、方向键 1 / Shift 10、按住 Alt 起拖复制，移动途中按 Alt 暂停吸附、Esc 取消；拖拽/框选近画布边缘自动滚动 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:63
FLOW-C03-04 | C03 | 按住 Alt 比较吸附 | 边缘/中心对齐、水平/垂直等距吸附和像素标注、Shift 拖动锁轴、方向键 1 / Shift 10、按住 Alt 起拖复制，移动途中按 Alt 暂停吸附、Esc 取消；拖拽/框选近画布边缘自动滚动 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:63
FLOW-C04-01 | C04 | 旋转 30° 后拖右下手柄测宽高 | 现有回归覆盖通常手柄越界，不能证明旋转 30° 的同手势结果 | 原生相邻行为有证据，需按该步骤单独对照 | UNKNOWN | E0/E2 | apps/gpui-viewer/src/workspace/tests.rs:3344
FLOW-C04-02 | C04 | 移动锚点后检查世界坐标 | 八向手柄、Shift 拖角等比缩放、R、Alt+Shift 拖动 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:64
FLOW-C04-03 | C04 | 非等比缩放后测试左上手柄 | 八向手柄、Shift 拖角等比缩放、R、Alt+Shift 拖动 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:64
FLOW-C05-01 | C05 | 拖入跨包未导出资源检查拒绝原因 | 对象工具栏，图片与组件拖入 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:65
FLOW-C05-02 | C05 | 拖入祖先组件检查循环保护 | 对象工具栏，图片与组件拖入 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:65
BIND-0002 | C08 | CTRL+C 复制 | Ctrl+C 复制当前选区 | 官方编辑菜单已验，未验证按键分发 | UNKNOWN | E3/E3 | apps/gpui-viewer/src/desktop/stage.rs:1609
BIND-0003 | C08 | CTRL+V 粘贴 | Ctrl+V 在视口中心粘贴，无法确定外框时保留原坐标 | 官方编辑菜单已验，未验证按键分发 | UNKNOWN | E3/E3 | apps/gpui-viewer/src/desktop/stage.rs:1609
BIND-0004 | C08 | CTRL+X 剪切 | Ctrl+X 剪切选区，撤销恢复干净状态 | 原生样本已验证；待官方同操作对照 | UNKNOWN | E3/E3 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:6152
BIND-0005 | C01 | CTRL+A 全选 | 画布全选三项；名称框全选文字，画布保留单选 | 官方进程内事件修饰位与实时按键状态不同，未验证实际键盘分发 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/stage.rs:1609
BIND-0006 | C01 | CTRL+SHIFT+A 取消全选 | 画布清空选区；名称框按键后文字仍全选，画布保留单选 | 官方进程内事件修饰位与实时按键状态不同，未验证实际键盘分发 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/stage.rs:1795
BIND-0301 | C06 | F4 （组件编辑） 调整设计图层次 | canvas_key 未见 F4 分支，需排查全局处理 | 仅评价画布分发分支，不外推全局或实际落点 | UNKNOWN | E3/E2 | apps/gpui-viewer/src/desktop/stage.rs:1609
BIND-0302 | C11 | F8 （组件编辑） 转换为组件 | canvas_key 未见 F8 分支，需排查全局处理 | 仅评价画布分发分支，不外推全局或实际落点 | UNKNOWN | E3/E2 | apps/gpui-viewer/src/desktop/stage.rs:1609
BIND-0304 | C07 | CTRL+G （组件编辑） 组合 | Ctrl+G 调用 group_selection | 仅评价画布分发分支，不外推全局或实际落点 | UNKNOWN | E3/E2 | apps/gpui-viewer/src/desktop/stage.rs:1609
BIND-0305 | C07 | CTRL+SHIFT+G （组件编辑） 取消组合 | Ctrl+Shift+G 调用 ungroup | 仅评价画布分发分支，不外推全局或实际落点 | UNKNOWN | E3/E2 | apps/gpui-viewer/src/desktop/stage.rs:1609
BIND-0306 | C08 | CTRL+SHIFT+V （组件编辑） 粘贴到当前位置 | Ctrl+Shift+V 跨组件原位粘贴，缩放 1.5 下坐标仍为 0,0，撤销重做通过 | 原生样本已验证；待官方同操作对照 | UNKNOWN | E3/E3 | apps/gpui-viewer/src/desktop/stage/window_tests.rs:6602
CMD-361 | C06 | 调整设计图层次 | 待查原生独立触发路径 | 快捷键管理器确认功能登记；需实际操作 | UNKNOWN | E1/E0 | apps/gpui-viewer/src/desktop/official.rs:768
POINTER-CANVAS | C08 | 画布右键命令 | 支持剪切、复制、粘贴、删除、全选、取消全选及四种调层；另有组合和取消组合 | 空白处粘贴条件不同；交换、替换、转换及定位见各自 POINTER 记录 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/pointer.rs:624
POINTER-HINT | C05 | 工具栏悬浮提示 | GPUI 悬浮后读到文本提示布局；拖动模式未宣称空格支持 | 未逐个复验其余图标、消失时序和真实窗口像素 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/pointer.rs:168
POINTER-TEXT-EXIT | C05 | 文本工具悬停及移出 | 两种布局在移入后绘制，移出后新帧无该提示绘制 | 只验 n72 或文本按钮的稳定状态；非所有控件和像素时序 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/pointer.rs:165
POINTER-STAGE-HOVER | C05 | 画布与图层双向悬停 | 画布命中高亮图层，图层悬停绘制同一矩形，移出清除，不改变选区 | 官方未取轮廓和图层视觉证据，仅校验单个直接子项 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/stage.rs:1559
POINTER-RESIZE | C05 | 八向缩放手柄悬停与拖动 | 八向悬停绘制高亮，拖动后边界正确，逐次撤销恢复 | 官方仅取选区与原始尺寸；未采到手柄绘制、实际光标或拖动结果 | PARTIAL | E3/E3 | apps/gpui-viewer/src/desktop/stage.rs:803
POINTER-RESIZE-INHERITED | C05 | 跨包组件缺省尺寸缩放 | 右侧手柄拖动，撤销恢复缺省；重做保存重开后为 63×16，源组件字节未变 | 官方使用属性 API；未核对官方指针和撤销，原生仅验证无变换的单选实例 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace.rs:339
POINTER-CONTEXT-LOCK | C05 | 锁定层下的画布命中 | 七组命中和最终选区一致，右键均弹出菜单 | 限两个矩形的进程内点击与最终选区；不含物理鼠标、拖拽和菜单项状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/groups.rs:246
POINTER-CONTEXT-GROUP | C05 | 组合成员鼠标命中 | 八组点击的最终选区成员和弹窗状态一致，文档未标脏 | 限单层闭合组的进程内单击；不比较主选对象、选择顺序或菜单项状态 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/groups.rs:246
POINTER-CONTEXT-STATE | C05 | 锁定对象菜单动态置灰 | 九组中七组完全一致；两组混选保留锁定保护，禁用剪切、复制和删除，粘贴状态一致 | 保留混选锁定保护。右键菜单核对六项状态，实际操作另由官方编辑菜单和原生工作区命令验证。 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/desktop/pointer.rs:624
ARRAY-COPY | C08 | 阵列复制 | 原生支持 Shift+D，多选保留尺寸限制，新增 512 个对象可预览，超限拒绝 | 仅原生验证；所测官方矩形右键菜单未见阵列命令，其他入口未知 | UNKNOWN | E1/E4 | apps/gpui-viewer/src/workspace/canvas.rs:314
POINTER-EXCHANGE | C05 | 双选右键交换位置 | 菜单实点交换两项，一次撤销，重做保存重开坐标正确 | 仅验两个普通未变换对象；单选原生禁用，官方可点但无修改，多选见 CMD-382 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/canvas.rs:812
POINTER-REPLACE | C05 | 右键替换组件实例 | 共用选择器搜索、预览后确认，取消、Esc、自引用保护、撤销重做、保存重开通过 | 官方通过 ReplaceSelection 调用；未验官方选择器、组、控制器、带子项覆盖的实例或不同资源类型 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/structure.rs:315
POINTER-REPLACE-PACKAGE | C05 | 替换元件时切换包引用 | 两次菜单替换均核对源资源、尺寸、撤销重做、保存及独立重开 | 官方为 ReplaceSelection 调用，未验官方自然入口和其他类型 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/structure.rs:315
POINTER-REPLACE-BUTTON | C05 | 替换带标题和关联的按钮 | 两按钮换皮，再把 n74 换为 ColorInput，保存后独立重开保留标题 XML 与关联 | 官方通过 API；换普通组件时官方删除按钮覆盖，原生拒绝有损操作 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/structure.rs:283
POINTER-REPLACE-BINDINGS | C05 | 按钮图标与控制器替换保护 | 原生保留兼容单绑定、标题、图标与关联；目标缺少控制器或非按钮时拒绝有损替换 | 有意保留原始绑定；未测多控制器、运行时页效果和官方为何省略该属性 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/structure.rs:315
POINTER-EXTRACT | C05 | 右键转换为组件 | 确认、取消、资源冲突、回滚、撤销重做及重开验证通过 | 主干同目录，另验组件继承尺寸；另验内部关联；变换、复杂组及跨边界关联受限。撤销保留新资源，未对比官方撤销 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:211
POINTER-EXTRACT-INHERITED | C05 | 转换含继承尺寸实例的选区 | 窗口操作、撤销重做与保存重开通过，源组件字节未变 | 仅验无变换的跨包组件；图片、复杂变换未验 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:62
POINTER-EXTRACT-INTERNAL | C05 | 转换组件：选区内部关联 | 新组件保留关联、标题，撤销重做与重开通过 | 仅验 left-right，编辑器联动另见 POINTER-EXTRACT-LAYOUT | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:16
POINTER-EXTRACT-INCOMING | C05 | 转换组件：外部对象引用选区 | 菜单禁用，调用拒绝，文件与清单不变 | 有意拒绝有损转换，不自动改绑 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:16
POINTER-EXTRACT-OUTGOING | C05 | 转换组件：选区引用外部对象 | 菜单禁用，调用拒绝，文件与清单不变 | 有意拒绝有损转换，不自动改绑 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:16
POINTER-EXTRACT-LAYOUT | C05 | 提取后右边缘关联联动 | 手柄拖动、命中范围、一步撤销、重做和重开通过 | 官方 SetProperty，未验官方手柄；原复选框未能改宽，使用 NumericInput 对照 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/relations.rs:196
POINTER-EXTRACT-GROUP | C05 | 整组转换为组件 | 画布点成员选择组，右键提取、撤销重做、保存重开通过 | 限普通单层组；官方预选组，未验自然点选或自动布局 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:81
POINTER-EXTRACT-NESTED | C05 | 嵌套组转换为组件 | 画布右键提取，撤销重做及保存重开通过 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:81
POINTER-EXTRACT-HORIZONTAL | C05 | 横向布局组转换为组件 | 画布右键提取，撤销重做及保存重开通过 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:81
POINTER-EXTRACT-VERTICAL | C05 | 纵向布局组转换为组件 | 画布右键提取，撤销重做及保存重开通过 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:81
POINTER-EXTRACT-ROTATE | C05 | 旋转实例转换为组件 | 画布右键提取，撤销重做及保存重开通过 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:81
POINTER-EXTRACT-SCALE | C05 | 缩放实例转换为组件 | 画布右键提取，撤销重做及保存重开通过 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素 | PARTIAL | E3/E3 | apps/gpui-viewer/src/workspace/extract.rs:81
