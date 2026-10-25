# FairyGUI-Editor IL2CPP 深挖（Ghidra / REA）

> 目的：对官方编辑器本体（`GameAssembly.dll`）做静态深挖，核对/补齐发布管线与编辑器行为的实现细节。
> 2026-10-25 主人明确要求“对 IL2CPP 本体做 Ghidra 深挖”，**本文件记录这一次越过了
> `docs/fgui-editor-rewrite-assessment.md` §8 的“不要反编译 GameAssembly”自律条款**；
> 只做静态分析、不搬运代码，结论用于格式核对。

## 1. 目标与环境

| 项 | 值 |
| --- | --- |
| 目标 | `C:\dev\FairyGUI-Editor\GameAssembly.dll`（45,874,176 B） |
| 元数据 | `FairyGUI-Editor_Data\il2cpp_data\Metadata\global-metadata.dat`（11,307,680 B，**v29**） |
| 反汇编 | Ghidra 12.1.4（headless + decompiler，Java 21） |
| REA | rea-agents 6.7.0（provider `ghidra`；`REA_GHIDRA_STARTUP_TIMEOUT_MS` 默认 330s → 调到 1h） |
| 内存 | 34 GB 物理；`GHIDRA_HEADLESS_MAXMEM=12G` |

启动命令（后台，输出落 `C:/Temp/rea-ga-analyze.json`）：

```bash
GHIDRA_HEADLESS_MAXMEM=12G REA_GHIDRA_STARTUP_TIMEOUT_MS=3600000 \
  rea analyze "C:/dev/FairyGUI-Editor/GameAssembly.dll" \
  --provider ghidra --format json --full-output
```

> 2026-10-25 21:46 启动，22:19 完成（**35.4 分钟**，~2.5 GB）。证据 `ev_187b4b61…`，
> authority `shipped-artifact`：`image_base=0x180000000`，段 `.text` 3.16MB / **`il2cpp` 30.44MB** /
> `.rdata` 7.66MB / `.data` 5.10MB；**108,503 functions / 8,460 defined strings**。
> 注意 REA 的 CLI 会话是 **ephemeral** 的（进程退出即丢库），后续查询要开常驻 MCP 会话。

## 2. 元数据事实（已核）

`global-metadata.dat` v29 的关键表：

| 表 | 偏移 | 大小 |
| --- | --- | --- |
| string（名字表） | 621,168 | 1,659,704 |
| methods（方法定义） | 2,694,936 | 3,086,272 |
| typeDefinitions | 9,253,236 | 1,089,616 |
| images | 10,342,852 | 2,920 |
| assemblies | 10,345,772 | 4,672 |
| exportedTypeDefinitions | 11,297,208 | 10,472 |

字符串表里已见：`FGUI`、`PublishHandler`、`onPublish`、`RawData`、`ToBinary`、`UIPackage`。
**DLL 本体不含这些字符串**（IL2CPP 把字面量全部搬进 metadata），所以单靠 Ghidra 字符串搜索
定位不到发布器；需要“方法名 → codegen 函数指针”的映射（Il2CppDumper 类工具，下一步自写最小解析）。

## 3. 已就绪的旁证

- `StreamingAssets/Scripts/Puerts/editor.d.ts`：`FairyEditor.PublishHandler`、`PackageItem.rawData: ByteBuffer`、
  `Serialize($forPublish?: boolean): XML`、`LoadForPublish($trim)`、`PublishSettings`（atlasSetting 等）。
- 在线编辑器 JS 参考：`C:/Temp/fgui-online/.../openfairygui-backend-browser.js`（REA evidence
  `ev_d350b1d7…`，shipped-artifact）；`rawdata.rs` 的 73 字节空组件已逐字节对齐。
- `StreamingAssets/Tools/pngquant/`：官方图集 PNG 走 pngquant（图集装箱阶段的线索）。

## 4. IL2CPP 方法 → 地址映射（已打通）

Ghidra 的字符串/函数搜索证实：DLL 里没有 `FGUI` / `publish` / `Package` 这类名字（8,460 个
 defined strings 全是 .NET/Unity 内部串；`search_procedures` 的 `Publish`/`Package` 都是 0 命中），
所以必须走 IL2CPP 的 codegen 映射。`scripts/il2cpp-map.py` 已实现（纯 stdlib）：

