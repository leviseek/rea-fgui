# 资产导入

## 已落地：通用资源登记（2026-10-27）

`crates/fgui-import` 提供 `fgui-import` CLI，先把外部资产复制进包并登记到
`package.xml`：

```bash
cargo run -p fgui-import -- \
  --project D:/path/to/project \
  --package Basic \
  --kind font \
  --file D:/path/to/JTFont.ttf \
  --path /fonts/ \
  --exported
```

支持：

| kind | 扩展名 | 默认属性 |
| --- | --- | --- |
| `image` | png/jpg/jpeg/svg/webp/gif | — |
| `font` | ttf/otf/ttc/fnt | `renderMode=sdfaa`、`samplePointSize=90` |
| `sound` | wav/mp3/ogg | — |

行为：

- 目标文件复制到 `<project>/assets/<package><path><name>`；
- 自动生成 5 位 base36 id，冲突时递增；
- 拒绝中文/非法文件名、重复 `path+name`、越界 `..`；
- 保留 `package.xml` 原有缩进与 CRLF/LF；
- 支持重复 `--attr key=value` 追加属性。

## 导入后校验与回滚

所有导入入口（通用资源、PSD、Spine、DragonBones）都会：

1. 快照目标包目录（文件清单 + `package.xml` 原字节）；
2. 记录导入前 `fgui_model::validate()` 的 error 级问题；
3. 执行导入；`package.xml`、生成组件、manifest 都走
   `fgui_model::write_atomic`（临时文件 + fsync + rename）；
4. 再跑一次校验，只比较**新增** error；
5. 若有新增 error（或导入中途失败）：恢复 `package.xml`、删除本次新增的
   文件与空目录，并返回校验明细；原有错误不会阻止导入。

回滚范围是**目标包目录**；包外产物（例如 `--manifest` 指定的 JSON）不在
回滚范围内。回滚依赖「导入只新增文件、不覆盖既有文件」的约束，各 importer
遇到同名目标会直接报 `Conflict`。

## PSD

```bash
# 合成图 + 所有有像素的图层（默认合成图；--layers 追加图层）
cargo run -p fgui-import -- psd   --project D:/p --package Basic --file D:/art/home.psd   --path /psd/ --prefix home --layers --include-hidden   --component Home.xml --nested --manifest C:/Temp/home-manifest.json
```

- 合成图：`<prefix>_flatten.png`
- 图层：按 bbox 裁切，`<prefix>_<layer>.png`；图层与**父组** `opacity` 会累计乘到
  PNG alpha（逐层近似，重叠子层与 PS 组合成可能有差异）。组/图层 hidden 以
  `ag-psd` 元数据为准（`--include-hidden` 保留），避开 `psd` crate 在真实 PSD 上
  把可见层读成 false 的问题。文本层同样累计自身/父组 opacity，写成 `<text alpha="…">`。
- clipping mask：被裁剪层按**同组下方最近基底**的 alpha × 基底自身 opacity 裁剪；
  基底隐藏时被裁剪层默认一起隐藏（`--include-hidden` 保留）；基底是文本/组或
  跨组时暂按原图导出。blend mode 暂不展开。
- `txt_` 前缀图层跳过；非 ASCII 图层名会生成 `layer_<n>`
- 输出 `manifest.json` 记录 canvas / 图层坐标 / 可见性
- PSD 的 `layers()` 是**自顶向下**（背景层 index 最大）；生成 displayList 时统一
  按 index **降序**写入（底→顶），子组件用组区间 `start` 参与同一排序
- `--component Home.xml` 生成组件：每个导出图层一个 `<image>`，按 bbox 写
  `xy/size`，`src` 指向刚登记的资源，并自动登记 `<component>`
- `--nested` 按 PSD 组范围生成嵌套子组件：根组件引用 `<component src=...>`，
  子组件资源自动登记；没有组时仍退化为扁平组件

- `btn_*` 图层（扁平 + 嵌套组件模式）：
  - 提升为 Button 子组件，例如 `BtnOkCom.xml`
  - 生成 `button` 控制器四页 + up/down/over gear
  - 自动识别 `btn_x_up/_down/_over` 三态素材；缺失态回退基础图/up 图
  - 三态图会从父组件 displayList 中消费，不再作为独立 image 输出
  - 按钮标题 `txt_*` 自动搬进 Button 的 `title`（扁平/嵌套均生效）
