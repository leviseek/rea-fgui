# P2 报告：Vue 只读视图（2026-10-23）

> 目标：把内核能力变成"看得见"的界面，验证 Vue 3 外壳能直接消费 Rust 的 JSON 契约。

## 一、新增

| 组件 | 说明 |
| --- | --- |
| `crates/fgui-http` | axum 只读 HTTP API（CORS 开放）+ 静态站点托管，单二进制 |
| `apps/viewer` | Vite 8 + Vue 3.5 单页应用（约 200 行，无路由、无状态库） |
| `Project::{info,resources,validate}_json` | MCP 与 HTTP 共用同一份 JSON 契约（避免两套口径） |

### 端点

```
GET /api/info?project=...
GET /api/resources?project=...&package=...&kind=...
GET /api/component?project=...&package=...&component=...
GET /api/validate?project=...
```

### 界面

三栏：**包/组件**（可过滤）· **元素树**（缩进 + 类型 + id）· **属性表**（含控制器、校验问题）。
打开工程后自动选中首个包的第一个组件，状态栏显示包数/资源数/元素数/校验结果。

## 二、验证

```
pnpm install            # 5 个包，秒级
pnpm build              # 69.98 kB JS / 27.51 kB gzip，94 ms
fgui-http --port 7879 --static apps/viewer/dist
Chrome --headless --dump-dom  → DOM 里出现 Basic/Builder/Test、165/581/8 资源
Chrome --headless --screenshot → 三栏渲染正常，状态栏「包 3 · 资源 754 · 元素 5 · 校验通过」
```

（截图见提交说明，实际为 `Basic/ScrollBar_VT.xml` 的 5 个元素 + `n6` 的 7 个属性。）

## 三、技术选择

- **不引入状态库**：单页、单向数据流，`ref` + 计算属性足够；等有画布交互再上 Pinia。
- **不做假数据层**：前端只认 HTTP JSON，不解析 XML——延续 P0 的结论（浏览器解析 FGUI XML 会丢换行）。
- **静态托管内置**：`fgui-http --static` 让"一个二进制 = 一个可用产品"，也方便将来 Tauri 打包。
- **CORS 全开**：仅监听 127.0.0.1，给 Vite dev server 用；后续加写入接口时需收紧。

## 四、追加：画布预览 + 界面内写入

### 画布（Canvas2D，非 PixiJS）

`apps/viewer/src/Stage.vue`：
- 按组件 `size` 自适应缩放（最大 300px 高、不放大超过 100%），棋盘底；
- `image`：经 `/api/asset` 取原始 PNG，支持 `scale="9grid"`（按 `scale9grid` 做九宫格切片）；
- `text`：字号/颜色/对齐/垂直对齐（`#AARRGGBB` 转 rgba）；
- `graph`：rect / ellipse，填充 + 描边；
- `component` / `loader` / `list` 等：虚线占位 + `title`；
- `visible="false"` 跳过，`alpha` / `rotation` 生效。

`GET /api/asset` 带**目录穿越防护**（canonicalize 后必须落在工程根内），实测
`id=../../../../Windows/win.ini` → 400。

### 界面内写入

`POST /api/set` → `Project::apply`（同一套事务/校验/回滚）。
属性面板变成输入框，改动后出「保存 / 撤销」，保存成功后自动重载组件与校验结果。

### 验收（CDP 驱动无头 Chrome，真实点击）

`scripts/ui_smoke.mjs`（Node 内置 WebSocket 讲 CDP）：

```json
{
  "ok": true,
  "step": "done",
  "oldValue": "P1-1792762489",
  "newValue": "UI-已保存-1792762833598",
  "notice": "已写入 1 个属性",
  "status": "包 3 资源 754 元素 10 校验通过"
}
```

文件 sha256 变化，`Button.xml` 内出现 `text="UI-已保存-…"` —— **界面点保存真的写到盘上了**。

## 五、未做（P3）

- 像素级渲染对齐：文本度量、图集取整、滤镜/遮罩仍未验证（当前是"结构预览"不是"像素复刻"）；
- 动效/控制器切换的预览（只画第 0 页）；
- 结构编辑（增删/移动）尚未接进界面（API 已有 `fgui_struct`，缺 UI）；
- 缩略图列表、引用面板、多工程标签。

## 六、结论

Rust 内核 → JSON → Vue 外壳 → 写回盘，整条链路验证完毕：
界面层不解析 XML、不拼文件，只发命令；事务、校验、回滚全在 Rust 侧。
下一步 P3 的重点从"能不能画"变成"画得对不对"（像素回归）。

### 6.1 P2 标记修正（2026-10-27）

**原结论「P2 通过」撤回：按评估文档（`fgui-editor-rewrite-assessment.md` §6）原口径，
P2 未完成；本报告的交付物是 P2 的前置切片，P2 的准确状态是「未开始（切片已验证）」。**

口径对照——原口径四件套的实际落地情况：

