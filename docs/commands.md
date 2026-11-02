# 命令层：统一写入口 / 逆命令 / 编辑日志（S2）

> 落地：2026-10-28 · 代码：`crates/fgui-model/src/{commands,journal,lock}.rs` ·
> HTTP：`POST /api/commands`、`POST /api/undo`、`POST /api/publish`

## 为什么要有这一层

P1 的写入口是两条独立路径（`fgui_set` 单属性、`fgui_struct` 结构编辑），各自事务化，
但没有共同的锁、没有逆操作、没有账。P2 的拖拽/多选/文本编辑需要三件事：

1. **一次操作 = 一条命令**：写完能拿到「怎么撤回去」；
2. **写者互斥**：viewer、MCP、导入、撤销不能互相覆盖；
3. **有账可查**：谁在什么时候改了哪几个文件，崩溃后能定位。

## 命令

```jsonc
// 属性
{"type":"set","package":"Basic","component":"Button.xml","element":"n5_f37u",
 "attrs":{"xy":"10,20"},"remove":[]}

// 结构
{"type":"struct","op":"add","package":"Basic","component":"Button.xml",
 "kind":"text","name":"title","attrs":{"text":"确定"}}
{"type":"struct","op":"remove","element":"n5_f37u"}
{"type":"struct","op":"move","element":"n5_f37u","index":0}
{"type":"struct","op":"clone","element":"n5_f37u","new_id":"n9_abcd"}
```

`restore` 是引擎内部逆操作（带被删元素的 `raw` 原文），正常调用不需要写它。

## 语义

- **一条命令 = 一次事务**：校验 → 落盘 → 复查，新增 error 就整条回滚（沿用 K1 的口径：
  比较「错误数变化」，不是「是否为零」）。
- **批次**：`commands: [c1, c2, ...]` 按顺序应用；`c2` 失败时用已产生的逆命令把 `c1` 也回滚，
  整批保持一致。批次开始前还会对涉及的文件做快照，逆命令回滚本身失败时由快照兜底。
- **原子写**：所有 XML 落盘走同目录临时文件 + fsync + rename；进程崩溃/磁盘写失败不会留下半写文件。
- **锁**：`apply` / `apply_struct` / 导入 / 撤销共用工程根 `.fgui-mcp.lock`，
  且**在读工程之前**就拿到——结构编辑以前只锁写盘那一步，两个写者会各自读到旧状态。
  持锁期间每 60 秒原子刷新时间戳；超过 10 分钟**没有刷新**才回收。Drop 只删自己
  nonce 的锁文件，不会误删后来者的锁。
- **返回值**：

```jsonc
{
  "dry_run": false, "applied": 1, "written": true, "rolled_back": false,
  "changes": [{"kind":"set_attr","file":"...","component":"Button.xml","element":"n5_f37u",
               "attr":"alpha","from":null,"to":"0.5"}],
  "issues": [],
  "inverse": [{"type":"set","package":"Basic","component":"Button.xml",
               "element":"n5_f37u","attrs":{},"remove":["alpha"]}],
  "files": {"assets/Basic/Button.xml": "97da7da1c25f36f1"},
  "journal_id": "18e271ebf86ec8cc"
}
```

`files` 是写入后每个文件的 FNV-1a 哈希（相对工程根）。客户端撤销/重做时把它原样放进
`/api/commands` 的 `expect` 字段；服务端先校验，工程被外部改过就返回 400，不覆盖别人的改动。

- **逆命令**（已按撤销顺序排好）：
  - `set`：改回旧值；原来没有该属性就 `remove`（同一个属性被改两次时按反序回放）；
  - `add` / `clone` → `remove` 新建的 id；
  - `move` → `move` 回原下标；
  - `remove` → `restore`：元素原文（含子节点、缩进、属性原始写法）+ 原下标，
    所以带 `<item>` 子节点的 list 也能逐字节还原。

## 编辑日志

- 位置：`REA_JOURNAL_DIR`，否则 `%USERPROFILE%/.rea/journal`，否则系统临时目录；
  每个工程一份 `project-<工程路径哈希>.jsonl`。**不进仓库、不写进 FGUI 工程**。
- 每条记录：命令、逆命令、写入后每个文件的 FNV-1a 哈希、时间。
- 撤销前先校验哈希：工程被别处改过 → 拒绝撤销（不覆盖别人的改动）。
- `dry_run` 不写日志。

## HTTP

```bash
curl -X POST http://127.0.0.1:7879/api/commands -H "Content-Type: application/json" -d '{
  "project":"C:/Temp/fgui-baseline2",
  "commands":[{"type":"set","package":"Basic","component":"Button.xml","element":"n5_f37u","attrs":{"alpha":"0.5"}}],
  "expect":{"assets/Basic/Button.xml":"<上一份 report.files 里的哈希>"}
}'

curl -X POST http://127.0.0.1:7879/api/undo -H "Content-Type: application/json" -d '{
  "project":"C:/Temp/fgui-baseline2"
}'
```

`/api/undo` 是 **toggle**：第一次撤销，第二次就是重做（返回的 `inverse` 是下一次的逆命令）。

发布（与 MCP `fgui_publish` 同一套 `fgui-publish` 逻辑）：

```bash
curl -X POST http://127.0.0.1:7879/api/publish -H "Content-Type: application/json" -d '{
  "project":"C:/Temp/fgui-baseline2",
  "package":"Basic"
}'
# => {"out":"...\ui_dist\Basic.bytes","bytes":52516,"from_scratch":true,...}
```

`out` 缺省为 `<project>/ui_dist/<package>.bytes`；显式 `out`/`atlas_png` 必须在工程目录内
（词法归一后校验，`..` 与绝对外路径都返回 400）。`baseline` 可选：给了且
`from_scratch=false` 时借用官方包的布局/rawData。

## 限制（P2 前要记住）

- 服务端只记「最近一次」的 toggle；**多步撤销/重做由调用方持有 inverse 栈**（P2 的命令栈），
  这是编辑器的常规做法，不要指望 `/api/undo` 连续回退 N 步。
- 逆命令回放是「按当前状态再改一次」，不是恢复文件快照；如果逆命令期间工程被外部改动，
  哈希校验会先拦下来。
- 结构化撤销依赖元素原文；`restore` 的 `raw` 字段只由引擎生成，手写属于未定义行为。