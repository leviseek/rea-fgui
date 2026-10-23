# 交接说明（HANDOFF）

> 目的：把「用 Rust + Vue 3 重写 FairyGUI 编辑器」的进行中工作交给下一位 agent（DSH）。
> 本文件只讲**现状、结论、坑、下一步**；细节在各 `docs/*.md` 与本文件末尾的命令清单。

## 0. 一句话现状

内核（Rust）已能无损读写 FGUI 工程、能被 agent 通过 MCP 操作、能在浏览器里预览并**回写**；
「像素对齐官方渲染」的度量体系已经建好，当前差在**文字排版规则**（步 2）。

## 1. 仓库地图

```
crates/
  fgui-xml/        FGUI 工程 XML 保真解析 / 原样写回 / 规范化（P0）
  fgui-model/      工程模型：包/资源、组件、校验、引用、事务化编辑、结构编辑、gear 过滤、九宫格透传
  fgui-mcp/        rmcp stdio MCP server（8 个工具）
  fgui-http/       只读 API + 静态站点 + POST /api/set（给 Vue 用）
  fgui-publish/    发布包 *_fui.bytes 解析 + 与源工程对照（publish-check）
  fgui-imgdiff/    PNG 像素对照（--bg / --grid 热力图）
  plugin-host/     mlua 插件宿主（证明官方 Lua 插件可复用）
apps/viewer/       Vite 8 + Vue 3.5：包/组件/元素/属性/画布/写入
tools/editor-capture/  官方编辑器抓图插件（Lua）
scripts/           基线、抓图、对照、Probe 工具
docs/              P0~P3 报告（先读 p3-baseline-report.md）
refs/official/     官方渲染黄金截图（含 Probe__S* 文字度量夹具）
```

## 2. 已验收的结果

| 阶段 | 结论 | 证据 |
| --- | --- | --- |
| P0 | 590 个真实 XML 解析→写回**字节一致**；官方 HelloWorld Lua 插件零改动跑通 | `docs/p0-report.md` |
| P1 | MCP 8 工具，读/改/批量/校验/结构编辑；事务回滚；0.3s 全流程 | `docs/p1-report.md` |
| P2 | Vue 只读视图 + 画布 + 界面内写入（CDP 实测写盘） | `docs/p2-report.md` |
| P3 | 发布包对照 **0 错误**（454 切片全部在界内）；像素基线跑通，6 组件 3%–19% | `docs/p3-baseline-report.md` |

当前像素水位（基线工程已重置，两侧同源）：

```
Button 15.9% · Checkbox 19.7% · WindowFrame 11.8%
ProgressBar 3.0% · ComboBox 6.8% · MainView 9.8%
```

## 3. 必须知道的七个坑（都踩过，别重踩）

1. **FGUI 的 XML 不是合范 XML**：属性值里有裸换行，浏览器 `DOMParser` / ElementTree 会把它规整成空格，直接坏数据。编解码必须留在 Rust（`fgui-xml`），前端只吃 JSON。
2. **官方编辑器 batch 模式是付费功能**：`-batchmode` 报 `This feature is only avaliable in professional FairyGUI-Editor`；`-script` 同样无效。**把 `.fairy` 路径作为唯一参数**传给 exe（等价双击）可以直接打开工程并加载项目插件。
3. **抓图必须抓 `doc.content`**：`UIPackage.CreateObject` 出来的运行时对象**永远抓不到动态字体文字**（预热/可见/置底/先开文档都试过）。正确姿势：
   `docView:OpenDocument("ui://" + pkgId + itemId)` → `FindDocument` → 抓 `doc.content.displayObject`。
4. `FPackageItem:GetURL()` 对目录里的组件返回**路径式 URL**（`ui://nk9ejx23/Button/`），`FindDocument` 找不到；`find_item` 必须过滤 `type == "component"`，否则会匹配到同名文件夹。
5. **两侧底色要统一**：viewer 加 `?bg=202020`，imgdiff 加 `--bg 202020`；否则比的是背景色不是渲染。
6. **基线工程必须可重置**：`scripts/baseline_project.mjs` 会重建副本并写 762 个文件的 sha256 manifest；`--verify` 可查手改漂移。（曾经因为在副本里做测试，把 Button 的 text/alpha 改脏，diff 虚高 16 个点。）
7. **写回只能动被改的属性**：`fgui-xml` 保留 raw，编辑时同步更新 `value+raw`，其余字节原样输出。

## 4. 当前唯一待办：文字行框模型（已完成实验，未落地）

实验夹具：`scripts/text_fixture.mjs`（生成 `C:/Temp/fgui-text-probe` 与 `C:/Temp/rea-capture-targets.txt`），
官方抓图 `refs/official/Probe__*.png`，我方抓图用 `baseline.mjs --project C:/Temp/fgui-text-probe`。

量到的数据（ink bbox，白字 on #202020，字符 `Hg`）：

