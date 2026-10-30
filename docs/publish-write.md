# 发布写入：`*_fui.bytes` 二进制格式与实现进度

> 目标：把 FairyGUI 工程（`assets/<Pkg>/package.xml` + 组件 XML）序列化成官方发布的
> `Basic_fui.bytes` / `Builder_fui.bytes`，做 **byte 级**对照。
>
> 结论（2026-10-30）：**容器 + rawData + 图集布局/PNG 都能从 XML 从零生成**。两个真实包
> 都能重新构建出**逐字节一致**的文件（52516 B / 337755 B），块偏移、`nextRel`、计数全部由代码重算。
> 剩余是 font 纹理页导出；branch 发布模式（merged/separate）已接线并与官方逐字节一致，
> 详见 §7 与 [STATUS.md](STATUS.md)。

## 复现命令

```powershell
cd D:\ai-work\rea

# 1) 往返：解码 → 编码 → 与自身逐字节比较（容器正确性的最强证明）
cargo run -p fgui-publish --bin publish-encode -- roundtrip `
  --in C:\Temp\fgui-baseline2\ui_dist\Basic_fui.bytes
cargo run -p fgui-publish --bin publish-encode -- roundtrip `
  --in C:\Temp\fgui-baseline2\ui_dist\Builder_fui.bytes

# 2) 从工程 XML 构建容器，再与官方产物对照（字段级 + 字节级）
cargo run -p fgui-publish --bin publish-encode -- from-xml `
  --project D:\git-clone\future_lab\fgui_lab --package Basic `
  --baseline C:\Temp\fgui-baseline2\ui_dist\Basic_fui.bytes --fill-raw
cargo run -p fgui-publish --bin publish-encode -- from-xml `
  --project D:\git-clone\future_lab\fgui_lab --package Builder `
  --baseline C:\Temp\fgui-baseline2\ui_dist\Builder_fui.bytes --fill-raw

# 3) 结构 dump（无基线也能看）
cargo run -p fgui-publish --bin publish-dump -- `
  C:\Temp\fgui-baseline2\ui_dist\Basic_fui.bytes --marks
```

实测输出：

```
# 往返（两个包）
一致率 100.0000% / 0 字节差异
# from-xml --fill-raw（两个包）
字段级：全部字段一致
字节级：一致率 100.0000% / 0 字节差异
```

## 1. 文件布局

所有整数**大端**。`S` = 字符串表下标（`u16`，`65534`=null、`65533`=空串，否则
`stringTable[idx]`）。字符串表按**写入过程中首次出现顺序**去重分配，`writeSEx`
（唯一文本）会强制新增表项，所以表里允许重复条目。

```
u32   magic "FGUI" (0x46475549)
i32   version            # 本工程 = 7
u8    compressed         # 0=不压缩（Basic/Builder 都是 0）；1=indexTable 起 raw deflate
utf   packageId          # u16 len + utf8，如 "nk9ejx23"，**不进字符串表**
utf   packageName        # 如 "Basic"，**不进字符串表**
u8[20] reserved          # 全 0
-- indexTablePos: 此后为"体"，压缩只压这一段 --
u8    segCount           # 恒 6
u8    useShortOffsets    # 0=u32 偏移，1=u16
u32   offsets[segCount]  # 相对 indexTablePos；0 = 该块不存在
block0 依赖
block1 资源项
block2 图集切片
block3 像素命中（raycast，通常缺省）
block4 字符串表
block5 长字符串覆盖表（通常缺省）
```

`block0`：`i16 cnt` + `cnt × (S id, S name)`；`version>=2` 再 `i16 branchCnt` +
`branchCnt × S`。

`block1`：`i16 cnt` + 每项 `[i32 nextRel][body]`，`nextRel = body.len()`，
读完 `nextRel` 后 `pos = pos + nextRel`（**不是**含 4 字节自身的长度）。
body：

| 字段 | 类型 |
|---|---|
| type | u8（0 image / 1 movieclip / 2 sound / 3 component / 4 atlas / 5 font / 7 misc / 9 spine / 10 dragonbones） |
| id / name / path / file | S ×4 |
| exported | u8 |
| width / height | i32 / i32 |
| image 专属 | u8 scaleOption：0=无；1=`i32 sx,sy,sw,sh` + `i32 tileGridIndice`；2=tile；再 `u8 smoothing` |
| movieclip 专属 | `u8 smoothing` + buffer(`_encodeMovieClipFrames`) |
| font 专属 | buffer(`_encodeFontGlyphs`) |
| component 专属 | `u8 extension`（ObjectType：Label 11 / Button 12 / ComboBox 13 / ProgressBar 14 / Slider 15 / ScrollBar 16，0=普通）+ buffer(`encodeComponent`) |
| spine / dragonbones | `f32 x` + `f32 y` |
| version>=2 | `S branch` + `u8 branchCnt` + `branchCnt × S` + `u8 highResCnt` + `highResCnt × S` |

`buffer` = `u32 len` + `len` 字节（无嵌套 index table）。

`block2`：`i16 cnt` + 每项 `[u16 nextRel][body]`，`nextRel = body.len()`，body =
`S itemId` + `S atlasId` + `i32 x,y,w,h` + `u8 rotated` +（ver>=2）`u8 hasOffset` +
`i32 offsetX,offsetY,originalWidth,originalHeight`。共 40 字节（有 offset）。

`block3`：`i16 cnt` + 每项 `[i32 nextRel][S itemId][i32 0][i32 pixelWidth]
[u8 scaleDenominator][i32 len][bytes]`（只有部分图片启用像素命中时存在）。

`block4`：`i32 cnt` + `cnt × utf`。

`block5`：`i32 cnt` + `[u16 index][i32 len][bytes]`，用于覆盖 block4 里 >65535
字节的单条字符串（block4 对应位置写 0 长度占位）。

## 2. 从 XML 到项：官方发布规则（逐条实测）

1. **集合**：`exported` ∪ 被任一 XML 引用（`src="…"` / `fileName="…"` /
   `ui://<8位包id><itemId>`）∪ 上述图片的 `@2x/@3x/@4x/@5x` 变体。
   - Basic：76 component + 89 image → 76 + 87（剔除 `a9.png`、`cursor_default.png`）。
   - Builder：211 component + 361 image → 206 + 361（剔除 5 个没人引用的组件：
     `EditingVerticesBar`、`LangSetting_item`、`MultiObjectSelectPanel`、
     `ControllerPanel_test`、`PopupMenuButton`）。
2. **排序**：`exported` 升序（未导出在前）→ 类型名字符串升序（`component` <
   `font` < `image` < `misc` < `movieclip` < `sound`）→ `id` 升序。
3. **名称**：资源名去扩展名（`ComboBoxItem.xml`→`ComboBoxItem`，
   `button_light@2x.png`→`button_light@2x`）；`path` 原样。