1. 解析 metadata v29（96,446 methods / 12,382 types / 73 images）；
2. DLL 里 `Assembly-CSharp.dll` 字符串 → 唯一指针 = `Il2CppCodeGenModule.moduleName`
   （VA `0x182117eb0`）；`methodPointerCount=5612`（与 metadata 求和一致）→
   `methodPointers` @ `0x182798520`；
3. 按 image 的 `typeStart/typeCount` 求方法区间 `[40898, 46510)`，逐方法输出 `idx,ns,type,method,token,addr`。

关键地址（Assembly-CSharp，preferred VA）：

| 方法 | 地址 |
| --- | --- |
| `FairyEditor.PublishHandler.EncodeBinary` | `0x180560be0` |
| `PublishHandler.EncodeObject` | `0x180565d70` |
| `PublishHandler.WriteResourceItem` | `0x180573840` |
| `PublishHandler.WriteString` | `0x180574b80` |
| `PublishHandler.WriteCount` | `0x1805737e0` |
| `PublishHandler.WriteSegmentPos` | `0x180574ae0` |
| `PublishHandler.EncodeController` / `EncodeRelations` / `EncodeTransition` | `0x180562f50` / `0x18056a3e0` / `0x18056c4d0` |
| `PublishHandler.AddToAtlas` / `CreateBins` / `PackSinglePage` | `0x18055b240` / `0x18055f3d0` / `0x18056f2a0` |
| `PublishHandler.CreateBin` / `AddSprite`×2 / `CreateOutput` | `0x18055e270` / `0x18055af50`,`0x18055b050` / `0x18055f4a0` |
| `FairyEditor.FPackageItem.Serialize` | `0x1805314f0` |
| `FairyEditor.FPackage.Save` | `0x18052da00` |
| `FairyEditor.BytesWriter.WriteInt` / `WriteShort` / `WriteBytes` | `0x18038ddd0` / `0x18038df40` / `0x18038dae0` |

**映射自证**（capstone 反汇编，不依赖 Ghidra）：

- `WriteString`：`0xfffe`（null）/ `0xfffd`（空串）常量 + 调 `WriteShort`（2 字节大端），与 JS 的 `writeSEx` 一致；
- `WriteInt`：4 次 `sar 0x18/0x10/0x8/0` 后逐字节写，确认**大端**；
- `WriteCount`：先用 `WriteShort` 写占位、再回填（对应 JS 的 `WriteCount` + `WriteSegmentPos`）。

## 5. 官方 rawData 写入器（已对上）

调用关系（capstone 反汇编 + 映射表）：

```
EncodeBinary (0x180560be0)        # 包级：容器 + 资源遍历
  └─ WriteResourceItem (0x180573840)
       ├─ AddComponent (0x1805586f0)   # 组件 rawData（8 块）
       ├─ AddMovieClip (0x18055a7b0)
       └─ AddFont (0x18055a0c0)
AddComponent
  ├─ EncodeController (0x180562f50)
  ├─ EncodeObject (0x180565d70)      # 显示列表逐个对象
  ├─ EncodeRelations (0x18056a3e0)
  ├─ EncodeTransition (0x18056c4d0)
  ├─ EncodeScrollPane (0x18056aa50)
  └─ AddAllBranches / MergeBranch / AddToAtlas
```

`AddComponent` 开头的指令序列（与 JS `encodeComponent` / `rawdata.rs` **逐条对上**）：

```asm
WriteByte(8)            ; 块数
WriteBoolean(0)         ; useShortOffsets = false
8 × WriteInt(0)         ; 8 个 u32 块偏移占位
block0 = 当前 pos (34)  ; set_position(2) + WriteInt(34)
...组件头: WriteInt(w), WriteInt(h), Boolean(restrict)+4×Int,
   Boolean(pivot)+2×Float+Boolean, Boolean(margin)+4×Int, WriteByte(overflow)
block1 = 47             ; 控制器数占位 + EncodeController 循环 + 回填
block2 = 49             ; 显示列表数占位 + EncodeObject 循环 + 回填
block3 = ...            ; EncodeRelations
block4 = ...            ; customData(0xfffe) / opaque / mask / hitTest / 两个 stage 音效
block5 = ...            ; EncodeTransition
block6 = ...            ; 扩展定义（0x21 起头的枚举/子块）
block7 = ...            ; EncodeScrollPane（仅 overflow==scroll）
```

结论：官方对 Basic/Builder 用的是 **u32 块偏移**（头部第二字节 0）；官方的 `AddComponent`
与 `rawdata.rs` 的块顺序、偏移基准（相对 buffer 起点）一致；`WriteResourceItem` 负责按资源
类型分派（component / movieclip / font），包级容器由 `EncodeBinary` 写。

