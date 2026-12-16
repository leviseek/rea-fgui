# 尺寸回读与源文件对照

省略 size 的组件和图片共 279 个，原生至少一维为 nil 的有 279 个。在这批 nil 样本中，官方读值等于源尺寸 259 个，不等 20 个，未解析 0 个；跨包 169 个，去重后涉及 75 个源资源。另有 125 个显式 size 读值不同，其中原生与 XML 相等 125 个。

按父组件 URL 和子项 ID 对照 [官方](evidence/sweep-official.tsv) 与 [原生](evidence/sweep-native.tsv) 同步记录。省略 size 时按 pkg（默认当前包）和 src 查询 package.xml，读取源组件根 size、PNG IHDR 或 SVG 根宽高。直接子元素的 relation、gearSize、gearXY 只作复验线索。没有执行布局、裁剪或控制器求值，数值相同不能证明具体取值算法。

类别 | 比较结果 | 实例数
--- | --- | ---
component | 原生等于 XML | 59
component | 官方等于源尺寸 | 219
graph | 原生等于 XML | 1
image | 官方与源尺寸不同 | 20
image | 官方等于源尺寸 | 40
richtext | 原生等于 XML | 2
text | 原生等于 XML | 63

20 个 SVG 实例中，20 个官方值等于 package.xml 的 width/height。此处只比较登记值与同步回读值。

## SVG 实例

只将无单位或 px 的 width、height 当作 SVG 声明尺寸，viewBox 只记录坐标范围。

源文件 | viewBox | 声明尺寸 | package.xml width/height | 官方回读 | 引用数
--- | --- | --- | --- | --- | ---
Basic/ComboBox/images/dropdown_arrow.svg | 0 0 1024 1024 | 128×128 | 12×12 | 12×12 | 4
Basic/Menu/sub_arrow.svg | 0 0 1024 1024 | 128×128 | 10×10 | 10×10 | 1
Basic/Tab/images/tab_cross.svg | 0 0 1024 1024 | 128×128 | 16×16 | 16×16 | 1
Basic/Tab/images/tab_cross_hover.svg | 0 0 1024 1024 | 128×128 | 16×16 | 16×16 | 1
Basic/Tree/i3.svg | 0 0 1024 1024 | 128×128 | 14×14 | 14×14 | 1
Basic/Tree/i4.svg | 0 0 1024 1024 | 128×128 | 12×12 | 12×12 | 1
Builder/icons/add.svg | 0 0 1024 1024 | 128×128 | 16×16 | 16×16 | 1
Builder/icons/dot.svg | 0 0 1024 1024 | 128×128 | 6×6 | 6×6 | 1
Builder/icons/down_arrow.svg | 0 0 1024 1024 | 128×128 | 14×14 | 14×14 | 2
Builder/icons/play.svg | 0 0 1024 1024 | 128×128 | 32×32 | 32×32 | 1
Builder/icons/volume.svg | 0 0 1024 1024 | 256×256 | 16×16 | 16×16 | 5
Builder/timeline/flag.svg | 0 0 1024 1024 | 128×128 | 11×11 | 11×11 | 1

## 显式尺寸且读值不同

[数据](data/explicit-size.jsonl)。autoSize 未写时保留为缺省。