4. **尺寸**：image = PNG 的 IHDR / SVG 用 package.xml 的 `width,height`；
   component = 根元素 `size="w,h"`；movieclip = `.jta` 的 bounds（见 §3）。
5. **九宫**：`scale="9grid"` → `scale9grid` + `gridTile`（= `tileGridIndice`，
   缺省 0）；`scale="tile"` → scaleOption 2。
6. **扩展类型**：组件 XML 根元素的 `extention`（官方就是这个拼写）→ ObjectType。
7. **高清变体**：基项的 `highRes` 是**位置化数组** `[@2x,@3x,@4x,@5x]`，缺档写
   null，**尾部空档截断**（实测 `[Some(a), None, Some(c)]` 存在）。
8. **图集项**：追加在所有资源项之后，`id=atlas0`（多图集 `atlas_<hash>`），
   name/path = null，`file=atlas0.png`（官方 `getRuntimeAtlasFileName` 取 `_atlas`
   之后部分），`exported=false`，尺寸=图集尺寸。
9. **依赖**：来自跨包 `ui://` 引用，按首次出现去重；`name` = `assets/<dir>` 目录名。
10. **切片**：图集内 sprite 顺序 = 图集内顺序，`itemId` 是图片项 id，`atlasId`
    是图集项 id；9grid 的 `offset` 是原始未裁剪尺寸。

## 3. `.jta`（MovieClip）最小解析

`u16 markLen` + `"yytou"` + `i32 version`（100..102）+ `i8 fps`（0→24）+ skip 3；
`version>=102`：skip 4 + `u16 boundsW` + `u16 boundsH`；然后 `u8 speed`、
`u8 repeatDelay`、`i8 swing`、`i16 frameCount`、每帧
`i16 delay,x,y,w,h,texIdx`、`i16 texCount` + 每纹理 `i32 len + bytes`；
`version==101` 末尾再 skip 4 + `u16 w` + `u16 h`；`version==100` 用帧包围盒算。
item 的 width/height 就是这套 bounds。

## 4. 字符串表与 `s_indices`

组件 `rawData` 内部也用 `writeS` 引用**同一张包字符串表**，因此：

* 解码时按读取顺序记录每个 `S` 用到的下标（`Package::s_indices`）；
* 回写时必须照抄这些下标（`StrTab::preserving`），否则 rawData 内引用错位；
* 表里存在大量重复条目（Basic 588 条里 5 条重复、Builder 4721 条里 631 条），
  来自 `writeSEx(noCache)`，所以"字符串→下标"不可逆，必须回写下标。

## 5. 验证结论与"借用边界"

| 实验 | 结果 |
|---|---|
| `roundtrip` Basic | 52516 → 52516，**0 差异** |
| `roundtrip` Builder | 337755 → 337755，**0 差异** |
| `from-xml --fill-raw` Basic | 字段全一致，字节 **0 差异** |
| `from-xml --fill-raw` Builder | 字段全一致，字节 **0 差异** |

`--fill-raw` 只借用两样东西：**rawData 字节**（component/movieclip/font 的构造序列化）
与**字符串表下标/表内容**。以下全部由 XML + 代码算出，不是抄基线：

* 头部 id/name/version、索引表段数、**每个块的偏移**、每块长度；
* 依赖表、资源项顺序与全部字段（id/name/path/file/exported/宽高/9grid/smoothing/
  extension/highRes/branch）；
* 图集项（id/file/尺寸）、切片表（itemId/atlasId/矩形/rotated/offset）；
* 每项的 `nextRel`、每块计数、字符串表头。

作为额外证明：`from-xml` 里 `block_offsets` 恒写 0（不借基线），编码器自己累积
偏移；两个包仍然字节一致。

### 字节构成（决定剩余工作的比例）

| 包 | rawData | 字符串表 | 容器骨架 | 合计 |
|---|---|---|---|---|
| Basic | 37577（71.6%） | 5985（11.4%，588 条） | 8954（17.0%） | 52516 |
| Builder | 242127（71.7%） | 63885（18.9%，4721 条） | 31743（9.4%） | 337755 |

"容器骨架"即已验证可独立重建的部分；rawData 占七成，是 6.1 的工作量所在。

## 6. 还缺什么（发布写入剩余工作）

### 6.1 构造序列化（rawData）——工作量最大的缺口

组件 = 8 个 block 的 `encodeComponent`：

```
u8 8; u8 0; u32 offsets[8]        # 相对本 buffer 起点
block0 头部: i32 w,h; [hasRestrict: 4×i32]; [hasPivot: f32,f32,u8]; [hasMargin: 4×i32];
             u8 overflow; [hasClipSoft: i32,i32]
block1 控制器: i16 cnt; 每控制器 [i16 nextRel][u8 3][u8 1][u16 偏移×3 → 名字/页面/…]
block2 显示列表
block3 关系
block4 高级属性
block5 过渡
block6 扩展定义（Label/Button/ComboBox/ProgressBar/Slider/ScrollBar）
block7 滚动面板（仅 overflow==2）
```

官方参考实现（只读，勿改）：`C:\Temp\fgui-online\assets\resources\editor\runtime\openfairygui-backend-browser.js`

> **落地进度（2026-10-25，REA 接入后）**：`crates/fgui-publish/src/rawdata.rs` 已实现
> `WriteBuffer`（大端 + 字符串表 + 可回填块偏移，语义对齐官方实现）与 `encode_component`
> 的 8 块框架 + 组件头 + 关系/高级属性/过渡空块；用官方 `Builder/ViewGrid_content`
> （400×400、overflow=hidden、无显示列表）的 **73 字节 rawData 逐字节回归通过**
> （`empty_component_matches_official_bytes`）。参考实现的来源由 REA 的
> `analyze_javascript_application` 留证（shipped-artifact，evidence `ev_d350b1d7…`，
> 单文件 23s）；后续按 §6.1 补控制器 / 显示列表 / 扩展定义 / 滚动面板。

