# 官方截图基线

把**官方编辑器**里同一组件的截图放在这里，文件名与 `refs/ours/` 一致：

```
<包>__<组件去掉 .xml、目录斜杠换下划线>.png
Basic__Button.png
Basic__WindowFrame.png
Builder__MainView.png
```

## 怎么截

当前 6 张基线图由 `tools/editor-capture/` 插件生成，不是手工截屏：

1. 把 `tools/editor-capture/` 复制到目标工程的 `plugins/rea-capture/`；
2. `FairyGUI-Editor.exe "C:\path\to\project\xxx.fairy"` 打开工程，插件自动逐组件抓 `doc.content`；
3. 插件会移出 `type=empty` 的 graph 设计占位（虚线框/「Graph」标签），并隐藏包装容器里
   `index >= 1` 的 `FairyGUI.Shape` 设计态描边（保留第 0 个子节点），截完先恢复 Shape、再恢复 graph；
4. 产物写到 `C:/Temp/fgui-official/<包>__<组件>.png`，复制到本目录，然后跑：

```bash
node scripts/baseline.mjs \
  --project C:/Temp/fgui-baseline \
  --components "Basic/Button.xml,Basic/WindowFrame.xml" \
  --outdir refs/ours --refdir refs/official
```

输出会逐条给 `PASS/FAIL` 和差异比例；差异图可用

```bash
./target/release/imgdiff.exe --a refs/official/Basic__Button.png --b refs/ours/Basic__Button.png --out /tmp/diff.png
```

## 注意

- 官方编辑器截图是 **sRGB 直出**，若你的显示器开了缩放，请用系统截图工具而不是手机拍屏；
- 首轮基线建议只挑 **5–10 个有代表性的组件**（纯图、纯文本、九宫格、列表项、弹窗），
  先确认测量尺子本身可信，再扩面。
