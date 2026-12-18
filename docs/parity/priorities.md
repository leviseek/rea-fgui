# 按生产影响排序的复验队列（含未确认的风险）

优先级 | 状态 | ID | 验收动作 | 差异或阻塞
--- | --- | --- | --- | ---
P0 | MATCH | CMD-13 | 关闭 | 仅五标签样本；外部冲突单列
P0 | MATCH | CMD-14 | 关闭其他文档 | 仅五标签三种选择；外改拒写为原生专项
P0 | MATCH | CMD-15 | 关闭所有文档 | 仅五标签三种选择；外改拒写为原生专项
P0 | DIFFERENT | CMD-25 | 删除 | 有意保护跨包引用
P0 | MATCH | CMD-351 | 保存文档 | 仅五标签样本；外部冲突单列
P0 | MATCH | CMD-352 | 保存所有文档 | 仅五标签样本；外部冲突单列
P0 | MATCH | CMD-353 | 关闭当前文档 | 仅单标签关闭结果；不含多标签、未提交输入和按钮文案
P0 | MATCH | CMD-428 | 关闭右侧文档 | 仅五标签三种选择；外改拒写为原生专项
P0 | DIFFERENT | CMD-475 | 还原文件 | 原生有意增加放弃修改确认
P0 | DIFFERENT | FLOW-F08-01 | 两个进程依次改同一属性后保存，检查是否提示冲突 | 官方后写覆盖；原生拒写保护并提供显式合并
P0 | DIFFERENT | FLOW-F08-02 | 修改互不重叠字段后合并，检查是否保留双方改动 | 官方后写覆盖；原生拒写保护并提供显式合并
P0 | DIFFERENT | FLOW-F08-03 | 解决冲突后撤销一次，核对磁盘基线 | 撤销基线不同；官方样本没有显式解决对话框
P0 | MATCH | FLOW-P05-01 | Unity 发布时比较定义字节 | Basic_fui.bytes，52516 B，SHA-256
P0 | MATCH | FLOW-P05-02 | CocosCreator 发布旋转图集比较 RGBA | 非方形旋转切片 Basic 23、Builder 120；不含运行时
P0 | MATCH | FLOW-P05-03 | 仅发布定义时核对旧图集时间戳 | 仅检查上一次完整输出，目录策略另计
P0 | MATCH | FLOW-P06-01 | 合并分支发布核对覆盖优先级 | 仅 dev 单分支同名覆盖；未验 SDK 取图
P0 | MATCH | FLOW-P06-02 | 独立分支发布检查主干引用 | 仅限仓库分支基准；未验证 SDK 加载
P0 | MATCH | FLOW-P07-01 | 启用代码生成并核对输出文件与类名 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | MATCH | FLOW-P07-02 | 修改组件名后检查旧代码处理策略 | 仅主干固定更新模式；XYInput → XYRenamed，旧类未经外部修改
P0 | DIFFERENT | PUB-ATLAS-PNG | PNG 文件字节 | 仅文件编码不同，不推断像素损失
P0 | MATCH | PUB-ATLAS-RGBA | 完整图集 RGBA 摘要 | 1024×512，PNG 解码后逐通道 SHA-256
P0 | MATCH | PUB-BUILDER-ATLAS | 多图集像素 | 仅发布产物；179 项 Binder 注册顺序一致
P0 | MATCH | PUB-BUILDER-CROSS | 跨包扩展类型 | 仅发布产物；179 项 Binder 注册顺序一致
P0 | MATCH | PUB-BUILDER-NAME | 按名字绑定 | 仅发布产物；179 项 Binder 注册顺序一致
P0 | MATCH | PUB-BUILDER-SUFFIX | 控制器与子项重名 | 仅发布产物；179 项 Binder 注册顺序一致
P0 | MATCH | PUB-CS-BASE | 扩展组件继承 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | MATCH | PUB-CS-BINDER | Binder 注册完整性 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | MATCH | PUB-CS-CHILD | 跳过匿名成员后保留子项索引 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | MATCH | PUB-CS-CONTROLLER | 控制器索引 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | DIFFERENT | PUB-CS-DESC | 仅定义模式重生成代码 | 有意跳过内容相同的代码，避免触发重新编译
P0 | MATCH | PUB-CS-FACTORY | 组件创建工厂 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | MATCH | PUB-CS-NS | 命名空间 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | MATCH | PUB-CS-ORDER | Binder 注册顺序 | Basic 39 项，完整与仅定义均逐行一致；未验运行时
P0 | MATCH | PUB-CS-URL | 组件 URL | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时
P0 | MATCH | PUB-DESC-BYTES | 仅定义发布字节 | 仅定义模式也与完整定义相同
P0 | MATCH | PUB-DESC-DIR | 仅定义发布目录策略 | 仅主干固定更新模式；默认仍每次新建
P0 | MATCH | PUB-RENAME-HASH | 改名后定义 SHA-256 | 仅 Basic 同包改名；不代表跨包移动
P0 | MATCH | PUB-RENAME-URL | 改名后 URL | 仅 Basic 同包改名；不代表跨包移动
P0 | MATCH | PUB-SDK-COMPILE | 真实 Unity SDK 编译全部类 | 未进 Unity Editor 或 Player 实例化
P0 | PARTIAL | PUB-SDK-RUNTIME | BindAll 后创建组件并逐成员回读 | 缺 Unity 引擎宿主，尚未实例化或读回成员
P0 | MATCH | REF-CROSS-SRC | 反查跨包 src | 仅 n72 的目标关系有双端取证；未验证官方依赖面板
P0 | DIFFERENT | SAVE-API-ALL | SaveAll 第二标签冲突 | 仅进程内直接保存；菜单、文件监听及取消按钮未验
P0 | DIFFERENT | SAVE-API-DELAY | 外改 3 秒后直接保存 | 有意保护；未证明监听器触发或菜单弹窗
P0 | DIFFERENT | SAVE-API-LOCK | SaveAll 第二文件锁定 | 仅进程内直接保存；菜单、文件监听及取消按钮未验
P0 | DIFFERENT | SAVE-API-SAME | Save 同字段 | 仅进程内直接保存；菜单、文件监听及取消按钮未验
P0 | DIFFERENT | SAVE-API-SPLIT | Save 不同字段 | 仅进程内直接保存；菜单、文件监听及取消按钮未验
P1 | MATCH | BASIC-RENAME-SERIAL | 多选名称 # 自动编号 | 限单个 # 和未锁定的直接子对象；官方通过名称控件 onChanged 提交
P1 | PARTIAL | BIND-0005 | CTRL+A 全选 | 官方进程内事件修饰位与实时按键状态不同，未验证实际键盘分发
P1 | PARTIAL | BIND-0006 | CTRL+SHIFT+A 取消全选 | 官方进程内事件修饰位与实时按键状态不同，未验证实际键盘分发
P1 | DIFFERENT | CLOSE-FAULTS | 关闭全部遇到外部更改或写入失败 | 仅 Windows 隔离工程，保存前注入故障，未覆盖崩溃或并发竞态
P1 | PARTIAL | CMD-104 | 粘贴到中心位置 | 官方经 API 验证，菜单和快捷键未对照；原生限明确尺寸、无受控变换
P1 | MATCH | CMD-139 | 均匀列距 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观
P1 | PARTIAL | CMD-2 | 复制 | 编辑菜单与原生工作区样本一致，未核对官方键盘焦点和其他选区
P1 | PARTIAL | CMD-3 | 粘贴 | 编辑菜单与原生工作区样本一致，未核对官方键盘焦点和其他选区
P1 | MATCH | CMD-310 | 表格排列 | 限所测普通矩形，不外推旋转、组、同位排序或弹窗外观
P1 | DIFFERENT | CMD-364 | 左对齐 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-365 | 左右居中对齐 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-366 | 右对齐 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-367 | 上对齐 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-368 | 上下居中对齐 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-369 | 下对齐 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | MATCH | CMD-370 | 相同宽度 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观
P1 | MATCH | CMD-371 | 相同高度 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观
P1 | PARTIAL | CMD-382 | 交换位置 | 单选官方可点但无修改，原生置灰；撤销顺序另验四组普通矩形
P1 | MATCH | CMD-436 | 均匀行距 | 只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观
P1 | PARTIAL | CMD-5 | 全选 | 编辑菜单与原生工作区样本一致，未核对官方键盘焦点和其他选区
P1 | DIFFERENT | CMD-6 | 移至顶层 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-7 | 上移一层 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-8 | 下移一层 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | CMD-9 | 移至底层 | 未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异
P1 | DIFFERENT | DOC-INIT | 首次打开的默认选区 | 仅对比该样本的查询值；不推断其他状态
P1 | MATCH | DOC-SELECT | SelectObject 单选字号对象 | 仅对比该样本的查询值；不推断其他状态
P1 | DIFFERENT | FLOW-T06-01 | 混合帧率第二子实例逐帧坐标 | 四个采样点相差 1px；SDK 与 TestView 分开判定
P1 | PARTIAL | LAYOUT-HISTORY | 改选与跨组连续撤销 | 组内第 11、12、14 步原生组宽实时为 80，官方暂为 72，关组后均为 80
P1 | MATCH | MENU-assets | GetSubMenu(assets) | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
P1 | MATCH | MENU-assets-ADD | 注册资源命令 | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
P1 | MATCH | MENU-assets-ARG | 菜单回调参数 | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
P1 | MATCH | MENU-assets-REMOVE | 撤销菜单注册 | 官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观
P1 | DIFFERENT | MENU-resource | GetSubMenu(resource) | 检查同一 Lua 脚本的注册与回调
P1 | MATCH | NESTED-SAVE | 嵌套组保存与重开 | 限普通自动组及所测几何字段，不比较 XML 字节、重开焦点或编辑中边界刷新时机
P1 | MATCH | PAIR-COUNT | 子项数 | 仅对比该样本的查询值；不推断其他状态
P1 | MATCH | PAIR-DIRTY | 初始脏标记 | 仅对比该样本的查询值；不推断其他状态
P1 | MATCH | PAIR-NAME | 子项名称 | 仅对比该样本的查询值；不推断其他状态
P1 | MATCH | PAIR-ORDER | 子项 ID 顺序 | 仅对比该样本的查询值；不推断其他状态
P1 | MATCH | PAIR-SIZE | 设计尺寸 | 仅对比该样本的查询值；不推断其他状态
P1 | DIFFERENT | PAIR-WH | 子项宽高 | 仅对比该样本的查询值；不推断其他状态
P1 | MATCH | PAIR-XY | 设计坐标 | 仅对比该样本的查询值；不推断其他状态
P1 | PARTIAL | POINTER-CANVAS | 画布右键命令 | 空白处粘贴条件不同；交换、替换、转换及定位见各自 POINTER 记录
P1 | MATCH | POINTER-CONTEXT-GROUP | 组合成员鼠标命中 | 限单层闭合组的进程内单击；不比较主选对象、选择顺序或菜单项状态
P1 | MATCH | POINTER-CONTEXT-LOCK | 锁定层下的画布命中 | 限两个矩形的进程内点击与最终选区；不含物理鼠标、拖拽和菜单项状态
P1 | DIFFERENT | POINTER-CONTEXT-STATE | 锁定对象菜单动态置灰 | 保留混选锁定保护。右键菜单核对六项状态，实际操作另由官方编辑菜单和原生工作区命令验证。
P1 | PARTIAL | POINTER-EXCHANGE | 双选右键交换位置 | 仅验两个普通未变换对象；单选原生禁用，官方可点但无修改，多选见 CMD-382
P1 | PARTIAL | POINTER-EXTRACT | 右键转换为组件 | 主干同目录，另验组件继承尺寸；另验内部关联；变换、复杂组及跨边界关联受限。撤销保留新资源，未对比官方撤销
P1 | PARTIAL | POINTER-EXTRACT-GROUP | 整组转换为组件 | 限普通单层组；官方预选组，未验自然点选或自动布局
P1 | PARTIAL | POINTER-EXTRACT-HORIZONTAL | 横向布局组转换为组件 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素
P1 | PARTIAL | POINTER-EXTRACT-INCOMING | 转换组件：外部对象引用选区 | 有意拒绝有损转换，不自动改绑
P1 | PARTIAL | POINTER-EXTRACT-INHERITED | 转换含继承尺寸实例的选区 | 仅验无变换的跨包组件；图片、复杂变换未验
P1 | PARTIAL | POINTER-EXTRACT-INTERNAL | 转换组件：选区内部关联 | 仅验 left-right，编辑器联动另见 POINTER-EXTRACT-LAYOUT
P1 | PARTIAL | POINTER-EXTRACT-LAYOUT | 提取后右边缘关联联动 | 官方 SetProperty，未验官方手柄；原复选框未能改宽，使用 NumericInput 对照
P1 | PARTIAL | POINTER-EXTRACT-NESTED | 嵌套组转换为组件 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素
P1 | PARTIAL | POINTER-EXTRACT-OUTGOING | 转换组件：选区引用外部对象 | 有意拒绝有损转换，不自动改绑
P1 | PARTIAL | POINTER-EXTRACT-ROTATE | 旋转实例转换为组件 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素
P1 | PARTIAL | POINTER-EXTRACT-SCALE | 缩放实例转换为组件 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素
P1 | PARTIAL | POINTER-EXTRACT-VERTICAL | 纵向布局组转换为组件 | 已验固定样本的文档结构和坐标，未验布局重排和变换后像素
P1 | PARTIAL | POINTER-HINT | 工具栏悬浮提示 | 未逐个复验其余图标、消失时序和真实窗口像素
P1 | PARTIAL | POINTER-LIB-FILE | 组件右键重命名 | 官方手动选行并调用 Show；未证实右击选区、动态置灰及命令执行结果
P1 | PARTIAL | POINTER-LIB-FOLDER | 目录右键新建组件 | 官方手动选行并调用 Show；未证实右击选区、动态置灰及命令执行结果
P1 | PARTIAL | POINTER-LIB-HOVER | 图片悬停切换及移出 | 原生增强；官方自然指针路径、缩略图像素、时序待验
P1 | PARTIAL | POINTER-LIB-IMAGE | 图片右键重命名 | 官方手动选行并调用 Show；未证实右击选区、动态置灰及命令执行结果
P1 | PARTIAL | POINTER-LIB-PACKAGE | 包右键新建文件夹 | 官方手动选行并调用 Show；未证实右击选区、动态置灰及命令执行结果
P1 | PARTIAL | POINTER-REPLACE | 右键替换组件实例 | 官方通过 ReplaceSelection 调用；未验官方选择器、组、控制器、带子项覆盖的实例或不同资源类型
P1 | PARTIAL | POINTER-REPLACE-BINDINGS | 按钮图标与控制器替换保护 | 有意保留原始绑定；未测多控制器、运行时页效果和官方为何省略该属性
P1 | PARTIAL | POINTER-REPLACE-BUTTON | 替换带标题和关联的按钮 | 官方通过 API；换普通组件时官方删除按钮覆盖，原生拒绝有损操作
P1 | PARTIAL | POINTER-REPLACE-PACKAGE | 替换元件时切换包引用 | 官方为 ReplaceSelection 调用，未验官方自然入口和其他类型
P1 | PARTIAL | POINTER-RESIZE | 八向缩放手柄悬停与拖动 | 官方仅取选区与原始尺寸；未采到手柄绘制、实际光标或拖动结果
P1 | PARTIAL | POINTER-RESIZE-INHERITED | 跨包组件缺省尺寸缩放 | 官方使用属性 API；未核对官方指针和撤销，原生仅验证无变换的单选实例
P1 | PARTIAL | POINTER-REVEAL | 跨包实例右键在库中显示 | 只验 n72 或文本按钮的稳定状态；非所有控件和像素时序
P1 | PARTIAL | POINTER-STAGE-HOVER | 画布与图层双向悬停 | 官方未取轮廓和图层视觉证据，仅校验单个直接子项
P1 | PARTIAL | POINTER-TAB | 标签页右键关闭 | 单标签关闭右侧原生置灰；右键单关见 CMD-13
P1 | PARTIAL | POINTER-TEXT-EXIT | 文本工具悬停及移出 | 只验 n72 或文本按钮的稳定状态；非所有控件和像素时序
P1 | MATCH | REOPEN-ICON | 跨包按钮图标与内部装载器 | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
P1 | MATCH | REOPEN-ITEM | 列表默认模板和无独立 URL 条目的实例化 | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
P1 | MATCH | REOPEN-MODE | 列表多选模式 | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
P1 | MATCH | REOPEN-SIZE | 关闭列表项自动尺寸 | 仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时
P1 | DIFFERENT | SAVE-FAULTS | 全部保存遇到外部更改或写入失败 | 仅 Windows 隔离工程，保存前注入故障，未覆盖崩溃或并发竞态
P1 | DIFFERENT | SAVEPOINT-BATCH | 返回保存点后关闭全部文档 | 按内容判断是已确认的有意差异；限关闭全部，取消仅验第 1 组
P1 | DIFFERENT | SAVEPOINT-CLOSE | 返回保存点后的关闭提示 | 限单文档关闭；另验官方是与否，原生七处直接关闭。未验证关闭整个窗口
P1 | DIFFERENT | SAVEPOINT-CLOSEOTHERS | 返回保存点后关闭其他 | 有意保留按内容判断的差异；限三页混合样本
P1 | DIFFERENT | SAVEPOINT-CLOSERIGHT | 返回保存点后关闭右侧 | 有意保留按内容判断的差异；限三页混合样本
P1 | DIFFERENT | SAVEPOINT-HISTORY | 跨保存点的撤销与重做 | 编辑中打开组的边界刷新时机另有差异；仅核对所测矩形及组，不外推任意 XML
P1 | DIFFERENT | SAVEPOINT-SAVEALL | 返回保存点后全部保存 | 有意保留按内容判断的差异；限三页混合样本
P1 | MATCH | SIZE-COMPONENT-HEIGHT | 组件省略尺寸：高度 | 只验同步查询；未验稳定帧和渲染
P1 | MATCH | SIZE-COMPONENT-WIDTH | 组件省略尺寸：宽度 | 只验同步查询；未验稳定帧和渲染
P1 | MATCH | SIZE-EXPLICIT-COMPONENT-WIDTH | 显式尺寸组件：宽度 | 限本批同步回读；不外推多级关联、复杂富文本或渲染
P1 | MATCH | SIZE-EXPLICIT-GRAPH-WIDTH | 显式尺寸图形：宽度 | 限本批同步回读；不外推多级关联、复杂富文本或渲染
P1 | MATCH | SIZE-EXPLICIT-RICH-HEIGHT | 显式尺寸富文本：高度 | 限本批同步回读；不外推多级关联、复杂富文本或渲染
P1 | MATCH | SIZE-EXPLICIT-RICH-WIDTH | 显式尺寸富文本：宽度 | 限本批同步回读；不外推多级关联、复杂富文本或渲染
P1 | MATCH | SIZE-EXPLICIT-TEXT-HEIGHT | 显式尺寸普通文本：高度 | 限本批首次打开的普通文本尺寸读回，不外推运行时或像素渲染
P1 | MATCH | SIZE-EXPLICIT-TEXT-WIDTH | 显式尺寸普通文本：宽度 | 限本批首次打开的普通文本尺寸读回，不外推运行时或像素渲染
P1 | MATCH | SIZE-PNG-HEIGHT | 位图省略尺寸：高度 | 只验同步查询；未验稳定帧和渲染
P1 | MATCH | SIZE-PNG-WIDTH | 位图省略尺寸：宽度 | 只验同步查询；未验稳定帧和渲染
P1 | MATCH | SIZE-SVG-HEIGHT | 矢量图省略尺寸：高度 | 只验同步查询；未验稳定帧和渲染
P1 | MATCH | SIZE-SVG-WIDTH | 矢量图省略尺寸：宽度 | 只验同步查询；未验稳定帧和渲染
P1 | MATCH | SWEEP-DIRTY | 初始脏标记 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素
P1 | MATCH | SWEEP-ORDER | 子对象 ID 顺序 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素
P1 | MATCH | SWEEP-ROOT | 根组件宽高 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素
P1 | MATCH | SWEEP-SELECTION | 首次同步选区数量 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素
P1 | MATCH | SWEEP-WH | 子对象宽高 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素
P1 | MATCH | SWEEP-XY | 子对象坐标 | 限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素
P1 | UNKNOWN | ARRAY-COPY | 阵列复制 | 仅原生验证；所测官方矩形右键菜单未见阵列命令，其他入口未知
P1 | UNKNOWN | BIND-0002 | CTRL+C 复制 | 官方编辑菜单已验，未验证按键分发
P1 | UNKNOWN | BIND-0003 | CTRL+V 粘贴 | 官方编辑菜单已验，未验证按键分发
P1 | UNKNOWN | BIND-0004 | CTRL+X 剪切 | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | BIND-0301 | F4 （组件编辑） 调整设计图层次 | 仅评价画布分发分支，不外推全局或实际落点
P1 | UNKNOWN | BIND-0302 | F8 （组件编辑） 转换为组件 | 仅评价画布分发分支，不外推全局或实际落点
P1 | UNKNOWN | BIND-0304 | CTRL+G （组件编辑） 组合 | 仅评价画布分发分支，不外推全局或实际落点
P1 | UNKNOWN | BIND-0305 | CTRL+SHIFT+G （组件编辑） 取消组合 | 仅评价画布分发分支，不外推全局或实际落点
P1 | UNKNOWN | BIND-0306 | CTRL+SHIFT+V （组件编辑） 粘贴到当前位置 | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | BIND-0317 | CTRL+D （组件编辑） 删除帧 | 仅评价画布分发分支，不外推全局或实际落点
P1 | UNKNOWN | BIND-0318 | CTRL+K （组件编辑） 转换为关键帧 | 仅评价画布分发分支，不外推全局或实际落点
P1 | UNKNOWN | BIND-0319 | CTRL+I （组件编辑） 插入帧 | 仅评价画布分发分支，不外推全局或实际落点
P1 | UNKNOWN | CMD-1 | 剪切 | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | CMD-10 | 替换元件 | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | CMD-105 | 粘贴到当前位置 | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | CMD-107 | 撤销 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-108 | 重做 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-11 | 在库中显示 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-16 | 复制URL | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-17 | 重命名 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-171 | 依赖关系查询 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-174 | 新建组件 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-175 | 新建按钮 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-176 | 新建标签 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-177 | 新建下拉框 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-178 | 新建滚动条 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-179 | 新建进度条 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-18 | 新建文件夹 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-180 | 新建滑动条 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-181 | 导入素材 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-182 | 依赖关系查询 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-183 | 字符串导入和导出 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-19 | 新建位图字体 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-192 | 使用外部程序打开 | 快捷键管理器确认功能登记；需实际操作
P1 | UNKNOWN | CMD-194 | 复制名称 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-20 | 设置为导出 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-208 | 仅发布定义包 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-21 | 设置为不导出 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-22 | 更新资源 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-226 | 关闭窗口 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-23 | 取消全选 | 原生窗口已验，待官方同手势对照
P1 | UNKNOWN | CMD-238 | 转换为组件 | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | CMD-24 | 在文件管理器中打开 | 快捷键管理器确认功能登记；需实际操作
P1 | UNKNOWN | CMD-240 | 新建弹出菜单 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-244 | 新建动画 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-245 | 移动至 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-246 | 直接复制 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-27 | 包设置 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-28 | 发布 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-29 | 删除包 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-311 | 新建窗口 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-320 | 导入资源包 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-321 | 导出资源包 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-325 | 转换为位图 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-334 | 加入收藏 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-335 | 取消收藏 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-336 | 粘贴全部 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-339 | 导入内置资源包 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-34 | 新建项目 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-35 | 打开项目 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-354 | 打开前一个文档 | 快捷键管理器确认功能登记；需实际操作
P1 | UNKNOWN | CMD-355 | 测试 | 快捷键管理器确认功能登记；需实际操作
P1 | UNKNOWN | CMD-356 | 放大舞台 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-357 | 缩小舞台 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-358 | 重置舞台比例 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-359 | 全部折叠 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-36 | 关闭项目 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-360 | 查找 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-361 | 调整设计图层次 | 快捷键管理器确认功能登记；需实际操作
P1 | UNKNOWN | CMD-362 | 组合 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-363 | 取消组合 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-37 | 项目设置 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-372 | 打开大文本编辑窗口 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-373 | 教程 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-374 | 技术支持 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-38 | 新建包 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-381 | 新建窗口框架 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-39 | 导入包 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-4 | 删除 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-41 | 发布设置 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-416 | 编辑分组 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-417 | 所有包 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-418 | 新的分组 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-42 | 首选项 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-420 | 创建分支 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-423 | 分支 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-432 | 最近打开项目 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-44 | 关于 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-46 | 导入资源到包 | 仅定位触发路径，需比对对象状态与副作用
P1 | UNKNOWN | CMD-470 | 定位当前文档 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-471 | 切换显示网格 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-472 | 切换贴近到网格 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-478 | 快速查找 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-479 | 发行说明 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-54 | 更新资源 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-67 | 检查更新 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | CMD-89 | 恢复默认布局 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件
P1 | UNKNOWN | FIELD-007afe547d7b50 | ListPropsPanel · defaultItem | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-014d89aca4acf0 | ComPropsPanel · height | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-02116bcde987c1 | Loader3DPropsPanel · playing | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-03504b27da13e7 | BasicPropsInTransPanel · scaleX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-03c55aea490e72 | BasicPropsPanel · maxWidth | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-04001e53822e95 | ImagePropsPanel · color | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-05f87cd247e734 | ScrollPropsPanel · headerRes | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-068211ed578fb2 | Loader3DPropsPanel · btnAlignMiddle | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-06abfbddb9b8f8 | Loader3DPropsPanel · fill | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-06d3dce7d5fc41 | FrameValuePropsPanel · textValue | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-06d43c88dd6145 | ButtonPropsPanel · selected | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0755eec2e53fd4 | ListPropsPanel · btnAlignBottom | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-07cf0d71a938ec | MarginPropsPanel · clipSoftnessX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-081c997014ad43 | ListItemPropsPanel · icon | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-08adc8fcd23612 | LabelPropsPanel · volume | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-08d78f72ab38bc | ScrollPropsPanel · maskDisabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0967d72a6cc025 | TextEffectPropsPanel · stroke | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-0a197d6b6190cf | RelationTypePopup · 12 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0a19dd2cd990c2 | FrameValuePropsPanel · py | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0a9eb1d227a33b | ScrollPropsPanel · floating | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0ab435a95bc072 | ListPropsPanel · childrenRenderOrder | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0b845d128cdc3a | RelationTypePopup · 15 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0b895d920ca362 | MarginPropsPanel · marginLeft | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0ba6116f0f501e | GearPropsItem · gearSettings | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0ccef952fd5150 | ComboBoxPropsPanel · titleColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0d097b1e962e01 | FramePropsPanel · easeType | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0e1fb4482f3abf | Loader3DPropsPanel · btnAlignBottom | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0e2462b3a787aa | BasicPropsPanel · skewX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-0f157329c3123b | ScrollPropsPanel · scrollBarMarginRight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-10a87c6b44e288 | FrameValuePropsPanel · pivotY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-12e9f1d31ce348 | LoaderPropsPanel · clearOnPublish | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-132a1aeb5b17d1 | FrameValuePropsPanel · pivotX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-13462fd628bc0b | FrameValuePropsPanel · frameEnabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-135b8261ef40ef | GearPropsItem2 · controller | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1372bd14ac17d3 | GraphPropsPanel · lineColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-13cd47ef1af02e | InputPropsPanel · promptText | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1447122d541239 | LoaderPropsPanel · playing | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-14dfb152fc8f0c | ListPropsPanel · margin | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1515e6362b40a7 | LoaderPropsPanel · autoSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-15d971ebb896d3 | ListItemPropsPanel · name | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-17557f2f0eeb01 | FrameValuePropsPanel · iconValue | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1790fb34f69e2f | ComPropsPanel · bgColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-17d0864c1cf2d1 | GraphPropsPanel · pointX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-17d697517a74bb | SliderPropsPanel · value | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-192a4c9bfc70c9 | ScrollPropsPanel · scrollSnapping | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-19f0f90524e5ed | GroupPropsPanel · visible | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1a9046de09b9f6 | TextPropsPanel · color | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1ae252627353d7 | ScrollPropsPanel · scrollBarMarginLeft | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1bf6f548871224 | ListPropsPanel · selectionController | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1ca3430e3153e9 | ButtonPropsPanel · title | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-1d6fc4c3a7904f | Loader3DPropsPanel · align | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1d8664761f841d | ComPropsPanel · mask | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1e2857aa5059d7 | RelationTypePopup · 16 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1ec98c42f370c7 | ComPropsPanel · margin | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1ef26329a2cf04 | GraphPropsPanel · lineSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1fbd33cce551b0 | TextPropsPanel · btnAlignMiddle | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-1fee04ab7f6cd5 | TextEffectPropsPanel · strokeColor | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-20580e27a6c019 | ButtonPropsPanel · selectedIcon | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2098d4cbeb1cb0 | GearPropsItem · image | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-21d45e534525a1 | LabelPropsPanel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-21e015e7097351 | RelationTypePopup · 22 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2271717529c92b | ListPropsPanel · align | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-22a14a82f412b3 | ScrollBarPropsPanel2 · fixedGripSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-24331fe9cd96c2 | ComboBoxPropsPanel · icon | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-24a615bf2630c1 | ListPropsPanel · treeViewEnabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-251dc41b1a4e17 | RelationTypePopup2 · 23 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-27e4b10c21eccf | TextPropsPanel · underline | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-27f59b420715d3 | TextEffectProPropsPanel · underlaySoftness | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-28b8a7c45fdfd8 | ButtonPropsPanel · sound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-291f54af2ff518 | TextPropsPanel · btnAlignCenter | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-293a722bc4fc30 | ButtonPropsPanel · soundSet | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-297af855b4efb5 | GearSettingsPanel · curveEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2a2ae0cd59c96c | TextEffectProPropsPanel · strokeColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2bef8e15aff5bc | TransitionPropsPanel · autoPlayRepeat | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2c27bf9a68fd44 | FrameValuePropsPanel · px | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2ccd25f82c4fc4 | RelationTypePopup · 6 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2cf7781e3a4317 | RelationPropsItem · target | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2dc7a343ada2f5 | RelationTypePopup · 18 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2e4824bc16a716 | GraphPropsPanel · cornerRadius | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2fe5714a37b767 | FrameValuePropsPanel · filter_cs | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-2ffe0701c963b6 | GroupPropsPanel · x | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3011c6ef71610c | ListLayoutPropsPanel · autoResizeItem | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-30a43e71f2f597 | FilterPropsPanel · brightness | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-31da0f4209c358 | RelationTypePopup2 · finish | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-31ec759686b423 | LoaderPropsPanel · btnAlignRight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3297e18d31604a | RelationLabel · percent | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-32e24433745e31 | ScrollPropsPanel · inertiaDisabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3309ac642cf475 | CustomPropsPanel · list | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-33262ac9317b43 | BasicPropsPanel · grayed | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-335e049cfd75a8 | ImagePropsPanel · fillMethod | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-34377cc1a04f8f | ListPropsPanel · lineGap | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-34af292668a475 | FrameValuePropsPanel · filter_ch | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-35fc8d79e3df9a | BasicPropsPanel · name | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-368b405d165e04 | FrameValuePropsPanel · color | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-36ed2763d551b0 | ControllerEdit_ActionPropsPanel · repeat | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-372fafc3e04e42 | Loader3DPropsPanel · shrinkOnly | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3774617fde93eb | ScrollPropsPanel · scrollPageMode | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-37ad4cbca2fa22 | LoaderPropsPanel · url | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-3811f97c26e812 | RelationTypePopup · 9 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-38197df6c9642f | ButtonPropsPanel2 · mode | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3918088c735422 | TextPropsPanel · text | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-39e695cfba15e7 | RelationPropsItem · clear | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3ac08f11c4abee | ScrollPropsPanel · scrollBarOnLeft | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3b57465845de77 | TextPropsPanel · btnAlignRight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3b8e8c9847f223 | ComPropsPanel · width | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3ba07e973a1e91 | ScrollPropsPanel · hzScrollBarRes | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3c219576fdaf13 | TextPropsPanel · clearOnPublish | 文本样式区未定位同名编辑入口；仅识别 XML 或运行时预览不足以通过
P1 | UNKNOWN | FIELD-3c60cb2f0258d3 | FramePropsPanel · yoyo | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3c70374f68419a | LoaderPropsPanel · fill | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3ce224847da488 | TextPropsPanel · font | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-3d434c94e46370 | BasicPropsInTransPanel · rotation | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3dad0346b140e6 | GroupPropsPanel · width | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3df7a9a82d64c1 | ImagePropsPanel · brightness | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3f4b2d0e38cb83 | FrameValuePropsPanel · shakeAmplitude | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-3fb696ed526d5b | TextEffectPropsPanel · shadowY | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-413ba4c190995f | FrameValuePropsPanel · sound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-417e018ec43472 | ComPropsPanel · extentionId | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-41962f83c668c1 | GraphPropsPanel · fillColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-41ace8900eea82 | BasicPropsPanel · visible | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4226f0fd23faba | TextEffectProPropsPanel · shadowX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-423ab8a15d02b1 | RelationTypePopup · 1 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-423c91e484f38b | BasicPropsInTransPanel · scaleY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4351e3b246f444 | ListPropsPanel · layoutEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-438479a3338707 | RelationPropsPanel · list | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-44063301933ac0 | TextEffectProPropsPanel · faceDilate | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-44513c35fe7e0b | ButtonPropsPanel · titleFontSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-446067201f4630 | RelationTypePopup2 · 22 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4527de6a7248c7 | TextPropsPanel · fontSize | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-453fe119a283c0 | ScrollPropsPanel · footerRes | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-454d600f64f02f | TextEffectPropsPanel · shadow | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-46d9a0a6bf3e5c | ListPropsPanel · columnGap | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-47fbe0c9ade11b | LabelPropsPanel · inputEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-481f6c59bbb145 | ComEtcPropsPanel · editCustomProps | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-487ca2b1628ab3 | ComboBoxPropsPanel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4ad1332b435db3 | MultiSelectionPanel · y | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4b0e0bcf449938 | GroupPropsPanel · excludeInvisibles | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4c1ab4efe13a8d | ListPropsPanel · btnAlignMiddle | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4c78cdc278c2f4 | MarginPropsPanel · marginBottom | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4d56d4d0ab852c | ComPropsPanel · bgColorEnabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4d737dd0b4e9b6 | TextPropsPanel · bold | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4e085bb96ad05a | GroupPropsPanel · hasMainGrid | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4e4ace120091d0 | FrameValuePropsPanel · width | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4eec3ad01e1d0a | ListItemPropsPanel · selectedTitle | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4fa372ea4ddc6b | ScrollPropsPanel · scrollBounceBackEffect | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-4faba82a5303ef | BasicPropsInTransPanel · height | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-501b0cbf457b90 | FrameValuePropsPanel · heightEnabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-507fa3045774c7 | FilterPropsPanel · saturation | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-50d0328712991a | ComboBoxPropsPanel · volume | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-50e54762827d78 | ComPropsPanel · overflow2 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-51567d880a6094 | RelationPropsItem · relations | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-51f9e5ad7f0254 | InputPropsPanel · restrict | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5205b222712e80 | GroupPropsPanel · lineGap | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5226acac60fab3 | FrameValuePropsPanel · pointX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-525e816be76409 | FrameValuePropsPanel · pathEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5359a74d3ec108 | GroupPropsPanel · layout | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5370579d81eeb8 | GearSettingsPanel · easeType | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5374092f715d4b | GraphPropsPanel · pointIndex | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-543366025a4f4d | ListPropsPanel · verticalAlign | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-568bd16dfba939 | ComDesignPropsPanel · alpha | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-571102232375e2 | TextPropsPanel · btnAlignBottom | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-571931d87ecd2a | SwfPropsPanel · playing | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5777ed6b5ab3ba | ComPropsPanel · minWidth | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-584de5548ab5a9 | RelationTypePopup · 8 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-58ee284c16b7bb | BasicPropsInTransPanel · x | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5a5c95981a3135 | RelationTypePopup · 19 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5aac41510f3055 | RelationTypePopup · 3 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5ae7f6d0a7bb74 | TextPropsPanel · leading | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5aea00387e87ee | ControllerEdit_ActionPropsPanel · delay | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5b980efee43cb6 | GearSettingsPanel · duration | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5bd67616ab3a06 | FrameValuePropsPanel · positionInPercent | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5d59323c7ee7eb | RelationPropsPanel · add | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5e28d3c3ce0af7 | ScrollPropsPanel · scrollBarInDemand | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5e936dd973aa57 | LoaderPropsPanel · fillMethod | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5ee61de0ad361e | GearPropsItem2 · pages | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-5f26b76c0f6ec6 | ProgressBarPropsPanel · min | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-61230ae1f98c63 | InputPropsPanel · password | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-617430225cf39d | GearPropsItem · tween | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-618e67802aab87 | ComPropsPanel · pivotX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-61eaef8abf4c05 | ListPropsPanel · btnAlignRight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-62396fbb3145fc | RelationTypePopup · 0 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-63c924250230fb | FrameValuePropsPanel · frame | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-644e9342dc50bf | TextPropsPanel · ubbEnabled | 文本样式区未定位同名编辑入口；仅识别 XML 或运行时预览不足以通过
P1 | UNKNOWN | FIELD-6477baf0c8d485 | FramePropsPanel · label | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6503d7550cbb1a | TransitionPropsPanel · autoStopAtEnd | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-65505e0795fe2c | GearSettingsPanel · delay | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6672e38653bd75 | GraphPropsPanel · distance | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-66aee232814b6a | ButtonPropsPanel2 · downEffectValue | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-673ab1807de09d | MarginPropsPanel · marginRight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-67774f857c94df | SliderPropsPanel · max | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6a15a0c6308636 | Loader3DPropsPanel · color | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6a42f56bb1f450 | BasicPropsInTransPanel · pivotX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6aba454fbd91aa | GroupPropsPanel · height | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6ba8d3a8d39a34 | ButtonPropsPanel2 · baseSound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6bc0800b9302ea | FrameValuePropsPanel · rotation | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6bdb858ac28dca | ListPropsPanel · scrollEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6be7a28dfe5638 | LoaderPropsPanel · color | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6d19e40a37cc58 | RelationTypePopup · 10 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6d22c7ede38a79 | ButtonPropsPanel2 · downEffect | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6d6970fcfc71e5 | TextPropsPanel · inputEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6eda05e8d3742e | TextEffectProPropsPanel · stroke | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6f4f2355d50fb5 | GearPropsItem2 · cond | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-6f8dd248d409d1 | ButtonPropsPanel · icon | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-6f9d15bcb767a7 | FramePropsPanel · curveEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-70506a04bd1c53 | ProgressBarPropsPanel · sound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-70cb4ef3c27e11 | ComPropsPanel · initName | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7113530d4f8291 | FrameValuePropsPanel · controllerSetting | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-727a9917d2d836 | BasicPropsInTransPanel · name | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-72baa66765bb5e | ListPropsPanel · apexIndex | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-72c76b8315a7dd | LoaderPropsPanel · btnAlignBottom | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-73f3c63187ddfd | FilterPropsPanel · copy | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-751a119ee75783 | FramePropsPanel · easeInOutType | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-75b264893aac38 | GroupPropsPanel · name | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-765d82605bc362 | Loader3DPropsPanel · autoSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-76793d5245802b | TextPropsPanel · italic | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7716323cb37b9f | ComboBoxPropsPanel · visibleItemCount | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-77cc67222f0727 | RelationTypePopup · 13 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-77ed3d67e7b24a | BasicPropsInTransPanel · alpha | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7a622f65eafe42 | GraphPropsPanel · sides | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7b73e5ec5d7f5f | TextEffectProPropsPanel · strokeSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7cd7accc357362 | InputPropsPanel · keyboardType | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7d671c2b8a4d42 | SelectObjectPanel · icon | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7da2a1f41418ec | ListLayoutPropsPanel · foldInvisibleItems | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7e423754ab0b17 | RelationTypePopup · 21 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7ea73249f4b83c | ComPropsPanel · maxHeight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7ed7cc06a1d25a | ScrollPropsPanel · scrollBarMarginBottom | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7f62cdb7ae1af6 | TextEffectProPropsPanel · shadowY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-7f933a7cbd30b7 | Loader3DPropsPanel · verticalAlign | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8038b01a99bc6f | GearPropsPanel · add | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-816bd220fdc240 | LoaderPropsPanel · align | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8212e77317691d | ComEtcPropsPanel · hideSound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-82e8f428a440da | ComDesignPropsPanel · forTest | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-83dcf624a34d04 | LabelPropsPanel · sound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-84b3500dec1a0b | ComDesignPropsPanel · src | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-856cbba5163796 | FramePropsPanel · repeat | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-861d279a6e993c | FrameValuePropsPanel · skewY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8641ce6e4f95ff | BasicPropsInTransPanel · icon | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8648634bfe13ae | TextEffectProPropsPanel · outlineSoftness | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-86bc9b2de1e3a5 | RelationTypePopup · finish | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8700e34e9f9677 | FrameValuePropsPanel · usePath | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-87288e18ca4d4a | RelationTypePopup2 · 11 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-87af965c5c90a2 | RelationTypePopup · 2 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-87bec5bbe864f2 | BasicPropsPanel · minWidth | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-881fb2a1fbe84c | ButtonPropsPanel · titleFontSizeSet | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8887e3470fe31f | TextPropsPanel · singleLine | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-895ee7cc3daa5c | RelationPropsItem · sizeRelation | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-89b4483da3c701 | ProgressBarPropsPanel · max | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8a20b610be879f | GearPropsItem2 · delete | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8a97d8b6310ef1 | FramePropsPanel · tween | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8ab0416f77510b | LabelPropsPanel · titleFontSizeSet | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8aeab443ce065f | TextPropsPanel · align | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8bc16488444225 | ScrollPropsPanel · globalSettings | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8bd7f1f1a48d23 | LabelPropsPanel · icon | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8dc61641206ac0 | BasicPropsPanel · scaleX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8e56da37418a00 | TextPropsPanel · verticalAlign | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-8fff298cf16549 | FrameValuePropsPanel · height | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-90a519fe1e171e | BasicPropsInTransPanel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9179ba7dabff0e | ComPropsPanel · reversedMask | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-91ac51ab8b15f6 | BasicPropsInTransPanel · skewY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-933c21bc727c35 | LoaderPropsPanel · fillOrigin | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-935ccad28be304 | LoaderPropsPanel · btnAlignCenter | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-93baf927c2daaf | ProgressBarPropsPanel · volume | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9503786b04a370 | ListPropsPanel · overflow2 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-951683d7627c03 | BasicPropsPanel · y | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-956a5f416c4ae7 | MovieClipPropsPanel · frame | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9696f3c186894d | BasicPropsPanel · aspectLocked | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-989d0c6eb927be | TextPropsPanel · varsEnabled | 文本样式区未定位同名编辑入口；仅识别 XML 或运行时预览不足以通过
P1 | UNKNOWN | FIELD-98d90ed7a9d420 | GroupPropsPanel · mainGridIndex | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-98ff437cb5ef29 | LabelPropsPanel · titleFontSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9905f17ceadbed | FrameValuePropsPanel · yEnabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9aef1554c46fc8 | GraphPropsPanel · resetAll | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9c78584844c092 | RelationTypePopup · 5 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9cb3d485e38ad0 | ComDesignPropsPanel · offsetY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9da5fb2e251745 | GearPropsItem · delete | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9dedbb791bfe38 | Loader3DPropsPanel · btnAlignCenter | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9eaf9c41414e4e | GearPropsItem · positionsInPercent | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-9f6bb4abc540c1 | ComPropsPanel · pivotY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a0dd29409dff2c | ButtonPropsPanel · titleColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a26c53eec81063 | ComboBoxPropsPanel · selectionController | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a371c4ca522347 | BasicPropsPanel · useSourceSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a3c7edd547e4c6 | LoaderPropsPanel · fillClockwise | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a60f3d8e05fb20 | ComPropsPanel2 · pageController | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a66d2aff12e577 | Loader3DPropsPanel · url | 待核对选择、依赖缺失提示和重开
P1 | UNKNOWN | FIELD-a6f3f6b70b88ce | LabelPropsPanel · titleColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a748800c63c2c6 | ScrollPropsPanel · vtScrollBarRes | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a83e54a50a0496 | GraphPropsPanel · shapeLocked | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a85df1f026d594 | ImagePropsPanel · fillClockwise | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a87caa5197c066 | RelationPropsItem · centerRelation | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a965e87e9277b4 | ListPropsPanel · editItems | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-a9bea3e50123cb | SliderPropsPanel · min | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-aaa41991280e79 | Loader3DPropsPanel · loop | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ab5c1d1dff6e1b | TextEffectProPropsPanel · shadowColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ab8272c3a6388f | RelationTypePopup · 11 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-aba73f19381105 | TextEffectPropsPanel · strokeSize | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-abb3abbcea05a9 | MultiSelectionPanel · width | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ac03cf05c346c0 | GroupPropsPanel · autoSizeDisabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ac2580ba71cda6 | FrameValuePropsPanel · pointY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ad1e461c4fa5ab | MovieClipPropsPanel · playing | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ad393a1d94612e | LabelPropsPanel · titleColorSet | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ad437dc8e052eb | LoaderPropsPanel · btnAlignMiddle | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ae9089899b9380 | ScrollPropsPanel · scrollBarDisplay | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-af7d75f6a90ad8 | LoaderPropsPanel · fillAmount | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b14eec030dbc3d | Loader3DPropsPanel · clearOnPublish | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b27cc0c4397337 | ProgressBarPropsPanel2 · reverse | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b32cb36ba1b71d | BasicPropsPanel · anchor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b3f86d613f6468 | TransitionPropsPanel · autoStop | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b4ba1ffec74407 | ImagePropsPanel · flipHZ | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b4c082a9886743 | ComEtcPropsPanel · showSound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b4dab881df1857 | Loader3DPropsPanel · skinName | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b4ef50e4dc74fd | InfoPropsPanel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b4f4898e906a8c | ComboBoxPropsPanel2 · dropdown | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b6128366f85527 | BasicPropsInTransPanel · y | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b62ed8259ae653 | Loader3DPropsPanel · btnAlignRight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b7f06a34322016 | MovieClipPropsPanel · brightness | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b80fde83979d19 | ListItemPropsPanel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-b84842af723298 | EffectPropsPanel · filter | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-baca1d5cf2e780 | ComDesignPropsPanel · layer | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bb5a062fe52616 | FrameValuePropsPanel · x | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bb6d2f5b6c59e0 | ListLayoutPropsPanel · scrollItemToViewOnClick | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bb7a8218c2333f | TreeSettingsPanel · clickToExpand | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bb8851a303bbd8 | FrameValuePropsPanel · xEnabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bbf289a4f47503 | BasicPropsPanel · width | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-bc16242b9ea5d2 | TransitionPropsPanel · ignoreDisplayController | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bce97ef0917ded | BasicPropsPanel · minHeight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bd8e791f914084 | InfoPropsPanel · icon | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bdc94303f55681 | BasicPropsInTransPanel · skewX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bde167437580d5 | ListPropsPanel · repeatY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-be96dd8b3b9b04 | BasicPropsPanel · showRestrictSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-beb7e5702d6cd4 | ListPropsPanel · pageController | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bedde2dee00426 | TextPropsPanel · autoSize | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-bf1d7dcc22fef1 | FrameValuePropsPanel · scaleY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-bf59b38f1f8fd3 | MarginPropsPanel · marginTop | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c0a04e4ac13fa5 | LoaderPropsPanel · shrinkOnly | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c1580e7c35721c | TextEffectPropsPanel · shadowColor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c1baea66435e25 | TransitionPropsPanel · autoPlayDelay | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c27b176a033ebd | RelationTypePopup · 17 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c28f8a5805e3e6 | ComPropsPanel · hitTestSource | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c2a94a8ad5b8fb | EffectPropsPanel · filterEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c36a68c5df5fa3 | TreeSettingsPanel · indent | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c3d7607502fa50 | MarginPropsPanel · clipSoftnessY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c45868b75e1b61 | BasicPropsPanel · pivotY | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-c4aff80931e33f | RelationTypePopup2 · 10 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c5eb3681f81a7a | MovieClipPropsPanel · color | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c710a9789ffd9b | FrameValuePropsPanel · transName | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c79c56b1da144b | SliderPropsPanel2 · titleType | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c91571aaf9cc64 | GraphPropsPanel · polygonEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c9188848d7aa59 | FilterPropsPanel · hue | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-c9fa324c0064aa | ProgressBarPropsPanel · value | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ca2385836a0d63 | SelectObjectPanel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ca5f90bd13b848 | ListPropsPanel · layout | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ca612625a0c9bf | ScrollPropsPanel · dontClipMargin | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-cb4a063dc52831 | RelationTypePopup · 20 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-cb5e14a90c22ef | FrameValuePropsPanel · filter_cc | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-cc22ab24a81cbb | ComPropsPanel · anchor | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ce1f3e043ef434 | RelationTypePopup · 4 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ce21352a5a1a76 | BasicPropsPanel · rotation | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ce3b62319262d9 | FrameValuePropsPanel · visible | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ce5c8c26a0a485 | Loader3DPropsPanel · animationName | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ce7e172a8672fd | BasicPropsPanel · scaleY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-cf23f778ae24b3 | GraphPropsPanel · pointY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d12dc307579602 | ButtonPropsPanel · page | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d202ee864e28f6 | ComEtcPropsPanel · remark | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d2eee9f7d007b0 | RelationTypePopup · 14 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d513b746ab9e84 | LoaderPropsPanel · verticalAlign | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d66dc99287f323 | MultiSelectionPanel · height | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d6bf26dbbba23d | GearSettingsPanel · easeInOutType | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d80c5a011f3b24 | FrameValuePropsPanel · filter_cb | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-d82257f32f6611 | FrameValuePropsPanel · widthEnabled | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-da7fac8464c6e7 | FrameValuePropsPanel · transTimes | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-db86a83cb334dd | ControllerEdit_ActionPropsPanel · stopOnExit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-dc42cc80c967a5 | ListPropsPanel · treeOption | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-dd86b4e4102f6d | FrameValuePropsPanel · playing | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-dda607307cdab0 | ButtonPropsPanel · titleColorSet | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-dde2975c9a373b | BasicPropsPanel · skewY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-de6ec0727526df | TransitionPropsPanel · autoPlay | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-df9b1a60513eb9 | ComPropsPanel · maxWidth | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e003d790e83a9d | TransitionPropsPanel · frameRate | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e008b0d5ccbd8e | EtcPropsPanel · tooltips | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e0446f55b25458 | ListItemPropsPanel · selectedIcon | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-e0870d55055ea4 | FilterPropsPanel · reset | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e192b1fbdf38e2 | GraphPropsPanel · startAngle | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e1b065c84c0127 | Loader3DPropsPanel · frame | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e3afa605078cda | ScrollPropsPanel · scrollBarMarginTop | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e3c57d2782d27e | BasicPropsInTransPanel · pivotY | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e4203ed9cbd7d6 | BasicPropsInTransPanel · width | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e4786e047aaa28 | ImagePropsPanel · fillAmount | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e494421eebe954 | SliderPropsPanel2 · reverse | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e4cdbda7b3fc32 | SwfPropsPanel · frame | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e4e65ce31d02ca | ButtonPropsPanel · controller | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e4ecc54dc5c7c6 | ScrollPropsPanel · scrollTouchEffect | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e55b4a686c0c53 | ComPropsPanel · opaque | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e67f0ff5b5564a | InputPropsPanel · maxLength | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e7a1db2d417f28 | ImagePropsPanel · flipVT | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e8cf44afe7f6c3 | GearPropsPanel · list | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e8f48b58da0d63 | ListPropsPanel · selectionMode | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-e8fc2872577d0e | FrameValuePropsPanel · alpha | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e8fd1e970e1861 | GroupPropsPanel · advanced | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e905f72c924ff1 | ButtonPropsPanel · volume | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-e993387a4bacab | FrameValuePropsPanel · skewX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ea202532f20833 | ComboBoxPropsPanel · sound | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ec3337678790f1 | FilterPropsPanel · paste | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ec69d6ea4289ac | BasicPropsPanel · pivotX | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-ec7dfd61b33a45 | EtcPropsPanel · customData | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ec9ee59cfdb495 | RelationTypePopup · 7 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ed7500c91868ff | GearPropsItem · controller | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ed8a9fc4ed16a2 | GearPropsItem2 · image | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-eddc551f4c2308 | FrameValuePropsPanel · shakePeriod | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ee056f0a249117 | EffectPropsPanel · blendMode | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-eefd848c3b84d5 | TextEffectProPropsPanel · shadow | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f1301cec128dbb | ComPropsPanel · scrollEdit | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f16ac93b14ed06 | ButtonPropsPanel · selectedTitle | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f206c974e82814 | ComDesignPropsPanel · offsetX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f2a598f6ddee72 | BasicPropsPanel · alpha | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f2d9da2bb1b938 | ComboBoxPropsPanel · direction | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f5458ddc50f978 | ProgressBarPropsPanel2 · titleType | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f566120591ac8b | ComboBoxPropsPanel · titleColorSet | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f6265688aac546 | FrameValuePropsPanel · volume | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f65b9223a526b3 | SliderPropsPanel2 · wholeNumbers | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f685781dce53f3 | GroupPropsPanel · columnGap | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f69a407c523e41 | ListPropsPanel · repeatX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f6cd51c0ca4de5 | FilterPropsPanel · contrast | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f744bcb04b0421 | BasicPropsPanel · height | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-f7eb6ba0b95741 | RelationTypePopup · 23 | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f88e9057805ff5 | ListItemPropsPanel · list | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f89e8d15b67fb1 | SliderPropsPanel2 · changeOnClick | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f8b7d4539c814e | FrameValuePropsPanel · scaleX | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f8fad0ea406bd7 | BasicPropsPanel · x | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f904e215acfdd4 | GroupPropsPanel · y | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f98cb6994cdf08 | ComPropsPanel · fitSize | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f9e555530aac80 | ListPropsPanel · btnAlignCenter | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-f9fa7693d651da | TextInputPanel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fa45a991ca7dcf | GraphPropsPanel · type | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fb733cb1a873e8 | FrameValuePropsPanel · selectPivot | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fb9f68c2ec10f0 | TextPropsPanel · letterSpacing | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fbbe993fc8b08e | TextEffectPropsPanel · shadowX | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FIELD-fbff6388e57021 | RelationLabel · title | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fcb2a00a889b87 | ComPropsPanel · minHeight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fce8dae799ad87 | FrameValuePropsPanel · y | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fd0c372fc87650 | TextPropsPanel · strike | 文本样式区未定位同名编辑入口；仅识别 XML 或运行时预览不足以通过
P1 | UNKNOWN | FIELD-fd404bf148f81a | BasicPropsPanel · touchable | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fe00121236e8f1 | BasicPropsPanel · maxHeight | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-fe04b0189cd228 | MultiSelectionPanel · x | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-feffc8d7d358fc | ImagePropsPanel · fillOrigin | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ffaa96a055d835 | LoaderPropsPanel · frame | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FIELD-ffb71323b7bd38 | ButtonPropsPanel2 · baseVolume | 核对默认值、联动条件与实际提交路径
P1 | UNKNOWN | FLOW-A01-01 | 复制序列帧后替换贴图 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A01-02 | 调整帧延迟后重开 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A02-01 | 非整除宽度网格切帧 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A02-02 | 导出透明 PNG 核对边缘 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A03-01 | 调整序列帧间隔后重开 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A03-02 | 往返播放检查端点重复 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A04-01 | 单页图集修改字形水平偏移 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A04-02 | 改步进后官方重开 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A04-03 | 添加新字形时核查裁切越界 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A04-04 | TTC 切换第二字面 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A05-01 | 换装后切换骨骼动画名 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A05-02 | 重开 Loader3D 核对皮肤名 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A06-01 | 加载二进制 skel | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A06-02 | 比对多页图集换页 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A06-03 | 检查 IK 末端位置 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A06-04 | 采样网格变形 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-A06-05 | 核对遮罩裁切边界 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-C03-01 | 方向键微调 1 像素并撤销 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-C03-02 | Shift 方向键比较步长 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-C03-03 | 拖动中按 Esc 确认不记历史 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-C03-04 | 按住 Alt 比较吸附 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-C04-01 | 旋转 30° 后拖右下手柄测宽高 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-C04-02 | 移动锚点后检查世界坐标 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-C04-03 | 非等比缩放后测试左上手柄 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-C05-01 | 拖入跨包未导出资源检查拒绝原因 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-C05-02 | 拖入祖先组件检查循环保护 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-F11-01 | 重启后检查面板宽度 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-F11-02 | 切换专注模式后还原选区 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-F11-03 | 切换 125% DPI 检查拖拽命中 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I03-01 | 切换平铺与九宫格后核对源图边界 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I03-02 | 调整径向填充起点后重开 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I04-01 | 设置四个不同圆角后核对顶点顺序 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I04-02 | 调整描边颜色时保留透明度 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I05-01 | 删除多边形顶点至最小数量 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I05-02 | 锁住顶点后修改坐标 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I06-01 | 替换 Loader 来源后核对 URL | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FLOW-I06-02 | 切换嵌套实例初始控制器页 | 原生样本已验证；待官方同操作对照
P1 | UNKNOWN | FLOW-I07-01 | 复制列表项后单独修改其标题 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I07-02 | 树折叠后重开检查深度 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I07-03 | 更换默认项目后验证已有覆盖值 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-I08-01 | 重命名控制器后检查所有 Gear | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I08-02 | 删除被动作引用的中间页 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-I08-03 | 交换页面顺序检查默认页 ID | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I08-04 | 保存后重开子控制器联动 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I08-05 | 切换回原页核对前页覆盖值 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I09-01 | 百分比 GearXY 切换第二页再平移 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-I09-02 | 删除 GearSize 后检查基础尺寸 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I09-03 | 绑定 GearDisplay2 并比对组合逻辑 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I09-04 | 修改 GearAnimation 帧号时保留播放位 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I09-05 | 修改 GearColor 后核对描边值 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I09-06 | 开启缓动后重开核对时长 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I09-07 | 取消绑定后撤销并核对原始页值 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I10-01 | 父组件扩宽后检查百分比关系 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I10-02 | 建立循环关系核对拒绝策略 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I10-03 | 删除被引用对象检查关联保护 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-I11-01 | 设置遮罩后重开检查目标 ID | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I11-02 | 修改 hitTestSource 后运行点击测试 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-I11-03 | 切换滚动方向后检查滚动条引用 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-L03-01 | 双栏切换后保持当前文件夹 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-L03-02 | 缩放缩略图后比较首个可见项 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-P01-01 | 切换分支后检查未覆盖资源回退 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-P01-02 | 修改主干只读对象验证写保护 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-P02-01 | 合并分支中同一字段的冲突 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-P02-02 | 合并前改动磁盘检查拒绝陈旧结果 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-P03-01 | 导出语言表后换行文本回导 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-P03-02 | 切换缺少译文的语言检查回退 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-P04-01 | 不同工程类型切换图集旋转开关 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-P04-02 | 设置代码输出目录错误路径 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T01-01 | 指定帧率新建动效后重开 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T01-02 | 插入同一轨道同帧关键帧 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T01-03 | 删除最后关键帧检查轨道 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T02-01 | 录制模式拖动图层后检查落帧 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T02-02 | 切换往返检查结束值 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T02-03 | 设定循环次数测试中断后重入 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T03-01 | 跨轨多选后整体平移到第 0 帧 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T03-02 | 复制到已有关键帧处检查冲突 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T03-03 | 缩放多轨后撤销核对相对时间 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T04-01 | 插入二次贝塞尔控制点并重开 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T04-02 | 移动终点后检查路径坐标 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T04-03 | 清除路径再撤销 | 原生相邻行为有证据，需按该步骤单独对照
P1 | UNKNOWN | FLOW-T05-01 | 重播父动画检查子动画复位 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T05-02 | 同帧音效重复触发次数 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-T05-03 | 停止父动画时检查子实例 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V01-01 | 按钮切换按下状态并记录标题 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V01-02 | 打开下拉菜单后点空白 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V01-03 | 拖动滑块越界再释放 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V01-04 | 输入密码后切换焦点 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V02-01 | 内层滚动到底后继续滚轮 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V02-02 | 虚拟列表滚出视口再回滚检查选择 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V02-03 | 折叠树父节点检查隐藏选区 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V03-01 | 暂停序列帧后单步检查附加延迟 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | FLOW-V03-02 | 静音后检查帧音效 | 旧表仅作检索线索，待双端复验
P1 | UNKNOWN | MENU-edit | GetSubMenu(edit) | 检查同一 Lua 脚本的注册与回调
P1 | UNKNOWN | MENU-file | GetSubMenu(file) | 检查同一 Lua 脚本的注册与回调
P1 | UNKNOWN | MENU-help | GetSubMenu(help) | 检查同一 Lua 脚本的注册与回调
P1 | UNKNOWN | MENU-tool | GetSubMenu(tool) | 检查同一 Lua 脚本的注册与回调
P1 | UNKNOWN | MENU-view | GetSubMenu(view) | 检查同一 Lua 脚本的注册与回调
P1 | UNKNOWN | TXT-FONT-AUTO | 自适应宽度文本字号翻倍，读取边界 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-BLUR | 输入 22，直接点另一图层 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-ESC | 把字号改成 28，按 Esc，重选并读回 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-FRAC | 输入 12.5 后提交 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-GEAR | 绑定 gearFontSize 后切换页面修改，检查另一页 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-LIMIT | 输入 513 比较面板与 Lua 写入 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-MIX | 多选字号 14 和 24 的文本，记录混合值 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-MULTI | 多选两个文本并提交字号 18，检查两个对象 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-NEG | 输入 -3 后提交 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-PRESET | 打开字号下拉，逐项抄录并选末项 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-PUBLISH | 发布字号 18 的组件，在同一 SDK 读取字号 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-REOPEN | 保存字号 18，官方重开并重新选择文本 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-RETURN | 输入 19，按 Enter 后切换选区 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-UNDO | 字号 14→18 后撤销一次再重做 | 控件存在；本条交互尚无双方同条件证据
P1 | UNKNOWN | TXT-FONT-ZERO | 输入 0 后提交 | 控件存在；本条交互尚无双方同条件证据
P2 | MISSING | CTL-ADD | FController:AddPageAt | 声明兼容性；不据此推断可视化入口
P2 | MISSING | CTL-SWAP | FController:SwapPage | 声明兼容性；不据此推断可视化入口
P2 | DIFFERENT | DOC-ADDCTL | View.Document:AddController | 声明兼容性；不据此推断可视化入口
P2 | MISSING | DOC-CLOSE | View.DocumentView:CloseDocument | 声明兼容性；不据此推断可视化入口
P2 | PARTIAL | DOC-COPY | View.Document:CopySelection | 声明兼容性；不据此推断可视化入口
P2 | MISSING | DOC-MOVE | View.Document:MoveSelection | 声明兼容性；不据此推断可视化入口
P2 | MISSING | DOC-MULTI | View.Document:SetSelection | 声明兼容性；不据此推断可视化入口
P2 | PARTIAL | DOC-OPEN | View.DocumentView:OpenDocument | 声明兼容性；不据此推断可视化入口
P2 | DIFFERENT | DOC-PASTE | View.Document:Paste | 声明兼容性；不据此推断可视化入口
P2 | PARTIAL | DOC-REMOVE | View.Document:RemoveObject | 声明兼容性；不据此推断可视化入口
P2 | MISSING | DOC-SAVE | View.Document:Save | 声明兼容性；不据此推断可视化入口
P2 | MISSING | DOC-SAVEALL | View.DocumentView:SaveAllDocuments | 声明兼容性；不据此推断可视化入口
P2 | PARTIAL | DOC-SWITCH | View.Document:SwitchPage | 声明兼容性；不据此推断可视化入口
P2 | MISSING | DOC-UNSELECT | View.Document:UnselectAll | 声明兼容性；不据此推断可视化入口
P2 | MISSING | OBJ-ADD | FComponent:AddChild | 声明兼容性；不据此推断可视化入口
P2 | MISSING | OBJ-DELETE | FComponent:RemoveChildren | 声明兼容性；不据此推断可视化入口
P2 | MISSING | OBJ-INSERT | FComponent:AddChildAt | 声明兼容性；不据此推断可视化入口
P2 | MISSING | OBJ-PATH | FComponent:GetChildByPath | 声明兼容性；不据此推断可视化入口
P2 | PARTIAL | OBJ-SET | FObject:SetProperty | 声明兼容性；不据此推断可视化入口
P2 | DIFFERENT | OBJ-SIZE | FObject:SetSize | 声明兼容性；不据此推断可视化入口