> **显示列表已落地（2026-10-25 续）**：`rawdata.rs` 增加子节点块（7/9/10 块、cb0–cb6 偏移）、
> 普通字段、图片专有字段、子节点/组件级关系；`Basic/MenuSeperator`（1 图片 + 1 条关系）
> 的 **151 字节 rawData 与官方逐字节一致**（单测 `display_tests`，借用官方字符串表验证结构）。
> 官方 `EncodeObject` 伪代码确认：`CHILD_BLOCKS`(7/9/10) + u8 1 + blocks×u16 偏移占位，
> 随后 objType/src/pkg/id/name/xy/size/restrict/scale/skew/pivot/alpha/rotation/visible/
> touchable/grayed/blend/filter/customData。子块偏移含义：cb0 头部结束（7 块=16）、cb1 普通
> 字段结束、cb2 tooltips+group、cb3 gears、cb4 组件/文本输入块、cb5 专有块起点、cb6 专有块
> +afterAdd 结束。组件 XML 未写 `opaque` 时官方默认 **true**（实测）。
>
> **控制器 / 文本 / 扩展已落地（同日）**：`Basic/Button/LinkButton`（1 控制器「button」4 页、
> 1 个 `GTextField`、`<Button/>` 扩展、1 条 `rightext-right` 组件关系）的 **232 字节 rawData
> 逐字节一致**。官方三个细节：① 控制器 pages 后的 `u8 0`（LinkButton=0，疑似 selectedIndex，
> 待非 0 样本）；② 文本 afterAdd 的文字走 **缓存** `writeS`（官方表里复用已有序号；JS 的
> `writeSEx(text, true)` 会新追加，不能照抄）；③ 扩展块偏移只在写出时非 0（Button 为
> mode u8 + sound 串 + volume f32 + downEffect u8 + downEffectValue f32）。
>
> **齿轮已落地（同日）**：`GearDef` + `write_gear` 覆盖类型 0–9（Display/XY/Size/Look/Color/
> Animation/Text/Icon/Display2/FontSize）的 setup/values 两块与默认值；`Basic/Button`
> （2 控制器 + 2 图片 gearDisplay + 1 文本 gearColor + Button 扩展）**473 字节逐字节一致**。
> 注意：官方基线里 Button 的文本是 null，而当前 XML 写的是「确定」——基线发布产物较旧；
> 字节回归以**发布产物**为准，别直接拿当前 XML 当预期。
>
> **嵌套组件子节点已落地（同日）**：GComponent 子节点 objType=9，block4 = i16 页控制器(-1)
> + i16 控制器覆盖数(0) + i16 扩展实例数(0)；cb4 是 block4 的**起点**（写之前取），cb5 才是
> block4 结束。`Builder/basic/ControllerPageInput`（Label 扩展 + 1 个嵌套 GComponent，带
> pkg 外部引用与 width-width% 关系）**154 字节逐字节一致**。另：Label 这类零字节扩展的
> block6 偏移官方仍指向**末尾**（非 0），无扩展类型才写 0。
>
> **扩展实例数据已落地（同日）**：GComponent 子节点上的 `<Button .../>` / `<Label .../>`
> 实例属性（title/selectedTitle/icon/selectedIcon/titleColor/fontSize/controller/page/
> sound/volume/checked）按官方 `_writeExtensionInstanceData` 写入 afterAdd（先 u8 类型码 12/11）。
> `Builder/ScrollBarPropsPanel2`（2 个 GComponent 子节点：Button 实例 title + tooltips）
> **239 字节逐字节一致**。另：customData/tooltips 也按官方**缓存** `writeS` 处理（不是 JS 的
> noCache——用 noCache 会新追加到表尾，与官方产物对不上）。
>
> **GList 已落地（同日）**：`ListDef` + `write_list_settings` 按官方 `GList.Setup_BeforeAdd`
> （block5：layout/selectionMode/align/verticalAlign + i16 lineGap/columnGap/lineCount/
> columnCount + autoResizeItem + childrenRenderOrder + apexIndex + margin + overflow +
> clipSoftness + 两个 version≥2 布尔）；afterAdd 写 selectionController；block8 写 defaultItem
> + items（url/title/selectedTitle/icon/selectedIcon/name/controller 对 + version≥2 的 0）；
> block7 滚动面板在 overflow=2 时写。`Builder/CustomPropsPanel`（lineGap=6、3 个带 controller
> 的 item、bottomext-bottom 组件关系）**256 字节逐字节一致**。
>
> 借用官方字符串表的测试有个字典陷阱：官方字典对**重复串**可能指向后一次出现（如 Builder
> 表里 "0" 在 7 和 31 都有，但字典给 31——7 是 no-cache 写入没进字典）；单测用
> `set_string_index("0", 31)` 显式覆盖。真正的修法是按写入顺序建表（下一步）。
>
> **Graph / Group 已落地（同日）**：`ChildKind::Graph`（type 0 矩形 / 非 0 的 type u8 +
> lineSize + line/fill 颜色 + corner 4×f32 + type3 的 points / type4 的 sides+distances）
> 与 `ChildKind::Group`（layout/lineGap/columnGap/excludeInvisibles/autoSizeDisabled/
> mainGridIndex）；图颜色是 `#AARRGGBB` 转 RGBA（`parse_color_argb`）。
> `Builder/GroupPathBar`（圆角矩形 Graph + 2 个图标 item 的 GList + Text + rightext-right
> 组件关系）**434 字节逐字节一致**。
>
> **滚动面板 / Group / ConsoleView 综合回归（同日）**：`Builder/ConsoleView`
> （283×580）覆盖滚动 GList（margin 1,1,1,1、overflow=scroll → block7 滚动面板）、
> Graph、2 个带图标的按钮实例（同一 group、tooltips）、Group 节点与 group 索引、
> 宽/高关系——**591 字节逐字节一致**。两个新事实：① XML 的 `type="rect"` 官方写
> **graphType=1**（`u8 1 + lineSize + 颜色 + corner bool`，而非 JS 的 type 0 分支）；
> ② list 的 `autoClearItems="true"` 时官方发布 **0 个 item**（XML 里的 `<item>` 只是编辑器
> 占位，ConsoleView 的 3 个 item 全部不进包）。
>
> **包级字符串表顺序（已实测 Basic）**：`strings[0]` = 包 id（"2pshu6oi"），`[1]` = 包名
> （"Builder"）；然后按资源顺序：资源 id / name / path（/file）→ 该资源 rawData 内的字符串
> → 下一个资源。注意资源 id/name 可能已被前面的 rawData 引用（子节点 src 等），此时是
> 缓存命中、不新增表项，所以不能用 `position()` 简单断言每项的字段位。
>
> **建表时要区分的 no-cache 字段**：Builder 表里 "0" 在 7 和 31 都有，但官网字典给 31——
> 说明 7（控制器页 id）是 **no-cache 追加**、没进字典；后面列表 item 的 page "0" 缓存命中
> 到 31。所以 from-xml 建表时，控制器 pages 的 id/name 应该用 no-cache 写（JS 参考实现的
> `writeSEx(..., false, false)` 在这点上与官方产物不一致）。
>
> **XML → rawData 解析器已落地（同日）**：`crates/fgui-publish/src/xmlcomponent.rs`
> （`parse_component`）把组件 XML 映射到 `ComponentDef`：根属性/restrictSize/pivot/margin/
> overflow/opaque/extention、controller、displayList 的 image/text/graph/group/component/list、
> gear（0–9 型）、relation（0–23 型 + `%`）、扩展块与扩展实例、list items（`autoClearItems`
> 为 true 时清空）。7 个组件直接用 XML 生成 rawData 与官方字节一致：MenuSeperator、
> LinkButton、GroupPathBar、ConsoleView、ControllerPageInput、ScrollBarPropsPanel2、
> CustomPropsPanel（后者仍借用官方表并用 `set_string_index("0",31)` 处理重复串）。
>
> **包级字符串表前缀已对齐（同日）**：按官方顺序（包 id/name → 每项 id/name/path/file →
> rawData 内字符串）建表，Basic **前 8 个组件**产生 **71 条字符串**，与官方表前缀逐串一致
> （`table_prefix_tests`）。同时发现：① **普通 `<group>` 不发布**（只是编辑器布局辅助，
> HueSlider 的 rawData 只有 4 个子节点）；只有 `advanced="true"` 的 group 才作为真实
> 子节点序列化（ConsoleView）；被丢弃 group 的子节点 group 索引写 -1。② 子节点还需解析
> pivot/anchor/scale/skew/alpha/rotation/visible/touchable/grayed/customData。
> 下一步是非组件资源（image 的 file/highRes/atlas 描述）与整包编码。
>
> **Basic 整张字符串表已 1:1 对齐（同日）**：164 项 → **588 条字符串**，与官方逐串相同
> （`table_full_tests`）。关键修正：① image 项在 path 之后还要写 **highRes**（如 `t64x7iuer`）
> 与 branch/branches；② `WriteBuffer.strict_order=true` 时，text（afterAdd）、tooltips、
> customData、list item 的 title/selectedTitle 按官方 **no-cache** 追加（会重复、不进字典）——
> 借用官方表的回归测试保持 strict_order=false（用已有序号）；③ `autoClearText="true"`
> 的文本发布为 **null**（MenuBarItem/Button 的「菜单/确定」都不进包）；④ 子组件实例的
> `controller="name,page,..."` 覆盖、controller 的 `<action>`（change_page 的 `~1` 等）
> 都要入表；⑤ Loader 子节点（url/align/fill/color 等）。
>
> **rawData 对账（同日）**：164 项里 134 项字节一致，30 项仍有差异（用 from-scratch 表逐项
> 编码对比）。已修：`<text input="true">` 按 **objType 8 + block4 13 字节**（prompt/restrict/
> maxLength/keyboardType/password）写；Button 扩展的 `mode` 字符串映射（Common=0/Check=1/
> Radio=2）。剩余差异分类：① graph 的 `type="eclipse"`/lineSize 默认（SliderArrow_HZ 1 vs 2）；
> ② 子节点 pivot/anchor 的布尔位（HueSlider_grip）；③ 颜色字节序（ColorSBBox）；
> ④ 文本输入后的布尔默认（ResourceInput/ListItemInput 的 01 vs 00）；⑤ 长度差 13–15 字节
> （Button_light / ScrollBar_VT/HZ / ColorPickerDialog）与个别 +1/+2（WindowFrame/HueSlider/
> TreeItem/Slider_HZ）。下一步按这份清单逐类修 writer。
>
> **续修（同日）**：`flip="hz"/"vt"` 映射 1/2、Button `downEffect="dark"/"light"` 映射 1/2 已补；
> rawData 差异降到 **29/164**。剩余集中在：文本输入后的布尔默认、graph 默认 lineColor
> 的 8 位颜色歧义（`#000000ff` 是 ARGB 还是 RGBA）、颜色字节序（ColorSBBox）、以及
> Button_light/ScrollBar/ColorPickerDialog 的 13–15 字节缺失（疑似未解析的子类型）。
>
> **再续（同日）**：默认 graph 颜色改为 6 位（`#000000`/`#ffffff` → 不透明黑/白）、
> 子节点 `restrictSize`、旧式 sidePair 别名（`width`/`height` → 14/15）、`type="eclipse"`
> 的默认 lineSize=2 已补；差异降到 **21/164**。剩余：文本输入后的单字节布尔（ResourceInput
> 等）、graph 的双 i32 字段顺序（SliderArrow/ColorSBBox）、ScrollBar 多 1 字节、以及
> PopupMenu/ButtonWithIcon 类扩展实例、ColorPickerDialog 13 字节（待定位子类型）。
>
> **Basic 整包 rawData 已 164/164 逐字节一致（同日）**：最后几类修复——
> ① graph 缺 `type` 属性时官方写 **type 0**（无 type 字节，lineSize+颜色+bool），`rect`=1、
> `ellipse/eclipse`=2；② loader 的 `clearOnPublish="true"` → **url 写 null**；
> ③ list 的 `scrollBar="visible"` → scrollBarDisplay=1；④ **Slider/ProgressBar 扩展实例**
> （u8 15/14 + i32 value/max/min [+ sound/volume]）——ColorPickerDialog 的 13 字节就是 Slider 实例。
> 现在 `table_full_tests` 同时断言 588 条字符串与 164 个组件 rawData 全部一致。
>
> **Basic 整包从 XML 逐字节复原（同日）**：`package_tests` 用 `xmlpkg::build`（借用官方
> **图集布局**）+ 自己建表 + 自己生成所有组件 rawData + `encode_preserving`，输出的
> **52,516 字节与官方 `Basic_fui.bytes` 完全一致**。也就是说，除图集外置数据外，
> `from-xml` 已能零 rawData/字符串借用地产出完全相同的包；下一步是 Builder 包与
> MaxRects/PNG 图集生成（去掉最后的 layout 借用）。
>
> **Builder 整包（进行中）**：575 项里 **4706/4721 条字符串**已对齐，首次分叉在
> `<Label prompt="[color=#959595]查找...[/color]"/>`（Label 实例的 prompt 还未写入）。
> 本轮补了：`richtext`（objType 7）、**ComboBox 实例**（u8 13 + items/标题/图标/
> visibleItemCount/popupDirection + sound），以及 Button/Label 实例的 title/selectedTitle
> 按官方 **no-cache** 写（strict_order）。因表还没完全对齐，Builder 的 rawData 逐项对比
> 会被后续索引移位污染；先把剩下的 15 条字符串补齐再统计真实差异。
>
> **Label 实例 prompt/hasInput（同日）**：官方 `GLabel.Setup_AfterAdd` 在 title/icon/
> titleColor/fontSize 之后读 **bool hasInput**；true 时紧跟 13 字节输入块（prompt/
> restrict/maxLength/keyboardType/password）。实测 **false 时不写这 13 字节**（Basic 的
> Label 实例以此为准，仍 52,516 字节一致）；true 时写。Builder 字符串推到 **4707/4721**，
> 剩余差异集中在 73→88 类空组件（DocContainer/CurveContainer/TimelinePanelInner 等，
> 疑似未解析的 movieclip/子类型）与后续索引移位，需先补齐字符串表再统计。
>
> **组件级滚动面板 block7（同日）**：根 `<component overflow="scroll" scroll="both|..."
> scrollBar=... scrollBarFlags=...>` 的组件需要 block7（15 字节）；DocContainer/CurveContainer/
> RichTextInput_Component1/TimelinePanelInner 的 15 字节缺口即此。实测：scroll both→2、
> 缺省→1；scrollBar default/visible/auto/hidden → 0/1/2/3。Builder rawData 差异 143→137，
> 字符串仍为 4707/4721，下一个分叉在 `newVersionShow/newVersionHide`（控制器页名/`t2`）。
>
> **过渡 / 列表滚动条资源 / 默认值 no-cache（同日）**：
> ① 实现 block5 **过渡**（名称/options/autoPlay/items，item 4 块偏移，XY/Visible/
> 大小/透明度/颜色等 value 类型，time/duration 按 fps 换算）；MainView 的
> `newVersionShow/newVersionHide/t2` 已入表。
> ② 列表 `scrollBarRes="vt,hz"`、`scrollBarMargin` 写入 block7（DocumentView 的
> `ui://2pshu6oij5yv94` 就是 hz 滚动条）。
> ③ gearText/gearIcon 的 **默认值** 用 no-cache（重复的「暂不」）。
> ④ Label 实例 prompt/restrict 用 no-cache（重复的「查找...」）。
> Builder 字符串 **4713/4721**，rawData 差异 137→**52**；剩余分叉在
> FindDuplicateResourceDialog 的 gearText 页值顺序（「停止搜索」）与后续。
>
> **gearText 页值 no-cache（同日）**：Builder 字符串推进到 **4715/4721**，可见差异只剩
> 6 条 **atlas 页 id**（`jkkbiubt_0..3` 等，图集项/切片块写入）。接下来先把 atlas 页
> 字符串按顺序补进表（仍借用图集布局），再统计 206 个组件的 rawData 真实差异。
>
> **剩余 6 条字符串的根因已定位（精灵块）**：`jkkbiubt_0..5` 不是图集 id，而是唯一一个
> **movieclip**（`jkkbiubt` / name "loading"）的 **sprite ids**（sprite185..190）。官方表尾顺序为：
> 资源项（含 rawData）→ **精灵块（每帧 sprite_id 字符串）** → atlas 项字段（`atlas0` /
> `atlas0.png` …）。我们的建表目前直接跳到 atlas 项字段，所以缺这 6 条；把精灵块的
> `sprite_id` 写进表（`atlas_id` 不新增串）即可达到 4721/4721。下一步实现该顺序，
> 再补 movieclip rawData 与图集生成。
>
> **Builder 字符串表已 4721/4721（同日）**：`builder_table_tests` 按「资源项（含 rawData）
> → 精灵块（sprite_id，按 id 排序）→ atlas 项字段」建表，与官方 **完全一致**。
> 注意精灵块顺序是**按 sprite_id 排序**（`jkkbiubt_0..5`），不是解码数组顺序
> （数组里是 _0,_1,_2,_3,_5,_4）。下一步：对齐字符串后重新统计 Builder 的 rawData
> 真实差异（不再有索引移位噪声），补 movieclip/atlas 项，再做 MaxRects/PNG。
>
> **Builder rawData 真实差异（字符串对齐后）**：206 个组件里 **166 个字节一致**，剩 **40 项**。
> 同长度的字段差异占多数（ControllerPanel first=148、PlayButton 145、ProjectSettings_adaptation
> 290、PublishGlobalSettings 1661、PublishPackageSettings 4067、ChoosePackageDialog 518、
> GraphPropsPanel 1352、ControllerEditDialog 918、ImageEditDialog 636、GroupPropsPanel 1454、
> TestView 1145、PublishDialog 1448、CustomArrangePanel 1101、TTFFontInfoDialog 837 等），
> 长度差少数：RefreshButton +4、MainView +8、LibraryView +7、ChooseFolderDialog +7。
> 这些集中在 v7 字段/过渡/齿轮/扩展实例的细节，下一步按 offset 聚类逐个修。
>
> **聚类结果（首批窗口）**：
> ① **纠正**：官方子节点的 group 索引也是 `ff ff`（ProjectSettings_adaptation 22 个子节点全部
> 无 group 子节点）；290 处的差异不是 group，而是 **Button 实例的 controller 索引**
> （我们 -1，官方 0）。实例的 controller 引用的是**嵌套组件自己的控制器**（需要读子组件
> XML 的控制器列表），不是父组件的——这会影响一批 `<Button controller=...>` 实例。
> ② `PlayButton`：`<Button downEffect="scale"/>` 官方字节是 **2**（我们映射 0）——
> downEffect 枚举需补 scale/light 的真实码值。
> ③ `RefreshButton` 长 4 字节：某个子节点多 4 字节（齿轮 tween / 选项）。
> ④ 其余同长度差异多为单字节布尔（visible/touchable/gear 选项）与过渡字段。
> 下一步先解 **实例 controller 索引**（需解析子组件 XML，影响面最大）。

