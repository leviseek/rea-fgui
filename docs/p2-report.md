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

**P2 通过。** Rust 内核 → JSON → Vue 外壳 → 写回盘，整条链路验证完毕：
界面层不解析 XML、不拼文件，只发命令；事务、校验、回滚全在 Rust 侧。
下一步 P3 的重点从"能不能画"变成"画得对不对"（像素回归）。