| 变体 | 字号 | 官方 | 我方 | dy |
| --- | --- | --- | --- | --- |
| S10L | 10 top/left | (3,4,14,15) | (1,0,13,10) | -4 |
| S12L | 12 top/left | (3,5,17,17) | (1,0,16,12) | -5 |
| S16L | 16 top/left | (4,6,23,22) | (2,0,21,16) | -6 |
| S20L | 20 top/left | (4,7,28,27) | (2,0,27,20) | -7 |
| S32L | 32 top/left | (5,10,44,41) | (3,0,42,32) | -10 |
| S12C | 12 center/top | (53,5,67,17) | (53,0,67,12) | -5 |
| S12M | 12 left/middle | (3,15,17,27) | (1,14,16,26) | -1 |
| S12B | 12 left/bottom | (3,26,17,38) | (1,28,16,40) | +2 |

**结论**：
- 字号正确（ink 高度吻合），
- 水平：文本框左右各 **2px** 内边距（左/右对齐生效，居中不变），
- 垂直：官方按**行框**布局，行高 ≈ `round(fontSize × 5/3)`，ink 顶在行框内偏移 `dy(f) ≈ round(0.2727f + 1.27)`；
  top 差 4–10px、middle 差 1px、bottom 反向 2px，全部由该模型解释。

**要做的实现**（`apps/viewer/src/Stage.vue` 的 `case 'text'`）：
1. `padX = 2`，文本框取 `[x+padX, x+w-2padX]`；
2. `lineH = Math.round(fontSize * 5 / 3)`，按 `vAlign` 算行框顶，再 `+ round(0.2727*fontSize + 1.27)`；
3. 用 `textBaseline='top'` 按该 y 绘制（保持现有 clip）；
4. 重跑 `baseline.mjs --project C:/Temp/fgui-text-probe ... --refdir refs/official` 验证 8 个变体 dy 归零，
   再跑主基线看 Button/Checkbox（现 15.9%/19.7%）降到多少。

## 5. 复现命令

```bash
# 构建 / 测试
cargo build --release && cargo test --release

# 发布包对照（0 错误）
./target/release/publish-check.exe --project D:/git-clone/future_lab/fgui_lab \
  --published D:/git-clone/future_lab/fgui_lab/ui_dist

# 基线工程（可重置）
node scripts/baseline_project.mjs --source D:/git-clone/future_lab/fgui_lab --dest C:/Temp/fgui-baseline

# 官方抓图：先写目标清单，再用 .fairy 打开编辑器
#   echo "Basic/Button" > C:/Temp/rea-capture-targets.txt   （或 Probe/S12L 等）
#   插件装在 <工程>/plugins/rea-capture（tools/editor-capture 复制过去）
"C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe" "C:/Temp/fgui-baseline/fgui_lab.fairy"
# 输出 C:/Temp/fgui-official/<包>__<组件>.png，日志 C:/Temp/fgui-capture.log

# 我方渲染 + 对照
cargo run --release --bin fgui-http -- --port 7879 --static apps/viewer/dist
node scripts/baseline.mjs --project C:/Temp/fgui-baseline \
  --components "Basic/Button.xml,Basic/Checkbox.xml,Basic/WindowFrame.xml,Basic/ProgressBar.xml,Basic/ComboBox.xml,Builder/MainView.xml" \
  --outdir refs/ours --refdir refs/official

# 热力图/逐像素
./target/release/imgdiff.exe --a refs/official/Basic__WindowFrame.png --b refs/ours/Basic__WindowFrame.png --bg 202020 --grid 8
python scripts/text_metrics.py refs/official refs/text-ours
```

## 6. 环境

- Rust 1.95（mise）、Node 24.22.1（mise，`rea` CLI 绑这个版本）、pnpm 11.18。
- 官方编辑器：`C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe`（已授权，`%APPDATA%/Hex-Rays` 无关；配置在 `%APPDATA%/FairyGUI-Editor`）。
- Chrome：`C:/Program Files/Google/Chrome/Application/chrome.exe`（CDP 抓图脚本会自动分配端口）。
- 源工程（**只读，别改**）：`D:/git-clone/future_lab/fgui_lab`；一切实验都在 `C:/Temp/` 副本里做。

## 7. 边界与纪律

- **不做 OS 级输入合成**（`mouse_event`/`keybd_event`/`SendKeys`）：编辑器操作一律走进程内插件 API；
- 抓图时把对象放在 GRoot 上（宁可闪一帧）比藏到屏幕外可靠；
- 别杀不认识的 PID（曾把用户的阿里云盘进程当成残留 Chrome 杀掉）；
- 提交信息格式：`option: 中文描述`（见 `~/.pi/agent/GIT_COMMIT_GUIDELINES.md`）。

## 8. 路线图（剩余）

1. 文字行框模型（上文，最高优先）；
2. WindowFrame 剩余 11.8%：顶部有 **2px 垂直偏移**（元素 `xy="-4,-4" size="359,149"` 超出组件矩形），
   怀疑编辑器对超界装饰边有额外锚定，建议用单变量夹具（改 xy / 改 size / 去 9grid）定位；
3. 动效/控制器分页的预览与对照；
4. 结构编辑（增删/移动）接进 Vue 界面（MCP 侧已具备）；
5. 发布对齐（只锁 cocos2d-x 一个目标，byte 级对照）。