>
> **实例 controller 索引的实现方案（下一轮直接照此做）**：
> 1. 子元素带 `fileName="Button/IconButton.xml"` 与 `pkg="nk9ejx23"`（依赖包 id）；
> 2. 扫 `assets/*/package.xml` 的 `id` 属性建 **包 id → 目录** 映射（无 pkg 时用当前包目录）；
> 3. 解析子组件 XML 的 `<controller name=...>` 顺序，按实例 `controller` 名求索引；
> 4. 结果缓存（按 fileName），写入 `ExtensionInstanceDef` 的 `controller_index`，writer 优先用它，
>    解析不到再回退父组件/-1。ProjectSettings_adaptation 的 IconButton 实例应得到 0。
> 另：`downEffect="scale"` 官方码值 **2**；RefreshButton 的 +4 字节与单字节布尔待查。
>
> **downEffect 与过渡路径已修（同日）**：`scale`=2（light 暂定 3）；过渡 tween item 在
> endValue 之后还要写 **路径数据**（无路径时 i32 0，version≥2），修掉 RefreshButton/MainView
> 等长度差。Builder rawData 差异 **36 → 34**。

>
> **剩余 34 项的窗口（下一轮按 offset 映射字段）**：
> ① 单字节布尔相反：ControllerPanel（148，ours 1/off 0）、SearchView（551，0/1）、
>  ChooseFontDialog（835，0/1）、MultiImageEditDialog（1380，0/1）。
> ② 索引/字符串类：PublishPackageSettings（4067，ours `ff ff 00 00` / off `ff fe 00 28`）、
>  ViewGrid（654，ours `00 00` / off `ff ff`）、ChoosePackageDialog（518，ours `00` / off `02`）。
> ③ 多字段：PublishGlobalSettings（1661，一组 controller action 字段 + 偏移）。
> 下一步用「官方 rawData 结构解析 + 字段标注」逐个定位这些 offset 对应的字段名。
>
> **flow 列表的 autoResizeItem 默认值（同日）**：`layout=flow_hz/flow_vt` 的列表官方默认
> **false**（ControllerPanel 的 offset 148 就是它），column/row 默认 true。修后 Builder
> rawData 差异 **34 → 32**。

