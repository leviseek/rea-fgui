# 来源与证据定位

证据 | 覆盖范围 | 限制
--- | --- | ---
[双语文案](data/strings.jsonl) | Locales/{en,zh-CN}/strings2.xml，按 name 合并 | 命令、提示、历史文案混合
[组件](windows.md) | ui/assets/*/package.xml 的 resources/component | 包括 Test 和基础零件
[节点](data/nodes.jsonl) | 组件 displayList 的直接子项；按 uid + node 定位 | 结构节点、图层和控件混合
[官方插件声明](data/plugin-api.jsonl) | plugin/LuaAPI/CS_FairyEditor_*.lua，保留成员和行号 | 签名存在不保证运行时可达
[快捷键实录](evidence/official.tsv) | 官方 6.1.4 App.hotkeyManager.functions 和 GetSubMenu | 只确认登记及查询，不等于键盘回放
[原生实现线索](data/native-menu.jsonl) | desktop/official.rs 菜单标题 | 未含动态插件项与右键
[原生按键线索](data/shortcut-sites.jsonl) | 含快捷键字符串的源行 | 不是完整键位集合
[逐组件对照](sweep.md) | 隔离工程双端 Lua 同步读取 | 未覆盖稳定后、交互编辑和发布
[动效严格回归](evidence/strict.md) | 既有 TestView 参考采样 | 新一轮时钟待采集