- 图片/按钮/子组件会按组件画布自动推断 relation：
  - 铺满 → `width-width,height-height`
  - 贴左右/上下/居中 → 对应 `left-left/right-right/center-center`
  - 静态布局不受影响，容器缩放时跟随
- `@List(ServerList, lineGap=8)`：
  - 生成 `<list name="ServerList" defaultItem="ui://<pkgId><itemId>" .../>`
  - `@Item(ServerItem)` 生成 `ServerItemCom.xml`，作为 `defaultItem`
  - 列表背景图层平铺在 list 之前
  - `<list>` 内生成一个预览子项实例，便于编辑器查看
  - 若模板项组件只有一个 controller，自动写 `selectionController`
- `@State(name)` / `@Case(page)`：
  - 生成 `<controller name="..." pages="0,page1,1,page2" .../>`
  - `@Case` 内元素自动挂 `<gearDisplay controller="..." pages="N"/>`
  - 页序按 PSD 中自上而下排列
  - `@List` 参数必须是 `key=value`；已知枚举（layout/overflow/selection）与
    数量参数（lineGap/columnGap/lineCount/columnCount）会在导入前校验，非法值直接报错；
    未知属性保留，便于传 FGUI 原生属性
- 组名映射：
  - `@Page(X)` → `XView.xml`
  - `@Component(X)` / `@Panel(X)` / `@Item(X)` → `XCom.xml`
  - `@Dialog(X)` → `XPopup.xml`
  - `@State(X)` → `XState.xml`
- **`@Panel` / `@Dialog` 只是命名与子组件边界，不写 `extention`**。
  FairyGUI 官方组件扩展只有 `Button` / `Label` / `ComboBox` / `ProgressBar` /
  `Slider` / `ScrollBar` 六种（`ObjectType` 11–16）；`Window` / `Dialog` 是运行时
  类，其内容仍是普通 `GComponent`，没有对应的组件扩展 XML。自定义扩展用
  `customExtention="<id>"`，不是 `extention`。`fgui_validate` 会把未知
  `extention` 报为 `unknown_extension`，防止手写或旧流程硬造类型
- 非 ASCII 组名会生成 `group_<n>.xml` 这类安全文件名
- 同范围的嵌套组按 PSD 组记录顺序取**后出现**的为父组：`@State > @Case`、
  `@List > @Item` 在「只有一个子组」时不会挂反；空组（如空 `@Case`）
  不会因区间落点相同而互相嵌套，也不会被相邻页“吞掉”，仍作为控制器页保留。
  `@Case` 页序按画面自上而下；起点相同时后记录的组在上
- 导入产物可直接走 `fgui-publish` 的 from-xml 发布；测试
  `psd_imported_project_can_publish` 覆盖 alpha/描边/leading/字距/下划线/删除线等属性
- 文本 bbox 默认按 **25% 外扩** 防止 FGUI `autoSize="none"` 横向裁剪；外扩按对齐
  方向进行（左对齐只向右、居中两边、右对齐向左，垂直只向下），relation 仍用
  原始 bbox。窄标签每边至少补 `fontSize × 0.25`。`--text-padding 0` 可关闭，
  MCP 对应 `text_padding` 参数
- 文本图层：用 `ag-psd` sidecar 读取内容/字号/颜色/对齐/粗体/斜体/下划线/删除线，
  fill color 带 alpha 时写成 FGUI 的 `#AARRGGBB`（与图层/组 alpha 相乘）；
  `fillFlag=false` 时填充色写透明 `#00000000`，保留描边；
  生成 `<text>`；文本描边映射 `strokeColor/strokeSize`；PSD tracking（1/1000 em）
  按 `tracking/1000 × fontSize` 转 `letterSpacing` 像素；PSD 明确
  `autoLeading=false` 时按
  `PSD leading − round(1.25×fontSize) + 1` 转 FGUI `leading`（自动行距不猜）；
  无硬换行且高度接近单行的文本写 `singleLine="true"`；
  按 PSD 组路径注入对应子组件（坐标换算为组件局部坐标）；`@State/@Case`
  归入状态组件，`@List/@Item` 归入列表/模板项；`@Case` 内的文本会同步挂
  `<gearDisplay>`，找不到目标组件时回退根组件
- 文本与其他元素一样按目标组件画布推断 relation（铺满/贴边/居中）；点文本的
  `size="0,0"` 不跳过，按 xy 锚点判断（与 `compose.ts::inferRelations` 同口径）。
