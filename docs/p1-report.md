# P1 报告：MCP 先行（2026-10-23）

> 目标：让 agent **全程无 GUI** 完成"读工程 → 查引用 → 改属性 → 批量改 → 校验"的闭环。

## 一、实现

| 组件 | 说明 |
| --- | --- |
| `crates/fgui-model` | 工程模型：包/资源索引、组件读写、引用反查、校验、事务化编辑（含回滚） |
| `crates/fgui-mcp` | rmcp 3.7 的 stdio MCP server，7 个工具 |
| `scripts/mcp_smoke.py` | 端到端验收客户端（JSON-RPC over stdio） |

### 工具面

| 工具 | 作用 |
| --- | --- |
| `fgui_open` | 工程概览：包、资源统计、校验错误数 |
| `fgui_list_resources` | 资源清单（按包/类型过滤，含文件是否存在） |
| `fgui_read` | 组件结构（元素 id/name/kind/全属性/深度） |
| `fgui_find_refs` | 反查资源引用（`src` + `ui://`） |
| `fgui_validate` | 校验：缺失文件 / 未知 src / 坏 url / 重复 id / 解析失败 |
| `fgui_set` | 改单个元素属性（`dry_run` 只报告） |
| `fgui_bulk` | 跨包批量改，事务语义：引入新错误整批回滚 |

### 写回策略

- 未修改属性按**原始字节**输出（`fgui-xml` 的 raw 保留），因此 diff 里只出现被改的属性；
- 写后自动全量校验，错误数增加即**整批回滚**并恢复原文件；
- `dry_run=true` 时零写盘（用文件 sha256 验证）。

## 二、验收结果（`fgui_lab` 副本，86 MB / 3 包 / 4.6 MB 资源）

```
[init]      server=rmcp v=3.7.0 protocol=2025-06-18
[tools]     7: fgui_bulk, fgui_find_refs, fgui_list_resources, fgui_open, fgui_read, fgui_set, fgui_validate
[open]      0.02s  packages=['Basic','Builder','Test']  errors=0
[resources] images=462
[read]      TestView.xml elements=1 in 0.01s
[refs]      Basic/background.png -> 4 refs
[validate]  baseline errors=0
[dry_run]   changes=1  file_unchanged=True
[set]       written=True changes=1 in 0.03s
[diff]      file_lines=20 changed_lines=1
[bulk]      files=2 changes=2 written=True
[rollback]  written=False rolled_back=True file_restored=True
[validate]  after errors=0
[done]      0.29s   PASS
```

关键指标：
- 单次读/写在**数十毫秒**量级，全流程 0.29 s；
- 改一个属性 → **20 行文件只变 1 行**（写回保真生效）；
- 坏引用被拦下并**回滚**，文件 sha256 恢复原值。

## 三、过程中修掉的两个真问题

1. **`ui://` 不能按固定 16 位切分**。包 id 是 8 位，但资源 id 是**变长**的（`xual0`、`gzca13`…）。
   最初按 `rest[..8] / rest[8..16]` 解析，导致 21 个误报（12 个 `bad_url` + 9 个 `unknown_url`）；
   改成"前 8 位包 id + 剩余全部资源 id"后，**校验错误从 21 降到 0**。
2. **事务需要基线**。工程本身可能已有历史错误，事务判定必须比较"编辑前后错误数变化"，而不是"是否为零"，否则老工程永远无法写入。

## 四、已知限制（P2/P3 处理）

- 只能改属性，不能增删元素/调整层级（`displayList` 结构编辑未实现）；
- 资源 id 分配（`next-id`）未接；
- 没有并发写保护（同一工程多 agent 同时写会互相覆盖）；
- 校验规则只覆盖引用与 id，不含"组件导出/命名规范"等业务规则（可复用 `fgui-agent` 的 `validate --strict`）。

## 五、结论

**P1 通过。** agent 已经可以在没有编辑器、没有 GUI 的情况下完成真实的工程读取、引用分析与受控写入，
并且写入是**最小 diff + 可回滚**的。下一步 P2：Vue 只读视图（消费同一批命令/补丁），
或先补 P2.5 的结构编辑（增删元素、层级、id 分配）。
