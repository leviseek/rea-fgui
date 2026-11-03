# P4.0 官方 MainView 壳

> 目标：先把官方编辑器 UI 的**外壳**跑起来，形成“官方 UI → 命令总线 → Rust Kernel”的闭环，
> 再逐层补齐 runtime UI 与编辑器功能；不是把 287 张设计图拼成静态海报。

## 1. 入口

`apps/viewer/src/main.ts` 按 `?shell=official` 切换到 `apps/viewer/src/Shell.vue`：

```text
/?shell=official&project=D:/ai-work/fgui-agent/FairyGUI-Editor/ui&package=Builder&component=MainView.xml
```

Shell 不显示当前 Vue 侧栏，只渲染官方 `Builder/MainView`（1200×800），并强制
`scale=1&runtime=1&bg=383838`；官方 UI 的 `menu/start` 控制器、toolbar、StartScene、
DocContainer 等按设计态/运行时页渲染。

## 2. P4.0 验收

`node scripts/shell_smoke.mjs`：

- 画布 **1200×800**；
- 与官方运行时 MainView 参考图 `refs/runtime/ref/Builder__MainView.png`：
  **82px / 0.0085%**（过 0.5%）；
- `window.__reaShell.dispatch('validate')` 可用；
- 模拟点击 Toolbar 保存按钮（坐标 316,35）落到 **`toolbar.save`**；
- 冒烟输出 `ready/last/hit/diffPixels/ratio`。

## 3. 命令总线

`window.__reaShell` 暴露：

```text
dispatch(name, payload?)   // validate / info / open / save / saveAll / publish / test / toolbar.*
lastCommand
lastHit
hits
```

已接：

- `validate` / `info` → 现有 HTTP API；
- `toolbar.save/saveAll/publish/test/import/newPackage/...` → 命令事件（目前 stub，等 P4.2 接真实编辑/发布）；
- **P4.1 nested UI hit**：Stage 的 `hit` 事件给出 `raw`（如 FlatIconButton 的 icon）
  和最近的 `depth=1` 组件 `owner`（如 `tbSave`）；Shell 按 `owner.name` 映射命令，
  **不再使用坐标硬编码热点**；
- Ctrl+S / F9 / F5 快捷键。

`node scripts/shell_smoke.mjs` 当前断言：点击保存 → `owner=tbSave`、`raw=icon`、
命令 `toolbar.save`。

MenuBar 仍是官方 `list`，运行时 item 需要 P4.1 的 List/事件层；当前只保证壳的视觉与总线骨架。

## 4. P4.2 MenuBar runtime list

- `MenuBar` 的 `list` 由 Shell 在 Stage ready 后注入官方顶层菜单名：
  `File / Edit / View / Help`（来源：编辑器 `StreamingAssets/Locales/en/strings2.xml`）；
- 菜单项通过 Stage 的 list runtime 实例化 `Basic/MenuBarItem`，实测 4 项出现在 y=1、
  x=10/59/108/160；
- 点击 File 命中 `title` → `menu.file`，`__reaShell.lastMenu` 记录 label/command；
- 命令目前只进总线（PopupMenu 展开留给 P4.3）。

加上菜单后，MainView 与 TestView 官方运行时参考图差异为 **608px / 0.063%**
（TestView 不填充编辑器菜单，真实编辑器有菜单；仍远低于 0.5%）。

## 5. P4.3 PopupMenu

- 点击 MenuBar `File` 打开官方 `Basic/PopupMenu.xml`（200×60）的第二个 take：
  Shell 用独立 `Stage`（`:transparent="true"`）渲染 popup，并注入
  `New Project / Open Project... / Save`；
- 点击第一项命中 `Basic/PopupMenuItem.xml` 的 title，按 y 行映射到
  `menu.file.newProject`，随后关闭 popup；
- Stage 新增 `transparent` prop：popup 不铺背景，主 MainView 仍 #383838；
- 验证：`node scripts/shell_smoke.mjs` 现在断言
  `menu.file` → popup 打开 → `menu.file.newProject` → popup 关闭 → `toolbar.save`；
- MainView 主截图仍是 **608px / 0.063%**（TestView ref 不含菜单/popup）。

## 6. 还缺什么（P4.1/P4.2）

- Runtime UI：Tree/List/ScrollPane、Popup/Window/Dialog、TextInput、焦点/键盘、Drag/Drop、Tooltip；
- 官方 MenuBar/Toolbar 的真实按钮事件与状态（不只是坐标热点）；
- 编辑器逻辑：包/组件/项目设置、导入、发布、撤销、窗口管理；
- 命令总线从 stub 切到真实 `POST /api/commands` / publish；
- AI 面板与 MCP 复用同一命令层。

P4.0/P4.3 的“闭环”是**官方壳 + 可观测命令总线 + 像素对照**；功能闭环在后续阶段补齐。
