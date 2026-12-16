# 尺寸和坐标的差异样本

按源组件标签分组。统计的是同步 API 回读，坐标和宽高差异可重叠。省略 size 与 nil 之间的关联不等于根因已确认。

标签 | 配对总数 | 坐标差异 | 宽高差异 | 宽高差异中省略 size | 原生缺宽高
--- | --- | --- | --- | --- | ---
component | 1276 | 11 | 278 | 219 | 219
text | 617 | 3 | 63 | 0 | 0
image | 238 | 0 | 60 | 60 | 60
richtext | 8 | 0 | 2 | 0 | 0
graph | 242 | 0 | 1 | 0 | 0
list | 62 | 0 | 0 | 0 | 0
group | 201 | 1 | 0 | 0 | 0
loader | 43 | 0 | 0 | 0 | 0

## 根组件尺寸差异

组件 | 源 XML | 官方 | 原生
--- | --- | --- | ---
Builder/inspectors/FramePropsPanel.xml | 270,164 | 270.0,65.0 | 270.0,164.0

## 按子项分类（互斥）

分类 | 数量
--- | ---
原生未返回宽高 / 省略 size | 279
两侧均有宽高但数值不同 / 有 size | 125
仅坐标 | 7

共涉及 154 个组件。优先复验以下组件，并记录首帧、稳定后、保存重开三个时点。

组件 | 差异子项
--- | ---
Basic/ColorPicker/ColorPickerDialog.xml | 13
Builder/dialogs/CreateScrollBarDialog.xml | 13
Builder/dialogs/CreateSliderDialog.xml | 12
Builder/dialogs/CreateComboBoxDialog.xml | 10
Builder/inspectors/FramePropsPanel.xml | 10
Builder/inspectors/FrameValuePropsPanel.xml | 10
Builder/dialogs/MultiImageEditDialog.xml | 8
Builder/dialogs/ReplaceObjectDialog.xml | 8
Builder/inspectors/GroupPropsPanel.xml | 8
Builder/dialogs/CurveEditDialog.xml | 7
Builder/dialogs/ProjectSettingsDialog.xml | 7
Builder/inspectors/ComPropsPanel.xml | 7

## 全部差异