组件 | 子项 | 类型 | XML | 官方 | 原生 | autoSize | 直接线索
--- | --- | --- | --- | --- | --- | --- | ---
Builder/dialogs/DownloadDialog.xml | n9 | text | 125×16 | 124×19 | 125×16 | 缺省 | relation
Builder/dialogs/DownloadDialog.xml | n10 | text | 65×16 | 64×19 | 65×16 | 缺省 | —
Builder/dialogs/DownloadDialog.xml | n11 | text | 185×16 | 184×19 | 185×16 | 缺省 | —
Builder/dialogs/MultiImageEditDialog.xml | n39 | component | 72×19 | 71×19 | 72×19 | 缺省 | —
Builder/dialogs/MultiImageEditDialog.xml | n40 | component | 72×19 | 71×19 | 72×19 | 缺省 | —
Builder/dialogs/MultiImageEditDialog.xml | n41 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/dialogs/MultiImageEditDialog.xml | n42 | component | 60×19 | 59×19 | 60×19 | 缺省 | —
Builder/dialogs/MultiImageEditDialog.xml | n43_r1st | component | 26×20 | 25×20 | 26×20 | 缺省 | —
Builder/dialogs/MultiImageEditDialog.xml | n44_r1st | component | 50×20 | 49×20 | 50×20 | 缺省 | —
Builder/dialogs/MultiImageEditDialog.xml | n47_pajj | component | 96×19 | 95×19 | 96×19 | 缺省 | —
Builder/inspectors/GearPropsPanel.xml | n52_93ak | component | 71×22 | 70×22 | 71×22 | 缺省 | relation
Builder/inspectors/GraphPropsPanel.xml | n102_828y | component | 72×19 | 71×19 | 72×19 | 缺省 | —
Builder/dialogs/SaveConfirmDialog.xml | n6 | text | 149×18 | 148×19 | 149×18 | 缺省 | —
Builder/dialogs/CreateComDialog.xml | n9 | text | 11×18 | 11×19 | 11×18 | 缺省 | —
Builder/dialogs/ImageEditDialog.xml | n64 | component | 37×19 | 36×19 | 37×19 | 缺省 | —
Builder/inspectors/RelationPropsPanel.xml | n52_gj1q | component | 83×22 | 82×22 | 83×22 | 缺省 | relation
Builder/inspectors/GroupPropsPanel.xml | n78 | component | 58×19 | 57×19 | 58×19 | 缺省 | —
Builder/inspectors/GroupPropsPanel.xml | n79 | component | 58×19 | 57×19 | 58×19 | 缺省 | —
Builder/inspectors/GroupPropsPanel.xml | n76 | component | 60×19 | 59×19 | 60×19 | 缺省 | —
Builder/inspectors/GroupPropsPanel.xml | n88_jej2 | component | 108×19 | 107×19 | 108×19 | 缺省 | —
Builder/inspectors/GroupPropsPanel.xml | n102_lmbt | component | 120×19 | 119×19 | 120×19 | 缺省 | —
Builder/inspectors/GroupPropsPanel.xml | n107_mq4a | component | 132×19 | 131×19 | 132×19 | 缺省 | —
Builder/inspectors/MovieClipPropsPanel.xml | n32 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/inspectors/SwfPropsPanel.xml | n32 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/inspectors/extention/ProgressBarPropsPanel2.xml | n47 | text | 80×18 | 80×19 | 80×18 | height | —
Builder/inspectors/extention/ProgressBarPropsPanel2.xml | n70 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/inspectors/extention/SliderPropsPanel2.xml | n47 | text | 80×18 | 80×19 | 80×18 | height | —
Builder/inspectors/extention/SliderPropsPanel2.xml | n70_in52 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/inspectors/extention/SliderPropsPanel2.xml | n73_iz6l | component | 120×19 | 119×19 | 120×19 | 缺省 | —
Builder/inspectors/extention/SliderPropsPanel2.xml | n72_9rrf | component | 72×19 | 71×19 | 72×19 | 缺省 | —
Builder/inspectors/extention/ScrollBarPropsPanel2.xml | n70 | component | 132×19 | 131×19 | 132×19 | 缺省 | —
Builder/TestView.xml | n28_g3d6 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/dialogs/PublishDialog.xml | n134_sym6 | component | 51×28 | 50×28 | 51×28 | 缺省 | —
Builder/dialogs/PublishDialog.xml | n135_sym6 | component | 63×28 | 62×28 | 63×28 | 缺省 | —
Builder/dialogs/ListItemsEditDialog.xml | n40_q4xf | component | 108×19 | 107×19 | 108×19 | 缺省 | —
Builder/dialogs/ListItemsEditDialog.xml | n85_ijwl | text | 166×18 | 163×19 | 166×18 | 缺省 | relation
Builder/dialogs/ComboBoxEditDialog.xml | n41_n6zs | component | 108×19 | 107×19 | 108×19 | 缺省 | —
Builder/dialogs/PasteOptionDialog.xml | n37 | component | 58×19 | 57×19 | 58×19 | 缺省 | —
Builder/dialogs/PasteOptionDialog.xml | n38 | component | 46×19 | 45×19 | 46×19 | 缺省 | —
Builder/dialogs/PasteOptionDialog.xml | n45 | component | 46×19 | 45×19 | 46×19 | 缺省 | —
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n131_byix | component | 144×19 | 143×19 | 144×19 | 缺省 | —
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n133_tkc0 | component | 108×19 | 107×19 | 108×19 | 缺省 | —
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n134_tkc0 | component | 204×19 | 203×19 | 204×19 | 缺省 | —
Builder/dialogs/ImportPackageDialog.xml | n48_vfm1 | component | 82×19 | 81×19 | 82×19 | 缺省 | —
Builder/dialogs/ImportPackageDialog.xml | n49_vfm1 | component | 70×19 | 69×19 | 70×19 | 缺省 | —
Builder/InlineSearchBar.xml | n94_qilr | text | 11×18 | 11×19 | 11×18 | 缺省 | —
Builder/dialogs/ComPropertyEdit_item.xml | n21_dx25 | component | 46×19 | 45×19 | 46×19 | 缺省 | —
Builder/dialogs/ComPropertyEdit_item.xml | n22_dx25 | component | 46×19 | 45×19 | 46×19 | 缺省 | —
Builder/dialogs/CurveGraph.xml | n4_eb4a | text | 31×19 | 30×19 | 31×19 | 缺省 | —
Builder/RecentItem.xml | n0_et85 | richtext | 166×24 | 170×24 | 166×24 | 缺省 | —
Builder/dialogs/CreateComboBoxDialog.xml | n32 | text | 101×18 | 100×19 | 101×18 | 缺省 | —
Builder/dialogs/CreateComboBoxDialog.xml | n30 | text | 209×18 | 208×19 | 209×18 | 缺省 | —
Builder/dialogs/CreateComboBoxDialog.xml | n36 | text | 125×18 | 124×19 | 125×18 | 缺省 | —
Builder/dialogs/CreateComboBoxDialog.xml | n42 | text | 377×18 | 376×19 | 377×18 | 缺省 | —
Builder/dialogs/CreateComboBoxDialog.xml | n60 | text | 209×18 | 208×19 | 209×18 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n64 | component | 82×19 | 81×19 | 82×19 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n65 | component | 82×19 | 81×19 | 82×19 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n32 | text | 153×18 | 153×19 | 153×18 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n36 | text | 185×18 | 184×19 | 185×18 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n42 | text | 153×18 | 153×19 | 153×18 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n60 | text | 209×18 | 208×19 | 209×18 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n68 | text | 125×18 | 124×19 | 125×18 | 缺省 | —
Builder/dialogs/CreateScrollBarDialog.xml | n70 | text | 209×18 | 208×19 | 209×18 | 缺省 | —
Builder/inspectors/RelationLabel.xml | n14_gj1q | component | 67×24 | 71×24 | 67×24 | 缺省 | relation
Builder/inspectors/RelationLabel.xml | n12_gj1q | component | 49×24 | 53×24 | 49×24 | 缺省 | —
Builder/inspectors/RelationLabel.xml | n15_erjf | graph | 48×1 | 52×1 | 48×1 | 缺省 | relation
Builder/basic/ChildObjectInput.xml | n16_gmju | text | 25×19 | 24×19 | 25×19 | 缺省 | —
Builder/dialogs/PromptDialog.xml | n0 | text | 387×22 | 387×26 | 387×22 | height | —
Builder/inspectors/EtcPropsPanel.xml | n49_sqzs | text | 80×18 | 80×19 | 80×18 | height | —
Builder/inspectors/extention/Instructions.xml | n88_gwcn | text | 53×18 | 52×19 | 53×18 | 缺省 | —
Builder/dialogs/CreateSliderDialog.xml | n64 | component | 82×19 | 81×19 | 82×19 | 缺省 | —
Builder/dialogs/CreateSliderDialog.xml | n65 | component | 82×19 | 81×19 | 82×19 | 缺省 | —
Builder/dialogs/CreateSliderDialog.xml | n36 | text | 137×18 | 136×19 | 137×18 | 缺省 | —
Builder/dialogs/CreateSliderDialog.xml | n68 | text | 149×18 | 148×19 | 149×18 | 缺省 | —
Builder/dialogs/CreateSliderDialog.xml | n70 | text | 209×18 | 208×19 | 209×18 | 缺省 | —
Builder/dialogs/CreateSliderDialog.xml | n83 | text | 161×18 | 160×19 | 161×18 | 缺省 | —
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n13_jz5v | text | 67×18 | 67×19 | 67×18 | height | —
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n15_jz5v | text | 67×18 | 67×19 | 67×18 | height | —
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n18_jz5v | component | 106×19 | 107×19 | 106×19 | 缺省 | —
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n19_jz5v | text | 74×18 | 71×19 | 74×18 | 缺省 | —
Builder/dialogs/AboutDialog.xml | n17_et85 | text | 205×40 | 222×42 | 205×40 | 缺省 | —
Builder/dialogs/AtlasDefinitionDialog.xml | n5_nb4z | text | 125×18 | 124×19 | 125×18 | 缺省 | —
Builder/dialogs/AtlasDefinitionDialog.xml | n29_nb4z | component | 70×19 | 72×19 | 70×19 | 缺省 | —
Builder/ConsoleView_item.xml | n0_ngyq | richtext | 368×18 | 368×19 | 368×18 | height | relation
Builder/dialogs/PackageGroupsEditDialog.xml | n39 | text | 125×18 | 124×19 | 125×18 | 缺省 | —
Builder/dialogs/PackageGroupsEditDialog.xml | n43 | text | 87×18 | 87×19 | 87×18 | height | relation
Builder/inspectors/popup/InputPropsPanel.xml | n44 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/inspectors/ComPropsPanel2.xml | n68_t23e | text | 80×18 | 80×19 | 80×18 | height | —
Builder/GroupPathBar.xml | n56 | text | 41×18 | 40×19 | 41×18 | 缺省 | —
Builder/EditingTransitionBar.xml | n94_qilr | text | 15×18 | 16×19 | 15×18 | 缺省 | —
Builder/inspectors/FrameValuePropsPanel.xml | n150_r1st | component | 132×19 | 131×19 | 132×19 | 缺省 | —
Builder/inspectors/FrameValuePropsPanel.xml | n148_qkqy | component | 84×19 | 83×19 | 84×19 | 缺省 | —
Builder/inspectors/FrameValuePropsPanel.xml | n83 | component | 36×19 | 35×19 | 36×19 | 缺省 | —
Builder/inspectors/FrameValuePropsPanel.xml | n49 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/inspectors/FrameValuePropsPanel.xml | n122 | component | 48×19 | 47×19 | 48×19 | 缺省 | —
Builder/dialogs/ImportResourceDialog.xml | n9 | text | 310×18 | 310×19 | 310×18 | height | —
Builder/dialogs/CreatePopupMenuDialog.xml | n102 | text | 281×18 | 280×19 | 281×18 | 缺省 | —
Builder/timeline/TimelineView.xml | n30 | text | 268×19 | 208×19 | 268×19 | 缺省 | —
Builder/inspectors/TransitionPropsPanel.xml | n70 | component | 132×19 | 131×19 | 132×19 | 缺省 | —
Builder/inspectors/TransitionPropsPanel.xml | n79 | component | 168×19 | 167×19 | 168×19 | 缺省 | —
Builder/inspectors/TransitionPropsPanel.xml | n72 | component | 72×19 | 71×19 | 72×19 | 缺省 | —
Builder/inspectors/TransitionPropsPanel.xml | n73 | text | 67×18 | 67×19 | 67×18 | height | —
Builder/inspectors/TransitionPropsPanel.xml | n76 | text | 67×18 | 67×19 | 67×18 | height | —
Builder/ReferenceView.xml | n27_btwf | component | 118×19 | 117×19 | 118×19 | 缺省 | —
Builder/ReferenceView.xml | n28_usin | component | 118×19 | 117×19 | 118×19 | 缺省 | —
Builder/dialogs/HotkeyDefinePanel.xml | n111_v3j1 | text | 77×18 | 76×19 | 77×18 | 缺省 | relation
Builder/timeline/TimelineIndicator.xml | n3_eyof | text | 25×16 | 24×16 | 25×16 | 缺省 | —
Builder/dialogs/ProjectSettings_quick.xml | n32 | text | 275×18 | 285×19 | 275×18 | 缺省 | —
Builder/inspectors/FramePropsPanel.xml | n33 | component | 62×19 | 61×19 | 62×19 | 缺省 | —
Basic/ColorPicker/ColorPickerPopup.xml | n8 | text | 16×18 | 15×19 | 16×18 | 缺省 | —
Basic/Button/ButtonWithIcon.xml | n4 | text | 33×19 | 28×19 | 33×19 | 缺省 | relation
Basic/Tooltips/TooltipsWin.xml | n0 | text | 29×18 | 28×19 | 29×18 | 缺省 | —
Basic/Button/TextButton.xml | n10_n1pz | text | 30×18 | 28×19 | 30×18 | 缺省 | relation
Basic/Button/LinkButton.xml | n0 | text | 53×16 | 52×19 | 53×16 | 缺省 | —
Basic/Button/TextButton_Radio.xml | n1 | text | 29×18 | 28×19 | 29×18 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n0_ss7s | text | 17×16 | 17×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n2_ss7s | text | 17×16 | 15×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n4_ss7s | text | 17×16 | 16×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n6_ss7s | text | 17×16 | 16×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n8_ss7s | text | 17×16 | 16×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n10_ss7s | text | 17×16 | 16×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n38_mkkf | text | 17×16 | 15×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n43_rxuv | text | 17×16 | 16×19 | 17×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n44_rxuv | text | 11×16 | 15×19 | 11×16 | 缺省 | —
Basic/ColorPicker/ColorPickerDialog.xml | n45_rxuv | text | 11×16 | 15×19 | 11×16 | 缺省 | —