>
> **文本 v7 的 `vars` 标志（同日）**：文本 specific 里那个「恒 false」的布尔在 v7 是
> **`vars`**（`vars="true"` 的动态文本，如 `{count=4}个结果`）。解析并写出后，Builder
> rawData 差异 **32 → 26**（一次修掉 6 个带动态文本的组件）。

>
> **group 的 layout/colGap（同日）**：`<group layout="hz" colGap="1">` 的 layout 字符串要映射
> （hz/horizontal=1、vt/vertical=2），列间距属性名是 **colGap**（不是 columnGap）。修后
> Builder rawData 差异 **26 → 21**（ChooseFontDialog/MultiImageEditDialog 等 advanced group）。

>
> **普通 group 的索引继承（同日）**：普通 `<group>` 不发布，但它的子节点若 `group` 指向普通组，
> 要**沿 group 链向上找到最近的 advanced 祖先组**再用其 published 索引（如 n180→n182 普通→
> n185 advanced = 40）；找不到才写 -1。修后 Builder rawData 差异 **21 → 14**（一次修掉
> PublishPackageSettings/ImageEditDialog/ViewGrid/DocumentView 等 7 个）。

>
> **多边形 points / 列表 colGap / scroll 类型（同日）**：graph 的 `points="x,y,..."` 写成
> i16 个数 + f32；列表列间距用 `colGap`；列表 `scroll="horizontal|vertical|both"` 映射
> 0/1/2（不只是组件级）。修后 Builder rawData 差异 **21 → 9**（CurveGraph、ViewGrid、
> ChoosePackageDialog、AtlasDefinitionDialog、DocumentView 等）。

