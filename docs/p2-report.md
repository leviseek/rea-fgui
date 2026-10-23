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

## 四、未做（P3）

- 画布渲染（当前只有结构/属性，没有视觉预览）——需要 PixiJS + FGUI 显示对象模型；
- 编辑能力（前端尚不写文件，写操作只在 MCP/CLI 侧）；
- 图片预览（可以从 `fileName` 直接出缩略图，成本很低，优先做）；
- 多工程标签、搜索、引用面板。

## 五、结论

**P2 通过。** Rust 内核 → JSON → Vue 外壳的链路是通的，界面层零业务逻辑（纯渲染），
这为 P3 的画布和编辑打好了结构基础。