- 文本不再是“永远追加到最后”：按 PSD 图层 index 与图片/子组件一起参与
  displayList 的底→顶排序（扁平/嵌套两种模式一致）；同名文本层优先按 xy
  匹配 PSD 图层 index，避免上下层对调。组件重名出现 `_1` 后缀时，文本按
  预计算的实际文件名绑定；同名组再按文本坐标选最小包含 bbox，避免落错组件
  生成顺序为 `<gearDisplay>` 在前、`<gearColor>` 次之、`<relation>` 最后，与官方 XML 一致

### 图层注解（本项目约定，非官方协议）

FairyGUI 没有 PSD 图层命名规范；以下后缀是本工具定义的**显式、可校验**约定，
直接映射到 `package.xml` / FGUI 元素属性。后缀可同时使用、顺序任意；已识别但
格式错误、九宫格越界、`values` 分段与 `pages` 数量不符都会让导入直接失败，不静默忽略。

| 后缀 | 作用 | 映射 |
| --- | --- | --- |
| `@9grid(x,y,w,h)` | 图片资源九宫格 | `package.xml`：`scale="9grid" scale9grid="x,y,w,h"` |
| `@gearColor(...)` | 元素颜色齿轮 | 元素内 `<gearColor/>` |

```text
img_window@9grid(12,20,576,540)
txt_title@gearColor(controller=button; pages=0,1; values=#bdbdbd,#000000|#ffffff,#000000; default=#bdbdbd)
```

- `@9grid`：`x,y` 为九宫中心区左上角，`w,h` 为正；`x+w` / `y+h` 不得超出导出图片。
  只作用于当前图层；按钮三态需要分别标注（三态可各写不同九宫）。
- `@gearColor`：`controller` 必填；`pages` 为控制器页索引（逗号分隔，从 0 起）；
  控制器不存在时 `fgui_validate` 会报 `unknown_controller` warning；`pages` 索引
  超出控制器页数时报告 `invalid_controller_page` warning。组件实例的
  `controller="name,page"` 也会解析子组件 XML 校验控制器名与页码；
  `values` 用 `|` 分页，每页 1 或 2 个 `#rrggbb`/`#rrggbbaa` 颜色（文本色/描边色）；
  `default` 可选。生成时补齐 FGUI 的 `pages`/`values`/`default` 属性。
- 注解从图层名剥离，不进入资源名、组件元素名或文件名。未识别的 `@...` 原样保留。
- 文本图层可挂 `@gearColor`，不可挂 `@9grid`。
- 文本层按 `ag-psd` sidecar 识别，不依赖 `txt_` 前缀：没有该前缀的文本层
  （如 `btn_register`）同样只生成 `<text>`，不会导出空白 PNG 或误判成 Button；
  显式 `txt_` 前缀仍是推荐的命名单一约定

## Spine

```bash
cargo run -p fgui-import -- spine   --project D:/p --package Basic   --skeleton D:/art/hero.skel --atlas D:/art/hero.atlas   --texture D:/art/hero.png   --path /spine/ --width 100 --height 200 --anchor 50,190   --atlas-names hero
```

登记：

- `<spine>` + `require="<atlas id>,<texture id>"`
- `.atlas` 作为 `<misc>`，纹理作为 `<image>`
- skeleton/atlas/texture 文件均复制进包
- skeleton 未给 `--width/--height` 时自动读取画布尺寸：
  - `.json`：`skeleton.width/height`（同时记录 `skeleton.spine` 版本）
  - `.skel`：解析二进制头部；支持 Spine 3.x（`string hash + string version`）
    与 4.x（`i32 lowHash + i32 highHash + string version`），读取
    `x/y/width/height`。显式 `--width/--height` 优先，逐维覆盖
- 导入报告额外返回 `width` / `height` / `version`，便于核对

Spine 的运行时骨骼预览/解析不在本模块。


## DragonBones

```bash
cargo run -p fgui-import -- dragonbones \
  --project D:/p --package Basic \
  --skeleton D:/art/dragon_ske.json \
  --texture-json D:/art/dragon_tex.json \
  --texture D:/art/dragon.png \
  --path /dragon/ --width 100 --height 200 \
  --anchor 0,0 --atlas-names dragon
```

登记：

- `<dragonbones require="<tex.json id>,<png id>" atlasNames="...">`
- `*_tex.json` 作为 `<misc>`
- 纹理 PNG 作为 `<image>`
- skeleton / texture-json / texture 文件均复制进包
- 未显式给 `--width/--height` 时，从 `armature[0].aabb.width/height` 自动读取画布
  尺寸，并记录 skeleton `version`；显式尺寸逐维优先