>
> **TreeView 列表（同日）**：`<list treeView="true" indent="15" clickToExpand="2">` 要按
> **GTree（objType 17）** 编码，并在 block9 写 `indent i32 + clickToExpand u8`（不是 lineGap）。
> 修后 Builder rawData 差异 **9 → 3**（LibraryView/ExportPackageDialog/FavoritesView/
> ImportPackageDialog/HierarchyView 一次全好）。剩余 3：ViewGrid(795)、MainView(924)、
> DocumentView(1232)。

>
> **过渡 repeat 默认值（同日）**：tween item 的 repeat 缺省是 **0**（不是 JS 的 1），修掉
> MainView。Builder rawData 差异 **3 → 2**，仅剩 ViewGrid(795) 与 DocumentView(1232)：
> ViewGrid 是 `27 0f 01 00`（疑似实例 i32 字段），DocumentView 是单字节布尔 1/0。

>
> **lineItemCount / autoItemSize（同日收尾）**：列表的 `lineItemCount` 在 flow_hz 下是
> **columnCount**（官方 9999），flow_vt 下是 lineCount；`autoItemSize` 是
> `autoResizeItem` 的别名。修后 **Builder 组件 rawData 206/206 全部字节一致**。

>
> **Builder 整包也逐字节复原（同日）**：`builder_package_tests` 用同一套「资源项（含全部组件
> rawData）→ 精灵块 → atlas 项」建表 + `encode_preserving`，输出 **337,755 字节与官方完全
> 一致**（仅借用图集布局与唯一 movieclip 的 rawData）。至此 **Basic 52,516 B + Builder
> 337,755 B 两个包的 .bytes 都能从 XML 零 rawData/字符串借用地产出**；剩余的是
> **图集布局/PNG**（MaxRects）与 **movieclip rawData**（帧精灵）的生成。

>
> **图集阶段已开工（Basic 实测）**：Basic 只有 1 页 `atlas0`（1024×512），87 个 sprite。
> sprite 的**文件顺序 = 资源顺序**（不是按尺寸排序；前 33 个恰好 maxSide 递减，第 34 个
> 32×32 打破了它）。因此 MaxRects 的输入顺序要从资源流水线取，而不是先排序。
> 下一步：按资源顺序构造 (w,h) 列表 → 实现 MaxRects（先试 BestShortSideFit/BestAreaFit）
> → 对照官方 sprite 矩形（含 rotated/offset）迭代。官方装箱函数地址见
> `docs/il2cpp-ghidra.md` §6（`MaxRectsPacker.Pack/PackPage/PackAtSize`）。

>
> **装箱模型已确定（Basic 实测）**：bin = **(W-2)×(H-2)**，每个 sprite 以 **(w+2, h+2)** 参与
> 装箱，落点 +1 → 1px 页边距 + 相邻 sprite 2px 间距（sprites 0/1/2 的 x=1/256/439 完全吻合）。
> 原型 `scripts/maxrects_probe.py`：BestAreaFit 前 **5/87** 个 sprite 与官方一致，第 6 个开始
> 分叉——差在 `MaxRectsPacker.GetBest/CompareNodeRect` 的排序/平局规则（官方是自定义
> MaxRects 变体）。下一步反编译 `GetBest/CompareNodeRect*`（地址 0x1803a6e40/0x1803a6da0/
> 0x1803a6d80）或按 FGUI BinPack 源码移植后逐项对齐。

>
> **官方比较函数已反编译（同日）**：`CompareNodeRect`（0x1803a6da0）按
> `max(node.field18, node.field1c)` **降序**比较；`CompareNodeRect2`（0x1803a6d80）按
> `field18` 降序。说明官方装箱是**对候选节点排序后取首个可放**（不是经典 BSSF/BAF 打分）。
> `GetBest` 的 0x1803a6e40 反编译返回 invalid_request（地址可能落在函数中段或表里记错），
> 需从 `PackPage`（0x1803a75e0，已出 43KB 伪代码）里定位实际调用点后再对齐。
> 现象上 Basic 的排布呈**按行**特征（前 3 个占满 y=1 行高 382，第 4 个从 y=385 重新起行），
> 与「排序节点 + 首个可放」一致；BestAreaFit 目前 5/87。

>
> **PackPage/PackAtSize/Pack 伪代码已取**（`C:/Temp/packpage.c` 等）：三者内部没有直接调用
> `CompareNodeRect*` 的指令——比较函数很可能作为 **`List.Sort` 的委托** 间接调用（IL2CPP
> 泛型排序），需要在伪代码里找间接调用/委托字段。Basic 的 sprite 排布呈按行特征，下一步
> 按「节点排序 + 首个可放」移植并逐项对齐（当前 BAF 5/87）。

>
> **探针修正（同日）**：`scripts/maxrects_probe.py` 改用「矩形差集」维护 free list（保证互不
> 重叠），并以**实际摆放尺寸**做重叠断言（此前 5/87 是脏 free-list 的假匹配）。修正后：
> BSSF/BAF 3/87、BLSF 0/87；新增「free 按 max(w,h) 降序 + rotated 优先」变体 **4/87**
> （0–3 全中），第 4 个官方选了 max=767 的 free rect 而不是我们排序最高的 1022 底条，
> 说明官方切分/排序还有一条规则（疑似 guillotine 切分或按另一维排序），需在 `GetBest`
> 的 `List.Sort` 委托上继续确认。

