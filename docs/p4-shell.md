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

P4.0 已接：

- `validate` / `info` → 现有 HTTP API；
- `toolbar.save/saveAll/publish/test/import/newPackage` → 命令事件（目前 stub，等 P4.2 接真实编辑/发布）；
- Toolbar 坐标热点（来自 `Toolbar.xml`，MainView y=23）；
- Ctrl+S / F9 / F5 快捷键。

MenuBar 仍是官方 `list`，运行时 item 需要 P4.1 的 List/事件层；当前只保证壳的视觉与总线骨架。

## 4. 还缺什么（P4.1/P4.2）

- Runtime UI：Tree/List/ScrollPane、Popup/Window/Dialog、TextInput、焦点/键盘、Drag/Drop、Tooltip；
- 官方 MenuBar/Toolbar 的真实按钮事件与状态（不只是坐标热点）；
- 编辑器逻辑：包/组件/项目设置、导入、发布、撤销、窗口管理；
- 命令总线从 stub 切到真实 `POST /api/commands` / publish；
- AI 面板与 MCP 复用同一命令层。

P4.0 的“闭环”是**官方壳 + 可观测命令总线 + 像素对照**；功能闭环在后续阶段补齐。