| 原口径要求 | 实际 |
| --- | --- |
| 拖拽/对齐/吸附/九宫格/尺寸/文本编辑 | 未做（viewer 无任何指针交互代码，Stage.vue 纯渲染） |
| 命令栈 Undo/Redo | 未做（现有「撤销」= 属性输入框回填旧值，仅单步） |
| XML 回写 + 校验必过、git 友好 diff | 已做（事务/回滚/1 行 diff，CDP 实测） |
| 验收标准：5 个真实界面全流程改造 + 官方编辑器打开无报错 | 从未执行 |

原由：当时把验收对象换成了「Vue 外壳能消费 Rust JSON 契约并写回」——这条成立且证据在上文，
但它只是 P2 的第一环。项目随后换轨为「AI 可驱动内核」：编辑语义由 MCP 8 工具（含
`fgui_struct` 增删/移动/克隆）在 agent 侧全覆盖，人用交互面降级为「看得见 + 单属性改」，
硬骨头时间全部流入 P3 的两把尺子（像素对照、发布 byte 对齐），P2 交互层就此搁置。

**不阻塞 P3**，依据：

1. **像素线**依赖 `Stage.vue` 渲染语义与抓图/对照工具链（官方编辑器进程内抓图 + imgdiff），
   与编辑交互零耦合——287 全工程 100% 的结论不需要 P2 任何东西背书；
2. **发布线**（`fgui-publish`）输入是工程 XML，不经过 viewer；且 Basic/Builder 整包从 XML
   逐字节复原，反向证明了内核模型写入的正确性——恰好回填了 P2 原验收想要的「端到端可信度」
   的大部分；
3. P3 剩余项中唯一沾 UI 的是「控制器分页/动效预览」，那是**查看态**交互（切页按钮），
   按需补即可，不等于编辑交互层。

真实连带欠账在别处：**P4（人用编辑生态）**依赖 P2 补全；「编辑后重发布」的融合路径
（人改 XML → 重新发布仍逐字节一致）当前未验证——这两条都不在 P3 的尺子上，但建议排期时
显式记账，避免再次被「已通过」字样掩盖。

**处置决议（2026-10-27 主人拍板）**：P2 交互层维持搁置、不预排期，**出现真实阻塞时再逐步重启**。
触发口径：

1. P4（人用编辑 / 插件生态）正式开工时——按「画布可选 → 拖拽/吸附 → 命令栈 → fgui_struct UI」
   的顺序逐步开，每一步独立可交付，不必一次做全；
2. P3 某验收项被证明确需**编辑交互**时（2026-10-27 复核：不存在——像素线与发布线零耦合，
   控制器分页预览只需查看态切换）；
3. 「编辑后重发布」融合回归若要先跑，用 MCP 侧 `fgui_set`/`fgui_struct` 合成即可，
   同样不依赖 P2。


### 6.3 五界面验收（2026-10-29）

原口径「5 个真实界面全流程改造 + 官方编辑器打开无报错」已完成：`scripts/p2_5ui_accept.mjs`
在 `fgui_lab` 副本上对 Button / ComboBox / WindowFrame / MainView / StartScene 各做一组
选择 → resize/移动/文本/新增/克隆/删除/撤销 → 写回；5 个文件 diff 均 ≤2 行级；
`/api/validate` **0 error**；官方编辑器重开改后工程 **5/5 张 stable**、像素 5/5 过 0.5%
（0.000% / 0.000% / 0.000% / 0.014% / 0.059%）。证据、表格与复现命令见
[docs/p2.md](p2.md)「五界面全流程验收」。

### 6.2 首段落地（2026-10-28）

P2 交互层的第一段已经接上 S2 命令层与 S4 场景快照：画布点选 → 根级拖拽 →
`POST /api/commands` 写回 → 客户端逆命令栈 Undo/Redo。属性面板「保存」也改走命令层，
因此属性编辑同样进撤销栈。验收 `scripts/p2_smoke.mjs`（CDP 合成 PointerEvent）：
`drag ok: n4 0,1 -> 20,11` / `undo ok` / `redo ok`；另加 `scripts/p2_snap_smoke.mjs`
验证吸附（B 拖到 12 吸到 A 左缘 10）与 Alt 关闭吸附（拖到 13 不吸）；
        `scripts/p2_multi_smoke.mjs` 验证多选/框选（A+B 一起拖、一次撤销一起回、框选 3 个）；
        `scripts/p2_resize_smoke.mjs` 验证 8 向 resize（右下/左上/Shift 等比）；
        `scripts/p2_struct_smoke.mjs` 验证删除/克隆/上移与撤销逐字节还原（含带 `<item>` 的 list）；
        `scripts/p2_add_smoke.mjs` 验证新增文本/图形、插入位置与撤销逐字节还原。

仍未做（原口径）：嵌套拖拽（建议改成进入子组件）、资源型元素新增、5 界面全流程验收 ——
**2026-10-29 补齐**：进入子组件（§5.15）、资源型新增（§5.16）、五界面验收（§6.3）。
选中框画在独立 overlay canvas 上，`?flat=1` 抓图与 287 像素基准不受影响（Basic/Button 0 diff）。