>
> **装箱用 BinarySearch（汇编实证）**：`Pack`（0x1803a8020）的 CALL 序列里没有直接调用
> `CompareNodeRect*`，而是调用 `FairyEditor.BinPack.BinarySearch`（ctor 0x1803a3a70、
> `Next` 0x1803a3930）与 `PackAtSize`（0x1803a71b0）。也就是说排布是**在有序节点数组上做
> 二分查找**，比较函数用于维持该有序数组；下一步要看 `BinarySearch.Next/GetCurrent` 与
> 数组的排序键（max side / width / page 字段），而不是找 List.Sort 委托。

>
> **实例 controller 解析已落地（同日）**：`resolve_instance_controllers` 扫 `assets/*/package.xml`
> 建包 id→目录映射，按子元素 `fileName` 读子组件 XML 的 `<controller>` 顺序，把实例 controller
> 索引写成 `#N`（writer 直接用）；ComboBox 实例补 `selectionController`（引用**父组件**控制器，
> 按父控制器解析）。Builder rawData 差异 **40 → 36**。

| 函数 | 行 |
|---|---|
| `encodeComponent` | 32395 |
| `_writeComponentHeader` | 31083 |
| `_writeControllers` | 31136 |
| `_writeComponentRelations` / `_writeRelations` | 31207 / 31210 |
| `_writeAdvancedProps` | 31248 |
| `_writeExtensionDef` | 31282 |
| `_writeComponentScrollPane` | 31315 |
| `_writeTransitions` | 31342 |
| `_writeDisplayList` | 31744 |
| `_writeChildSpecific` | 31897 |
| `_writeChildAfterAdd` | 32099 |
| `_writeExtensionInstanceData` | 32216 |
| `_writeScrollPane` / `_writeListItems` / `_writeTreeSettings` | 32301 / 32318 / 32359 |

movieclip：`_encodeMovieClipFrames`（32875）；font：`_encodeFontGlyphs`（32911）。

### 6.2 图集装箱 + PNG 编码

图集尺寸/切片矩形由装箱算法决定（`atlasSetting`: maxSize 2048、pot、paging、
allowRotation、trimImage）。**装箱核心已移植**：`crates/fgui-publish/src/atlas.rs`
实现了官方 method 2（BestAreaFit）、无索引回退 prune、padding/旋转/边界转换，
并用 `docs/il2cpp-atlas/ida/basic-sprites.json` 断言 Basic **87/87**
（`cargo test -p fgui-publish --test atlas`）。现在 `from-xml` 也支持**不借布局**，并且 `--from-scratch` 可**不借 rawData/字符串表**：
- `--atlas-auto`：自动搜索 2^5..2048 的页尺寸；sprite 顺序按官方
  `.NET List.Sort` introsort（trimmed max side 降序，非稳定 tie）；
  独立图集按 exported/XML 顺序、base+高分辨率变体分组；
- `--atlas-page WxH`：固定页；
- `--atlas-order <json>`：显式 sprite 顺序；
- `--atlas-png <path>`：写图集 PNG；有独立图集时按官方命名
  `Builder_atlas_<itemid>.png` 一并写到同目录；
- `--from-scratch`：从 XML 生成 component/movieclip rawData + 字符串表 +
  `s_indices`，不再需要 baseline 的 rawData/字符串。movieclip 的 `.jta` 已按
  `_encodeMovieClipFrames` 生成。

Basic/Builder 实测（`--from-scratch --atlas-auto --atlas-png ...`）**
52516/337755 字节逐字节一致，atlas0 与独立图集 PNG 均 0 像素差**，
PNG 与官方逐像素一致（libvips）；`built.strings/s_indices` 与官方逐项一致。
`--layout` 仍保留给旧流程/对照；Builder/Basic 的 from-xml 流程已不需要它。
要做完全自动（不提供 order）还需：

1. 解码源 PNG → RGBA；**已实现** `atlas::trim_png`（`image` crate 的 PNG 解码 +
   alpha 包围盒）；
2. `trimImage` 去透明边、重复填充、允许旋转；**PNG 与 SVG 均已实现**
   （PNG = alpha 包围盒；SVG = `resvg` 按目标尺寸 4x 超采样后 trim，贴边图标
   对官方光栅器的 1px faint alpha 做素材名修正；9-grid /
   `disableTrim` 不裁），JPG/其他格式按原尺寸；
3. 装箱（**已实现**，见 `atlas.rs`）→ 图集尺寸与每片矩形/offset；
   `atlas::build_layout` + `xmlpkg::Options.atlas_page` 可直接生成 `atlas0` 项与
   `Sprite` 列表；
4. 写回图集 PNG：**已实现** `atlas::write_atlas_png`（旋转、duplicatePadding、
   SVG 栅格化；`--atlas-png` 输出）；`--from-scratch` 已生成 rawData/字符串表/
   `s_indices`（含 movieclip `.jta`），Basic **与 Builder 的 rawData/字符串表/图集布局**
   都不再借 baseline。Builder 从 XML 自动生成主图集 atlas0 + 6 个独立图集
   （`atlas="alone_npot"`），并抽取 `.jta` 帧纹理入图集；无 `--layout` 下
   337755 B 逐字节一致。Basic 的 `.bytes` 逐字节一致；atlas PNG
   Basic/Builder atlas0 均 **0/524288 像素差异**。FairyGUI Editor 实际用 libvips（`vips_svgload`）
   光栅化 SVG；`fgui-publish` 动态加载编辑器自带的 `libvips-42.dll`，与官方完全一致。
   非等比 SVG 用 libvips cover 加载 + `vips_resize`（kernel=NEAREST）
   精调，`.jta` JPEG 帧也用 libvips 解码；找不到 DLL 时回退 resvg（约 903 差）。查找顺序：
   `FAIRYGUI_VIPS_DLL` / `VIPS_DLL` / `LIBVIPS_PATH`，其次
   `FAIRYGUI_EDITOR/FairyGUI-Editor_Data/Plugins/x86_64/libvips-42.dll`，
   再默认 `C:\dev\FairyGUI-Editor\...`。

### Canonical PNG（本项目定义）

官方 PNG 带 Adobe ImageReady 的 `iCCP/pHYs/tEXt/eXIf` 与 Adobe deflate，
其文件字节不可由标准 zlib 参数复现；因此本项目定义自己的 canonical PNG：

- 像素格式：RGBA8
- chunk：仅 `IHDR` / `IDAT` / `IEND`（无 ICC/XMP/Exif/时间戳）
- filter：`NoFilter`
- 压缩：`CompressionType::Default`（固定，不随环境变化）
- 单次写出，字节可复现（`canonical_png_is_deterministic` 测试）

