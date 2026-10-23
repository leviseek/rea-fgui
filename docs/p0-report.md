# P0 报告：内核证伪（2026-10-23）

> 目的：在投入界面之前，先证明三件最容易翻车的事——**能不能无损读写 FGUI 工程**、
> **官方 Lua 插件能不能复用**、**语义解析能不能和独立实现对上**。

## 一、语料

| 工程 | 来源 | XML 数 |
| --- | --- | --- |
| 官方编辑器 UI 工程 | `D:/git-clone/FairyGUI-Editor/ui/assets` | 289 |
| fgui_lab（3 包，含 en/繁体分支） | `D:/git-clone/future_lab/fgui_lab/assets` | 294 |
| FGUIProject | `D:/projects/fgui/FGUIProject/assets` | 5 |
| qphall | `D:/hall/fgui/assets` | 2 |
| **合计** | | **590 个 / 1,255,164 字节** |

规模：**12,953 个元素、57,538 个属性、最大嵌套 5 层**。

## 二、结果

| 验收项 | 结果 | 说明 |
| --- | --- | --- |
| 解析 → 原样写回（字节） | **590/590** | 保留 BOM、声明、属性原文、引号、自闭合、行尾、文件尾部换行 |
| 规范化输出 → 再解析（语义） | **590/590** | 忽略缩进/行尾/自闭合/转义写法 |
| 规范化输出与原文逐字节相同 | 534/590 | 差异仅来自 4 空格缩进与 LF/CRLF，不作验收条件 |
| 全量解析耗时 | **6.9 ms**（release） | 平均 12 µs/文件 |
| 官方 Lua 插件 | **零改动跑通** | `plugin/HelloWorld/main.lua`：注册菜单 → 模拟点击 → 输出 `Hello world` → `onDestroy` 后条目为 0 |

## 三、关键发现（会影响架构）

### 1. FGUI 的 XML 不是"规范 XML"

`Builder/Toolbar.xml` 的 `tooltips` 属性里有**裸换行**（LF/CRLF）和 `&apos;`。
按 XML 规范，属性值中的换行必须被规整为空格——**所有合范解析器都这么做**：

```
原始（Rust 保真解析）： "放大Ctrl+'+'\n缩小Ctrl+'-'\n…"     73 字符
ElementTree（合范）  ： "放大Ctrl+'+' 缩小Ctrl+'-' …"       53 字符
```

590 个文件里 **6 个**受影响（`DocumentView.xml`、`Toolbar.xml`、`RegisterNoticeDialog.xml` ×2 份工程）。

**结论**：浏览器 `DOMParser`/前端 XML 库不能碰 FGUI 文件，编解码必须留在 Rust 内核，
并保留"原文 + 解码值"双份。这条直接否掉了"Vue 直接读 XML"的偷懒方案。

### 2. 跨实现一致性：584/590

用 Python `ElementTree` 独立解析同一批文件，与 Rust 的语义树逐节点比对：

- **584/590 完全一致**；
- 6 个不一致 **全部**是上面那条规范差异，属于"Rust 是对的、合范解析器丢信息"。

这证明 Rust 侧的解码（实体、结构、属性顺序）没有自说自话。

### 3. Lua 插件兼容是可行的

`mlua` 0.12（Lua 5.4，vendored）+ 约 120 行宿主胶水，就吃下了官方插件格式：
`package.json` 声明入口 → 加载 `main.lua` → 提供 `App.menu` / `fprint` → 点击回调 → `onDestroy`。

注意点：xLua 的 `obj:Method(...)` 会把对象自身作为第一个参数传入，宿主签名要按 `(self, ...)` 写。

## 四、未覆盖（P1 起）

- 发布二进制格式（`Package1_fui.bytes`）的读写与 byte 对齐；
- 文本排版/图集/动效的渲染一致性（需要 webview 基线）；
- 大工程（>1000 组件）的内存与时延；
- 插件的完整 API 面（813 个 Lua 桩，P0 只实现 3 个）。

## 五、结论

**P0 通过，可以进入 P1（MCP 先行）。**
最危险的假设"FGUI 工程文件能被无损解析回写"已被 590 个真实文件证伪为真；
最容易被低估的"Lua 插件生态"也被证明可复用。
