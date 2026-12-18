# FairyGUI 6.1.4 与原生 GPUI：逐项调查

首轮基线 cbe4883 + 工作区每周活动面板；续查基线 a742238，含保存与 Unity 发布取证。2026-12-18 按 9a28c39 刷新原生源码、窗口测试和资源重开记录；本轮在 b10b8c8 上复验 P0 保存、标签及发布，历史官方样本沿用原基线。只审计编辑器，不计 Vue。原始项见 [历史映射](legacy.md)，每个旧 ID 至少拆出一条，不能据此推断范围穷尽。

**811 条调查项**：{'UNKNOWN': 687, 'MATCH': 46, 'DIFFERENT': 26, 'MISSING': 13, 'PARTIAL': 38, 'BACKEND_ONLY': 1}。包含 96 条待采样工作流步骤。官方已实测证据关联 125 条。未给出官方功能总量或替代率。68 个快捷键函数中 29 个已绑定。

模块 | 调查项 | 已给差异判断 | 仍需核对
--- | --- | --- | ---
[专用资源](modules/A.md) | 40 | 0 | 40
[画布与层级](modules/C.md) | 95 | 26 | 69
[工程与工作台、插件](modules/F.md) | 104 | 58 | 46
[属性、控制器和关系](modules/I.md) | 351 | 5 | 346
[资源管理](modules/L.md) | 42 | 7 | 35
[分支、语言与发布](modules/P.md) | 42 | 27 | 15
[时间轴](modules/T.md) | 75 | 1 | 74
[运行预览](modules/V.md) | 62 | 0 | 62


优先阅读 [前 30 项生产风险](top30.md) · [反查遗漏](coverage.md) · [关键差异与复验](progress.md) · [按生产影响排序](priorities.md) · [工作流](workflows.md) · [口径](methodology.md)。

[全工程同步回读](sweep.md) · [尺寸差异分类](geometry.md) · [源尺寸对照](inherited-size.md) · [分类型复验](size-cases.md) · [逐项判断](decisions.md) · [双端模型回读](paired.md) · [保存冲突和快捷键焦点](focus-save.md) · [官方命令映射](registry.md) · [命令候选](commands.md) · [快捷键实录](hotkeys.md) · [来源索引](sources.md) · [组件目录](windows.md) · [Builder 控件](controls.md) · [属性复核索引](field-summary.md) · [检查器矩阵](inspectors.md) · [插件声明对照](plugins.md) · [XML 键](xml.md)。

索引 | 条数 | 统计边界
--- | --- | ---
[windows](data/windows.jsonl) | 288 | 登记的组件，不是窗口总数
[nodes](data/nodes.jsonl) | 2687 | 全部直接子项，含 Basic 和 Test
[geometry](data/geometry.jsonl) | 411 | 坐标或宽高不同的已配对子项
[controls](data/controls.jsonl) | 1621 | Builder 非检查器的直接子节点
[properties](data/properties.jsonl) | 778 | 检查器区域直接子节点，含装饰
[xml](data/xml.jsonl) | 225 | 观察到的标签与属性组合
[strings](data/strings.jsonl) | 468 | 中英文字符串键并集
[api-types](data/api-types.jsonl) | 249 | FairyEditor 命名空间声明文件
[plugin-api](data/plugin-api.jsonl) | 2809 | 字段、方法及重载，按声明计
[legacy](data/legacy.jsonl) | 70 | 原清单行
[hotkeys](data/hotkeys.jsonl) | 68 | 官方快捷键管理器函数
[native-menu](data/native-menu.jsonl) | 50 | 原生菜单标题，含互斥标题
[shortcut-sites](data/shortcut-sites.jsonl) | 92 | 原生快捷键相关词法线索，不作分母
[features](data/features.jsonl) | 811 | 调查项，包括未确认假设


444 个命名控件候选中 444 个关联调查项。API 已明确标注状态 280 条，剩余 2529 条。两个数字都不是功能通过率。插件 API 表和调查项部分重叠，不可相加。
