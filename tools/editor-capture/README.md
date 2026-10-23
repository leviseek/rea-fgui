# 官方编辑器抓图插件（REA Capture）

把本目录整个复制到目标工程的 `<工程>/plugins/rea-capture/`，然后用编辑器打开工程：

```bash
FairyGUI-Editor.exe "C:\path\to\project\xxx.fairy"
```

插件在工程打开后自动：**打开组件文档**（`docView:OpenDocument`）→ 等 0.5s →
遍历 `doc.content`，把 `type=empty` / 无填充无描边的 `<graph>` 设计占位从显示列表移除 →
抓 **`doc.content`**（文档自己的渲染，含动态字体文字）→ `EncodeToPNG` 写盘 →
把移除的 graph 按原父节点/索引放回 → 退出。

> 关键 1：不要抓 `UIPackage.CreateObject` 出来的运行时对象——那条路径**永远抓不到动态字体文字**
> （实测四种绕法全失败）。文档的 `content` 才是编辑器真正渲染的东西。
>
> 关键 2：编辑器会把空 graph 画成虚线框 +「Graph」标签，这不是运行时 UI；不清理就会把设计占位
> 混进官方基线（WindowFrame 曾因此虚高 2.6 个百分点）。

- 输出：`C:/Temp/fgui-official/<包>__<组件>.png`（自动去掉 `.xml`；改脚本顶部 `OUT` / `TARGETS`）
- 日志：`C:/Temp/fgui-capture.log`，每个组件会记录 `blank graphs hidden: N`
- 文本度量：`C:/Temp/fgui-text-metrics.log` —— 截图前遍历 `doc.content` 的 text 子对象，直接记录
  `FairyGUI.TextField.textWidth / textHeight / lines`（行的 `y / height / baseline`），
  用于核对行框模型。

## 为什么不用 CLI batchmode

`-batchmode` 是**付费专业版**功能：实测返回
`UserActionException: This feature is only avaliable in professional FairyGUI-Editor.`
`-script` 同样不生效。但**把 `.fairy` 路径作为唯一参数传给 exe**（等价于双击工程文件）
可以直接打开工程，插件随即加载——全程无 OS 输入合成。

## 注意事项

- 抓图前把 `assets/` 里被前面测试改过的组件恢复（本项目用副本 `C:/Temp/fgui-p1`）；
- 抓的是**默认控制器页**、100% 缩放、无编辑器辅助线（CaptureCamera 直接渲染对象）；
- 与官方"编辑器视图"截图相比，这套抓图**不含**网格/选中框，更适合做像素基线。
