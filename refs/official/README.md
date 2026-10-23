# 官方截图基线

把**官方编辑器**里同一组件的截图放在这里，文件名与 `refs/ours/` 一致：

```
<包>__<组件去掉 .xml、目录斜杠换下划线>.png
Basic__Button.png
Basic__WindowFrame.png
Builder__MainView.png
```

## 怎么截

1. 官方编辑器打开工程 → 双击组件进入编辑视图；
2. 关掉选中框/网格/参考线（视图菜单），缩放到 **100%**；
3. 只截组件矩形区域（不要带编辑器边框），存为 PNG；
4. 放到本目录，然后跑：

```bash
node scripts/baseline.mjs \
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