**显示列表子块（`EncodeObject`，Ghidra 伪代码逐条对上 JS `_writeDisplayList`）**：

```c
WriteByte(CHILD_BLOCKS);            // 7；List=9、Tree=10（类型 switch 判定）
WriteBoolean(1);
CHILD_BLOCKS × WriteShort(0);       // 子块偏移占位（u16）
WriteSegmentPos(...);               // 回填子块起始
WriteByte(objType);                 // 类型 switch：0/1/2/3/4/5/6/7/8/9/10/0x11/0x12
WriteString(src), WriteString(pkgId), WriteString(id), WriteString(name);
WriteInt(x), WriteInt(y);
WriteBoolean(hasSize) + 2×Int;      // 尺寸
WriteBoolean(hasRestrict) + 4×Int;  // min/max W/H
...
```

这与 JS 的 `writeUint8(CHILD_BLOCKS) / writeUint8(1) / CHILD_BLOCKS×writeUint16(0) /
objType / src / packageId / id / name / x / y / size / restrictSize` 完全一致。

## 6. 图集 / PNG 管线（已定位）

调用关系（capstone 反汇编 + 全程序集映射）：

```
AddToAtlas / AddSprite (0x18055b240 / 0x18055af50,0x18055b050)
  └─ CreateBins (0x18055f3d0)        # 图集页/描述 XML
  └─ PackSinglePage (0x18056f2a0)    # MaxRects 装箱
       ├─ MaxRectsPacker.GetNextPowerOfTwo (0x1803a6e60)
       └─ PackedPage..ctor (0x1803ac2c0)
  └─ CreateBin (0x18055e270)         # 切片图像合成
       ├─ VImage.Crop / Rotate / Embed / Composite / ExtractAlpha (vips)
       ├─ VImage.New / Dispose
       └─ ImageUtil.Quantize (0x180394da0 / 0x180394b30)
  └─ CreateOutput (0x18055f4a0)      # 输出 XML/二进制描述
```

关键地址：

| 方法 | 地址 |
| --- | --- |
| `FairyEditor.BinPack.MaxRectsPacker.Pack` / `PackPage` / `PackAtSize` | `0x1803a8020` / `0x1803a75e0` / `0x1803a71b0` |
| `MaxRectsPacker.GetBest` / `InitSizeSchemes` / `GetNextPowerOfTwo` | `0x1803a6e40` / `0x1803a6e80` / `0x1803a6e60` |
| `FairyEditor.BinPack.PackedPage..ctor` | `0x1803ac2c0` |
| `VImage.Crop` / `Rotate` / `Embed` / `Composite` / `ExtractAlpha` | `0x1803b4600` / `0x1803b71c0` / `0x1803b4a90` / `0x1803b3870` / `0x1803b4e90` |
| `ImageUtil.Quantize` | `0x180394da0` / `0x180394b30` |
| `PublishHandler.CreateBins` / `CreateBin` / `PackSinglePage` / `CreateOutput` | `0x18055f3d0` / `0x18055e270` / `0x18056f2a0` / `0x18055f4a0` |

结论：官方图集是 **MaxRects 装箱（2 的幂尺寸）+ vips 切片/旋转/嵌入 + `ImageUtil.Quantize`**；
编辑器自带 `StreamingAssets/Tools/pngquant` 对应量化这一步。当前 `fgui-publish` 仍用
`--layout` 借官方布局，实现真发布时按这条链补 MaxRects + PNG 量化/编码。

## 7. 下一步

1. ~~常驻 Ghidra 反编译~~ 已完成：`EncodeBinary` / `EncodeObject` / `WriteResourceItem` /
   `FPackageItem.Serialize` / 4 个 BytesWriter 方法已出伪代码（`C:/Temp/pseudo/`）；
2. 逐字段对照 `EncodeObject` 与 JS 的 `_writeChildSpecific` / `_writeChildAfterAdd`（对象类型 switch、
   gear/relation/自定义属性/`EncodeColor`/`EncodeAlign`/`EncodeLoaderFill`），有差异再补 `rawdata.rs`；
3. 用同一张表核对**图集装箱/PNG**（`AddToAtlas` / `CreateBins` / `PackSinglePage` / `CreateBin` /
   `CreateOutput`；编辑器自带 `pngquant`）与分支处理（`AddAllBranches` / `MergeBranch`）。