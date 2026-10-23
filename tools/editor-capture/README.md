# 官方编辑器抓图插件（REA Capture）

把本目录整个复制到目标工程的 `<工程>/plugins/rea-capture/`，然后用编辑器打开工程：

```bash
FairyGUI-Editor.exe "C:\path\to\project\xxx.fairy"
```

插件在工程打开后自动：建组件对象 → 挂到 GRoot（移出可视区）→ 等 0.4s →
`FairyGUI.CaptureCamera` 渲染 → `EncodeToPNG` 写盘 → 退出。

- 输出：`C:/Temp/fgui-official/<包>__<组件>.png`（改脚本顶部 `OUT` / `TARGETS`）
- 日志：`C:/Temp/fgui-capture.log`

## 为什么不用 CLI batchmode

`-batchmode` 是**付费专业版**功能：实测返回
`UserActionException: This feature is only avaliable in professional FairyGUI-Editor.`
`-script` 同样不生效。但**把 `.fairy` 路径作为唯一参数传给 exe**（等价于双击工程文件）
可以直接打开工程，插件随即加载——全程无 OS 输入合成。

## 注意事项

- 抓图前把 `assets/` 里被前面测试改过的组件恢复（本项目用副本 `C:/Temp/fgui-p1`）；
- 抓的是**默认控制器页**、100% 缩放、无编辑器辅助线（CaptureCamera 直接渲染对象）；
- 与官方"编辑器视图"截图相比，这套抓图**不含**网格/选中框，更适合做像素基线。
