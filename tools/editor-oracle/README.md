# editor-oracle

在官方 FairyGUI Editor 进程内直接调用 `FairyEditor.BinPack.MaxRects`，导出逐步
`PLACE` 与 `freeRectangles`。用于给 MaxRects 逆向提供运行时真值，不依赖 OS 输入。

## 前置

- `C:/dev/FairyGUI-Editor` 可用（IDA 反编译目标是同一个 `GameAssembly.dll`）。
- 一个可写的工程副本（不要改 `D:/git-clone/future_lab/fgui_lab`）。
  工程里要有 `Basic` 包或你自己的测试包。

## 使用

1. 把本目录复制到工程 `<project>/plugins/editor-oracle`。
2. 生成 `C:/Temp/maxrects-oracle-input.txt`，每行：

   ```
   <spriteIndex> <internalWidth> <internalHeight>
   ```

   `internalWidth/Height` 是 **已含 padding** 的尺寸（Basic 为 trimmed + 2）；
   顺序就是 `MaxRects.Insert` 的输入顺序。
3. 打开工程：`FairyGUI-Editor.exe "<project>/xxx.fairy"`。
4. 插件 0.8s 后运行并退出；结果写入 `C:/Temp/maxrects-oracle.log`：
   - `PLACE i x y w h rot`：第 i 次插入的官方放置（内部坐标，output = x+1/y+1，size-2）
   - `FREE i ...`：插入后 `MaxRects.freeRectangles` 的逐项转储

## 注意

- Lua API 的 `CS.FairyEditor.BinPack.MaxRects.New()` 在运行时**未注册**；本插件用
  `CS.System.Type.GetType(...)` + `Activator.CreateInstance` 构造。
- `GetResult().remainingRects` 在 `Insert` 路径是 nil；free list 通过反射私有字段
  `freeRectangles`（`BindingFlags = NonPublic | Instance = 36`）读取。
- 插件中的 `mr:Init(1022, 510)` 只是旧版示例；Basic 官方对齐值见下节
  （内部 bin 为 1024x512）。

## Basic 的实际对齐参数（2026-10-27）

- `PackSettings`: `padding=2, rotation=true, fast=true, edgePadding=false,
  duplicatePadding=false, pot=true, mof=true, min=16x16, max=2048x2048, multiPage=true`。
- 输入列表：`PublishHandler._sprites` 顺序（已发布 sprite 表顺序）；尺寸取
  `SpriteInfo.width/height`（trimmed）+ 2；`duplicatePadding=true`、`rotationForbiden=false`。
- 内部 bin：**1024x512**（不是 1022x510）。
- `MaxRectsPacker.Pack` 实跑：87/87，`occupancy=0.67977333068848`。