组件 | ID | 类型 | 名称 | XML size | 官方 x,y,w,h | 原生 x,y,w,h
--- | --- | --- | --- | --- | --- | ---
Basic/Button/ButtonWithIcon.xml | n4 | text | title | 33,19 | 24.0,1.0,28.0,19.0 | 24.0,1.0,33.0,19.0
Basic/Button/Button_light.xml | n1 | image | n1 | 省略 | 0.0,0.0,32.0,32.0 | 0.0,0.0,nil,nil
Basic/Button/Checkbox.xml | n8_lgdb | image | n8 | 省略 | 0.0,3.0,14.0,14.0 | 0.0,3.0,nil,nil
Basic/Button/Checkbox.xml | n7 | image | n7 | 省略 | 3.0,6.0,8.0,8.0 | 3.0,6.0,nil,nil
Basic/Button/Checkbox_as.xml | n8_lgdb | image | n8 | 省略 | 0.0,3.0,14.0,14.0 | 0.0,3.0,nil,nil
Basic/Button/Checkbox_as.xml | n7 | image | n7 | 省略 | 3.0,6.0,8.0,8.0 | 3.0,6.0,nil,nil
Basic/Button/EmCheckbox_as.xml | n8_lgdb | image | n8 | 省略 | 0.0,3.0,14.0,14.0 | 0.0,3.0,nil,nil
Basic/Button/EmCheckbox_as.xml | n7 | image | n7 | 省略 | 3.0,6.0,8.0,8.0 | 3.0,6.0,nil,nil
Basic/Button/LinkButton.xml | n0 | text | title | 53,16 | 6.0,1.0,52.0,19.0 | 6.0,1.0,53.0,16.0
Basic/Button/RadioButton.xml | n1 | image | n1 | 省略 | 1.0,3.0,14.0,14.0 | 1.0,3.0,nil,nil
Basic/Button/RadioButton.xml | n2 | image | n2 | 省略 | 1.0,3.0,14.0,14.0 | 1.0,3.0,nil,nil
Basic/Button/TextButton.xml | n10_n1pz | text | title | 30,18 | 2.0,2.0,28.0,19.0 | 2.0,2.0,30.0,18.0
Basic/Button/TextButton_Radio.xml | n1 | text | title | 29,18 | 4.0,1.0,28.0,19.0 | 4.0,1.0,29.0,18.0
Basic/ColorPicker/ColorPickerDialog.xml | n42_mkkf | component | hueSlider | 省略 | 270.0,30.0,46.0,258.0 | 270.0,30.0,nil,nil
Basic/ColorPicker/ColorPickerDialog.xml | n47_nm5v | component | sbBox | 省略 | 8.0,30.0,258.0,258.0 | 8.0,30.0,nil,nil
Basic/ColorPicker/ColorPickerDialog.xml | n0_ss7s | text | n0 | 17,16 | 322.0,109.0,17.0,19.0 | 322.0,109.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n2_ss7s | text | n2 | 17,16 | 322.0,135.0,15.0,19.0 | 322.0,135.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n4_ss7s | text | n4 | 17,16 | 322.0,161.0,16.0,19.0 | 322.0,161.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n6_ss7s | text | n6 | 17,16 | 322.0,187.0,16.0,19.0 | 322.0,187.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n8_ss7s | text | n8 | 17,16 | 322.0,213.0,16.0,19.0 | 322.0,213.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n10_ss7s | text | n10 | 17,16 | 322.0,239.0,16.0,19.0 | 322.0,239.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n38_mkkf | text | n38 | 17,16 | 322.0,267.0,15.0,19.0 | 322.0,267.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n22_ss7s | component | colorValue | 省略 | 338.0,266.0,71.0,20.0 | 338.0,266.0,nil,nil
Basic/ColorPicker/ColorPickerDialog.xml | n43_rxuv | text | n43 | 17,16 | 387.0,109.0,16.0,19.0 | 387.0,109.0,17.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n44_rxuv | text | n44 | 11,16 | 387.0,134.0,15.0,19.0 | 387.0,134.0,11.0,16.0
Basic/ColorPicker/ColorPickerDialog.xml | n45_rxuv | text | n45 | 11,16 | 387.0,161.0,15.0,19.0 | 387.0,161.0,11.0,16.0
Basic/ColorPicker/ColorPickerPopup.xml | n3 | component | currentColorValue | 省略 | 60.0,4.0,71.0,20.0 | 60.0,4.0,nil,nil
Basic/ColorPicker/ColorPickerPopup.xml | n6 | image | colorTable | 省略 | 4.0,29.0,301.0,181.0 | 4.0,29.0,nil,nil
Basic/ColorPicker/ColorPickerPopup.xml | n8 | text | n8 | 16,18 | 230.0,6.0,15.0,19.0 | 230.0,6.0,16.0,18.0
Basic/ColorPicker/ColorSBBox.xml | n16_ss7s | image | n16 | 省略 | 1.0,1.0,256.0,256.0 | 1.0,1.0,nil,nil
Basic/ColorPicker/HueSlider.xml | n12_ss7s | image | n12 | 省略 | 12.0,1.0,20.0,256.0 | 12.0,1.0,nil,nil
Basic/ColorPicker/HueSlider_grip.xml | n41_mkkf | image | n41 | 省略 | 3.0,2.0,12.0,13.0 | 3.0,2.0,nil,nil
Basic/ColorPicker/HueSlider_grip.xml | n42_mkkf | image | n42 | 省略 | 38.0,2.0,12.0,13.0 | 38.0,2.0,nil,nil
Basic/ComboBox/ComboBox.xml | n6_e4p4 | image | n6 | 省略 | 83.0,3.0,12.0,12.0 | 83.0,3.0,nil,nil
Basic/ComboBox/ComboBox2.xml | n6_e4p4 | image | n6 | 省略 | 83.0,3.0,12.0,12.0 | 83.0,3.0,nil,nil
Basic/ComboBox/DropdownButton.xml | n16_phl6 | image | n16 | 省略 | 83.0,3.0,12.0,12.0 | 83.0,3.0,nil,nil
Basic/List/CheckIconListItem.xml | n8 | image | n8 | 省略 | 7.0,7.0,8.0,8.0 | 7.0,7.0,nil,nil
Basic/Menu/PopupMenuItem.xml | n13 | image | n13 | 省略 | 3.0,7.0,12.0,9.0 | 3.0,7.0,nil,nil
Basic/Menu/PopupMenuItem.xml | n16_nisj | image | arrow | 省略 | 91.0,6.0,10.0,10.0 | 91.0,6.0,nil,nil
Basic/Menu/PopupMenuItem3.xml | n8_bg8o | image | n8 | 省略 | 6.0,6.0,8.0,8.0 | 6.0,6.0,nil,nil
Basic/ScrollBar/ScrollBar_HZ.xml | n4 | component | grip | 省略 | 36.0,1.0,20.0,10.0 | 36.0,1.0,nil,nil
Basic/ScrollBar/ScrollBar_VT.xml | n4 | component | grip | 省略 | 1.0,33.0,10.0,20.0 | 1.0,33.0,nil,nil
Basic/Slider/Slider_HZ.xml | n1 | component | grip | 省略 | 100.0,0.0,16.0,16.0 | 100.0,0.0,nil,nil
Basic/Tab/FileTabButton.xml | n3 | component | closeButton | 省略 | 34.0,5.0,20.0,20.0 | 34.0,5.0,nil,nil
Basic/Tab/TabCloseButton.xml | n1 | image | n1 | 省略 | 2.0,2.0,16.0,16.0 | 2.0,2.0,nil,nil
Basic/Tab/TabCloseButton.xml | n2 | image | n2 | 省略 | 2.0,2.0,16.0,16.0 | 2.0,2.0,nil,nil
Basic/Tooltips/TooltipsWin.xml | n0 | text | title | 29,18 | 5.0,5.0,28.0,19.0 | 5.0,5.0,29.0,18.0
Basic/Tree/EditableTreeItem.xml | n10 | component | expandButton | 省略 | 15.0,3.0,15.0,15.0 | 15.0,3.0,nil,nil
Basic/Tree/TreeExpandButton.xml | n1 | image | n1 | 省略 | 1.0,1.0,14.0,14.0 | 1.0,1.0,nil,nil
Basic/Tree/TreeExpandButton.xml | n2 | image | n2 | 省略 | 1.0,1.0,12.0,12.0 | 1.0,1.0,nil,nil
Basic/Tree/TreeItem.xml | n7 | component | expandButton | 省略 | 15.0,3.0,15.0,15.0 | 15.0,3.0,nil,nil
Basic/Window/WindowCloseButton.xml | n1 | image | n1 | 省略 | 1.0,1.0,19.0,15.0 | 1.0,1.0,nil,nil
Basic/Window/WindowCloseButton.xml | n2 | image | n2 | 省略 | 1.0,1.0,19.0,15.0 | 1.0,1.0,nil,nil
Basic/Window/WindowCloseButton.xml | n3 | image | n3 | 省略 | 1.0,1.0,19.0,15.0 | 1.0,1.0,nil,nil
Builder/AlignToolbar.xml | n98_wc5q | image | n98 | 省略 | 5.0,0.0,22.0,1.0 | 5.0,0.0,nil,nil
Builder/AlignToolbar.xml | n77 | image | n77 | 省略 | 5.0,87.0,22.0,1.0 | 5.0,87.0,nil,nil
Builder/AlignToolbar.xml | n79 | image | n79 | 省略 | 5.0,235.0,22.0,1.0 | 5.0,235.0,nil,nil
Builder/AlignToolbar.xml | n78 | image | n78 | 省略 | 5.0,175.0,22.0,1.0 | 5.0,175.0,nil,nil
Builder/CanvasSettingsPanel.xml | n2_qilr | component | backgroundColor | 省略 | 97.0,19.0,30.0,16.0 | 97.0,19.0,nil,nil
Builder/CanvasSettingsPanel.xml | n3_qilr | component | canvasColor | 省略 | 221.0,18.0,30.0,16.0 | 221.0,18.0,nil,nil
Builder/ConsoleView_item.xml | n0_ngyq | richtext | title | 368,18 | 32.0,1.0,368.0,19.0 | 32.0,1.0,368.0,18.0
Builder/CustomArrangePanel.xml | n38 | component | columnSpacing | 省略 | 95.0,38.0,60.0,20.0 | 95.0,38.0,nil,nil
Builder/CustomArrangePanel.xml | n39 | component | columnCount | 省略 | 95.0,63.0,60.0,20.0 | 95.0,63.0,nil,nil
Builder/DocumentView.xml | n33 | component | alignToolbar | 省略 | 3.0,356.0,30.0,314.0 | 3.0,356.0,nil,nil
Builder/DocumentView.xml | n42 | component | objToolbar | 省略 | 3.0,107.0,30.0,248.0 | 3.0,107.0,nil,nil
Builder/DocumentView.xml | n58 | image | n58 | 省略 | 8.0,100.0,22.0,1.0 | 8.0,100.0,nil,nil
Builder/DocumentView.xml | n92_qilr | component | groupPathBar | 省略 | 50.0,68.0,102.0,26.0 | 50.0,68.0,nil,nil
Builder/DocumentView.xml | n93_qilr | component | editingTransBar | 省略 | 604.0,68.0,79.0,27.0 | 604.0,68.0,nil,nil
Builder/EditingTransitionBar.xml | n94_qilr | text | title | 15,18 | 6.0,5.0,16.0,19.0 | 6.0,5.0,15.0,18.0
Builder/GroupPathBar.xml | n56 | text | n56 | 41,18 | 5.0,4.0,40.0,19.0 | 5.0,4.0,41.0,18.0
Builder/HierarchyView.xml | n42_dp9p | component | searchBar | 省略 | 237.0,28.0,23.0,27.0 | 237.0,28.0,nil,nil
Builder/HierarchyView_item.xml | n13 | component | expandButton | 省略 | 15.0,3.0,15.0,15.0 | 15.0,3.0,nil,nil
Builder/InlineSearchBar.xml | n94_qilr | text | title | 11,18 | 6.0,4.0,11.0,19.0 | 6.0,4.0,11.0,18.0
Builder/LibraryView.xml | n14_emg4 | component | sep | 省略 | 137.0,27.0,4.0,552.0 | 137.0,27.0,nil,nil
Builder/LibraryView.xml | n18_ep4r | component | iconSize | 省略 | 138.0,558.0,145.0,21.0 | 138.0,558.0,nil,nil
Builder/MainView.xml | n43 | component | toolbar | 省略 | 0.0,23.0,1192.0,27.0 | 0.0,23.0,nil,nil
Builder/MainView.xml | n100_ah2b | component | newVersionPrompt | 省略 | 253.0,-36.0,694.0,33.0 | 253.0,-36.0,nil,nil
Builder/MainView.xml | n138_cgoa | component | userInfo | 省略 | 1160.0,24.0,34.0,24.0 | 1160.0,24.0,nil,nil
Builder/ObjectToolbar.xml | n30 | image | n30 | 省略 | 4.0,190.0,22.0,1.0 | 4.0,190.0,nil,nil
Builder/PlugInView.xml | n61_exa7 | component | reload | 省略 | 397.0,6.0,22.0,22.0 | 397.0,6.0,nil,nil
Builder/PlugInView.xml | n53_mvnb | component | pluginFolder | 省略 | 5.0,6.0,22.0,22.0 | 5.0,6.0,nil,nil
Builder/PlugInView.xml | n60_exa7 | component | newPlugin | 省略 | 34.0,6.0,22.0,22.0 | 34.0,6.0,nil,nil
Builder/PreviewView.xml | n20_w36i | component | option | 省略 | 191.0,4.0,22.0,22.0 | 191.0,4.0,nil,nil
Builder/RecentItem.xml | n0_et85 | richtext | title | 166,24 | 33.0,3.0,170.0,24.0 | 33.0,3.0,166.0,24.0
Builder/ReferenceView.xml | n19_kk1i | component | showReplace | 省略 | 8.0,60.0,22.0,22.0 | 8.0,60.0,nil,nil
Builder/ReferenceView.xml | n27_btwf | component | n27 | 118,19 | 17.0,7.0,117.0,19.0 | 17.0,7.0,118.0,19.0
Builder/ReferenceView.xml | n28_usin | component | n28 | 118,19 | 17.0,32.0,117.0,19.0 | 17.0,32.0,118.0,19.0
Builder/SearchView.xml | n17_ml2h | component | find | 省略 | 222.0,10.0,22.0,22.0 | 222.0,10.0,nil,nil
Builder/TestView.xml | n28_g3d6 | component | adaptation | 48,19 | 10.0,7.0,47.0,19.0 | 10.0,7.0,48.0,19.0
Builder/TestView.xml | n41_rvrn | component | landscape | 省略 | 649.0,3.0,24.0,24.0 | 649.0,3.0,nil,nil
Builder/TestView.xml | n44_rvrn | component | portrait | 省略 | 675.0,3.0,24.0,24.0 | 675.0,3.0,nil,nil
Builder/Toolbar.xml | n51 | image | n51 | 省略 | 295.0,3.0,1.0,22.0 | 295.0,3.0,nil,nil
Builder/Toolbar.xml | n52 | image | n52 | 省略 | 362.0,3.0,1.0,22.0 | 362.0,3.0,nil,nil
Builder/Toolbar.xml | n81 | image | n81 | 省略 | 463.0,3.0,1.0,22.0 | 463.0,3.0,nil,nil
Builder/Toolbar.xml | n101_jv5l | image | n101 | 省略 | 666.0,3.0,1.0,22.0 | 666.0,3.0,nil,nil
Builder/Toolbar.xml | n125_qilr | image | n125 | 省略 | 535.0,3.0,1.0,22.0 | 535.0,3.0,nil,nil
Builder/basic/ChildObjectInput.xml | n16_gmju | text | n16 | 25,19 | 3.0,1.0,24.0,19.0 | 3.0,1.0,25.0,19.0
Builder/basic/ControllerMultiPageInput2.xml | n66_dp9p | image | n66 | 省略 | 133.0,3.0,12.0,12.0 | 133.0,3.0,nil,nil
Builder/basic/InfoButton.xml | n1 | image | n1 | 省略 | 0.0,0.0,16.0,16.0 | 0.0,0.0,nil,nil
Builder/basic/PlayButton.xml | n19_d1l0 | image | play | 省略 | 16.0,16.0,32.0,32.0 | 16.0,16.0,nil,nil
Builder/basic/PopupMenuButton.xml | n2 | image | n2 | 省略 | 1.0,6.0,14.0,14.0 | 1.0,6.0,nil,nil
Builder/basic/TitleBar.xml | n1_itme | image | n1 | 省略 | 5.0,4.0,14.0,14.0 | 5.0,4.0,nil,nil
Builder/basic/addOtherButton.xml | n52_93ak | image | n52 | 省略 | 0.0,5.0,16.0,16.0 | 0.0,5.0,nil,nil
Builder/dialogs/AboutDialog.xml | n14 | component | n14 | 省略 | 392.0,310.0,85.0,25.0 | 392.0,310.0,nil,nil
Builder/dialogs/AboutDialog.xml | n17_et85 | text | n17 | 205,40 | 184.0,34.0,222.0,42.0 | 184.0,34.0,205.0,40.0
Builder/dialogs/AlertDialog.xml | n1 | component | n1 | 省略 | 167.0,63.0,85.0,25.0 | 167.0,63.0,nil,nil
Builder/dialogs/AtlasDefinitionDialog.xml | n5_nb4z | text | n5 | 125,18 | 200.0,31.0,124.0,19.0 | 200.0,31.0,125.0,18.0
Builder/dialogs/AtlasDefinitionDialog.xml | n28_nb4z | component | max | 省略 | 118.0,449.0,60.0,20.0 | 118.0,449.0,nil,nil
Builder/dialogs/AtlasDefinitionDialog.xml | n29_nb4z | component | compression | 70,19 | 555.0,30.0,72.0,19.0 | 555.0,30.0,70.0,19.0
Builder/dialogs/ChoosePackageDialog.xml | n46_ajkn | component | selectAll | 省略 | 550.0,30.0,22.0,22.0 | 550.0,30.0,nil,nil
Builder/dialogs/ChoosePackageDialog.xml | n47_ajkn | component | selectReverse | 省略 | 584.0,30.0,22.0,22.0 | 584.0,30.0,nil,nil
Builder/dialogs/ChoosePackageDialog.xml | n48_ajkn | component | selectNone | 省略 | 618.0,30.0,22.0,22.0 | 618.0,30.0,nil,nil
Builder/dialogs/ComPropertyEditDialog.xml | n67_dx25 | component | n67 | 省略 | 421.0,34.0,16.0,16.0 | 421.0,34.0,nil,nil
Builder/dialogs/ComPropertyEdit_item.xml | n21_dx25 | component | propText | 46,19 | 159.0,0.0,45.0,19.0 | 159.0,0.0,46.0,19.0
Builder/dialogs/ComPropertyEdit_item.xml | n22_dx25 | component | propIcon | 46,19 | 223.0,0.0,45.0,19.0 | 223.0,0.0,46.0,19.0
Builder/dialogs/ComboBoxEditDialog.xml | n41_n6zs | component | clearOnPublish | 108,19 | 309.0,32.0,107.0,19.0 | 309.0,32.0,108.0,19.0
Builder/dialogs/ConfirmDialog.xml | n1 | component | n1 | 省略 | 77.0,63.0,85.0,25.0 | 77.0,63.0,nil,nil
Builder/dialogs/ConfirmDialog.xml | n3 | component | n3 | 省略 | 198.0,63.0,85.0,25.0 | 198.0,63.0,nil,nil
Builder/dialogs/ControllerEdit_ActionItem.xml | n94_dp9p | component | edit | 省略 | 267.0,38.0,22.0,22.0 | 267.0,38.0,nil,nil
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n13_jz5v | text | n13 | 67,18 | 14.0,12.0,67.0,19.0 | 14.0,12.0,67.0,18.0
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n15_jz5v | text | n15 | 67,18 | 13.0,37.0,67.0,19.0 | 13.0,37.0,67.0,18.0
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n18_jz5v | component | stopOnExit | 106,19 | 14.0,65.0,107.0,19.0 | 14.0,65.0,106.0,19.0
Builder/dialogs/ControllerEdit_ActionPropsPanel.xml | n19_jz5v | text | n19 | 74,18 | 138.0,14.0,71.0,19.0 | 138.0,14.0,74.0,18.0
Builder/dialogs/CreateButtonDialog.xml | n19 | component | n19 | 省略 | 134.0,86.0,71.0,20.0 | 134.0,86.0,nil,nil
Builder/dialogs/CreateButtonDialog.xml | n21 | component | n21 | 省略 | 230.0,86.0,71.0,20.0 | 230.0,86.0,nil,nil
Builder/dialogs/CreateButtonDialog.xml | n13 | component | n13 | 省略 | 108.0,365.0,85.0,25.0 | 108.0,365.0,nil,nil
Builder/dialogs/CreateButtonDialog.xml | n14 | component | n14 | 省略 | 226.0,365.0,85.0,25.0 | 226.0,365.0,nil,nil
Builder/dialogs/CreateComDialog.xml | n9 | text | n9 | 11,18 | 168.0,66.0,11.0,19.0 | 168.0,66.0,11.0,18.0
Builder/dialogs/CreateComDialog.xml | n8 | component | n8 | 省略 | 91.0,63.0,71.0,20.0 | 91.0,63.0,nil,nil
Builder/dialogs/CreateComDialog.xml | n10 | component | n10 | 省略 | 187.0,63.0,71.0,20.0 | 187.0,63.0,nil,nil
Builder/dialogs/CreateComDialog.xml | n6 | component | n6 | 省略 | 80.0,158.0,85.0,25.0 | 80.0,158.0,nil,nil
Builder/dialogs/CreateComDialog.xml | n7 | component | n7 | 省略 | 198.0,158.0,85.0,25.0 | 198.0,158.0,nil,nil
Builder/dialogs/CreateComboBoxDialog.xml | n15 | image | n15 | 省略 | 29.0,62.0,173.0,244.0 | 29.0,62.0,nil,nil
Builder/dialogs/CreateComboBoxDialog.xml | n6 | component | n6 | 省略 | 388.0,367.0,85.0,25.0 | 388.0,367.0,nil,nil
Builder/dialogs/CreateComboBoxDialog.xml | n7 | component | n7 | 省略 | 503.0,367.0,85.0,25.0 | 503.0,367.0,nil,nil
Builder/dialogs/CreateComboBoxDialog.xml | n18 | component | n18 | 省略 | 388.0,367.0,85.0,25.0 | 388.0,367.0,nil,nil
Builder/dialogs/CreateComboBoxDialog.xml | n32 | text | n32 | 101,18 | 231.0,106.0,100.0,19.0 | 231.0,106.0,101.0,18.0
Builder/dialogs/CreateComboBoxDialog.xml | n30 | text | n30 | 209,18 | 232.0,135.0,208.0,19.0 | 232.0,135.0,209.0,18.0
Builder/dialogs/CreateComboBoxDialog.xml | n36 | text | n36 | 125,18 | 231.0,106.0,124.0,19.0 | 231.0,106.0,125.0,18.0
Builder/dialogs/CreateComboBoxDialog.xml | n42 | text | n42 | 377,18 | 225.0,105.0,376.0,19.0 | 225.0,105.0,377.0,18.0
Builder/dialogs/CreateComboBoxDialog.xml | n60 | text | n60 | 209,18 | 232.0,135.0,208.0,19.0 | 232.0,135.0,209.0,18.0
Builder/dialogs/CreateComboBoxDialog.xml | n63 | component | n63 | 省略 | 273.0,367.0,85.0,25.0 | 273.0,367.0,nil,nil
Builder/dialogs/CreateFontDialog.xml | n6 | component | btnCreate | 省略 | 91.0,158.0,85.0,25.0 | 91.0,158.0,nil,nil
Builder/dialogs/CreateFontDialog.xml | n7 | component | btnCancel | 省略 | 209.0,158.0,85.0,25.0 | 209.0,158.0,nil,nil
Builder/dialogs/CreateLabelDialog.xml | n8 | component | n8 | 省略 | 87.0,63.0,71.0,20.0 | 87.0,63.0,nil,nil
Builder/dialogs/CreateLabelDialog.xml | n10 | component | n10 | 省略 | 183.0,63.0,71.0,20.0 | 183.0,63.0,nil,nil
Builder/dialogs/CreateLabelDialog.xml | n6 | component | n6 | 省略 | 87.0,158.0,85.0,25.0 | 87.0,158.0,nil,nil
Builder/dialogs/CreateLabelDialog.xml | n7 | component | n7 | 省略 | 205.0,158.0,85.0,25.0 | 205.0,158.0,nil,nil
Builder/dialogs/CreateMovieClipDialog.xml | n6 | component | btnCreate | 省略 | 85.0,158.0,85.0,25.0 | 85.0,158.0,nil,nil
Builder/dialogs/CreateMovieClipDialog.xml | n7 | component | btnCancel | 省略 | 203.0,158.0,85.0,25.0 | 203.0,158.0,nil,nil
Builder/dialogs/CreatePackageDialog.xml | n6 | component | btnCreate | 省略 | 80.0,158.0,85.0,25.0 | 80.0,158.0,nil,nil
Builder/dialogs/CreatePackageDialog.xml | n7 | component | btnCancel | 省略 | 198.0,158.0,85.0,25.0 | 198.0,158.0,nil,nil
Builder/dialogs/CreatePluginDialog.xml | n6 | component | ok | 省略 | 117.0,217.0,85.0,25.0 | 117.0,217.0,nil,nil
Builder/dialogs/CreatePluginDialog.xml | n7 | component | cancel | 省略 | 235.0,217.0,85.0,25.0 | 235.0,217.0,nil,nil
Builder/dialogs/CreatePopupMenuDialog.xml | n91 | image | n91 | 省略 | 21.0,43.0,187.0,186.0 | 21.0,43.0,nil,nil
Builder/dialogs/CreatePopupMenuDialog.xml | n6 | component | n6 | 省略 | 321.0,367.0,85.0,25.0 | 321.0,367.0,nil,nil
Builder/dialogs/CreatePopupMenuDialog.xml | n7 | component | n7 | 省略 | 447.0,367.0,85.0,25.0 | 447.0,367.0,nil,nil
Builder/dialogs/CreatePopupMenuDialog.xml | n102 | text | n102 | 281,18 | 236.0,202.0,280.0,19.0 | 236.0,202.0,281.0,18.0
Builder/dialogs/CreateProgressBarDialog.xml | n90 | image | n90 | 省略 | 26.0,50.0,173.0,154.0 | 26.0,50.0,nil,nil
Builder/dialogs/CreateProgressBarDialog.xml | n6 | component | n6 | 省略 | 321.0,367.0,85.0,25.0 | 321.0,367.0,nil,nil
Builder/dialogs/CreateProgressBarDialog.xml | n7 | component | n7 | 省略 | 447.0,367.0,85.0,25.0 | 447.0,367.0,nil,nil
Builder/dialogs/CreateProjectDialog.xml | n6 | component | ok | 省略 | 154.0,239.0,85.0,25.0 | 154.0,239.0,nil,nil
Builder/dialogs/CreateProjectDialog.xml | n7 | component | cancel | 省略 | 272.0,239.0,85.0,25.0 | 272.0,239.0,nil,nil
Builder/dialogs/CreateScrollBarDialog.xml | n15 | image | n15 | 省略 | 13.0,37.0,200.0,319.0 | 13.0,37.0,nil,nil
Builder/dialogs/CreateScrollBarDialog.xml | n6 | component | n6 | 省略 | 384.0,378.0,85.0,25.0 | 384.0,378.0,nil,nil
Builder/dialogs/CreateScrollBarDialog.xml | n7 | component | n7 | 省略 | 499.0,378.0,85.0,25.0 | 499.0,378.0,nil,nil
Builder/dialogs/CreateScrollBarDialog.xml | n18 | component | n18 | 省略 | 384.0,378.0,85.0,25.0 | 384.0,378.0,nil,nil
Builder/dialogs/CreateScrollBarDialog.xml | n64 | component | n64 | 82,19 | 241.0,252.0,81.0,19.0 | 241.0,252.0,82.0,19.0
Builder/dialogs/CreateScrollBarDialog.xml | n65 | component | n65 | 82,19 | 344.0,252.0,81.0,19.0 | 344.0,252.0,82.0,19.0
Builder/dialogs/CreateScrollBarDialog.xml | n32 | text | n32 | 153,18 | 225.0,106.0,153.0,19.0 | 225.0,106.0,153.0,18.0
Builder/dialogs/CreateScrollBarDialog.xml | n36 | text | n36 | 185,18 | 225.0,106.0,184.0,19.0 | 225.0,106.0,185.0,18.0
Builder/dialogs/CreateScrollBarDialog.xml | n42 | text | n42 | 153,18 | 225.0,106.0,153.0,19.0 | 225.0,106.0,153.0,18.0
Builder/dialogs/CreateScrollBarDialog.xml | n60 | text | n60 | 209,18 | 232.0,137.0,208.0,19.0 | 232.0,137.0,209.0,18.0
Builder/dialogs/CreateScrollBarDialog.xml | n63 | component | n63 | 省略 | 269.0,378.0,85.0,25.0 | 269.0,378.0,nil,nil
Builder/dialogs/CreateScrollBarDialog.xml | n68 | text | n68 | 125,18 | 225.0,106.0,124.0,19.0 | 225.0,106.0,125.0,18.0
Builder/dialogs/CreateScrollBarDialog.xml | n70 | text | n70 | 209,18 | 232.0,137.0,208.0,19.0 | 232.0,137.0,209.0,18.0
Builder/dialogs/CreateSliderDialog.xml | n6 | component | n6 | 省略 | 379.0,365.0,85.0,25.0 | 379.0,365.0,nil,nil
Builder/dialogs/CreateSliderDialog.xml | n7 | component | n7 | 省略 | 494.0,366.0,85.0,25.0 | 494.0,366.0,nil,nil
Builder/dialogs/CreateSliderDialog.xml | n18 | component | n18 | 省略 | 379.0,365.0,85.0,25.0 | 379.0,365.0,nil,nil
Builder/dialogs/CreateSliderDialog.xml | n64 | component | n64 | 82,19 | 241.0,226.0,81.0,19.0 | 241.0,226.0,82.0,19.0
Builder/dialogs/CreateSliderDialog.xml | n65 | component | n65 | 82,19 | 344.0,226.0,81.0,19.0 | 344.0,226.0,82.0,19.0
Builder/dialogs/CreateSliderDialog.xml | n91 | component | titleType | 省略 | 306.0,259.0,100.0,20.0 | 306.0,259.0,nil,nil
Builder/dialogs/CreateSliderDialog.xml | n36 | text | n36 | 137,18 | 228.0,112.0,136.0,19.0 | 228.0,112.0,137.0,18.0
Builder/dialogs/CreateSliderDialog.xml | n63 | component | n63 | 省略 | 264.0,365.0,85.0,25.0 | 264.0,365.0,nil,nil
Builder/dialogs/CreateSliderDialog.xml | n68 | text | n68 | 149,18 | 225.0,106.0,148.0,19.0 | 225.0,106.0,149.0,18.0
Builder/dialogs/CreateSliderDialog.xml | n70 | text | n70 | 209,18 | 232.0,137.0,208.0,19.0 | 232.0,137.0,209.0,18.0
Builder/dialogs/CreateSliderDialog.xml | n82 | image | n82 | 省略 | 9.0,42.0,200.0,300.0 | 9.0,42.0,nil,nil
Builder/dialogs/CreateSliderDialog.xml | n83 | text | n83 | 161,18 | 228.0,112.0,160.0,19.0 | 228.0,112.0,161.0,18.0
Builder/dialogs/CreateWindowFrameDialog.xml | n6 | component | n6 | 省略 | 101.0,203.0,85.0,25.0 | 101.0,203.0,nil,nil
Builder/dialogs/CreateWindowFrameDialog.xml | n7 | component | n7 | 省略 | 227.0,203.0,85.0,25.0 | 227.0,203.0,nil,nil
Builder/dialogs/CurveEditDialog.xml | n2_eb4a | component | save | 省略 | 180.0,618.0,85.0,25.0 | 180.0,618.0,nil,nil
Builder/dialogs/CurveEditDialog.xml | n3_eb4a | component | apply | 省略 | 291.0,618.0,85.0,25.0 | 291.0,618.0,nil,nil
Builder/dialogs/CurveEditDialog.xml | n4_eb4a | component | cancel | 省略 | 397.0,618.0,85.0,25.0 | 397.0,618.0,nil,nil
Builder/dialogs/CurveEditDialog.xml | n16_eb4a | component | copy | 省略 | 599.0,30.0,22.0,22.0 | 599.0,30.0,nil,nil
Builder/dialogs/CurveEditDialog.xml | n17_eb4a | component | paste | 省略 | 626.0,30.0,22.0,22.0 | 626.0,30.0,nil,nil
Builder/dialogs/CurveEditDialog.xml | n20_eb4a | component | redo | 省略 | 572.0,30.0,22.0,22.0 | 572.0,30.0,nil,nil
Builder/dialogs/CurveEditDialog.xml | n21_eb4a | component | undo | 省略 | 545.0,30.0,22.0,22.0 | 545.0,30.0,nil,nil
Builder/dialogs/CurveGraph.xml | n4_eb4a | text | n4 | 31,19 | 553.0,816.0,30.0,19.0 | 553.0,816.0,31.0,19.0
Builder/dialogs/DownloadDialog.xml | n2 | component | btnInstall | 省略 | 137.0,90.0,85.0,25.0 | 137.0,90.0,nil,nil
Builder/dialogs/DownloadDialog.xml | n9 | text | n9 | 125,16 | 118.0,32.0,124.0,19.0 | 118.0,32.0,125.0,16.0
Builder/dialogs/DownloadDialog.xml | n10 | text | n10 | 65,16 | 144.0,41.0,64.0,19.0 | 144.0,41.0,65.0,16.0
Builder/dialogs/DownloadDialog.xml | n11 | text | n11 | 185,16 | 95.0,62.0,184.0,19.0 | 95.0,62.0,185.0,16.0
Builder/dialogs/FindDuplicateResourceDialog.xml | n23_rj5h | component | selectAll | 省略 | 405.0,445.0,22.0,22.0 | 405.0,445.0,nil,nil
Builder/dialogs/FindDuplicateResourceDialog.xml | n24_rj5h | component | selectReverse | 省略 | 439.0,445.0,22.0,22.0 | 439.0,445.0,nil,nil
Builder/dialogs/FindDuplicateResourceDialog.xml | n25_rj5h | component | selectNone | 省略 | 473.0,445.0,22.0,22.0 | 473.0,445.0,nil,nil
Builder/dialogs/FixConflictedNameDialog.xml | n3 | component | n3 | 省略 | 70.0,98.0,85.0,25.0 | 70.0,98.0,nil,nil
Builder/dialogs/FixConflictedNameDialog.xml | n4 | component | n4 | 省略 | 220.0,98.0,85.0,25.0 | 220.0,98.0,nil,nil
Builder/dialogs/FontEditDialog.xml | n20 | component | n20 | 省略 | 296.0,416.0,16.0,16.0 | 296.0,416.0,nil,nil
Builder/dialogs/FontEditDialog.xml | n23 | component | n23 | 省略 | 135.0,449.0,16.0,16.0 | 135.0,449.0,nil,nil
Builder/dialogs/FontEditDialog.xml | n26 | component | n26 | 省略 | 293.0,449.0,16.0,16.0 | 293.0,449.0,nil,nil
Builder/dialogs/FontEditDialog.xml | n9 | component | save | 省略 | 174.0,482.0,85.0,25.0 | 174.0,482.0,nil,nil
Builder/dialogs/FontEditDialog.xml | n17 | component | apply | 省略 | 285.0,482.0,85.0,25.0 | 285.0,482.0,nil,nil
Builder/dialogs/FontEditDialog.xml | n10 | component | cancel | 省略 | 391.0,482.0,85.0,25.0 | 391.0,482.0,nil,nil
Builder/dialogs/HotkeyDefinePanel.xml | n111_v3j1 | text | n111 | 77,18 | 83.0,14.0,76.0,19.0 | 83.0,14.0,77.0,18.0
Builder/dialogs/ImageEditDialog.xml | n74_qual | component | n74 | 省略 | 701.0,183.0,16.0,16.0 | 701.0,183.0,nil,nil
Builder/dialogs/ImageEditDialog.xml | n117_teue | component | n117 | 省略 | 725.0,208.0,16.0,16.0 | 725.0,208.0,nil,nil
Builder/dialogs/ImageEditDialog.xml | n64 | component | n64 | 37,19 | 287.0,437.0,36.0,19.0 | 287.0,437.0,37.0,19.0
Builder/dialogs/ImportPackageDialog.xml | n48_vfm1 | component | n48 | 82,19 | 15.0,399.0,81.0,19.0 | 15.0,399.0,82.0,19.0
Builder/dialogs/ImportPackageDialog.xml | n49_vfm1 | component | n49 | 70,19 | 15.0,429.0,69.0,19.0 | 15.0,429.0,70.0,19.0
Builder/dialogs/ImportResourceDialog.xml | n9 | text | n9 | 310,18 | 27.0,32.0,310.0,19.0 | 27.0,32.0,310.0,18.0
Builder/dialogs/InputDialog.xml | n3 | component | ok | 省略 | 75.0,91.0,85.0,25.0 | 75.0,91.0,nil,nil
Builder/dialogs/InputDialog.xml | n4 | component | cancel | 省略 | 193.0,91.0,85.0,25.0 | 193.0,91.0,nil,nil
Builder/dialogs/ListItemsEditDialog.xml | n40_q4xf | component | clearOnPublish | 108,19 | 194.0,33.0,107.0,19.0 | 194.0,33.0,108.0,19.0
Builder/dialogs/ListItemsEditDialog.xml | n85_ijwl | text | n85 | 166,18 | 503.0,32.0,163.0,19.0 | 503.0,32.0,166.0,18.0
Builder/dialogs/MovieClipEditDialog.xml | n88_nama | component | n88 | 省略 | 251.0,474.0,16.0,16.0 | 251.0,474.0,nil,nil
Builder/dialogs/MultiImageEditDialog.xml | n39 | component | cb0 | 72,19 | 18.0,31.0,71.0,19.0 | 18.0,31.0,72.0,19.0
Builder/dialogs/MultiImageEditDialog.xml | n40 | component | cb1 | 72,19 | 18.0,59.0,71.0,19.0 | 18.0,59.0,72.0,19.0
Builder/dialogs/MultiImageEditDialog.xml | n41 | component | cb2 | 48,19 | 18.0,89.0,47.0,19.0 | 18.0,89.0,48.0,19.0
Builder/dialogs/MultiImageEditDialog.xml | n42 | component | cb3 | 60,19 | 18.0,120.0,59.0,19.0 | 18.0,120.0,60.0,19.0
Builder/dialogs/MultiImageEditDialog.xml | n43_r1st | component | n43 | 26,20 | 139.0,31.0,25.0,20.0 | 139.0,31.0,26.0,20.0
Builder/dialogs/MultiImageEditDialog.xml | n44_r1st | component | n44 | 50,20 | 170.0,31.0,49.0,20.0 | 170.0,31.0,50.0,20.0
Builder/dialogs/MultiImageEditDialog.xml | n45_r1st | component | n45 | 省略 | 225.0,31.0,38.0,20.0 | 225.0,31.0,nil,nil
Builder/dialogs/MultiImageEditDialog.xml | n47_pajj | component | cb4 | 96,19 | 18.0,152.0,95.0,19.0 | 18.0,152.0,96.0,19.0
Builder/dialogs/PackageGroupsEditDialog.xml | n39 | text | n39 | 125,18 | 200.0,31.0,124.0,19.0 | 200.0,31.0,125.0,18.0
Builder/dialogs/PackageGroupsEditDialog.xml | n43 | text | count | 87,18 | 329.0,31.0,87.0,19.0 | 329.0,31.0,87.0,18.0
Builder/dialogs/PackageGroupsEditDialog.xml | n52_e4cx | component | selectAll | 省略 | 643.0,28.0,22.0,22.0 | 643.0,28.0,nil,nil
Builder/dialogs/PackageGroupsEditDialog.xml | n53_e4cx | component | selectReverse | 省略 | 677.0,28.0,22.0,22.0 | 677.0,28.0,nil,nil
Builder/dialogs/PackageGroupsEditDialog.xml | n55_e4cx | component | selectNone | 省略 | 711.0,28.0,22.0,22.0 | 711.0,28.0,nil,nil
Builder/dialogs/PasteOptionDialog.xml | n37 | component | n37 | 58,19 | 30.0,62.0,57.0,19.0 | 30.0,62.0,58.0,19.0
Builder/dialogs/PasteOptionDialog.xml | n38 | component | n38 | 46,19 | 30.0,89.0,45.0,19.0 | 30.0,89.0,46.0,19.0
Builder/dialogs/PasteOptionDialog.xml | n3 | component | n3 | 省略 | 102.0,149.0,85.0,25.0 | 102.0,149.0,nil,nil
Builder/dialogs/PasteOptionDialog.xml | n4 | component | n4 | 省略 | 231.0,149.0,85.0,25.0 | 231.0,149.0,nil,nil
Builder/dialogs/PasteOptionDialog.xml | n45 | component | n45 | 46,19 | 30.0,117.0,45.0,19.0 | 30.0,117.0,46.0,19.0
Builder/dialogs/PreferencesDialog.xml | n15 | component | cancel | 省略 | 472.0,430.0,85.0,25.0 | 472.0,430.0,nil,nil
Builder/dialogs/ProjectSettingsDialog.xml | n1 | component | basic | 省略 | 150.0,26.0,440.0,420.0 | 150.0,26.0,nil,nil
Builder/dialogs/ProjectSettingsDialog.xml | n2 | component | common | 省略 | 150.0,26.0,440.0,420.0 | 150.0,26.0,nil,nil
Builder/dialogs/ProjectSettingsDialog.xml | n25 | component | quick | 省略 | 150.0,26.0,440.0,420.0 | 150.0,26.0,nil,nil
Builder/dialogs/ProjectSettingsDialog.xml | n111_ntzr | component | i18n | 省略 | 150.0,26.0,440.0,420.0 | 150.0,26.0,nil,nil
Builder/dialogs/ProjectSettingsDialog.xml | n43 | component | customprops | 省略 | 150.0,26.0,440.0,420.0 | 150.0,26.0,nil,nil
Builder/dialogs/ProjectSettingsDialog.xml | n69_q6js | component | adaptation | 省略 | 150.0,26.0,440.0,420.0 | 150.0,26.0,nil,nil
Builder/dialogs/ProjectSettingsDialog.xml | n132_wxof | component | branch | 省略 | 150.0,26.0,440.0,420.0 | 150.0,26.0,nil,nil
Builder/dialogs/ProjectSettings_common.xml | n12 | component | textColor | 省略 | 128.0,64.0,30.0,16.0 | 128.0,64.0,nil,nil
Builder/dialogs/ProjectSettings_quick.xml | n32 | text | n32 | 275,18 | 8.0,331.0,285.0,19.0 | 8.0,331.0,275.0,18.0
Builder/dialogs/PromptDialog.xml | n0 | text | title | 387,22 | 9.0,23.0,387.0,26.0 | 9.0,23.0,387.0,22.0
Builder/dialogs/PublishDialog.xml | n134_sym6 | component | n134 | 51,28 | 196.0,25.0,50.0,28.0 | 196.0,25.0,51.0,28.0
Builder/dialogs/PublishDialog.xml | n135_sym6 | component | n135 | 63,28 | 248.0,25.0,62.0,28.0 | 248.0,25.0,63.0,28.0
Builder/dialogs/PublishGlobalSettings.xml | n32_x392 | component | maxAtlasSize | 省略 | 113.0,233.0,100.0,20.0 | 113.0,233.0,nil,nil
Builder/dialogs/PublishGlobalSettings.xml | n48_x392 | component | sizeOption | 省略 | 113.0,262.0,100.0,20.0 | 113.0,262.0,nil,nil
Builder/dialogs/PublishPackageSettings.xml | n177_x392 | component | n177 | 省略 | 439.0,65.0,16.0,16.0 | 439.0,65.0,nil,nil
Builder/dialogs/PublishPackageSettings.xml | n197_as27 | component | n197 | 省略 | 439.0,94.0,16.0,16.0 | 439.0,94.0,nil,nil
Builder/dialogs/PublishPackageSettings.xml | n145_x392 | component | maxAtlasSize | 省略 | 127.0,207.0,100.0,20.0 | 127.0,207.0,nil,nil
Builder/dialogs/PublishPackageSettings.xml | n150_x392 | component | sizeOption | 省略 | 127.0,236.0,100.0,20.0 | 127.0,236.0,nil,nil
Builder/dialogs/RegisterNoticeDialog.xml | n2_gcfv | component | buy | 省略 | 37.0,224.0,85.0,25.0 | 37.0,224.0,nil,nil
Builder/dialogs/RegisterNoticeDialog.xml | n3_gcfv | component | cancel | 省略 | 283.0,224.0,85.0,25.0 | 283.0,224.0,nil,nil
Builder/dialogs/RegisterNoticeDialog.xml | n7_mvnb | component | revoke | 省略 | 24.0,224.0,85.0,25.0 | 24.0,224.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n7_f613 | component | text | 省略 | 93.0,60.0,22.0,22.0 | 93.0,60.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n8_f613 | component | graph | 省略 | 168.0,60.0,22.0,22.0 | 168.0,60.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n10_f613 | component | loader | 省略 | 193.0,60.0,22.0,22.0 | 193.0,60.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n11_f613 | component | richtext | 省略 | 118.0,60.0,22.0,22.0 | 118.0,60.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n12_ii6t | component | inputtext | 省略 | 143.0,60.0,22.0,22.0 | 143.0,60.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n13_mdir | component | loader3D | 省略 | 218.0,60.0,22.0,22.0 | 218.0,60.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n1 | component | ok | 省略 | 97.0,213.0,85.0,25.0 | 97.0,213.0,nil,nil
Builder/dialogs/ReplaceObjectDialog.xml | n6 | component | cancel | 省略 | 195.0,213.0,85.0,25.0 | 195.0,213.0,nil,nil
Builder/dialogs/SaveConfirmDialog.xml | n6 | text | n6 | 149,18 | 14.0,30.0,148.0,19.0 | 14.0,30.0,149.0,18.0
Builder/dialogs/SaveConfirmDialog.xml | n2 | component | btnYes | 省略 | 51.0,256.0,85.0,25.0 | 51.0,256.0,nil,nil
Builder/dialogs/SaveConfirmDialog.xml | n3 | component | btnNo | 省略 | 158.0,256.0,85.0,25.0 | 158.0,256.0,nil,nil
Builder/dialogs/SaveConfirmDialog.xml | n4 | component | btnCancel | 省略 | 264.0,255.0,85.0,25.0 | 264.0,255.0,nil,nil
Builder/dialogs/ScrollBarSettingDialog.xml | n1 | component | n1 | 省略 | 61.0,94.0,85.0,25.0 | 61.0,94.0,nil,nil
Builder/dialogs/ScrollBarSettingDialog.xml | n6 | component | n6 | 省略 | 173.0,94.0,85.0,25.0 | 173.0,94.0,nil,nil
Builder/dialogs/SkeletonInfoDialog.xml | n9 | component | save | 省略 | 67.0,166.0,85.0,25.0 | 67.0,166.0,nil,nil
Builder/dialogs/SkeletonInfoDialog.xml | n10 | component | cancel | 省略 | 265.0,166.0,85.0,25.0 | 265.0,166.0,nil,nil
Builder/dialogs/SkeletonInfoDialog.xml | n38_cp0j | component | reset | 省略 | 166.0,166.0,85.0,25.0 | 166.0,166.0,nil,nil
Builder/dialogs/TTFFontInfoDialog.xml | n9 | component | save | 省略 | 67.0,193.0,85.0,25.0 | 67.0,193.0,nil,nil
Builder/dialogs/TTFFontInfoDialog.xml | n10 | component | cancel | 省略 | 265.0,193.0,85.0,25.0 | 265.0,193.0,nil,nil
Builder/dialogs/TTFFontInfoDialog.xml | n40_cp0j | component | reset | 省略 | 166.0,193.0,85.0,25.0 | 166.0,193.0,nil,nil
Builder/dialogs/ToggleColorSpaceDialog.xml | n9 | component | save | 省略 | 95.0,84.0,85.0,25.0 | 95.0,84.0,nil,nil
Builder/dialogs/ToggleColorSpaceDialog.xml | n10 | component | cancel | 省略 | 236.0,84.0,85.0,25.0 | 236.0,84.0,nil,nil
Builder/inspectors/BasicPropsPanel.xml | n53 | component | n53 | 省略 | 247.0,7.0,16.0,16.0 | 247.0,7.0,nil,nil
Builder/inspectors/BasicPropsPanel.xml | n81_ruil | component | showRestrictSize | 省略 | 244.0,57.0,22.0,22.0 | 244.0,57.0,nil,nil
Builder/inspectors/ComDesignPropsPanel.xml | n69 | component | n69 | 省略 | 247.0,8.0,16.0,16.0 | 247.0,8.0,nil,nil
Builder/inspectors/ComEtcPropsPanel.xml | n54_rlad | component | editCustomProps | 省略 | 97.0,5.0,85.0,25.0 | 97.0,5.0,nil,nil
Builder/inspectors/ComPropsPanel.xml | n82 | component | n82 | 省略 | 247.0,124.0,16.0,16.0 | 247.0,124.0,nil,nil
Builder/inspectors/ComPropsPanel.xml | n115_gmju | component | n115 | 省略 | 247.0,203.0,16.0,16.0 | 247.0,203.0,nil,nil
Builder/inspectors/ComPropsPanel.xml | n114_gmju | component | n114 | 省略 | 247.0,256.0,16.0,16.0 | 247.0,256.0,nil,nil
Builder/inspectors/ComPropsPanel.xml | n87 | component | n87 | 省略 | 247.0,282.0,16.0,16.0 | 247.0,282.0,nil,nil
Builder/inspectors/ComPropsPanel.xml | n64 | component | bgColorEnabled | 省略 | 87.0,334.0,62.0,19.0 | 87.0,334.0,nil,nil
Builder/inspectors/ComPropsPanel.xml | n63 | component | bgColor | 省略 | 107.0,336.0,55.0,16.0 | 107.0,336.0,nil,nil
Builder/inspectors/ComPropsPanel.xml | n95 | component | n95 | 省略 | 247.0,334.0,16.0,16.0 | 247.0,334.0,nil,nil
Builder/inspectors/ComPropsPanel2.xml | n68_t23e | text | n68 | 80,18 | 4.0,7.0,80.0,19.0 | 4.0,7.0,80.0,18.0
Builder/inspectors/EtcPropsPanel.xml | n49_sqzs | text | n49 | 80,18 | 4.0,50.0,80.0,19.0 | 4.0,50.0,80.0,18.0
Builder/inspectors/FramePropsPanel.xml | n33 | component | tween | 62,19 | 10.0,39.0,61.0,19.0 | 10.0,39.0,62.0,19.0
Builder/inspectors/FramePropsPanel.xml | n86 | text | n86 | 80,18 | 4.0,-23.0,80.0,18.0 | 4.0,76.0,80.0,18.0
Builder/inspectors/FramePropsPanel.xml | n105 | text | n105 | 80,18 | 4.0,5.0,80.0,18.0 | 4.0,104.0,80.0,18.0
Builder/inspectors/FramePropsPanel.xml | n127 | text | n127 | 163,18 | 74.0,30.0,163.0,18.0 | 74.0,129.0,163.0,18.0
Builder/inspectors/FramePropsPanel.xml | n31 | component | easeType | 96,20 | 87.0,-25.0,96.0,20.0 | 87.0,74.0,96.0,20.0
Builder/inspectors/FramePropsPanel.xml | n72 | component | easeInOutType | 73,20 | 189.0,-25.0,73.0,20.0 | 189.0,74.0,73.0,20.0
Builder/inspectors/FramePropsPanel.xml | n107 | component | repeat | 省略 | 87.0,3.0,60.0,20.0 | 87.0,102.0,nil,nil
Builder/inspectors/FramePropsPanel.xml | n104 | component | yoyo | 51,19 | 155.0,5.0,51.0,19.0 | 155.0,104.0,51.0,19.0
Builder/inspectors/FramePropsPanel.xml | n130_eb4a | component | curveEdit | 省略 | 190.0,-25.0,22.0,22.0 | 190.0,74.0,nil,nil
Builder/inspectors/FramePropsPanel.xml | n73 | group | n73 | 258,73 | 4.0,-25.0,258.0,73.0 | 4.0,74.0,258.0,73.0
Builder/inspectors/FrameValuePropsPanel.xml | n124 | component | n124 | 省略 | 232.0,14.0,16.0,16.0 | 232.0,14.0,nil,nil
Builder/inspectors/FrameValuePropsPanel.xml | n150_r1st | component | positionInPercent | 132,19 | 10.0,58.0,131.0,19.0 | 10.0,58.0,132.0,19.0
Builder/inspectors/FrameValuePropsPanel.xml | n148_qkqy | component | usePath | 84,19 | 10.0,84.0,83.0,19.0 | 10.0,84.0,84.0,19.0
Builder/inspectors/FrameValuePropsPanel.xml | n161_m89o | component | pathEdit | 省略 | 99.0,83.0,22.0,22.0 | 100.0,83.0,nil,nil
Builder/inspectors/FrameValuePropsPanel.xml | n125 | component | n125 | 省略 | 191.0,15.0,16.0,16.0 | 191.0,15.0,nil,nil
Builder/inspectors/FrameValuePropsPanel.xml | n47 | component | color | 省略 | 60.0,13.0,55.0,16.0 | 60.0,13.0,nil,nil
Builder/inspectors/FrameValuePropsPanel.xml | n83 | component | frameEnabled | 36,19 | 10.0,14.0,35.0,19.0 | 10.0,14.0,36.0,19.0
Builder/inspectors/FrameValuePropsPanel.xml | n51 | component | frame | 省略 | 62.0,13.0,60.0,20.0 | 62.0,13.0,nil,nil
Builder/inspectors/FrameValuePropsPanel.xml | n49 | component | playing | 48,19 | 133.0,14.0,47.0,19.0 | 133.0,14.0,48.0,19.0
Builder/inspectors/FrameValuePropsPanel.xml | n122 | component | visible | 48,19 | 14.0,14.0,47.0,19.0 | 14.0,14.0,48.0,19.0
Builder/inspectors/GearPropsPanel.xml | n52_93ak | component | add | 71,22 | 10.0,89.0,70.0,22.0 | 10.0,89.0,71.0,22.0
Builder/inspectors/GraphPropsPanel.xml | n86_eemc | component | polygonEdit | 省略 | 239.0,6.0,22.0,22.0 | 239.0,6.0,nil,nil
Builder/inspectors/GraphPropsPanel.xml | n59 | component | lineColor | 省略 | 87.0,59.0,55.0,16.0 | 87.0,59.0,nil,nil
Builder/inspectors/GraphPropsPanel.xml | n60 | component | fillColor | 省略 | 87.0,87.0,55.0,16.0 | 87.0,87.0,nil,nil
Builder/inspectors/GraphPropsPanel.xml | n101_k7pj | component | resetAll | 省略 | 159.0,166.0,85.0,25.0 | 159.0,166.0,nil,nil
Builder/inspectors/GraphPropsPanel.xml | n102_828y | component | shapeLocked | 72,19 | 88.0,191.0,71.0,19.0 | 88.0,191.0,72.0,19.0
Builder/inspectors/GroupPropsPanel.xml | n78 | component | n78 | 58,19 | 59.0,5.0,57.0,19.0 | 59.0,5.0,58.0,19.0
Builder/inspectors/GroupPropsPanel.xml | n79 | component | advanced | 58,19 | 151.0,5.0,57.0,19.0 | 151.0,5.0,58.0,19.0
Builder/inspectors/GroupPropsPanel.xml | n76 | component | visible | 60,19 | 19.0,106.0,59.0,19.0 | 19.0,106.0,60.0,19.0
Builder/inspectors/GroupPropsPanel.xml | n88_jej2 | component | excludeInvisibles | 108,19 | 19.0,218.0,107.0,19.0 | 19.0,218.0,108.0,19.0
Builder/inspectors/GroupPropsPanel.xml | n102_lmbt | component | autoSizeDisabled | 120,19 | 19.0,243.0,119.0,19.0 | 19.0,243.0,120.0,19.0
Builder/inspectors/GroupPropsPanel.xml | n103_lmbt | component | n103 | 省略 | 141.0,244.0,16.0,16.0 | 142.0,244.0,nil,nil
Builder/inspectors/GroupPropsPanel.xml | n107_mq4a | component | hasMainGrid | 132,19 | 19.0,268.0,131.0,19.0 | 19.0,268.0,132.0,19.0
Builder/inspectors/GroupPropsPanel.xml | n108_mq4a | component | n108 | 省略 | 153.0,270.0,16.0,16.0 | 154.0,270.0,nil,nil
Builder/inspectors/ImagePropsPanel.xml | n72 | component | color | 省略 | 87.0,6.0,55.0,16.0 | 87.0,6.0,nil,nil
Builder/inspectors/Loader3DPropsPanel.xml | n73_x133 | component | color | 省略 | 87.0,139.0,55.0,16.0 | 87.0,139.0,nil,nil
Builder/inspectors/Loader3DPropsPanel.xml | n78_pdlw | component | frame | 省略 | 87.0,194.0,60.0,20.0 | 87.0,194.0,nil,nil
Builder/inspectors/LoaderPropsPanel.xml | n70 | component | frame | 省略 | 87.0,134.0,60.0,20.0 | 87.0,134.0,nil,nil
Builder/inspectors/LoaderPropsPanel.xml | n72 | component | color | 省略 | 87.0,163.0,55.0,16.0 | 87.0,163.0,nil,nil
Builder/inspectors/MovieClipPropsPanel.xml | n70 | component | frame | 省略 | 87.0,7.0,60.0,20.0 | 87.0,7.0,nil,nil
Builder/inspectors/MovieClipPropsPanel.xml | n32 | component | playing | 48,19 | 163.0,8.0,47.0,19.0 | 163.0,8.0,48.0,19.0
Builder/inspectors/MovieClipPropsPanel.xml | n72 | component | color | 省略 | 87.0,35.0,55.0,16.0 | 87.0,35.0,nil,nil
Builder/inspectors/RelationLabel.xml | n14_gj1q | component | percent | 67,24 | 0.0,0.0,71.0,24.0 | 0.0,0.0,67.0,24.0
Builder/inspectors/RelationLabel.xml | n12_gj1q | component | title | 49,24 | 0.0,0.0,53.0,24.0 | 0.0,0.0,49.0,24.0
Builder/inspectors/RelationLabel.xml | n15_erjf | graph | n15 | 48,1 | 0.0,23.0,52.0,1.0 | 0.0,23.0,48.0,1.0
Builder/inspectors/RelationPropsPanel.xml | n52_gj1q | component | add | 83,22 | 10.0,110.0,82.0,22.0 | 10.0,110.0,83.0,22.0
Builder/inspectors/SwfPropsPanel.xml | n32 | component | playing | 48,19 | 150.0,12.0,47.0,19.0 | 150.0,12.0,48.0,19.0
Builder/inspectors/TextEffectProPropsPanel.xml | n153_13hgb | component | strokeColor | 省略 | 131.0,82.0,55.0,16.0 | 131.0,82.0,nil,nil
Builder/inspectors/TextEffectProPropsPanel.xml | n161_13hgb | component | shadowColor | 省略 | 131.0,161.0,55.0,16.0 | 131.0,161.0,nil,nil
Builder/inspectors/TextEffectPropsPanel.xml | n154_13hgb | component | strokeColor | 省略 | 131.0,29.0,55.0,16.0 | 131.0,29.0,nil,nil
Builder/inspectors/TextEffectPropsPanel.xml | n156_13hgb | component | shadowColor | 省略 | 131.0,83.0,55.0,16.0 | 131.0,83.0,nil,nil
Builder/inspectors/TextPropsPanel.xml | n55 | component | fontSize | 省略 | 87.0,122.0,54.0,20.0 | 87.0,122.0,nil,nil
Builder/inspectors/TextPropsPanel.xml | n56 | component | color | 省略 | 87.0,148.0,55.0,16.0 | 87.0,148.0,nil,nil
Builder/inspectors/TransitionPropsPanel.xml | n70 | component | ignoreDisplayController | 132,19 | 19.0,33.0,131.0,19.0 | 19.0,33.0,132.0,19.0
Builder/inspectors/TransitionPropsPanel.xml | n71 | component | n71 | 省略 | 168.0,35.0,16.0,16.0 | 169.0,35.0,nil,nil
Builder/inspectors/TransitionPropsPanel.xml | n79 | component | autoStop | 168,19 | 19.0,56.0,167.0,19.0 | 19.0,56.0,168.0,19.0
Builder/inspectors/TransitionPropsPanel.xml | n72 | component | autoPlay | 72,19 | 17.0,104.0,71.0,19.0 | 17.0,104.0,72.0,19.0
Builder/inspectors/TransitionPropsPanel.xml | n73 | text | n73 | 67,18 | 33.0,125.0,67.0,19.0 | 33.0,125.0,67.0,18.0
Builder/inspectors/TransitionPropsPanel.xml | n76 | text | n76 | 67,18 | 32.0,150.0,67.0,19.0 | 32.0,150.0,67.0,18.0
Builder/inspectors/TransitionPropsPanel.xml | n86_kbvs | component | n86 | 省略 | 168.0,126.0,16.0,16.0 | 169.0,126.0,nil,nil
Builder/inspectors/extention/ButtonPropsPanel.xml | n57 | component | titleColor | 省略 | 109.0,102.0,55.0,16.0 | 109.0,102.0,nil,nil
Builder/inspectors/extention/ButtonPropsPanel.xml | n80 | component | titleFontSize | 省略 | 109.0,127.0,54.0,20.0 | 109.0,127.0,nil,nil
Builder/inspectors/extention/ButtonPropsPanel.xml | n89_mbaw | image | n89 | 省略 | 89.0,229.0,16.0,16.0 | 89.0,229.0,nil,nil
Builder/inspectors/extention/ButtonPropsPanel2.xml | n88_gwcn | component | n88 | 省略 | 86.0,114.0,87.0,20.0 | 86.0,114.0,nil,nil
Builder/inspectors/extention/ButtonPropsPanel2.xml | n89_mbaw | image | n89 | 省略 | 91.0,56.0,16.0,16.0 | 91.0,56.0,nil,nil
Builder/inspectors/extention/ComboBoxPropsPanel.xml | n73 | component | titleColor | 省略 | 161.0,50.0,30.0,16.0 | 161.0,50.0,nil,nil
Builder/inspectors/extention/ComboBoxPropsPanel.xml | n76 | component | visibleItemCount | 省略 | 86.0,98.0,60.0,20.0 | 86.0,98.0,nil,nil
Builder/inspectors/extention/ComboBoxPropsPanel.xml | n96_mbaw | image | n96 | 省略 | 89.0,175.0,16.0,16.0 | 89.0,175.0,nil,nil
Builder/inspectors/extention/ComboBoxPropsPanel2.xml | n71_e0th | component | n71 | 省略 | 86.0,40.0,87.0,20.0 | 86.0,40.0,nil,nil
Builder/inspectors/extention/Instructions.xml | n88_gwcn | text | n88 | 53,18 | 4.0,1.0,52.0,19.0 | 4.0,1.0,53.0,18.0
Builder/inspectors/extention/Instructions.xml | n89_gwcn | component | n89 | 省略 | 63.0,2.0,16.0,16.0 | 63.0,2.0,nil,nil
Builder/inspectors/extention/LabelPropsPanel.xml | n57 | component | titleColor | 省略 | 107.0,52.0,55.0,16.0 | 107.0,52.0,nil,nil
Builder/inspectors/extention/LabelPropsPanel.xml | n69 | component | titleFontSize | 省略 | 107.0,75.0,54.0,20.0 | 107.0,75.0,nil,nil
Builder/inspectors/extention/LabelPropsPanel.xml | n77_mbaw | image | n77 | 省略 | 89.0,151.0,16.0,16.0 | 89.0,151.0,nil,nil
Builder/inspectors/extention/LabelPropsPanel2.xml | n48_e0th | component | n48 | 省略 | 101.0,9.0,87.0,20.0 | 101.0,9.0,nil,nil
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n79_vdln | component | min | 省略 | 89.0,7.0,60.0,20.0 | 89.0,7.0,nil,nil
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n77_vdln | component | max | 省略 | 89.0,34.0,60.0,20.0 | 89.0,34.0,nil,nil
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n75_vdln | component | value | 省略 | 89.0,60.0,60.0,20.0 | 89.0,60.0,nil,nil
Builder/inspectors/extention/ProgressBarPropsPanel.xml | n83_mbaw | image | n83 | 省略 | 89.0,111.0,16.0,16.0 | 89.0,111.0,nil,nil
Builder/inspectors/extention/ProgressBarPropsPanel2.xml | n47 | text | n47 | 80,18 | 4.0,8.0,80.0,19.0 | 4.0,8.0,80.0,18.0
Builder/inspectors/extention/ProgressBarPropsPanel2.xml | n70 | component | reverse | 48,19 | 24.0,31.0,47.0,19.0 | 24.0,31.0,48.0,19.0
Builder/inspectors/extention/ProgressBarPropsPanel2.xml | n71_e0th | component | n71 | 省略 | 101.0,61.0,87.0,20.0 | 101.0,61.0,nil,nil
Builder/inspectors/extention/ScrollBarPropsPanel2.xml | n70 | component | fixedGripSize | 132,19 | 15.0,7.0,131.0,19.0 | 15.0,7.0,132.0,19.0
Builder/inspectors/extention/ScrollBarPropsPanel2.xml | n71_e0th | component | n71 | 省略 | 101.0,40.0,87.0,20.0 | 101.0,40.0,nil,nil
Builder/inspectors/extention/SliderPropsPanel.xml | n75_vdln | component | min | 省略 | 89.0,7.0,60.0,20.0 | 89.0,7.0,nil,nil
Builder/inspectors/extention/SliderPropsPanel.xml | n73 | component | max | 省略 | 89.0,34.0,60.0,20.0 | 89.0,34.0,nil,nil
Builder/inspectors/extention/SliderPropsPanel.xml | n71 | component | value | 省略 | 89.0,60.0,60.0,20.0 | 89.0,60.0,nil,nil
Builder/inspectors/extention/SliderPropsPanel2.xml | n47 | text | n47 | 80,18 | 4.0,9.0,80.0,19.0 | 4.0,9.0,80.0,18.0
Builder/inspectors/extention/SliderPropsPanel2.xml | n70_in52 | component | reverse | 48,19 | 26.0,38.0,47.0,19.0 | 26.0,38.0,48.0,19.0
Builder/inspectors/extention/SliderPropsPanel2.xml | n73_iz6l | component | changeOnClick | 120,19 | 26.0,92.0,119.0,19.0 | 26.0,92.0,120.0,19.0
Builder/inspectors/extention/SliderPropsPanel2.xml | n72_9rrf | component | wholeNumbers | 72,19 | 26.0,64.0,71.0,19.0 | 26.0,64.0,72.0,19.0
Builder/inspectors/extention/SliderPropsPanel2.xml | n71_e0th | component | n71 | 省略 | 101.0,129.0,87.0,20.0 | 101.0,129.0,nil,nil
Builder/inspectors/popup/FilterPropsPanel.xml | n141_ikov | component | copy | 省略 | 35.0,113.0,22.0,22.0 | 35.0,113.0,nil,nil
Builder/inspectors/popup/FilterPropsPanel.xml | n143_ikov | component | paste | 省略 | 63.0,113.0,22.0,22.0 | 63.0,113.0,nil,nil
Builder/inspectors/popup/FilterPropsPanel.xml | n144_ikov | component | reset | 省略 | 93.0,112.0,22.0,22.0 | 93.0,112.0,nil,nil
Builder/inspectors/popup/GearSettingsPanel.xml | n13_eb4a | component | curveEdit | 省略 | 193.0,66.0,22.0,22.0 | 193.0,66.0,nil,nil
Builder/inspectors/popup/InputPropsPanel.xml | n44 | component | password | 48,19 | 169.0,11.0,47.0,19.0 | 169.0,11.0,48.0,19.0
Builder/inspectors/popup/InputPropsPanel.xml | n43 | component | n43 | 省略 | 240.0,65.0,16.0,16.0 | 240.0,65.0,nil,nil
Builder/inspectors/popup/InputPropsPanel.xml | n42 | component | n42 | 省略 | 93.0,90.0,16.0,16.0 | 93.0,90.0,nil,nil
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n131_byix | component | autoResizeItem | 144,19 | 19.0,16.0,143.0,19.0 | 19.0,16.0,144.0,19.0
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n132_byix | component | n132 | 省略 | 162.0,17.0,16.0,16.0 | 163.0,17.0,nil,nil
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n133_tkc0 | component | foldInvisibleItems | 108,19 | 19.0,41.0,107.0,19.0 | 19.0,41.0,108.0,19.0
Builder/inspectors/popup/ListLayoutPropsPanel.xml | n134_tkc0 | component | scrollItemToViewOnClick | 204,19 | 19.0,66.0,203.0,19.0 | 19.0,66.0,204.0,19.0
Builder/inspectors/popup/TreeSettingsPanel.xml | n139_osko | component | clickToExpand | 省略 | 175.0,41.0,100.0,20.0 | 175.0,41.0,nil,nil
Builder/timeline/TimelineIndicator.xml | n1 | image | n1 | 省略 | 2.0,7.0,6.0,6.0 | 2.0,7.0,nil,nil
Builder/timeline/TimelineIndicator.xml | n2_dpcr | image | flag | 省略 | -1.0,3.0,11.0,11.0 | -1.0,3.0,nil,nil
Builder/timeline/TimelineIndicator.xml | n3_eyof | text | label | 25,16 | 9.0,-3.0,24.0,16.0 | 9.0,-3.0,25.0,16.0
Builder/timeline/TimelineView.xml | n30 | text | prompt | 268,19 | 179.0,29.0,208.0,19.0 | 179.0,29.0,268.0,19.0
Builder/timeline/TweenLine.xml | n1 | image | n1 | 省略 | 3.0,6.0,3.0,7.0 | 3.0,6.0,nil,nil
Builder/timeline/TweenLine.xml | n2 | image | n2 | 省略 | 3.0,6.0,3.0,7.0 | 3.0,6.0,nil,nil
Builder/timeline/TweenLine.xml | n3 | image | n3 | 省略 | 193.0,7.0,4.0,5.0 | 193.0,7.0,nil,nil