## 省略尺寸的组件和图片

[数据](data/inherited-size.jsonl)。优先列出官方与源尺寸不一致或未解析的引用。

组件 | 子项 | 源资源 | 文件尺寸 | 官方 | 原生 | 直接线索
--- | --- | --- | --- | --- | --- | ---
Basic/ComboBox/ComboBox.xml | n6_e4p4 | Basic/ComboBox/images/dropdown_arrow.svg | 128×128 | 12×12 | nil×nil | relation
Basic/ComboBox/ComboBox2.xml | n6_e4p4 | Basic/ComboBox/images/dropdown_arrow.svg | 128×128 | 12×12 | nil×nil | relation
Basic/ComboBox/DropdownButton.xml | n16_phl6 | Basic/ComboBox/images/dropdown_arrow.svg | 128×128 | 12×12 | nil×nil | relation
Basic/Menu/PopupMenuItem.xml | n16_nisj | Basic/Menu/sub_arrow.svg | 128×128 | 10×10 | nil×nil | relation
Basic/Tab/TabCloseButton.xml | n1 | Basic/Tab/images/tab_cross.svg | 128×128 | 16×16 | nil×nil | relation
Basic/Tab/TabCloseButton.xml | n2 | Basic/Tab/images/tab_cross_hover.svg | 128×128 | 16×16 | nil×nil | relation
Basic/Tree/TreeExpandButton.xml | n1 | Basic/Tree/i3.svg | 128×128 | 14×14 | nil×nil | —
Basic/Tree/TreeExpandButton.xml | n2 | Basic/Tree/i4.svg | 128×128 | 12×12 | nil×nil | —
Builder/basic/ControllerMultiPageInput2.xml | n66_dp9p | Basic/ComboBox/images/dropdown_arrow.svg | 128×128 | 12×12 | nil×nil | relation
Builder/basic/PlayButton.xml | n19_d1l0 | Builder/icons/play.svg | 128×128 | 32×32 | nil×nil | —
Builder/basic/PopupMenuButton.xml | n2 | Builder/icons/down_arrow.svg | 128×128 | 14×14 | nil×nil | relation
Builder/basic/TitleBar.xml | n1_itme | Builder/icons/down_arrow.svg | 128×128 | 14×14 | nil×nil | —
Builder/basic/addOtherButton.xml | n52_93ak | Builder/icons/add.svg | 128×128 | 16×16 | nil×nil | relation
Builder/inspectors/extention/ButtonPropsPanel.xml | n89_mbaw | Builder/icons/volume.svg | 256×256 | 16×16 | nil×nil | —
Builder/inspectors/extention/ButtonPropsPanel2.xml | n89_mbaw | Builder/icons/volume.svg | 256×256 | 16×16 | nil×nil | —
Builder/inspectors/extention/ComboBoxPropsPanel.xml | n96_mbaw | Builder/icons/volume.svg | 256×256 | 16×16 | nil×nil | —
Builder/inspectors/extention/LabelPropsPanel.xml | n77_mbaw | Builder/icons/volume.svg | 256×256 | 16×16 | nil×nil | —
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n83_mbaw | Builder/icons/volume.svg | 256×256 | 16×16 | nil×nil | —
Builder/timeline/TimelineIndicator.xml | n1 | Builder/icons/dot.svg | 128×128 | 6×6 | nil×nil | —
Builder/timeline/TimelineIndicator.xml | n2_dpcr | Builder/timeline/flag.svg | 128×128 | 11×11 | nil×nil | —
Basic/Button/Button_light.xml | n1 | Basic/Button/images/button_light.png | 32×32 | 32×32 | nil×nil | relation
Basic/Button/Checkbox.xml | n7 | Basic/Button/images/gou.png | 8×8 | 8×8 | nil×nil | —
Basic/Button/Checkbox.xml | n8_lgdb | Basic/Button/images/checkbox_disabled.png | 14×14 | 14×14 | nil×nil | —
Basic/Button/Checkbox_as.xml | n7 | Basic/Button/images/gou.png | 8×8 | 8×8 | nil×nil | —
Basic/Button/Checkbox_as.xml | n8_lgdb | Basic/Button/images/checkbox_disabled.png | 14×14 | 14×14 | nil×nil | —
Basic/Button/EmCheckbox_as.xml | n7 | Basic/Button/images/gou.png | 8×8 | 8×8 | nil×nil | —
Basic/Button/EmCheckbox_as.xml | n8_lgdb | Basic/Button/images/checkbox_disabled.png | 14×14 | 14×14 | nil×nil | —
Basic/Button/RadioButton.xml | n1 | Basic/Button/images/radio_up.png | 14×14 | 14×14 | nil×nil | —
Basic/Button/RadioButton.xml | n2 | Basic/Button/images/radio_down.png | 14×14 | 14×14 | nil×nil | —
Basic/ColorPicker/ColorPickerDialog.xml | n22_ss7s | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | gearXY
Basic/ColorPicker/ColorPickerDialog.xml | n42_mkkf | Basic/ColorPicker/HueSlider.xml | 46×258 | 46×258 | nil×nil | —
Basic/ColorPicker/ColorPickerDialog.xml | n47_nm5v | Basic/ColorPicker/ColorSBBox.xml | 258×258 | 258×258 | nil×nil | —
Basic/ColorPicker/ColorPickerPopup.xml | n3 | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | —
Basic/ColorPicker/ColorPickerPopup.xml | n6 | Basic/ColorPicker/images/color_table.png | 301×181 | 301×181 | nil×nil | —
Basic/ColorPicker/ColorSBBox.xml | n16_ss7s | Basic/ColorPicker/images/gradient.png | 256×256 | 256×256 | nil×nil | —
Basic/ColorPicker/HueSlider.xml | n12_ss7s | Basic/ColorPicker/images/hue_bar.png | 20×256 | 20×256 | nil×nil | —
Basic/ColorPicker/HueSlider_grip.xml | n41_mkkf | Basic/ColorPicker/images/hue_arrow.png | 12×13 | 12×13 | nil×nil | —
Basic/ColorPicker/HueSlider_grip.xml | n42_mkkf | Basic/ColorPicker/images/hue_arrow.png | 12×13 | 12×13 | nil×nil | —
Basic/List/CheckIconListItem.xml | n8 | Basic/Button/images/gou.png | 8×8 | 8×8 | nil×nil | —
Basic/Menu/PopupMenuItem.xml | n13 | Basic/Menu/a18.png | 12×9 | 12×9 | nil×nil | —
Basic/Menu/PopupMenuItem3.xml | n8_bg8o | Basic/Button/images/gou.png | 8×8 | 8×8 | nil×nil | —
Basic/ScrollBar/ScrollBar_HZ.xml | n4 | Basic/ScrollBar/GripButton_HZ.xml | 20×10 | 20×10 | nil×nil | —
Basic/ScrollBar/ScrollBar_VT.xml | n4 | Basic/ScrollBar/GripButton_VT.xml | 10×20 | 10×20 | nil×nil | —
Basic/Slider/Slider_HZ.xml | n1 | Basic/Slider/SliderArrow_HZ.xml | 16×16 | 16×16 | nil×nil | relation
Basic/Tab/FileTabButton.xml | n3 | Basic/Tab/TabCloseButton.xml | 20×20 | 20×20 | nil×nil | relation
Basic/Tree/EditableTreeItem.xml | n10 | Basic/Tree/TreeExpandButton.xml | 15×15 | 15×15 | nil×nil | relation
Basic/Tree/TreeItem.xml | n7 | Basic/Tree/TreeExpandButton.xml | 15×15 | 15×15 | nil×nil | relation
Basic/Window/WindowCloseButton.xml | n1 | Basic/Window/f3.png | 19×15 | 19×15 | nil×nil | —
Basic/Window/WindowCloseButton.xml | n2 | Basic/Window/f5.png | 19×15 | 19×15 | nil×nil | —
Basic/Window/WindowCloseButton.xml | n3 | Basic/Window/f4.png | 19×15 | 19×15 | nil×nil | —
Builder/AlignToolbar.xml | n77 | Basic/HzSeperator.png | 22×1 | 22×1 | nil×nil | —
Builder/AlignToolbar.xml | n78 | Basic/HzSeperator.png | 22×1 | 22×1 | nil×nil | —
Builder/AlignToolbar.xml | n79 | Basic/HzSeperator.png | 22×1 | 22×1 | nil×nil | —
Builder/AlignToolbar.xml | n98_wc5q | Basic/HzSeperator.png | 22×1 | 22×1 | nil×nil | —
Builder/CanvasSettingsPanel.xml | n2_qilr | Basic/ColorPicker/ColorInput.xml | 30×16 | 30×16 | nil×nil | —
Builder/CanvasSettingsPanel.xml | n3_qilr | Basic/ColorPicker/ColorInput.xml | 30×16 | 30×16 | nil×nil | —
Builder/CustomArrangePanel.xml | n38 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/CustomArrangePanel.xml | n39 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/DocumentView.xml | n33 | Builder/AlignToolbar.xml | 30×314 | 30×314 | nil×nil | —
Builder/DocumentView.xml | n42 | Builder/ObjectToolbar.xml | 30×248 | 30×248 | nil×nil | —
Builder/DocumentView.xml | n58 | Basic/HzSeperator.png | 22×1 | 22×1 | nil×nil | —
Builder/DocumentView.xml | n92_qilr | Builder/GroupPathBar.xml | 102×26 | 102×26 | nil×nil | relation
Builder/DocumentView.xml | n93_qilr | Builder/EditingTransitionBar.xml | 79×27 | 79×27 | nil×nil | relation
Builder/HierarchyView.xml | n42_dp9p | Builder/InlineSearchBar.xml | 23×27 | 23×27 | nil×nil | relation
Builder/HierarchyView_item.xml | n13 | Basic/Tree/TreeExpandButton.xml | 15×15 | 15×15 | nil×nil | relation
Builder/LibraryView.xml | n14_emg4 | Builder/LibView_sep.xml | 4×552 | 4×552 | nil×nil | —
Builder/LibraryView.xml | n18_ep4r | Builder/LibraryView_Slider.xml | 145×21 | 145×21 | nil×nil | relation, relation
Builder/MainView.xml | n100_ah2b | Builder/NewVersionPrompt.xml | 694×33 | 694×33 | nil×nil | relation
Builder/MainView.xml | n138_cgoa | Builder/UserInfo.xml | 34×24 | 34×24 | nil×nil | gearXY, relation
Builder/MainView.xml | n43 | Builder/Toolbar.xml | 1192×27 | 1192×27 | nil×nil | gearXY
Builder/ObjectToolbar.xml | n30 | Basic/HzSeperator.png | 22×1 | 22×1 | nil×nil | —
Builder/PlugInView.xml | n53_mvnb | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/PlugInView.xml | n60_exa7 | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/PlugInView.xml | n61_exa7 | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | relation
Builder/PreviewView.xml | n20_w36i | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | relation
Builder/ReferenceView.xml | n19_kk1i | Basic/Button/ToggleIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/SearchView.xml | n17_ml2h | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/TestView.xml | n41_rvrn | Basic/Button/FlatIconButton_Radio.xml | 24×24 | 24×24 | nil×nil | —
Builder/TestView.xml | n44_rvrn | Basic/Button/FlatIconButton_Radio.xml | 24×24 | 24×24 | nil×nil | —
Builder/Toolbar.xml | n101_jv5l | Basic/VtSeperator.png | 1×22 | 1×22 | nil×nil | —
Builder/Toolbar.xml | n125_qilr | Basic/VtSeperator.png | 1×22 | 1×22 | nil×nil | —
Builder/Toolbar.xml | n51 | Basic/VtSeperator.png | 1×22 | 1×22 | nil×nil | —
Builder/Toolbar.xml | n52 | Basic/VtSeperator.png | 1×22 | 1×22 | nil×nil | —
Builder/Toolbar.xml | n81 | Basic/VtSeperator.png | 1×22 | 1×22 | nil×nil | —
Builder/basic/InfoButton.xml | n1 | Builder/icons/info.png | 16×16 | 16×16 | nil×nil | —
Builder/dialogs/AboutDialog.xml | n14 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/AlertDialog.xml | n1 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | relation
Builder/dialogs/AtlasDefinitionDialog.xml | n28_nb4z | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/dialogs/ChoosePackageDialog.xml | n46_ajkn | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ChoosePackageDialog.xml | n47_ajkn | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ChoosePackageDialog.xml | n48_ajkn | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ComPropertyEditDialog.xml | n67_dx25 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/dialogs/ConfirmDialog.xml | n1 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | relation
Builder/dialogs/ConfirmDialog.xml | n3 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | relation
Builder/dialogs/ControllerEdit_ActionItem.xml | n94_dp9p | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/CreateButtonDialog.xml | n13 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateButtonDialog.xml | n14 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateButtonDialog.xml | n19 | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | —
Builder/dialogs/CreateButtonDialog.xml | n21 | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | —
Builder/dialogs/CreateComDialog.xml | n10 | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | —
Builder/dialogs/CreateComDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateComDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateComDialog.xml | n8 | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | —
Builder/dialogs/CreateComboBoxDialog.xml | n15 | Builder/images/guide_combo.png | 173×244 | 173×244 | nil×nil | —
Builder/dialogs/CreateComboBoxDialog.xml | n18 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateComboBoxDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateComboBoxDialog.xml | n63 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateComboBoxDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateFontDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateFontDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateLabelDialog.xml | n10 | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | —
Builder/dialogs/CreateLabelDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateLabelDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateLabelDialog.xml | n8 | Basic/Input/TextInput.xml | 71×20 | 71×20 | nil×nil | —
Builder/dialogs/CreateMovieClipDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateMovieClipDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreatePackageDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreatePackageDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreatePluginDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreatePluginDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreatePopupMenuDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreatePopupMenuDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreatePopupMenuDialog.xml | n91 | Builder/images/guide_menu.png | 187×186 | 187×186 | nil×nil | —
Builder/dialogs/CreateProgressBarDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateProgressBarDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateProgressBarDialog.xml | n90 | Builder/images/guide_progressbar.png | 173×154 | 173×154 | nil×nil | —
Builder/dialogs/CreateProjectDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateProjectDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateScrollBarDialog.xml | n15 | Builder/images/guide_scrollbar.png | 200×319 | 200×319 | nil×nil | —
Builder/dialogs/CreateScrollBarDialog.xml | n18 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateScrollBarDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateScrollBarDialog.xml | n63 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateScrollBarDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateSliderDialog.xml | n18 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateSliderDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateSliderDialog.xml | n63 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateSliderDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateSliderDialog.xml | n82 | Builder/images/guide_slider.png | 200×300 | 200×300 | nil×nil | —
Builder/dialogs/CreateSliderDialog.xml | n91 | Basic/ComboBox/ComboBox.xml | 100×20 | 100×20 | nil×nil | —
Builder/dialogs/CreateWindowFrameDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CreateWindowFrameDialog.xml | n7 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CurveEditDialog.xml | n16_eb4a | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/CurveEditDialog.xml | n17_eb4a | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/CurveEditDialog.xml | n20_eb4a | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/CurveEditDialog.xml | n21_eb4a | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/CurveEditDialog.xml | n2_eb4a | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CurveEditDialog.xml | n3_eb4a | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/CurveEditDialog.xml | n4_eb4a | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/DownloadDialog.xml | n2 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/FindDuplicateResourceDialog.xml | n23_rj5h | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/FindDuplicateResourceDialog.xml | n24_rj5h | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/FindDuplicateResourceDialog.xml | n25_rj5h | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/FixConflictedNameDialog.xml | n3 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/FixConflictedNameDialog.xml | n4 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/FontEditDialog.xml | n10 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/FontEditDialog.xml | n17 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/FontEditDialog.xml | n20 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/dialogs/FontEditDialog.xml | n23 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/dialogs/FontEditDialog.xml | n26 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/dialogs/FontEditDialog.xml | n9 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ImageEditDialog.xml | n117_teue | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/dialogs/ImageEditDialog.xml | n74_qual | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/dialogs/InputDialog.xml | n3 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/InputDialog.xml | n4 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/MovieClipEditDialog.xml | n88_nama | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/dialogs/MultiImageEditDialog.xml | n45_r1st | Basic/Button/TextButton_Radio.xml | 38×20 | 38×20 | nil×nil | —
Builder/dialogs/PackageGroupsEditDialog.xml | n52_e4cx | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/PackageGroupsEditDialog.xml | n53_e4cx | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/PackageGroupsEditDialog.xml | n55_e4cx | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/PasteOptionDialog.xml | n3 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/PasteOptionDialog.xml | n4 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/PreferencesDialog.xml | n15 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ProjectSettingsDialog.xml | n1 | Builder/dialogs/ProjectSettings_basic.xml | 440×420 | 440×420 | nil×nil | —
Builder/dialogs/ProjectSettingsDialog.xml | n111_ntzr | Builder/dialogs/ProjectSettings_i18n.xml | 440×420 | 440×420 | nil×nil | —
Builder/dialogs/ProjectSettingsDialog.xml | n132_wxof | Builder/dialogs/ProjectSettings_branch.xml | 440×420 | 440×420 | nil×nil | —
Builder/dialogs/ProjectSettingsDialog.xml | n2 | Builder/dialogs/ProjectSettings_common.xml | 440×420 | 440×420 | nil×nil | —
Builder/dialogs/ProjectSettingsDialog.xml | n25 | Builder/dialogs/ProjectSettings_quick.xml | 440×420 | 440×420 | nil×nil | —
Builder/dialogs/ProjectSettingsDialog.xml | n43 | Builder/dialogs/ProjectSettings_customprops.xml | 440×420 | 440×420 | nil×nil | —
Builder/dialogs/ProjectSettingsDialog.xml | n69_q6js | Builder/dialogs/ProjectSettings_adaptation.xml | 440×420 | 440×420 | nil×nil | —
Builder/dialogs/ProjectSettings_common.xml | n12 | Basic/ColorPicker/ColorInput.xml | 30×16 | 30×16 | nil×nil | —
Builder/dialogs/PublishGlobalSettings.xml | n32_x392 | Basic/ComboBox/ComboBox.xml | 100×20 | 100×20 | nil×nil | —
Builder/dialogs/PublishGlobalSettings.xml | n48_x392 | Basic/ComboBox/ComboBox.xml | 100×20 | 100×20 | nil×nil | —
Builder/dialogs/PublishPackageSettings.xml | n145_x392 | Basic/ComboBox/ComboBox.xml | 100×20 | 100×20 | nil×nil | —
Builder/dialogs/PublishPackageSettings.xml | n150_x392 | Basic/ComboBox/ComboBox.xml | 100×20 | 100×20 | nil×nil | —
Builder/dialogs/PublishPackageSettings.xml | n177_x392 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/dialogs/PublishPackageSettings.xml | n197_as27 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/dialogs/RegisterNoticeDialog.xml | n2_gcfv | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/RegisterNoticeDialog.xml | n3_gcfv | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/RegisterNoticeDialog.xml | n7_mvnb | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n1 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n10_f613 | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n11_f613 | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n12_ii6t | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n13_mdir | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n7_f613 | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/ReplaceObjectDialog.xml | n8_f613 | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/dialogs/SaveConfirmDialog.xml | n2 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/SaveConfirmDialog.xml | n3 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/SaveConfirmDialog.xml | n4 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ScrollBarSettingDialog.xml | n1 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ScrollBarSettingDialog.xml | n6 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/SkeletonInfoDialog.xml | n10 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/SkeletonInfoDialog.xml | n38_cp0j | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/SkeletonInfoDialog.xml | n9 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/TTFFontInfoDialog.xml | n10 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/TTFFontInfoDialog.xml | n40_cp0j | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/TTFFontInfoDialog.xml | n9 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ToggleColorSpaceDialog.xml | n10 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/dialogs/ToggleColorSpaceDialog.xml | n9 | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/inspectors/BasicPropsPanel.xml | n53 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/BasicPropsPanel.xml | n81_ruil | Basic/Button/ToggleIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/inspectors/ComDesignPropsPanel.xml | n69 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/ComEtcPropsPanel.xml | n54_rlad | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/inspectors/ComPropsPanel.xml | n114_gmju | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/ComPropsPanel.xml | n115_gmju | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/ComPropsPanel.xml | n63 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/ComPropsPanel.xml | n64 | Basic/Button/Checkbox.xml | 62×19 | 62×19 | nil×nil | —
Builder/inspectors/ComPropsPanel.xml | n82 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/ComPropsPanel.xml | n87 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/ComPropsPanel.xml | n95 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/FramePropsPanel.xml | n107 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/FramePropsPanel.xml | n130_eb4a | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/inspectors/FrameValuePropsPanel.xml | n124 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/FrameValuePropsPanel.xml | n125 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/FrameValuePropsPanel.xml | n161_m89o | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | relation
Builder/inspectors/FrameValuePropsPanel.xml | n47 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/FrameValuePropsPanel.xml | n51 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/GraphPropsPanel.xml | n101_k7pj | Basic/Button/Button.xml | 85×25 | 85×25 | nil×nil | —
Builder/inspectors/GraphPropsPanel.xml | n59 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/GraphPropsPanel.xml | n60 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/GraphPropsPanel.xml | n86_eemc | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/inspectors/GroupPropsPanel.xml | n103_lmbt | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/inspectors/GroupPropsPanel.xml | n108_mq4a | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/inspectors/ImagePropsPanel.xml | n72 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/Loader3DPropsPanel.xml | n73_x133 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/Loader3DPropsPanel.xml | n78_pdlw | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/LoaderPropsPanel.xml | n70 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/LoaderPropsPanel.xml | n72 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/MovieClipPropsPanel.xml | n70 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/MovieClipPropsPanel.xml | n72 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/TextEffectProPropsPanel.xml | n153_13hgb | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/TextEffectProPropsPanel.xml | n161_13hgb | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/TextEffectPropsPanel.xml | n154_13hgb | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/TextEffectPropsPanel.xml | n156_13hgb | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/TextPropsPanel.xml | n55 | Builder/basic/FontSizeInput.xml | 54×20 | 54×20 | nil×nil | —
Builder/inspectors/TextPropsPanel.xml | n56 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/TransitionPropsPanel.xml | n71 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/inspectors/TransitionPropsPanel.xml | n86_kbvs | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/inspectors/extention/ButtonPropsPanel.xml | n57 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/extention/ButtonPropsPanel.xml | n80 | Builder/basic/FontSizeInput.xml | 54×20 | 54×20 | nil×nil | —
Builder/inspectors/extention/ButtonPropsPanel2.xml | n88_gwcn | Builder/inspectors/extention/Instructions.xml | 87×20 | 87×20 | nil×nil | —
Builder/inspectors/extention/ComboBoxPropsPanel.xml | n73 | Basic/ColorPicker/ColorInput.xml | 30×16 | 30×16 | nil×nil | —
Builder/inspectors/extention/ComboBoxPropsPanel.xml | n76 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/extention/ComboBoxPropsPanel2.xml | n71_e0th | Builder/inspectors/extention/Instructions.xml | 87×20 | 87×20 | nil×nil | —
Builder/inspectors/extention/Instructions.xml | n89_gwcn | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/inspectors/extention/LabelPropsPanel.xml | n57 | Basic/ColorPicker/ColorInputWithPreset.xml | 55×16 | 55×16 | nil×nil | —
Builder/inspectors/extention/LabelPropsPanel.xml | n69 | Builder/basic/FontSizeInput.xml | 54×20 | 54×20 | nil×nil | —
Builder/inspectors/extention/LabelPropsPanel2.xml | n48_e0th | Builder/inspectors/extention/Instructions.xml | 87×20 | 87×20 | nil×nil | —
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n75_vdln | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n77_vdln | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n79_vdln | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/extention/ProgressBarPropsPanel2.xml | n71_e0th | Builder/inspectors/extention/Instructions.xml | 87×20 | 87×20 | nil×nil | —
Builder/inspectors/extention/ScrollBarPropsPanel2.xml | n71_e0th | Builder/inspectors/extention/Instructions.xml | 87×20 | 87×20 | nil×nil | —
Builder/inspectors/extention/SliderPropsPanel.xml | n71 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/extention/SliderPropsPanel.xml | n73 | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/extention/SliderPropsPanel.xml | n75_vdln | Basic/Input/NumericInput.xml | 60×20 | 60×20 | nil×nil | —
Builder/inspectors/extention/SliderPropsPanel2.xml | n71_e0th | Builder/inspectors/extention/Instructions.xml | 87×20 | 87×20 | nil×nil | —
Builder/inspectors/popup/FilterPropsPanel.xml | n141_ikov | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/inspectors/popup/FilterPropsPanel.xml | n143_ikov | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/inspectors/popup/FilterPropsPanel.xml | n144_ikov | Basic/Button/FlatIconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/inspectors/popup/GearSettingsPanel.xml | n13_eb4a | Basic/Button/IconButton.xml | 22×22 | 22×22 | nil×nil | —
Builder/inspectors/popup/InputPropsPanel.xml | n42 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/popup/InputPropsPanel.xml | n43 | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | —
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n132_byix | Builder/basic/InfoButton.xml | 16×16 | 16×16 | nil×nil | relation
Builder/inspectors/popup/TreeSettingsPanel.xml | n139_osko | Basic/ComboBox/ComboBox.xml | 100×20 | 100×20 | nil×nil | —
Builder/timeline/TweenLine.xml | n1 | Builder/timeline/tweenline2.png | 3×7 | 3×7 | nil×nil | —
Builder/timeline/TweenLine.xml | n2 | Builder/timeline/tweenline_tail.png | 3×7 | 3×7 | nil×nil | —
Builder/timeline/TweenLine.xml | n3 | Builder/timeline/tweenline_head.png | 4×5 | 4×5 | nil×nil | relation
