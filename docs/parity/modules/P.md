# 分支、语言与发布

编号 | 旧项 | 操作 | 我方观察 | 差异或待查 | 状态 | 证据 官/原生 | 源码
--- | --- | --- | --- | --- | --- | --- | ---
CMD-420 | P01 | 创建分支 | 43 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:764
CMD-423 | P01 | 分支 | 43 个静态菜单标题中没有已审核的映射 | 需核对工具栏、右键、快捷键、动态菜单及其触发条件 | UNKNOWN | E1/E1 | apps/gpui-viewer/src/desktop/official.rs:764
CMD-183 | P03 | 字符串导入和导出 | 文件 → 多语言 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:764
CMD-41 | P04 | 发布设置 | 文件 → 发布设置 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:764
CMD-28 | P05 | 发布 | 文件 → 发布当前包 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:764
CMD-208 | P05 | 仅发布定义包 | 文件 → 仅发布定义 | 仅定位触发路径，需比对对象状态与副作用 | UNKNOWN | E1/E2 | apps/gpui-viewer/src/desktop/official.rs:764
FLOW-P01-01 | P01 | 切换分支后检查未覆盖资源回退 | 文件 → 工程分支 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:119
FLOW-P01-02 | P01 | 修改主干只读对象验证写保护 | 文件 → 工程分支 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:119
FLOW-P02-01 | P02 | 合并分支中同一字段的冲突 | 工程分支 → 对照主干文件 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:120
FLOW-P02-02 | P02 | 合并前改动磁盘检查拒绝陈旧结果 | 原生分支回归复核两端文件，正式工程合并待验 | 原生相邻行为有证据，需按该步骤单独对照 | UNKNOWN | E0/E2 | apps/gpui-viewer/src/workspace/tests.rs:1151
FLOW-P03-01 | P03 | 导出语言表后换行文本回导 | 文件 → 多语言 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:121
FLOW-P03-02 | P03 | 切换缺少译文的语言检查回退 | 文件 → 多语言 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:121
FLOW-P04-01 | P04 | 不同工程类型切换图集旋转开关 | 文件 → 发布设置 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:122
FLOW-P04-02 | P04 | 设置代码输出目录错误路径 | 文件 → 发布设置 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:122
FLOW-P05-01 | P05 | Unity 发布时比较定义字节 | 文件菜单；顶栏当前包定义 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:123
FLOW-P05-02 | P05 | CocosCreator 发布旋转图集比较 RGBA | 文件菜单；顶栏当前包定义 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:123
FLOW-P05-03 | P05 | 仅发布定义时核对旧图集时间戳 | 文件菜单；顶栏当前包定义 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:123
FLOW-P06-01 | P06 | 合并分支发布核对覆盖优先级 | 分支窗口 → 发布 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:124
FLOW-P06-02 | P06 | 独立分支发布检查主干引用 | 分支窗口 → 发布 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:124
FLOW-P07-01 | P07 | 启用代码生成并核对输出文件与类名 | 现有原生发布流程不生成代码；见旧 P07 与发布说明 | 生成代码目录、类名、清理规则均需目标工程对照 | MISSING | E1/E2 | docs/gpui-editor-parity.md:125
FLOW-P07-02 | P07 | 修改组件名后检查旧代码处理策略 | 原生发布流程 | 旧表仅作检索线索，待双端复验 | UNKNOWN | E0/E1 | docs/gpui-editor-parity.md:125
