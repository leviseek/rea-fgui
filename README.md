# rea —— FairyGUI 编辑器内核重写（Rust + Vue 3）

> 目标不是"再写一个编辑器"，而是把 FGUI 的编辑能力做成**可编程、AI 可驱动**的内核：
> 一个 Rust 内核（文档模型 / 编解码 / 校验 / 发布 / MCP），两个外壳（CLI 与 Vue 3 界面）。

## 现状

**P0（技术证伪）已通过**，详见 [docs/p0-report.md](docs/p0-report.md)、背景与选型见
[docs/fgui-editor-rewrite-assessment.md](docs/fgui-editor-rewrite-assessment.md)。

| 指标 | 结果 |
| --- | --- |
| 语料 | 590 个 XML / 4 个真实工程 / 1.26 MB |
| 解析 → 原样写回 | **590/590 字节一致** |
| 规范化输出 → 再解析 | **590/590 语义一致** |
| 全量解析耗时 | **6.9 ms**（12,953 元素 / 57,538 属性） |
| 官方 Lua 插件 | **HelloWorld 零改动跑通**（菜单注册 → 点击 → onDestroy 清理） |

## 结构

```
crates/
  fgui-xml/        FGUI 工程 XML 的保真解析 / 原样写回 / 规范化输出
    src/lib.rs
    src/bin/roundtrip.rs   语料级回归工具（字节 + 语义双重校验）
  plugin-host/     最小 FGUI 插件宿主（mlua）：证明 Lua 插件可兼容
scripts/
  oracle_check.py  与 Python ElementTree 交叉验证语义树
docs/              评估报告与 P0 结论
```

## 快速开始

```bash
# 1) 语料回归：字节一致 + 规范化语义一致
cargo run --release --bin roundtrip -- \
  --root "D:/git-clone/FairyGUI-Editor/ui/assets" \
  --root "D:/git-clone/future_lab/fgui_lab/assets" \
  --dump p0-roundtrip.json

# 2) 跨实现交叉验证（Rust ↔ Python ElementTree）
python scripts/oracle_check.py p0-roundtrip.json

# 3) 官方 Lua 插件零改动运行
cargo run --release --bin plugin-host -- \
  "D:/git-clone/FairyGUI-Editor/plugin/HelloWorld/main.lua" test
```

## 设计约束（P0 结论沉淀）

1. **XML 编解码必须自己实现**：FGUI 会在属性值里写裸换行，符合 XML 规范的解析器（浏览器 `DOMParser`、ElementTree）会把它们规整成空格，直接破坏 `tooltips` / `text`。590 个文件里 6 个踩坑。
2. **文档模型只有一份**，在 Rust；Vue 只能消费命令与补丁，不能自己解析 XML。
3. **语义比较忽略"自闭合风格"和"转义写法"**，只比较解码后的值与结构。
4. 规范化写盘的字节差异来自缩进（2/4 空格）与行尾（CRLF/LF），属可接受差异，不作为验收条件。

## 下一步（P1）

- `rmcp` 起 MCP server：读结构 / 查引用 / 改属性 / 批量操作 / 截图；
- 用 agent 全程无 GUI 完成 3 个真实改造任务，作为 P1 验收。