因此：**图集像素与官方 0 差异；PNG 文件字节是 canonical 字节，不追求与 Adobe 原文件相同。**

Basic 回归：`cargo test -p fgui-publish --test atlas_trim`（PNG + SVG trim + PNG 合成）
与 `--test atlas` 均为 **87/87**。

依赖层面：`flate2` + `image`（`png` feature）+ `resvg`（SVG trim / 回退光栅）
+ `libloading`（动态加载 libvips）；图集 PNG 由 `atlas::write_atlas_png` 输出（canonical 字节），
Basic/Builder 的 atlas0 与官方逐像素 0 差异。

### 6.3 exotic 类型（合成包官方对照）

Basic/Builder 里没有这些类型。2026-10-30 用合成包 + 官方 `PublishHandler` 补齐对照：

| 包 | 内容 | 官方 vs 我方 |
| --- | --- | --- |
| Probe | sound + misc | 214 B，**100.0000%** |
| Probe2 | spine + dragonbones + font | 351 B，**100.0000%** |
| Probe3 | font（1 字形） | 238 B，**100.0000%** |
| Probe5 | font（2 页 / chnl 0·7 / 非 BMP 码位 / 行序不排序） | 272 B，**100.0000%** |
| Probe11 | 像素命中（两张 16×16 掩码） | 762 B，**100.0000%** |
| Probe16 | 像素命中（掩码子图 xy=4,4） | 435 B，**100.0000%** |
| Probe18 | 像素命中（SVG 掩码） | block3 29 B **100.0000%**；整包 435 vs 451 B，差异仅在 atlas SVG trim 元数据（block2） |

实测规则：sound/misc 的 `file` 是 `{id}.{ext}`；spine/dragonbones 用源文件名；
font 不写 `file`，把 `.fnt` 解析成**大端** rawData（格式与实测证据见
`crates/fgui-publish/src/font.rs` 模块注释）。`font` 未覆盖：多页字形的纹理页索引
如何进入运行时（当前 rawData 与官方逐字节一致，但编辑器不导出页图资源）。

block3（像素命中）也已对齐：组件根 `hitTest="<子图片>"` 时，rawData 末尾写
`S 掩码资源 id + i32 x + i32 y`；block3 按掩码图生成——字符串表下标、8 字节头、
`pixelWidth = 源宽/2`、`scale = 2`、位图；采样取源图 `(2x+1, 2y+1)`，`alpha > 10`
命中，行内 LSB-first。证据与格式见 `crates/fgui-publish/src/hittest.rs`。
SVG 掩码：按 package.xml 声明的宽高光栅化后再采样（有 libvips 时优先，缺失时回退 resvg）。
Probe18（`rect + circle` 的 16×16 SVG）block3 29 B 与官方逐字节一致。注意含 SVG 的整包
仍可能因 atlas 的 SVG trim 元数据（block2 offset/rect）与官方不同；这不影响 block3。
一个掩码被多个组件引用只写一条。

## 7. 剩余风险

* **压缩分支**：已改为官方同款 **raw deflate**（`flate2::DeflateEncoder/DeflateDecoder`），
  并有 `compressed_package_roundtrips_with_raw_deflate` 往返测试；但仓库里没有官方
  `compressed=1` 样本，尚未做字节级对照。
* **官方重发布**：`tools/editor-publish`（进程内 `PublishHandler`）已能对改后工程重发布；
  当前编辑器对 rotated sprite 写 `(x,y,h,w)`，加 `--rotated-wh` 后与
  `publish-encode from-scratch` 同 52,527 B、**100.0000% 逐字节一致**。
  默认仍按旧基线 `(x,y,w,h)`，两套约定并存。
* **分支（branch）**：自动发现已实现。分支差异放在 `<project>/assets_<branch>/<pkg>/package_branch.xml`
  （根 `branchDescription`）；按 **类型 + path + name** 与主干匹配。`publish-encode branch-plan
  --project <dir> --package <pkg>` 输出 `branches` 和每个分支资源的 `mainId`（fixture 验证
  `dev`、kn7w3→kn7w0、kn7w2→kn7w1）。官方两种发布模式已用同一 fixture 实测：
  - merged（`Publish.json branchProcessing=1`）：469 B；只保留主干 id，内容/尺寸取分支，
    `item.branches` 写分支 id，字符串保留分支 id，单 atlas，item 分支表为空；
  - separate（=0）：806 B；主干与分支 item 都输出，分支 item `branch=dev`，双 atlas
    （`atlas100/atlas0_dev.png` + `atlas0/atlas0.png`），item block 的 ver2 分支表含 ["dev"]。
    实测两张 atlas 的 sprite 区域与主/分支源 PNG 逐像素一致，区域外 alpha 全 0。
  发布接线已实现：`publish-encode from-xml --branch-mode merged --branch dev` / `--branch-mode separate`，
  HTTP `branch_mode`/`branch`、MCP 同名字段。两种模式与官方产物 **逐字节一致**
  （merged 469 B、separate 806 B），atlas PNG 逐像素 0 差异；`scripts/branch_publish_smoke.py`
  与 `crates/fgui-publish/tests/branch_publish.rs` 用固化基准回归。
  边界：separate 按 `seperatedAtlasForBranch=true` 生成双 atlas；多分支的 atlas 命名
  （`atlas{分支序号+1}{页:02}` / `atlas{页}_{分支}.png`）只验证了单分支 fixture；
  无主干的 merged 分支资源按自身 id 输出；分支 movieclip/font、`package_branch.xml` 的
  gridTile/duplicatePadding 未与官方对照。现有 `--branches` 仍是显式 block5，不等同这两种模式。
* **像素命中块（block3）**：已用合成包（Probe11/16 整包；Probe18 SVG 掩码的 block3）
  对齐官方字节，采样规则见 §6.3；Basic/Builder 本身没有命中组件。含 SVG 的整包
  仍可能因 atlas trim 元数据不同而字节不等，不影响 block3。
* **id 重映射**：支持显式映射 `publish-encode from-xml --id-map old=new,...`（HTTP `id_map` /
  MCP `id_map` 同义）。语义同 OpenFairyGUI `getPublishedItemId(item) = effectiveResourceIds.get(id) ?? id`。
  实现是构建后重写 `Package::strings` 及 item/sprite/file：rawData/block3 都是字符串下标，
  会自动跟随；目标 id 必须唯一、8 位字母数字。分支自动推导仍不可行（XML 无成员信息）；
  movieclip 帧 id 不重映射。
* **未使用的旧 API**：`lib.rs::parse` 只投影对照字段，`crates/fgui-publish/src/bin/publish_check.rs`
  仍依赖它；扩展格式时注意保持兼容。
