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

> 2026-10-25 21:46 启动；约 23 分钟 CPU、2.5 GB 常驻，仍在分析。Ghidra 对 45 MB IL2CPP 的
> 全量 auto-analysis 是小时级，**先落证据再取函数**。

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

## 4. 下一步

1. Ghidra 分析完成后取 `binary_overview`（函数/段/导入导出）+ 证据；
2. 解析 metadata v29 的 methods/typeDefinitions + DLL 的 `Il2CppCodeRegistration`/`Il2CppCodeGenModule`，
   建立“方法名 → 地址”表（最小实现，只保留名称含 `FairyEditor`/`Package`/`Publish`/`Binary` 的项）；
3. 反编译发布写入函数，逐字段对照 `docs/publish-write.md` §6.1 与 JS 参考；有差异再修 `rawdata.rs`；
4. 用同一张表核对图集装箱/PNG（pngquant）与分支处理。