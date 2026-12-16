# 分类型复验宽高

[逐项来源](inherited-size.md) · [原生记录](evidence/sweep-native.tsv) · [官方记录](evidence/sweep-official.tsv)

下表细分 SWEEP-WH，宽高可同时出错。显式尺寸仅取至少一维不同的基线对象。0 不表示该类型全工程通过。复验时用本次数据中的 URL 和子项 ID 作为固定输入，比较同一时点的 width、height。对象清单见 [省略尺寸](data/inherited-size.jsonl) 和 [显式尺寸](data/explicit-size.jsonl) 的 features 字段。

类型 | 轴 | 样本数 | 差异数 | 调查 ID | 取值关系
--- | --- | --- | --- | --- | ---
组件省略尺寸 | 宽度 | 219 | 219 | SIZE-COMPONENT-WIDTH | 219 个宽度差异，原生 nil 219 个；官方与源组件根 size相等 219 个
组件省略尺寸 | 高度 | 219 | 219 | SIZE-COMPONENT-HEIGHT | 219 个高度差异，原生 nil 219 个；官方与源组件根 size相等 219 个
位图省略尺寸 | 宽度 | 40 | 40 | SIZE-PNG-WIDTH | 40 个宽度差异，原生 nil 40 个；官方与PNG 像素宽高相等 40 个
位图省略尺寸 | 高度 | 40 | 40 | SIZE-PNG-HEIGHT | 40 个高度差异，原生 nil 40 个；官方与PNG 像素宽高相等 40 个
矢量图省略尺寸 | 宽度 | 20 | 20 | SIZE-SVG-WIDTH | 20 个宽度差异，原生 nil 20 个；官方与package.xml 登记宽高相等 20 个
矢量图省略尺寸 | 高度 | 20 | 20 | SIZE-SVG-HEIGHT | 20 个高度差异，原生 nil 20 个；官方与package.xml 登记宽高相等 20 个
显式尺寸组件 | 宽度 | 59 | 59 | SIZE-EXPLICIT-COMPONENT-WIDTH | 59 个宽度差异，原生 nil 0 个；原生与组件实例 XML相等 59 个
显式尺寸组件 | 高度 | 59 | 0 | — | 仅指本批子集
显式尺寸普通文本 | 宽度 | 63 | 47 | SIZE-EXPLICIT-TEXT-WIDTH | 47 个宽度差异，原生 nil 0 个；原生与文本 XML相等 47 个
显式尺寸普通文本 | 高度 | 63 | 58 | SIZE-EXPLICIT-TEXT-HEIGHT | 58 个高度差异，原生 nil 0 个；原生与文本 XML相等 58 个
显式尺寸富文本 | 宽度 | 2 | 1 | SIZE-EXPLICIT-RICH-WIDTH | 1 个宽度差异，原生 nil 0 个；原生与富文本 XML相等 1 个
显式尺寸富文本 | 高度 | 2 | 1 | SIZE-EXPLICIT-RICH-HEIGHT | 1 个高度差异，原生 nil 0 个；原生与富文本 XML相等 1 个
显式尺寸图形 | 宽度 | 1 | 1 | SIZE-EXPLICIT-GRAPH-WIDTH | 1 个宽度差异，原生 nil 0 个；原生与图形 XML相等 1 个
显式尺寸图形 | 高度 | 1 | 0 | — | 仅指本批子集
