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

这不是完整的 PSD/Spine 导入：PSD 还需要图层解析、切图、组件树生成；Spine
还需要 `.atlas` / 纹理关联与预览。下一步在同一个登记层上增加专用 importer。
