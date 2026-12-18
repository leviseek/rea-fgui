# 分类型复验宽高

[逐项来源](inherited-size.md) · [原生基线](evidence/sweep-native.tsv) · [继承修复后](evidence/sweep-inherited.tsv) · [官方记录](evidence/sweep-official.tsv)

[普通文本测量后](evidence/sweep-text.tsv) 解决 662 个差异轴；[按钮和关联复测](evidence/sweep-relations.tsv) 覆盖 288 个文档、2687 个子项，历史 725 个差异轴已解决 724 个，当时仅 TimelineView.n30 宽度不同。[控制器首次打开复测](evidence/controller-pages.tsv) 后，[原生全量回读](evidence/sweep-pages.tsv) 的 725 个历史差异轴全部解决，无新增差异或重排。

[6.1.4 延迟复测](evidence/stable-sizes.tsv)：59 个文档的 125 个显式尺寸对象在打开时、约 100 ms、约 300 ms 回读全部一致，均复现原始差异。

下表细分 SWEEP-WH，宽高可同时出错。显式尺寸仅取至少一维不同的基线对象。0 不表示该类型全工程通过。复验时用本次数据中的 URL 和子项 ID 作为固定输入，比较同一时点的 width、height。对象清单见 [省略尺寸](data/inherited-size.jsonl) 和 [显式尺寸](data/explicit-size.jsonl) 的 features 字段。

类型 | 轴 | 样本数 | 差异数 | 调查 ID | 取值关系
--- | --- | --- | --- | --- | ---
组件省略尺寸 | 宽度 | 219 | 0 | SIZE-COMPONENT-WIDTH | 原 219 个差异轴全部与官方同步读值一致
组件省略尺寸 | 高度 | 219 | 0 | SIZE-COMPONENT-HEIGHT | 原 219 个差异轴全部与官方同步读值一致
位图省略尺寸 | 宽度 | 40 | 0 | SIZE-PNG-WIDTH | 原 40 个差异轴全部与官方同步读值一致
位图省略尺寸 | 高度 | 40 | 0 | SIZE-PNG-HEIGHT | 原 40 个差异轴全部与官方同步读值一致
矢量图省略尺寸 | 宽度 | 20 | 0 | SIZE-SVG-WIDTH | 原 20 个差异轴全部与官方同步读值一致
矢量图省略尺寸 | 高度 | 20 | 0 | SIZE-SVG-HEIGHT | 原 20 个差异轴全部与官方同步读值一致
显式尺寸组件 | 宽度 | 59 | 0 | SIZE-EXPLICIT-COMPONENT-WIDTH | 原 59 个宽度差异全部与官方同步读值一致
显式尺寸组件 | 高度 | 59 | 0 | — | 仅指本批子集
显式尺寸普通文本 | 宽度 | 63 | 0 | SIZE-EXPLICIT-TEXT-WIDTH | 原 47 个宽度差异全部与官方同步读值一致
显式尺寸普通文本 | 高度 | 63 | 0 | SIZE-EXPLICIT-TEXT-HEIGHT | 原 58 个高度差异全部与官方同步读值一致
显式尺寸富文本 | 宽度 | 2 | 0 | SIZE-EXPLICIT-RICH-WIDTH | 原 1 个宽度差异全部与官方同步读值一致
显式尺寸富文本 | 高度 | 2 | 0 | SIZE-EXPLICIT-RICH-HEIGHT | 原 1 个高度差异全部与官方同步读值一致
显式尺寸图形 | 宽度 | 1 | 0 | SIZE-EXPLICIT-GRAPH-WIDTH | 原 1 个宽度差异全部与官方同步读值一致
显式尺寸图形 | 高度 | 1 | 0 | — | 仅指本批子集

## 内容变化对照

[只改文本或标题为 A](evidence/size-content.tsv)，XML 尺寸不变。RelationLabel 只修改 n12_gj1q，另两项通过 width-width 关联跟随。结果为官方读值，不等于原生已对齐。

文档 | 子项 | 原内容 | 改后
--- | --- | --- | ---
Builder/dialogs/DownloadDialog.xml | n9 | 124×19 | 11×19
Builder/dialogs/MultiImageEditDialog.xml | n39 | 71×19 | 30×19
Builder/RecentItem.xml | n0_et85 | 170×24 | 14×24
Builder/inspectors/RelationLabel.xml | n12_gj1q | 53×24 | 17×24
Builder/inspectors/RelationLabel.xml | n14_gj1q | 71×24 | 35×24
Builder/inspectors/RelationLabel.xml | n15_erjf | 52×1 | 16×1
