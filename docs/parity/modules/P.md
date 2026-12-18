# 分支、语言与发布

编号 | 旧项 | 操作 | 我方观察 | 差异或待查 | 状态 | 证据 官/原生 | 源码
--- | --- | --- | --- | --- | --- | --- | ---
CMD-420 | P01 | 创建分支 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-423 | P01 | 分支 | 51 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-183 | P03 | 字符串导入和导出 | 文件 → 多语言 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-41 | P04 | 发布设置 | 文件 → 发布设置 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-28 | P05 | 发布 | 文件 → 发布当前包 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
CMD-208 | P05 | 仅发布定义包 | 文件 → 仅发布定义 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:768
FLOW-P01-01 | P01 | 切换分支后检查未覆盖资源回退 | 文件 → 工程分支 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:121
FLOW-P01-02 | P01 | 修改主干只读对象验证写保护 | 文件 → 工程分支 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:121
FLOW-P02-01 | P02 | 合并分支中同一字段的冲突 | 工程分支 → 对照主干文件 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:122
FLOW-P02-02 | P02 | 合并前改动磁盘检查拒绝陈旧结果 | 原生分支回归复核两端文件，正式工程合并待验 | 原生相邻行为有证据，需按该步骤单独对照 | UNKNOWN | E0/E2 | apps/gpui-viewer/src/workspace/tests.rs:2379
FLOW-P03-01 | P03 | 导出语言表后换行文本回导 | 文件 → 多语言 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:123
FLOW-P03-02 | P03 | 切换缺少译文的语言检查回退 | 文件 → 多语言 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:123
FLOW-P04-01 | P04 | 不同工程类型切换图集旋转开关 | 文件 → 发布设置 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:124
FLOW-P04-02 | P04 | 设置代码输出目录错误路径 | 文件 → 发布设置 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:124
FLOW-P05-01 | P05 | Unity 发布时比较定义字节 | cb37f764f3eef09578bbca793664c3c859f0c9ed6156c4adcbd1cde3d4f39b65 | Basic_fui.bytes，52516 B，SHA-256 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
FLOW-P05-02 | P05 | CocosCreator 发布旋转图集比较 RGBA | 两份定义逐字节一致，8 张图集解码 RGBA 一致 | 非方形旋转切片 Basic 23、Builder 120；不含运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:2715
FLOW-P05-03 | P05 | 仅发布定义时核对旧图集时间戳 | 旧 PNG 时间戳和字节不变 | 仅检查上一次完整输出，目录策略另计 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
FLOW-P06-01 | P06 | 合并分支发布核对覆盖优先级 | dev 覆盖主干，merged.bytes 与图集 RGBA 一致 | 仅 dev 单分支同名覆盖；未验 SDK 取图 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/tests.rs:2793
FLOW-P06-02 | P06 | 独立分支发布检查主干引用 | 单、双分支定义逐字节一致，5 张图集 RGBA 一致 | 仅限仓库分支基准；未验证 SDK 加载 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:851
FLOW-P07-01 | P07 | 启用代码生成并核对输出文件与类名 | code/Basic 下 39 个组件类和 BasicBinder.cs | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
FLOW-P07-02 | P07 | 修改组件名后检查旧代码处理策略 | 固定更新移除旧类，Binder 指向新类 | 仅主干固定更新模式；XYInput → XYRenamed，旧类未经外部修改 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/incremental.rs:251
PUB-DESC-BYTES | P05 | 仅定义发布字节 | cb37f764f3eef09578bbca793664c3c859f0c9ed6156c4adcbd1cde3d4f39b65 | 仅定义模式也与完整定义相同 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-ATLAS-RGBA | P05 | 完整图集 RGBA 摘要 | e5a57fca4eaf6ef800e631ee0c82c69457ed88c41786ceb872a45c72841e02be | 1024×512，PNG 解码后逐通道 SHA-256 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-ATLAS-PNG | P05 | PNG 文件字节 | 138174 B | 仅文件编码不同，不推断像素损失 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-DESC-DIR | P05 | 仅定义发布目录策略 | 固定更新模式在原目录更新定义并保留图集 | 仅主干固定更新模式；默认仍每次新建 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/incremental.rs:251
PUB-CS-NS | P07 | 命名空间 | namespace Parity.Basic | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-CS-BASE | P07 | 扩展组件继承 | public partial class UI_XYInput : GLabel | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-CS-URL | P07 | 组件 URL | public const string URL = "ui://nk9ejx23wqe79a"; | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-CS-FACTORY | P07 | 组件创建工厂 | return (UI_XYInput)UIPackage.CreateObject("Basic", "XYInput"); | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-CS-CONTROLLER | P07 | 控制器索引 | m_xy = GetControllerAt(1); | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-CS-CHILD | P07 | 跳过匿名成员后保留子项索引 | m_holder = (GGraph)GetChildAt(2); | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-CS-BINDER | P07 | Binder 注册完整性 | 39 个注册与 39 个类逐名对应 | 逐类正文及注册集合；不含注册顺序、SDK 编译和运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-CS-DESC | P07 | 仅定义模式重生成代码 | 固定更新重新生成后跳过 40 个内容相同的文件，时间戳不变 | 有意跳过内容相同的代码，避免触发重新编译 | DIFFERENT | E4/E4 | apps/gpui-viewer/src/workspace/incremental.rs:251
PUB-CS-ORDER | P07 | Binder 注册顺序 | 按组件资源 ID 升序 | Basic 39 项，完整与仅定义均逐行一致；未验运行时 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-RENAME-URL | P07 | 改名后 URL | ui://nk9ejx23wqe79a | 仅 Basic 同包改名；不代表跨包移动 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-RENAME-HASH | P07 | 改名后定义 SHA-256 | c589a10d1db1661ff60eee64339c81d87f98ee071bdabc7f2937bf33d8bd1015 | 仅 Basic 同包改名；不代表跨包移动 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-BUILDER-CROSS | P07 | 跨包扩展类型 | ImagePropsPanel.m_color 为 GButton | 仅发布产物；179 项 Binder 注册顺序一致 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-BUILDER-SUFFIX | P07 | 控制器与子项重名 | m_scaleMode 和 m_scaleMode_2 | 仅发布产物；179 项 Binder 注册顺序一致 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-BUILDER-NAME | P07 | 按名字绑定 | GetChild("scaleMode") 保留原名 | 仅发布产物；179 项 Binder 注册顺序一致 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-BUILDER-ATLAS | P05 | 多图集像素 | 7 张图集尺寸和 RGBA 摘要一致 | 仅发布产物；179 项 Binder 注册顺序一致 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-SDK-COMPILE | P07 | 真实 Unity SDK 编译全部类 | 索引 220、按名称 180 文件编译通过 | 未进 Unity Editor 或 Player 实例化 | MATCH | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
PUB-SDK-RUNTIME | P07 | BindAll 后创建组件并逐成员回读 | 真实 SDK 注册已执行：索引 218、名称 179，四组 URL 和类型一致 | 缺 Unity 引擎宿主，尚未实例化或读回成员 | PARTIAL | E4/E4 | apps/gpui-viewer/src/workspace/catalog.rs:989
