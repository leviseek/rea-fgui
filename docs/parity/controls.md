# Builder 控件复核队列

按所在资源分类，保留具名候选、提示和含选项的控件。隐藏条件取自源 XML，非实测。完整索引见 [controls.jsonl](data/controls.jsonl)。

## 其他 Builder 组件（114）

组件 | 节点 | 名称 | 控件 | 文案或提示 | 显隐绑定 | 选项
--- | --- | --- | --- | --- | --- | ---
Builder/CanvasSettingsPanel.xml | n2_qilr | backgroundColor | ColorInput |  |  |
Builder/CanvasSettingsPanel.xml | n3_qilr | canvasColor | ColorInput |  |  |
Builder/CanvasSettingsPanel.xml | n6_qilr | auxline1 | Checkbox_as | 显示组件边缘虚线 |  |
Builder/CanvasSettingsPanel.xml | n7_qilr | auxline2 | Checkbox_as | 显示对齐提示线 |  |
Builder/CanvasSettingsPanel.xml | n9_omhu | docScaleOption | Checkbox_as | 每个文档使用单独的缩放比例 |  |
Builder/CanvasSettingsPanel.xml | n10_12gvk | showGrid | Checkbox_as | 显示网格 |  |
Builder/CanvasSettingsPanel.xml | n12_12gvk | gridSize | NumericInput |  |  |
Builder/CanvasSettingsPanel.xml | n13_12gvk | snapToGrid | Checkbox_as | 吸附到网格 |  |
Builder/CanvasSettingsPanel.xml | n15_h39q | gridColor | NumericInput |  |  |
Builder/ConsoleView.xml | n3 | list | list |  |  |
Builder/ConsoleView.xml | n13_jrsv | btnCopy | FlatIconButton | 复制到剪贴板 |  |
Builder/ConsoleView.xml | n5_qilr | btnClear | FlatIconButton | 清空 |  |
Builder/ConsoleView_item.xml | n0_ngyq | title | richtext | text |  |
Builder/ConsoleView_item.xml | n1_u2dk | icon | loader |  |  |
Builder/CustomArrangePanel.xml | n37 | lineSpacing | NumericInput |  |  |
Builder/CustomArrangePanel.xml | n38 | columnSpacing | NumericInput |  |  |
Builder/CustomArrangePanel.xml | n39 | columnCount | NumericInput |  |  |
Builder/CustomArrangePanel.xml | n49_ryaj | ok | Button | 排列 |  |
Builder/DocumentView.xml | n0 | docContainer | DocContainer |  |  |
Builder/DocumentView.xml | n33 | alignToolbar | AlignToolbar |  |  |
Builder/DocumentView.xml | n42 | objToolbar | ObjectToolbar |  | [{'controller': 'timelineMode', 'pages': '0'}] |
Builder/DocumentView.xml | n57 | hand | FlatIconButton_Radio | 拖动模式（按住空格可快捷切换） 或使用鼠标中键拖动 |  |
Builder/DocumentView.xml | n60 | arrow | FlatIconButton_Radio | 选择模式 |  |
Builder/DocumentView.xml | n47 | controllerPanel | ControllerPanel |  |  |
Builder/DocumentView.xml | n1 | tabs | list |  |  |
Builder/DocumentView.xml | n92_qilr | groupPathBar | GroupPathBar |  |  |
Builder/DocumentView.xml | n93_qilr | editingTransBar | EditingTransitionBar |  | [{'controller': 'timelineMode', 'pages': '1'}] |
Builder/FavoritesView.xml | n3 | treeView | list |  |  |
Builder/FavoritesView.xml | n5_qilr | btnCollapseAll | FlatIconButton | 全部折叠 |  |
Builder/FavoritesView.xml | n14_d8p0 | btnExpandAll | FlatIconButton | 全部展开 |  |
Builder/GroupPathBar.xml | n51 | list | list |  |  |
Builder/HierarchyView.xml | n21 | list | list |  |  |
Builder/HierarchyView.xml | n34_jvd5 | expand | ToggleIconButton | 全部展开/全部收起 |  |
Builder/HierarchyView.xml | n27_jvd5 | status | FlatIconButton | 隐藏元件 |  |
Builder/HierarchyView.xml | n29_jvd5 | lock | FlatIconButton | 锁定元件 |  |
Builder/HierarchyView.xml | n38_qilr | btnRelationDisabled | ToggleIconButton | 切换关联系统屏蔽状态（仅设计期有效） 屏蔽后，当手动修改元件坐标和大小时所有关联将不起作用。 |  |
Builder/HierarchyView.xml | n39_qilr | btnShowAllInvisibles | ToggleIconButton | 显示所有被显示控制器隐藏的元件（仅设计期有效） 即所有显示控制器不起作用，方便查看所有被控制器隐藏的元件 |  |
Builder/HierarchyView.xml | n41_dp9p | rename | FlatIconButton | 重命名(F2) |  |
Builder/HierarchyView.xml | n37_li8o | warnings | FlatIconButton |  |  |
Builder/HierarchyView.xml | n42_dp9p | searchBar | InlineSearchBar |  |  |
Builder/HierarchyView_item.xml | n6 | icon | loader |  |  |
Builder/HierarchyView_item.xml | n13 | expandButton | TreeExpandButton |  | [{'controller': 'leaf', 'pages': '0'}] |
Builder/HierarchyView_item.xml | n9 | status | ToggleIconButton |  |  |
Builder/HierarchyView_item.xml | n11 | lock | ToggleIconButton |  |  |
Builder/InlineSearchBar.xml | n99_dp9p | cancel | FlatIconButton_nobg |  | [{'controller': 'button', 'pages': '2,3'}] |
Builder/InspectorView.xml | n73 | list | list |  |  |
Builder/LibraryView.xml | n5_qilr | btnCollapseAll | FlatIconButton | 全部折叠 |  |
Builder/LibraryView.xml | n6_qilr | btnRefresh | RefreshButton | 刷新 |  |
Builder/LibraryView.xml | n7_qilr | btnSync | FlatIconButton_Check | 与编辑器链接 |  |
Builder/LibraryView.xml | n13_emg4 | btnTwoColumn | FlatIconButton_Check | 两栏显示 |  |
Builder/LibraryView.xml | n8_qilr | btnLocate | FlatIconButton | 定位当前文档 |  |
Builder/LibraryView.xml | n11_qilr | group | ComboBox |  |  |
Builder/LibraryView.xml | n3 | treeView | list |  |  |
Builder/LibraryView.xml | n14_emg4 | sep | LibView_sep |  |  |
Builder/LibraryView.xml | n15_emg4 | listView | list |  |  |
Builder/LibraryView.xml | n18_ep4r | iconSize | LibraryView_Slider |  |  |
Builder/LibraryView_Slider.xml | n17_ep4r | slider | Slider_HZ |  |  |
Builder/MainView.xml | n43 | toolbar | Toolbar |  | [{'controller': 'start', 'pages': '0'}] |
Builder/MainView.xml | n128_et85 | startScene | StartScene |  | [{'controller': 'start', 'pages': '1'}] |
Builder/MainView.xml | n136_u2dk | logItem | ConsoleView_item |  |  |
Builder/MainView.xml | n100_ah2b | newVersionPrompt | NewVersionPrompt |  |  |
Builder/MainView.xml | n10 | menuBar | MenuBar |  | [{'controller': 'menu', 'pages': '0'}] |
Builder/MainView.xml | n138_cgoa | userInfo | UserInfo |  |  |
Builder/NewVersionPrompt.xml | n97_ah2b | upgrade | Button_light | 立即更新 |  |
Builder/NewVersionPrompt.xml | n98_ah2b | later | Button_light | 稍后通知 |  |
Builder/NewVersionPrompt.xml | n99_fm2z | notes | Button_light | 发行说明 |  |
Builder/PlugInView.xml | n19 | list | list |  |  |
Builder/PlugInView.xml | n61_exa7 | reload | FlatIconButton | 重新载入全部插件 |  |
Builder/PlugInView.xml | n53_mvnb | pluginFolder | FlatIconButton | 打开插件文件夹 |  |
Builder/PlugInView.xml | n60_exa7 | newPlugin | FlatIconButton | 新建插件 |  |
Builder/PlugInView_item.xml | n21_mvnb | icon | loader |  |  |
Builder/PreviewView.xml | n19_d1l0 | play | PlayButton |  |  |
Builder/PreviewView.xml | n20_w36i | option | FlatIconButton |  |  |
Builder/RecentItem.xml | n0_et85 | title | richtext | [url=xx]FairyGUI-Unity-Demo[/url] |  |
Builder/RecentItem.xml | n2_et85 | delete | FlatIconButton |  | [{'controller': 'button', 'pages': '2,3'}] |
Builder/ReferenceView.xml | n13_n5mh | source | ResourceInput |  |  |
Builder/ReferenceView.xml | n19_kk1i | showReplace | ToggleIconButton | 显示替换选项 | [{'controller': 'queryType', 'pages': '0'}] |
Builder/ReferenceView.xml | n22_kk1i | find | Button | 查询 |  |
Builder/ReferenceView.xml | n20_kk1i | replaceTarget | ResourceInput |  |  |
Builder/ReferenceView.xml | n23_kk1i | replace | Button | 替换 |  |
Builder/ReferenceView.xml | n3 | list | list |  |  |
Builder/SearchView.xml | n3 | list | list |  |  |
Builder/SearchView.xml | n13_n5mh | keyword | TextInput |  |  |
Builder/SearchView.xml | n17_ml2h | find | IconButton |  |  |
Builder/StartScene.xml | n7_et85 | recentList | list |  |  |
Builder/TestView.xml | n6 | docContainer | DocContainer |  |  |
Builder/TestView.xml | n28_g3d6 | adaptation | EmCheckbox_as | 适配 |  |
Builder/TestView.xml | n29_g3d6 | device | ComboBox |  |  |
Builder/TestView.xml | n30_g3d6 | screenMatch | ComboBox |  |  | ['(无)', '全屏', '适应高度，左右居中', '适应宽度，上下居中']
Builder/TestView.xml | n34_g3d6 | contentScaler | IconButton | 输入设置 |  |
Builder/TestView.xml | n37_hv6o | controllerList | list |  |  |
Builder/TestView.xml | n41_rvrn | landscape | FlatIconButton_Radio | 横屏 |  |
Builder/TestView.xml | n44_rvrn | portrait | FlatIconButton_Radio | 竖屏 |  |
Builder/basic/ChildObjectInput.xml | n10 | icon | loader |  | [{'controller': 'c1', 'pages': '0'}] |
Builder/basic/ChildObjectInput.xml | n17_pxtp | clear | FlatIconButton | 删除关联 | [{'controller': 'c1', 'pages': '0'}, {'controller': 'hideClear', 'pages': '0', 'condition': '0'}] |
Builder/basic/ComPropertyInput.xml | n78_dx25 | title | Checkbox | Title |  |
Builder/basic/ComPropertyInput.xml | n75 | pages | ComboBox |  | [{'controller': 'propertyId', 'pages': '0'}] |
Builder/basic/ComPropertyInput.xml | n83_yo9d | textValue | TextArea |  | [{'controller': 'propertyId', 'pages': '1'}] |
Builder/basic/ComPropertyInput.xml | n85_yo9d | iconValue | ResourceInput |  | [{'controller': 'propertyId', 'pages': '2'}] |
Builder/basic/ControllerInput.xml | n64 | title | DropdownButton |  |  |
Builder/basic/ControllerMultiPageInput.xml | n64 | title | DropdownButton |  |  |
Builder/basic/ControllerPageInput.xml | n64 | title | DropdownButton |  |  |
Builder/basic/FontInput.xml | n132 | title | ResourceInput |  |  |
Builder/basic/FontInput.xml | n140 | chooseFont | IconButton |  |  |
Builder/basic/FontInput.xml | n164_s8d3 | preset | FlatIconButton |  |  |
Builder/basic/FontSizeInput.xml | n55 | title | NumericInput |  |  |
Builder/basic/FontSizeInput.xml | n78 | btn | FlatIconButton |  |  |
Builder/basic/RefreshButton.xml | n4 | icon | loader |  |  |
Builder/basic/ViewGrid.xml | n0_7fi9 | tab | list |  | [{'controller': 'tabLayout', 'pages': '0'}] |
Builder/basic/ViewGrid.xml | n9_gzi6 | tab2 | list |  | [{'controller': 'tabLayout', 'pages': '1'}] |
Builder/basic/ViewGrid.xml | n5_r5uk | content | ViewGrid_content |  |  |
Builder/controller/ControllerNameItem.xml | n4 | icon | loader |  |  |
Builder/controller/ControllerPanel.xml | n1 | list | list |  |  |
Builder/controller/ControllerPanel_test.xml | n1 | list | list |  |  |

## 动效区（17）

组件 | 节点 | 名称 | 控件 | 文案或提示 | 显隐绑定 | 选项
--- | --- | --- | --- | --- | --- | ---
Builder/TransitionListView.xml | n38_qilr | delete | FlatIconButton | 删除动效 |  |
Builder/TransitionListView.xml | n41_qilr | duplicate | FlatIconButton | 复制动效 |  |
Builder/TransitionListView.xml | n42_dp9p | rename | FlatIconButton | 重命名(F2) |  |
Builder/TransitionListView.xml | n21 | list | list |  |  |
Builder/TransitionListView.xml | n39_qilr | add | FlatIconButton | 新建动效 | [{'controller': 'testMode', 'pages': '0'}] |
Builder/TransitionListView_item.xml | n6 | icon | loader |  |  |
Builder/TransitionListView_item.xml | n2 | title | ListItemInput |  |  |
Builder/basic/TransitionInput.xml | n64 | title | DropdownButton |  |  |
Builder/timeline/Timeline.xml | n1 | range | TimelineRange |  |  |
Builder/timeline/TimelineNameItem.xml | n4 | icon | loader |  |  |
Builder/timeline/TimelinePanelInner.xml | n1 | head | TimelineHead |  |  |
Builder/timeline/TimelineView.xml | n16 | nameList | list |  |  |
Builder/timeline/TimelineView.xml | n29 | list | list |  |  |
Builder/timeline/TimelineView.xml | n15 | inner | TimelinePanelInner |  |  |
Builder/timeline/TimelineView.xml | n45_7s7j | timeTitles | list |  |  |
Builder/timeline/TimelineView.xml | n33_mcag | selContainer | TimelinePanelSelection |  |  |
Builder/timeline/TimelineView.xml | n38_kbvs | maxFrame | Slider_HZ |  |  |

## 工具栏和菜单条（45）

组件 | 节点 | 名称 | 控件 | 文案或提示 | 显隐绑定 | 选项
--- | --- | --- | --- | --- | --- | ---
Builder/AlignToolbar.xml | n33 | n33 | FlatIconButton | 左对齐 |  |
Builder/AlignToolbar.xml | n34 | n34 | FlatIconButton | 左右居中对齐 |  |
Builder/AlignToolbar.xml | n35 | n35 | FlatIconButton | 右对齐 |  |
Builder/AlignToolbar.xml | n36 | n36 | FlatIconButton | 上对齐 |  |
Builder/AlignToolbar.xml | n37 | n37 | FlatIconButton | 上下居中对齐 |  |
Builder/AlignToolbar.xml | n38 | n38 | FlatIconButton | 下对齐 |  |
Builder/AlignToolbar.xml | n39 | n39 | FlatIconButton | 相同宽度 |  |
Builder/AlignToolbar.xml | n40 | n40 | FlatIconButton | 相同高度 |  |
Builder/AlignToolbar.xml | n41 | n41 | FlatIconButton | 均匀行距 |  |
Builder/AlignToolbar.xml | n96_shwj | n96 | FlatIconButton | 均匀列距 |  |
Builder/AlignToolbar.xml | n97_shwj | n97 | FlatIconButton | 表格排列 |  |
Builder/MenuBar.xml | n2 | list | list |  |  |
Builder/ObjectToolbar.xml | n26 | text | FlatIconButton | 文本 |  |
Builder/ObjectToolbar.xml | n27 | graph | FlatIconButton | 图形 |  |
Builder/ObjectToolbar.xml | n28 | list | FlatIconButton | 列表 |  |
Builder/ObjectToolbar.xml | n29 | loader | FlatIconButton | 装载器 |  |
Builder/ObjectToolbar.xml | n31 | group | FlatIconButton | 组合 |  |
Builder/ObjectToolbar.xml | n32 | ungroup | FlatIconButton | 取消组合 |  |
Builder/ObjectToolbar.xml | n49 | richtext | FlatIconButton | 富文本 |  |
Builder/ObjectToolbar.xml | n98_ii6t | inputtext | FlatIconButton | 输入文本 |  |
Builder/ObjectToolbar.xml | n99_w1my | loader3D | FlatIconButton | 3D内容装载器 |  |
Builder/Toolbar.xml | n43 | viewScale | ComboBox | 放大：Ctrl+'+' 缩小：Ctrl+'-' 自由缩放：Ctrl+鼠标滚轮 恢复到100%：Ctrl+1 |  |
Builder/Toolbar.xml | n45 | tbCreateCom | FlatIconButton | 新建组件 |  |
Builder/Toolbar.xml | n46 | tbCreateButton | FlatIconButton | 新建按钮 |  |
Builder/Toolbar.xml | n47 | tbSave | FlatIconButton | 保存(Ctrl+S) |  |
Builder/Toolbar.xml | n48 | tbSaveAll | FlatIconButton | 全部保存 |  |
Builder/Toolbar.xml | n74 | tbCreateFont | FlatIconButton | 新建位图字体 |  |
Builder/Toolbar.xml | n75 | tbImport | FlatIconButton | 导入素材 |  |
Builder/Toolbar.xml | n84 | tbPublish | FlatIconButton | 发布(F9) |  |
Builder/Toolbar.xml | n85 | tbTest | FlatIconButton | 测试(F5) | [{'controller': 'test', 'pages': '0'}] |
Builder/Toolbar.xml | n87 | tbCreateMc | FlatIconButton | 新建动画 |  |
Builder/Toolbar.xml | n107_o859 | tbCreateComboBox | FlatIconButton | 新建下拉框 |  |
Builder/Toolbar.xml | n108_o859 | tbCreateProgressBar | FlatIconButton | 新建进度条 |  |
Builder/Toolbar.xml | n109_mcls | tbCreateSlider | FlatIconButton | 新建滑动条 |  |
Builder/Toolbar.xml | n110_f4bq | tbCreateLabel | FlatIconButton | 新建标签 |  |
Builder/Toolbar.xml | n121_qilr | tbCanvas | FlatIconButton | 显示设置 |  |
Builder/Toolbar.xml | n122_qilr | tbPublishSettings | FlatIconButton | 发布设置 |  |
Builder/Toolbar.xml | n123_qilr | tbPublishDesc | FlatIconButton | 发布定义(F10) |  |
Builder/Toolbar.xml | n127_qilr | branches | ComboBox |  |  |
Builder/Toolbar.xml | n129_dp9p | tbCreatePkg | FlatIconButton | 新建包 |  |
Builder/Toolbar.xml | n131_s3qd | lang | ComboBox |  |  |
Builder/Toolbar.xml | n132_s3qd | tbStopTest | FlatIconButton | 退出测试(ESC) | [{'controller': 'test', 'pages': '1'}] |
Builder/Toolbar.xml | n133_s3qd | tbReload | FlatIconButton | 重新载入(F5) |  |
Builder/Toolbar.xml | n134_nhhk | tbBranch | FlatIconButton | 发布设置 |  |
Builder/Toolbar.xml | n135_nhhk | tbLang | FlatIconButton | 语言设置 |  |

## 弹窗与子模板（509）

组件 | 节点 | 名称 | 控件 | 文案或提示 | 显隐绑定 | 选项
--- | --- | --- | --- | --- | --- | ---
Builder/dialogs/AboutDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/AboutDialog.xml | n13 | msg | richtext |  |  |
Builder/dialogs/AboutDialog.xml | n16_pmbq | license | richtext |  |  |
Builder/dialogs/AlertDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/AtlasDefinitionDialog.xml | n0_nb4z | frame | WindowFrame |  |  |
Builder/dialogs/AtlasDefinitionDialog.xml | n3_nb4z | resList | list |  |  |
Builder/dialogs/AtlasDefinitionDialog.xml | n7_nb4z | atlasList | list |  |  |
Builder/dialogs/AtlasDefinitionDialog.xml | n28_nb4z | max | NumericInput |  |  |
Builder/dialogs/AtlasDefinitionDialog.xml | n29_nb4z | compression | Checkbox_as | 压缩PNG |  |
Builder/dialogs/AtlasDefinitionDialog.xml | n1_nb4z | close | Button | 关闭 |  |
Builder/dialogs/AtlasList_item.xml | n20 | name | ListItemInput |  |  |
Builder/dialogs/Branch_item.xml | n13 | branchName | ListItemInput |  |  |
Builder/dialogs/ChooseFolderDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ChooseFolderDialog.xml | n19 | list | list |  |  |
Builder/dialogs/ChooseFontDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ChooseFontDialog.xml | n40 | select | Button | 选择 |  |
Builder/dialogs/ChooseFontDialog.xml | n41 | cancel | Button | 取消 |  |
Builder/dialogs/ChooseFontDialog.xml | n43_s8d3 | copy | Button | 复制 |  |
Builder/dialogs/ChooseFontDialog.xml | n48_nqrp | btnRefresh | IconButton | 刷新字体列表 |  |
Builder/dialogs/ChooseFontDialog.xml | n19 | list | list |  |  |
Builder/dialogs/ChoosePackageDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ChoosePackageDialog.xml | n40 | ok | Button | 确认 |  |
Builder/dialogs/ChoosePackageDialog.xml | n41 | cancel | Button | 取消 |  |
Builder/dialogs/ChoosePackageDialog.xml | n44_ajkn | pkgList | list |  |  |
Builder/dialogs/ChoosePackageDialog.xml | n46_ajkn | selectAll | IconButton | 全选 |  |
Builder/dialogs/ChoosePackageDialog.xml | n47_ajkn | selectReverse | IconButton | 反向选择 |  |
Builder/dialogs/ChoosePackageDialog.xml | n48_ajkn | selectNone | IconButton | 取消全选 |  |
Builder/dialogs/ChoosePackageDialog.xml | n50_ajkn | find | TextInput |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n19 | list | list |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n13 | save | Button | 保存 |  |
Builder/dialogs/ComPropertyEditDialog.xml | n14 | close | Button | 取消 |  |
Builder/dialogs/ComPropertyEditDialog.xml | n42_nhha | addItem | IconButton |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n43_nhha | removeItem | IconButton |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n44_nhha | moveUp | IconButton |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n45_nhha | moveDown | IconButton |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n68_c22z | insertItem | IconButton |  |  |
Builder/dialogs/ComPropertyEditDialog.xml | n67_dx25 | n67 | InfoButton | 可以将容器内任一元件或者嵌套的元件的指定属性暴露给外层。  元件名称：例如text1， comp.comp.loader1，层次关系用句号分隔 备注：显示在属性前的提示文字。 |  |
Builder/dialogs/ComPropertyEdit_item.xml | n13 | target | ListItemInput |  |  |
Builder/dialogs/ComPropertyEdit_item.xml | n17 | label | ListItemInput |  |  |
Builder/dialogs/ComPropertyEdit_item.xml | n21_dx25 | propText | RadioButton | 文本 |  |
Builder/dialogs/ComPropertyEdit_item.xml | n22_dx25 | propIcon | RadioButton | 图标 |  |
Builder/dialogs/ComboBoxEditDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ComboBoxEditDialog.xml | n19 | list | list |  |  |
Builder/dialogs/ComboBoxEditDialog.xml | n13 | save | Button | 保存 |  |
Builder/dialogs/ComboBoxEditDialog.xml | n14 | close | Button | 取消 |  |
Builder/dialogs/ComboBoxEditDialog.xml | n41_n6zs | clearOnPublish | EmCheckbox_as | 发布时自动清空 |  |
Builder/dialogs/ComboBoxEditDialog.xml | n42_nhha | addItem | IconButton |  |  |
Builder/dialogs/ComboBoxEditDialog.xml | n43_nhha | removeItem | IconButton |  |  |
Builder/dialogs/ComboBoxEditDialog.xml | n44_nhha | moveUp | IconButton |  |  |
Builder/dialogs/ComboBoxEditDialog.xml | n45_nhha | moveDown | IconButton |  |  |
Builder/dialogs/ComboBoxEditDialog.xml | n68_c22z | insertItem | IconButton |  |  |
Builder/dialogs/ComboBoxEdit_item.xml | n13 | text | ListItemInput |  |  |
Builder/dialogs/ComboBoxEdit_item.xml | n17 | value | ListItemInput |  |  |
Builder/dialogs/ComboBoxEdit_item.xml | n19 | icon | ListItemResourceInput |  |  |
Builder/dialogs/ConfirmDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ControllerEditDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ControllerEditDialog.xml | n16 | name | ComboBox2 |  |  |
Builder/dialogs/ControllerEditDialog.xml | n40 | alias | TextInput |  |  |
Builder/dialogs/ControllerEditDialog.xml | n118_omf5 | homePage_var | ComboBox |  | [{'controller': 'homepage', 'pages': '3'}] |
Builder/dialogs/ControllerEditDialog.xml | n116_omf5 | homePageType | ComboBox |  |  | ['第一页', '指定页面', '匹配分支名称', '匹配变量名称']
Builder/dialogs/ControllerEditDialog.xml | n117_omf5 | homePage | ControllerPageInput |  | [{'controller': 'homepage', 'pages': '1'}] |
Builder/dialogs/ControllerEditDialog.xml | n19 | pageList | list |  |  |
Builder/dialogs/ControllerEditDialog.xml | n34 | deleteController | Button | 删除控制器 |  |
Builder/dialogs/ControllerEditDialog.xml | n36 | autoRadioGroupDepth | EmCheckbox_as | 勾选后，在所有属于此控制器控制的单选按钮中， 选中状态的按钮都会被自动调整到其他按钮的最上面 |  |
Builder/dialogs/ControllerEditDialog.xml | n41 | exported | EmCheckbox_as | 勾选后，可以在组件的附加属性页面设置此控制器的活动页面。属性标题为别名或者控制器名称。 |  |
Builder/dialogs/ControllerEditDialog.xml | n13 | save | Button | 保存 |  |
Builder/dialogs/ControllerEditDialog.xml | n14 | cancel | Button | 取消 |  |
Builder/dialogs/ControllerEditDialog.xml | n56_ncy4 | actionList | list |  |  |
Builder/dialogs/ControllerEditDialog.xml | n58_dp9p | addPage | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n59_dp9p | removePage | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n60_dp9p | moveUp | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n61_dp9p | moveDown | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n62_dp9p | buttonTemplate | IconButton | 按钮控制器模板 |  |
Builder/dialogs/ControllerEditDialog.xml | n120_pptp | insertPage | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n67_dp9p | addAction | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n68_dp9p | removeAction | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n69_dp9p | moveUpAction | IconButton |  |  |
Builder/dialogs/ControllerEditDialog.xml | n70_dp9p | moveDownAction | IconButton |  |  |
Builder/dialogs/ControllerEdit_ActionItem.xml | n59_5yy4 | fromPage | ControllerMultiPageInput2 |  |  |
Builder/dialogs/ControllerEdit_ActionItem.xml | n61_5yy4 | toPage | ControllerMultiPageInput2 |  |  |
Builder/dialogs/ControllerEdit_ActionItem.xml | n69_qqmo | transitionName | TransitionInput |  |  |
Builder/dialogs/ControllerEdit_ActionItem.xml | n94_dp9p | edit | IconButton |  |  |
Builder/dialogs/ControllerEdit_ActionItem.xml | n79_g0r8 | controllerName | ControllerInput |  |  |
Builder/dialogs/ControllerEdit_ActionItem.xml | n83_g0r8 | targetPage | ControllerPageInput |  |  |
Builder/dialogs/ControllerEdit_PageItem.xml | n13 | name | ListItemInput |  |  |
Builder/dialogs/ControllerEdit_PageItem.xml | n15_kvg9 | remark | ListItemInput |  |  |
Builder/dialogs/CreateButtonDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateButtonDialog.xml | n29 | mode | ComboBox |  |  |
Builder/dialogs/CreateComDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateComboBoxDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateFontDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateFontDialog.xml | n6 | btnCreate | Button | 创建 |  |
Builder/dialogs/CreateFontDialog.xml | n7 | btnCancel | Button | 取消 |  |
Builder/dialogs/CreateLabelDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateMovieClipDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateMovieClipDialog.xml | n6 | btnCreate | Button | 创建 |  |
Builder/dialogs/CreateMovieClipDialog.xml | n7 | btnCancel | Button | 取消 |  |
Builder/dialogs/CreatePackageDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreatePackageDialog.xml | n6 | btnCreate | Button | 创建 |  |
Builder/dialogs/CreatePackageDialog.xml | n7 | btnCancel | Button | 取消 |  |
Builder/dialogs/CreatePluginDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreatePluginDialog.xml | n17_et85 | name | TextInput |  |  |
Builder/dialogs/CreatePluginDialog.xml | n18_et85 | displayName | TextInput |  |  |
Builder/dialogs/CreatePluginDialog.xml | n21_et85 | template | ComboBox |  |  | ['空白(Lua)', '空白(JavaScript)', '空白(TypeScript)', '发布代码(Lua)', '发布代码(TypeScript)']
Builder/dialogs/CreatePluginDialog.xml | n23_exa7 | desc | TextArea |  |  |
Builder/dialogs/CreatePluginDialog.xml | n6 | ok | Button | 创建 |  |
Builder/dialogs/CreatePluginDialog.xml | n7 | cancel | Button | 取消 |  |
Builder/dialogs/CreatePopupMenuDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateProgressBarDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateProgressBarDialog.xml | n88 | titleType | ComboBox |  |  |
Builder/dialogs/CreateProgressBarDialog.xml | n89 | reverse | Checkbox | 反向 |  |
Builder/dialogs/CreateProjectDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateProjectDialog.xml | n17_et85 | name | TextInput |  |  |
Builder/dialogs/CreateProjectDialog.xml | n18_et85 | path | TextInput |  |  |
Builder/dialogs/CreateProjectDialog.xml | n19_et85 | btnBrowse | Button | 浏览.. |  |
Builder/dialogs/CreateProjectDialog.xml | n21_et85 | type | ComboBox |  |  |
Builder/dialogs/CreateProjectDialog.xml | n6 | ok | Button | 创建 |  |
Builder/dialogs/CreateProjectDialog.xml | n7 | cancel | Button | 取消 |  |
Builder/dialogs/CreateProjectDialog.xml | n22_oqea | shouldCreateSubFolder | Checkbox | 在此位置创建子目录 |  |
Builder/dialogs/CreateScrollBarDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateSliderDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CreateSliderDialog.xml | n91 | titleType | ComboBox |  |  |
Builder/dialogs/CreateWindowFrameDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/CurveEditDialog.xml | n0_eb4a | frame | WindowFrame |  |  |
Builder/dialogs/CurveEditDialog.xml | n2_eb4a | save | Button | 保存 |  |
Builder/dialogs/CurveEditDialog.xml | n3_eb4a | apply | Button | 应用 |  |
Builder/dialogs/CurveEditDialog.xml | n4_eb4a | cancel | Button | 取消 |  |
Builder/dialogs/CurveEditDialog.xml | n10_eb4a | graphContainer | CurveContainer |  |  |
Builder/dialogs/CurveEditDialog.xml | n16_eb4a | copy | FlatIconButton | 复制数据 |  |
Builder/dialogs/CurveEditDialog.xml | n17_eb4a | paste | FlatIconButton | 粘贴数据 |  |
Builder/dialogs/CurveEditDialog.xml | n18_eb4a | easeType | ComboBox |  |  |
Builder/dialogs/CurveEditDialog.xml | n19_eb4a | easeInOutType | ComboBox |  |  |
Builder/dialogs/CurveEditDialog.xml | n20_eb4a | redo | FlatIconButton | 重做 |  |
Builder/dialogs/CurveEditDialog.xml | n21_eb4a | undo | FlatIconButton | 撤销 |  |
Builder/dialogs/DeviceEdit_item.xml | n13 | name | ListItemInput |  |  |
Builder/dialogs/DeviceEdit_item.xml | n14_uebo | x | ListItemInput |  |  |
Builder/dialogs/DeviceEdit_item.xml | n15_uebo | y | ListItemInput |  |  |
Builder/dialogs/DownloadDialog.xml | n1 | frame | WindowFrame |  |  |
Builder/dialogs/DownloadDialog.xml | n2 | btnInstall | Button | 立即安装 | [{'controller': 'c1', 'pages': '1'}] |
Builder/dialogs/DownloadDialog.xml | n3 | btnCancel | Button | 残忍取消 | [{'controller': 'c1', 'pages': '0'}] |
Builder/dialogs/ExcludedResourceEdit_item.xml | n15 | title | ListItemResourceInput |  |  |
Builder/dialogs/ExportPackageDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ExportPackageDialog.xml | n19 | list | list |  |  |
Builder/dialogs/ExportPackageDialog.xml | n40 | ok | Button | 导出 |  |
Builder/dialogs/ExportPackageDialog.xml | n41 | cancel | Button | 取消 |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n0_ajkn | frame | WindowFrame |  |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n4_hitu | start | Button | 搜索 |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n8_rj5h | close | Button | 关闭 |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n20_twsl | list1 | list |  |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n5_hitu | list2 | list |  |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n21_rj5h | progress | ProgressBar |  | [{'controller': 'step', 'pages': '1'}] |
Builder/dialogs/FindDuplicateResourceDialog.xml | n22_rj5h | merge | Button | 合并选中资源 |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n23_rj5h | selectAll | IconButton | 全选 |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n24_rj5h | selectReverse | IconButton | 反向选择 |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n25_rj5h | selectNone | IconButton | 取消全选 |  |
Builder/dialogs/FindDuplicateResourceDialog.xml | n29_rj5h | setMergeTarget | Button | 设置为保留资源 |  |
Builder/dialogs/FindUnusedResourceDialog.xml | n0_ajkn | frame | WindowFrame |  |  |
Builder/dialogs/FindUnusedResourceDialog.xml | n4_hitu | start | Button | 搜索 |  |
Builder/dialogs/FindUnusedResourceDialog.xml | n8_rj5h | close | Button | 关闭 |  |
Builder/dialogs/FindUnusedResourceDialog.xml | n20_twsl | pkgList | list |  |  |
Builder/dialogs/FindUnusedResourceDialog.xml | n5_hitu | list | list |  |  |
Builder/dialogs/FindUnusedResourceDialog.xml | n21_rj5h | progress | ProgressBar |  | [{'controller': 'step', 'pages': '1'}] |
Builder/dialogs/FixConflictedNameDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/FolderPropertyDialog.xml | n61 | frame | WindowFrame |  |  |
Builder/dialogs/FolderPropertyDialog.xml | n63 | ok | Button | 保存 |  |
Builder/dialogs/FolderPropertyDialog.xml | n64 | cancel | Button | 取消 |  |
Builder/dialogs/FolderPropertyDialog.xml | n71_prja | atlas | ComboBox |  |  |
Builder/dialogs/FolderPropertyDialog.xml | n72_prja | atlasEnabled | Checkbox | 纹理集 |  |
Builder/dialogs/FontEditDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/FontEditDialog.xml | n1 | list | list |  |  |
Builder/dialogs/FontEditDialog.xml | n15 | imageContainer | ImageContainer |  |  |
Builder/dialogs/FontEditDialog.xml | n7 | deleteChar | Button | 删除选定字符 | [{'controller': 'ttf', 'pages': '0'}] |
Builder/dialogs/FontEditDialog.xml | n6 | size | NumericInput |  |  |
Builder/dialogs/FontEditDialog.xml | n19 | xadvance | NumericInput |  |  |
Builder/dialogs/FontEditDialog.xml | n20 | n20 | InfoButton | 当表格中的占位设置为0时， 使用这里的值 | [{'controller': 'ttf', 'pages': '0'}] |
Builder/dialogs/FontEditDialog.xml | n24 | resizable | Checkbox_as | 允许动态改变字号 |  |
Builder/dialogs/FontEditDialog.xml | n23 | n23 | InfoButton | 勾选后，使用这个字体的文本可以设置字体大小使图片缩放 |  |
Builder/dialogs/FontEditDialog.xml | n27 | colored | Checkbox_as | 允许动态改变颜色 |  |
Builder/dialogs/FontEditDialog.xml | n26 | n26 | InfoButton | 勾选后，使用这个字体的文本可以设置字体图片的颜色 |  |
Builder/dialogs/FontEditDialog.xml | n29 | fontTexture | ResourceInput |  |  |
Builder/dialogs/FontEditDialog.xml | n9 | save | Button | 保存 |  |
Builder/dialogs/FontEditDialog.xml | n17 | apply | Button | 应用 |  |
Builder/dialogs/FontEditDialog.xml | n10 | cancel | Button | 取消 |  |
Builder/dialogs/FontEdit_item.xml | n19 | char | ListItemInput |  |  |
Builder/dialogs/FontEdit_item.xml | n20 | xoffset | ListItemInput |  |  |
Builder/dialogs/FontEdit_item.xml | n21 | yoffset | ListItemInput |  |  |
Builder/dialogs/FontEdit_item.xml | n22 | xadvance | ListItemInput |  |  |
Builder/dialogs/FontList_item.xml | n19 | demo | loader |  |  |
Builder/dialogs/HotkeyDefinePanel.xml | n113_v3j1 | ok | Button | 确定 |  |
Builder/dialogs/HotkeyDefinePanel.xml | n114_v3j1 | cancel | Button | 取消 |  |
Builder/dialogs/HotkeyDefinePanel.xml | n115_v3j1 | reset | Button | 重置 |  |
Builder/dialogs/Hotkey_item.xml | n17 | title | richtext |  |  |
Builder/dialogs/ImageEditDialog.xml | n24 | frame | WindowFrame |  |  |
Builder/dialogs/ImageEditDialog.xml | n26 | imageContainer | ImageContainer |  |  |
Builder/dialogs/ImageEditDialog.xml | n105_gq8o | width | XYInput |  |  |
Builder/dialogs/ImageEditDialog.xml | n106_gq8o | height | XYInput |  |  |
Builder/dialogs/ImageEditDialog.xml | n111_obsv | tileGrid | EmCheckbox_as | 平铺部分宫格 |  |
Builder/dialogs/ImageEditDialog.xml | n55 | gridTile0 | Checkbox |  |  |
Builder/dialogs/ImageEditDialog.xml | n59 | gridTile1 | Checkbox |  |  |
Builder/dialogs/ImageEditDialog.xml | n57 | gridTile2 | Checkbox |  |  |
Builder/dialogs/ImageEditDialog.xml | n58 | gridTile3 | Checkbox |  |  |
Builder/dialogs/ImageEditDialog.xml | n56 | gridTile4 | Checkbox |  |  |
Builder/dialogs/ImageEditDialog.xml | n13 | grid1 | NumericInput |  |  |
Builder/dialogs/ImageEditDialog.xml | n12 | grid3 | NumericInput |  |  |
Builder/dialogs/ImageEditDialog.xml | n11 | grid0 | NumericInput |  |  |
Builder/dialogs/ImageEditDialog.xml | n10 | grid2 | NumericInput |  |  |
Builder/dialogs/ImageEditDialog.xml | n118_nj9w | smoothing | Checkbox |  |  |
Builder/dialogs/ImageEditDialog.xml | n92_r1st | qualityOption | ComboBox |  |  | ['默认', '使用原始数据', '自定义']
Builder/dialogs/ImageEditDialog.xml | n25 | quality | NumericInput |  | [{'controller': 'qualityOption', 'pages': '2'}] |
Builder/dialogs/ImageEditDialog.xml | n20 | atlas | ComboBox |  |  |
Builder/dialogs/ImageEditDialog.xml | n71_qual | duplicatePadding | EmCheckbox_as | 重复边缘像素 |  |
Builder/dialogs/ImageEditDialog.xml | n74_qual | n74 | InfoButton | 勾选后，在图集里会自动将图片最边缘的像素扩充出来，以避免图片在拼接或者平铺时产生缝隙。 |  |
Builder/dialogs/ImageEditDialog.xml | n116_teue | disableTrim | EmCheckbox_as | 禁止裁剪边缘空白 |  |
Builder/dialogs/ImageEditDialog.xml | n117_teue | n117 | InfoButton | 勾选后，在发布时不会自动裁剪这张图片的边缘空白，即使在发布设置里勾选了裁剪图片边缘空白。 |  |
Builder/dialogs/ImageEditDialog.xml | n34 | import | Button | 更新... |  |
Builder/dialogs/ImageEditDialog.xml | n70_rynq | cutAlpha | Button | 裁剪边缘空白 |  |
Builder/dialogs/ImageEditDialog.xml | n21 | save | Button | 保存 |  |
Builder/dialogs/ImageEditDialog.xml | n22 | apply | Button | 应用 |  |
Builder/dialogs/ImageEditDialog.xml | n23 | close | Button | 关闭 |  |
Builder/dialogs/ImageEditDialog.xml | n109_gq8o | 4x | Button | 生成 @4x |  |
Builder/dialogs/ImageEditDialog.xml | n108_gq8o | 3x | Button | 生成 @3x |  |
Builder/dialogs/ImageEditDialog.xml | n107_gq8o | 2x | Button | 生成 @2x |  |
Builder/dialogs/ImportPackageDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ImportPackageDialog.xml | n19 | list | list |  |  |
Builder/dialogs/ImportPackageDialog.xml | n40 | ok | Button | 导入 |  |
Builder/dialogs/ImportPackageDialog.xml | n41 | cancel | Button | 取消 |  |
Builder/dialogs/ImportPackageDialog.xml | n44_cdxv | targetLocation | TextInput |  |  |
Builder/dialogs/ImportPackageDialog.xml | n45_cdxv | browse | Button | ... |  |
Builder/dialogs/ImportPackageDialog.xml | n50_vfm1 | targetPackage | TextInput |  |  |
Builder/dialogs/ImportResourceDialog.xml | n1 | frame | WindowFrame |  |  |
Builder/dialogs/ImportResourceDialog.xml | n3 | btnCancel | Button | 取消 |  |
Builder/dialogs/InputDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/InputDialog.xml | n2 | input | TextInput |  |  |
Builder/dialogs/InputDialog.xml | n3 | ok | Button | 确定 |  |
Builder/dialogs/InputDialog.xml | n4 | cancel | Button | 取消 |  |
Builder/dialogs/LangSetting_item.xml | n15 | url | ListItemResourceInput |  |  |
Builder/dialogs/LangSetting_item.xml | n13 | title | ListItemInput |  |  |
Builder/dialogs/Lang_item.xml | n13 | title | ListItemInput |  |  |
Builder/dialogs/Lang_item.xml | n14_vbd2 | path | ListItemInput |  |  |
Builder/dialogs/ListItemsEditDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ListItemsEditDialog.xml | n19 | list | list |  |  |
Builder/dialogs/ListItemsEditDialog.xml | n13 | save | Button | 保存 |  |
Builder/dialogs/ListItemsEditDialog.xml | n14 | cancel | Button | 取消 |  |
Builder/dialogs/ListItemsEditDialog.xml | n53_uytn | apply | Button | 应用 |  |
Builder/dialogs/ListItemsEditDialog.xml | n40_q4xf | clearOnPublish | EmCheckbox_as | 发布时自动清空 |  |
Builder/dialogs/ListItemsEditDialog.xml | n64_nhha | addItem | IconButton |  |  |
Builder/dialogs/ListItemsEditDialog.xml | n84_f5gz | insertItem | IconButton |  |  |
Builder/dialogs/ListItemsEditDialog.xml | n65_nhha | removeItem | IconButton |  |  |
Builder/dialogs/ListItemsEditDialog.xml | n66_nhha | moveUp | IconButton |  |  |
Builder/dialogs/ListItemsEditDialog.xml | n67_nhha | moveDown | IconButton |  |  |
Builder/dialogs/ListItemsEdit_item.xml | n15 | url | ListItemResourceInput |  |  |
Builder/dialogs/ListItemsEdit_item.xml | n13 | title | ListItemInput |  |  |
Builder/dialogs/ListItemsEdit_item.xml | n14 | icon | ListItemResourceInput |  |  |
Builder/dialogs/ListItemsEdit_item.xml | n20_mwte | name | ListItemInput |  |  |
Builder/dialogs/ListItemsEdit_item.xml | n22_duy1 | level | ListItemInput |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n24 | frame | WindowFrame |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n82_xbeb | fps | ComboBox |  |  | ['24', '30', '60']
Builder/dialogs/MovieClipEditDialog.xml | n60 | speed | NumericInput |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n63 | repeatDelay | NumericInput |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n65 | frameDelay | NumericInput |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n66 | swing | Checkbox |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n87_r1st | smoothing | Checkbox |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n20 | atlas | ComboBox |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n74 | container | ImageContainer |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n76 | btnImport | Button | 导入图片序列 |  |
Builder/dialogs/MovieClipEditDialog.xml | n77 | btnImport2 | Button | 导入Sprite表 |  |
Builder/dialogs/MovieClipEditDialog.xml | n88_nama | n88 | InfoButton | 也可以从库中拖入图片 |  |
Builder/dialogs/MovieClipEditDialog.xml | n89_nama | btnExport | Button | 导出图片序列 |  |
Builder/dialogs/MovieClipEditDialog.xml | n42 | btnSave | Button | 保存 |  |
Builder/dialogs/MovieClipEditDialog.xml | n44 | btnClose | Button | 关闭 |  |
Builder/dialogs/MovieClipEditDialog.xml | n68 | play | ToggleIconButton |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n69 | currentFrame | TextInput |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n70 | prevFrame | FlatIconButton |  |  |
Builder/dialogs/MovieClipEditDialog.xml | n71 | nextFrame | FlatIconButton |  |  |
Builder/dialogs/MultiImageEditDialog.xml | n24 | frame | WindowFrame |  |  |
Builder/dialogs/MultiImageEditDialog.xml | n18 | qualityOption | ComboBox |  |  | ['默认', '使用原始数据', '自定义']
Builder/dialogs/MultiImageEditDialog.xml | n25 | quality | TextInput |  | [{'controller': 'qualityOption', 'pages': '2'}] |
Builder/dialogs/MultiImageEditDialog.xml | n20 | atlas | ComboBox |  |  |
Builder/dialogs/MultiImageEditDialog.xml | n33 | smoothing | ComboBox |  |  | ['否', '是']
Builder/dialogs/MultiImageEditDialog.xml | n39 | cb0 | Checkbox_as | 缩放模式 |  |
Builder/dialogs/MultiImageEditDialog.xml | n40 | cb1 | Checkbox_as | 允许平滑 |  |
Builder/dialogs/MultiImageEditDialog.xml | n41 | cb2 | Checkbox_as | 质量 |  |
Builder/dialogs/MultiImageEditDialog.xml | n42 | cb3 | Checkbox_as | 纹理集 |  |
Builder/dialogs/MultiImageEditDialog.xml | n47_pajj | cb4 | EmCheckbox_as | 重复边缘像素 |  |
Builder/dialogs/MultiImageEditDialog.xml | n48_pajj | duplicatePadding | ComboBox |  |  | ['否', '是']
Builder/dialogs/PackageGroupsEditDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n14 | close | Button | 关闭 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n19 | pkgList | list |  |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n45_e4cx | groupList | list |  |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n49_e4cx | addGroup | IconButton | 增加分组 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n50_e4cx | removeGroup | IconButton | 删除分组 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n56_e4cx | moveUp | IconButton | 上移 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n57_e4cx | moveDown | IconButton | 下移 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n58_e4cx | editGroup | IconButton | 重命名分组 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n52_e4cx | selectAll | IconButton | 全选 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n53_e4cx | selectReverse | IconButton | 反向选择 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n55_e4cx | selectNone | IconButton | 取消全选 |  |
Builder/dialogs/PackageGroupsEditDialog.xml | n59_t5zw | find | TextInput |  |  |
Builder/dialogs/PasteOptionDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/PreferencesDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/PreferencesDialog.xml | n43_g9yd | tab | list |  |  |
Builder/dialogs/PreferencesDialog.xml | n40_htim | checkNewVersion | ComboBox |  |  |
Builder/dialogs/PreferencesDialog.xml | n38 | language | ComboBox |  |  |
Builder/dialogs/PreferencesDialog.xml | n64_q3bc | publishAction | ComboBox |  |  | ['发布当前包', '发布所有修改过的包', '发布所有包']
Builder/dialogs/PreferencesDialog.xml | n66_p3dt | saveBeforePublish | ComboBox |  |  | ['否', '是']
Builder/dialogs/PreferencesDialog.xml | n72_oqea | editorFont | TextInput |  |  |
Builder/dialogs/PreferencesDialog.xml | n48_g9yd | functionList | list |  |  |
Builder/dialogs/PreferencesDialog.xml | n51_v3j1 | resetHotkeys | Button | 恢复默认设置 |  |
Builder/dialogs/PreferencesDialog.xml | n15 | cancel | Button | 关闭 |  |
Builder/dialogs/PreferencesDialog.xml | n68_h76e | pngTool | TextInput |  |  |
Builder/dialogs/PreferencesDialog.xml | n69_h76e | browseTool | Button | .. |  |
Builder/dialogs/ProjectProps_item.xml | n13 | text | ListItemInput |  |  |
Builder/dialogs/ProjectProps_item.xml | n17 | value | ListItemInput |  |  |
Builder/dialogs/ProjectSettingsDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ProjectSettingsDialog.xml | n52_vbrg | tab | list |  |  |
Builder/dialogs/ProjectSettingsDialog.xml | n14 | ok | Button | 确定 |  |
Builder/dialogs/ProjectSettingsDialog.xml | n15 | cancel | Button | 取消 |  |
Builder/dialogs/ProjectSettingsDialog.xml | n82_q6js | apply | Button | 应用 |  |
Builder/dialogs/ProjectSettingsDialog.xml | n1 | basic | ProjectSettings_basic |  | [{'controller': 'c1', 'pages': '0'}] |
Builder/dialogs/ProjectSettingsDialog.xml | n2 | common | ProjectSettings_common |  | [{'controller': 'c1', 'pages': '1'}] |
Builder/dialogs/ProjectSettingsDialog.xml | n25 | quick | ProjectSettings_quick |  | [{'controller': 'c1', 'pages': '2'}] |
Builder/dialogs/ProjectSettingsDialog.xml | n111_ntzr | i18n | ProjectSettings_i18n |  | [{'controller': 'c1', 'pages': '6'}] |
Builder/dialogs/ProjectSettingsDialog.xml | n43 | customprops | ProjectSettings_customprops |  | [{'controller': 'c1', 'pages': '5'}] |
Builder/dialogs/ProjectSettingsDialog.xml | n69_q6js | adaptation | ProjectSettings_adaptation |  | [{'controller': 'c1', 'pages': '4'}] |
Builder/dialogs/ProjectSettingsDialog.xml | n132_wxof | branch | ProjectSettings_branch |  | [{'controller': 'c1', 'pages': '7'}] |
Builder/dialogs/ProjectSettings_adaptation.xml | n70_q6js | scaleMode | ComboBox |  |  | ['根据屏幕大小缩放', '不缩放']
Builder/dialogs/ProjectSettings_adaptation.xml | n71_q6js | designResolutionX | XYInput |  |  |
Builder/dialogs/ProjectSettings_adaptation.xml | n74_q6js | designResolutionY | XYInput |  |  |
Builder/dialogs/ProjectSettings_adaptation.xml | n75_q6js | screenMatchMode | ComboBox |  |  | ['适应宽度和高度', '适应宽度', '适应高度']
Builder/dialogs/ProjectSettings_adaptation.xml | n107_mdir | list | list |  |  |
Builder/dialogs/ProjectSettings_adaptation.xml | n108_mdir | add | IconButton |  |  |
Builder/dialogs/ProjectSettings_adaptation.xml | n109_mdir | remove | IconButton |  |  |
Builder/dialogs/ProjectSettings_adaptation.xml | n110_mdir | moveUp | IconButton |  |  |
Builder/dialogs/ProjectSettings_adaptation.xml | n111_mdir | moveDown | IconButton |  |  |
Builder/dialogs/ProjectSettings_adaptation.xml | n112_mdir | insert | IconButton |  |  |
Builder/dialogs/ProjectSettings_basic.xml | n8 | projectName | TextInput |  |  |
Builder/dialogs/ProjectSettings_basic.xml | n35 | projectType | ComboBox |  |  |
Builder/dialogs/ProjectSettings_branch.xml | n133_wxof | branches | list |  |  |
Builder/dialogs/ProjectSettings_branch.xml | n134_wxof | addBranch | IconButton | 新建分支 |  |
Builder/dialogs/ProjectSettings_branch.xml | n135_wxof | removeBranch | IconButton | 移除分支 |  |
Builder/dialogs/ProjectSettings_branch.xml | n146_wxof | editBranch | IconButton | 重命名分支 |  |
Builder/dialogs/ProjectSettings_common.xml | n9 | fontName | ResourceInput |  |  |
Builder/dialogs/ProjectSettings_common.xml | n11 | fontSize | NumericInput |  |  |
Builder/dialogs/ProjectSettings_common.xml | n12 | textColor | ColorInput |  |  |
Builder/dialogs/ProjectSettings_common.xml | n36 | chooseFont | IconButton |  |  |
Builder/dialogs/ProjectSettings_common.xml | n90_wqe7 | pivot | ComboBox |  |  | ['左上角', '中心作为轴心', '中心作为锚点']
Builder/dialogs/ProjectSettings_common.xml | n95_wqe7 | scrollBarDisplay | ComboBox |  |  |
Builder/dialogs/ProjectSettings_common.xml | n96_wqe7 | vtScrollBarRes | ResourceInput |  |  |
Builder/dialogs/ProjectSettings_common.xml | n97_wqe7 | hzScrollBarRes | ResourceInput |  |  |
Builder/dialogs/ProjectSettings_common.xml | n99_wqe7 | tipsRes | ResourceInput |  |  |
Builder/dialogs/ProjectSettings_common.xml | n101_wqe7 | buttonClickSound | ResourceInput |  |  |
Builder/dialogs/ProjectSettings_customprops.xml | n44 | customProps | list |  |  |
Builder/dialogs/ProjectSettings_customprops.xml | n106_nhha | addProp | IconButton |  |  |
Builder/dialogs/ProjectSettings_customprops.xml | n107_nhha | removeProp | IconButton |  |  |
Builder/dialogs/ProjectSettings_i18n.xml | n112_ntzr | langs | list |  |  |
Builder/dialogs/ProjectSettings_i18n.xml | n114_ntzr | addLang | IconButton |  |  |
Builder/dialogs/ProjectSettings_i18n.xml | n115_ntzr | removeLang | IconButton |  |  |
Builder/dialogs/ProjectSettings_i18n.xml | n120_ntzr | newLangFile | IconButton | 生成新的语言文件 |  |
Builder/dialogs/ProjectSettings_i18n.xml | n121_ntzr | syncLangFiles | IconButton | 更新所有语言文件 |  |
Builder/dialogs/ProjectSettings_quick.xml | n25 | colorScheme | TextArea |  |  |
Builder/dialogs/ProjectSettings_quick.xml | n26 | fontSizeScheme | TextArea |  |  |
Builder/dialogs/ProjectSettings_quick.xml | n83_s8d3 | fontScheme | TextArea |  |  |
Builder/dialogs/PublishDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/PublishDialog.xml | n26 | pkgs | list |  |  |
Builder/dialogs/PublishDialog.xml | n25 | publish | Button | 发布 |  |
Builder/dialogs/PublishDialog.xml | n53 | publishDesc | Button | 仅发布定义 |  |
Builder/dialogs/PublishDialog.xml | n35 | publishAll | Button | 全部发布 |  |
Builder/dialogs/PublishDialog.xml | n131_x392 | packageSettings | PublishPackageSettings |  | [{'controller': 'global', 'pages': '0'}] |
Builder/dialogs/PublishDialog.xml | n126_x392 | globalSettings | PublishGlobalSettings |  | [{'controller': 'global', 'pages': '1'}] |
Builder/dialogs/PublishDialog.xml | n4 | close | Button | 关闭 |  |
Builder/dialogs/PublishGlobalSettings.xml | n1_x392 | path | TextInput |  |  |
Builder/dialogs/PublishGlobalSettings.xml | n2_x392 | browse1 | Button | ... |  |
Builder/dialogs/PublishGlobalSettings.xml | n77_95yy | branchPath | TextInput |  |  |
Builder/dialogs/PublishGlobalSettings.xml | n79_95yy | browse3 | Button | ... |  |
Builder/dialogs/PublishGlobalSettings.xml | n8_x392 | fileExtension | TextInput |  |  |
Builder/dialogs/PublishGlobalSettings.xml | n28_x392 | binaryFormat | Checkbox_as | 使用二进制格式 |  |
Builder/dialogs/PublishGlobalSettings.xml | n27_x392 | compressDesc | Checkbox_as | 压缩描述文件 |  |
Builder/dialogs/PublishGlobalSettings.xml | n51_x392 | twoPackages | Checkbox_as | 两个压缩包 |  |
Builder/dialogs/PublishGlobalSettings.xml | n76_as27 | branchProcessing | ComboBox |  |  | ['主干包含所有分支', '主干合并活跃分支']
Builder/dialogs/PublishGlobalSettings.xml | n61_x392 | 2x | Checkbox | @2x |  |
Builder/dialogs/PublishGlobalSettings.xml | n62_x392 | 3x | Checkbox | @3x |  |
Builder/dialogs/PublishGlobalSettings.xml | n63_x392 | 4x | Checkbox | @4x |  |
Builder/dialogs/PublishGlobalSettings.xml | n80_ogj0 | seperatedAtlasForBranch | Checkbox_as | 每个分支使用独立的纹理集 | [{'controller': 'brach_processing', 'pages': '0'}] |
Builder/dialogs/PublishGlobalSettings.xml | n67_ht85 | image_bar | TitleBar | 图片质量 | [{'controller': 'support_atlas', 'pages': '0'}] |
Builder/dialogs/PublishGlobalSettings.xml | n69_ht85 | jpegQuality | NumericInput |  |  |
Builder/dialogs/PublishGlobalSettings.xml | n71_ht85 | compressPNG | ComboBox |  |  | ['否', '是']
Builder/dialogs/PublishGlobalSettings.xml | n32_x392 | maxAtlasSize | ComboBox |  |  | ['256', '512', '1024', '2048', '4096', '8192']
Builder/dialogs/PublishGlobalSettings.xml | n33_x392 | paging | Checkbox_as | 超出后自动分页 |  |
Builder/dialogs/PublishGlobalSettings.xml | n48_x392 | sizeOption | ComboBox |  |  | ['2的n次幂', '4的倍数', '不限制']
Builder/dialogs/PublishGlobalSettings.xml | n35_x392 | square | Checkbox_as | 正方形 |  |
Builder/dialogs/PublishGlobalSettings.xml | n36_x392 | rotation | Checkbox_as | 允许旋转 |  |
Builder/dialogs/PublishGlobalSettings.xml | n74_oh40 | trimImage | Checkbox_as | 裁剪图片边缘空白 |  |
Builder/dialogs/PublishGlobalSettings.xml | n57_x392 | allowGenCode | Checkbox_as | 允许发布代码 |  |
Builder/dialogs/PublishGlobalSettings.xml | n13_x392 | codePath | TextInput |  |  |
Builder/dialogs/PublishGlobalSettings.xml | n20_x392 | browse2 | Button | ... |  |
Builder/dialogs/PublishGlobalSettings.xml | n15_x392 | classNamePrefix | TextInput |  |  |
Builder/dialogs/PublishGlobalSettings.xml | n17_x392 | memberNamePrefix | TextInput |  |  |
Builder/dialogs/PublishGlobalSettings.xml | n21_x392 | ignoreNoname | Checkbox_as | 不生成使用默认名称的成员 |  |
Builder/dialogs/PublishGlobalSettings.xml | n22_x392 | getMemberByName | Checkbox_as | 使用名称获取成员对象 |  |
Builder/dialogs/PublishGlobalSettings.xml | n19_x392 | codePackageName | TextInput |  |  |
Builder/dialogs/PublishPackageSettings.xml | n131_x392 | pack_bar | TitleBar | 打包 |  |
Builder/dialogs/PublishPackageSettings.xml | n30 | fileName | TextInput |  |  |
Builder/dialogs/PublishPackageSettings.xml | n133_x392 | path | TextInput |  |  |
Builder/dialogs/PublishPackageSettings.xml | n134_x392 | browse1 | Button | ... |  |
Builder/dialogs/PublishPackageSettings.xml | n194_as27 | branchPath | TextInput |  |  |
Builder/dialogs/PublishPackageSettings.xml | n198_95yy | browse3 | Button | ... |  |
Builder/dialogs/PublishPackageSettings.xml | n132_x392 | pathOption | Checkbox_as | 使用全局配置 |  |
Builder/dialogs/PublishPackageSettings.xml | n177_x392 | n177 | InfoButton | 支持的变量： 分支名 - {branch_name}  文件名 - {publish_file_name} |  |
Builder/dialogs/PublishPackageSettings.xml | n197_as27 | n197 | InfoButton | 支持的变量： 分支名 - {branch_name}  文件名 - {publish_file_name} |  |
Builder/dialogs/PublishPackageSettings.xml | n174_x392 | twoPackages | Checkbox_as | 两个压缩包 | [{'controller': 'global_path', 'pages': '0'}] |
Builder/dialogs/PublishPackageSettings.xml | n143_x392 | atlas_bar | TitleBar | 纹理集 | [{'controller': 'support_atlas', 'pages': '1'}] |
Builder/dialogs/PublishPackageSettings.xml | n145_x392 | maxAtlasSize | ComboBox |  |  | ['256', '512', '1024', '2048', '4096', '8192']
Builder/dialogs/PublishPackageSettings.xml | n146_x392 | paging | Checkbox_as | 超出后自动分页 |  |
Builder/dialogs/PublishPackageSettings.xml | n150_x392 | sizeOption | ComboBox |  |  | ['2的n次幂', '4的倍数', '不限制']
Builder/dialogs/PublishPackageSettings.xml | n147_x392 | square | Checkbox_as | 正方形 |  |
Builder/dialogs/PublishPackageSettings.xml | n148_x392 | rotation | Checkbox_as | 允许旋转 |  |
Builder/dialogs/PublishPackageSettings.xml | n149_x392 | extractAlpha | Checkbox_as | 通过此方法，可以在Unity里将原纹理设置为不支持Alpha通道的格式（例如ETC1）以减少内存占用。 FairyGUI提供了专门的着色器混合。 |  |
Builder/dialogs/PublishPackageSettings.xml | n190_oakd | atlasOption | Checkbox_as | 使用全局配置 |  |
Builder/dialogs/PublishPackageSettings.xml | n193_nb4z | openDefinition | Button | 纹理集定义.. |  |
Builder/dialogs/PublishPackageSettings.xml | n154_x392 | code_bar | TitleBar | 发布代码 |  |
Builder/dialogs/PublishPackageSettings.xml | n168_x392 | genCode | Checkbox_as | 为本包生成代码 |  |
Builder/dialogs/PublishPackageSettings.xml | n156_x392 | codePath | TextInput |  |  |
Builder/dialogs/PublishPackageSettings.xml | n163_x392 | browse2 | Button | ... |  |
Builder/dialogs/PublishPackageSettings.xml | n192_qilr | codePathOption | Checkbox_as | 使用全局配置 |  |
Builder/dialogs/PublishPackageSettings.xml | n179_oakd | exclude_bar | TitleBar | 排除资源 |  |
Builder/dialogs/PublishPackageSettings.xml | n181_oakd | excludedList | list |  |  |
Builder/dialogs/PublishPackageSettings.xml | n184_oakd | removeExcluded | IconButton | 删除项目 |  |
Builder/dialogs/RegisterDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/RegisterDialog.xml | n45_p462 | code | TextArea |  |  |
Builder/dialogs/RegisterDialog.xml | n40 | ok | Button | 确定 |  |
Builder/dialogs/RegisterDialog.xml | n41 | cancel | Button | 取消 |  |
Builder/dialogs/RegisterDialog.xml | n50_d008 | machineId | TextInput |  |  |
Builder/dialogs/RegisterNoticeDialog.xml | n0_gcfv | frame | WindowFrame |  |  |
Builder/dialogs/RegisterNoticeDialog.xml | n2_gcfv | buy | Button | 购买 | [{'controller': 'c1', 'pages': '0,2,3'}] |
Builder/dialogs/RegisterNoticeDialog.xml | n3_gcfv | cancel | Button | 暂不 |  |
Builder/dialogs/RegisterNoticeDialog.xml | n6_fqsb | register | Button | 已有注册码 | [{'controller': 'c1', 'pages': '0,2,3'}] |
Builder/dialogs/RegisterNoticeDialog.xml | n7_mvnb | revoke | Button | 暂不 | [{'controller': 'c1', 'pages': '1'}] |
Builder/dialogs/ReplaceObjectDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n5 | target | ResourceInput |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n7_f613 | text | FlatIconButton |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n8_f613 | graph | FlatIconButton |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n10_f613 | loader | FlatIconButton |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n11_f613 | richtext | FlatIconButton |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n12_ii6t | inputtext | FlatIconButton |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n13_mdir | loader3D | FlatIconButton |  |  |
Builder/dialogs/ReplaceObjectDialog.xml | n1 | ok | Button | 确定 |  |
Builder/dialogs/ReplaceObjectDialog.xml | n6 | cancel | Button | 取消 |  |
Builder/dialogs/ReplaceObjectDialog.xml | n17_li0v | history | list |  |  |
Builder/dialogs/SaveConfirmDialog.xml | n1 | frame | WindowFrame |  |  |
Builder/dialogs/SaveConfirmDialog.xml | n7 | list | list |  |  |
Builder/dialogs/SaveConfirmDialog.xml | n2 | btnYes | Button | 是 |  |
Builder/dialogs/SaveConfirmDialog.xml | n3 | btnNo | Button | 否 |  |
Builder/dialogs/SaveConfirmDialog.xml | n4 | btnCancel | Button | 取消 |  |
Builder/dialogs/ScrollBarSettingDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ScrollBarSettingDialog.xml | n5 | vtScrollBar | ResourceInput |  |  |
Builder/dialogs/ScrollBarSettingDialog.xml | n9 | hzScrollBar | ResourceInput |  |  |
Builder/dialogs/SkeletonInfoDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/SkeletonInfoDialog.xml | n29 | shader | ComboBox |  |  |
Builder/dialogs/SkeletonInfoDialog.xml | n30_zsu0 | pma | Checkbox_as | 贴图是否已预乘 |  |
Builder/dialogs/SkeletonInfoDialog.xml | n31_cp0j | width | XYInput |  |  |
Builder/dialogs/SkeletonInfoDialog.xml | n32_cp0j | height | XYInput |  |  |
Builder/dialogs/SkeletonInfoDialog.xml | n34_cp0j | anchorX | XYInput |  |  |
Builder/dialogs/SkeletonInfoDialog.xml | n35_cp0j | anchorY | XYInput |  |  |
Builder/dialogs/SkeletonInfoDialog.xml | n9 | save | Button | 保存 |  |
Builder/dialogs/SkeletonInfoDialog.xml | n10 | cancel | Button | 取消 |  |
Builder/dialogs/SkeletonInfoDialog.xml | n38_cp0j | reset | Button | 重置 |  |
Builder/dialogs/StringsFunctionDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/StringsFunctionDialog.xml | n43 | next | Button | 下一步 |  |
Builder/dialogs/StringsFunctionDialog.xml | n73_hx5d | merge | Checkbox_as | 如果导出目标文件已存在，与目标文件合并 | [{'controller': 'c2', 'pages': '0'}] |
Builder/dialogs/StringsFunctionDialog.xml | n76_p4u6 | ignoreDiscarded | Checkbox_as | 不导出已标记为发布时清空的内容 | [{'controller': 'c2', 'pages': '0'}] |
Builder/dialogs/StringsFunctionDialog.xml | n77_rj5h | choosePkgs | Button | 选择包... | [{'controller': 'c2', 'pages': '0'}] |
Builder/dialogs/StringsFunctionDialog.xml | n52 | importFile | TextInput |  |  |
Builder/dialogs/StringsFunctionDialog.xml | n53 | browse | Button | 浏览... |  |
Builder/dialogs/StringsFunctionDialog.xml | n55 | importPkgList | list |  |  |
Builder/dialogs/StringsFunctionDialog.xml | n61 | import | Button | 导入 |  |
Builder/dialogs/StringsFunctionDialog.xml | n14 | close | Button | 关闭 |  |
Builder/dialogs/TTFFontInfoDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/TTFFontInfoDialog.xml | n6 | family | TextInput |  |  |
Builder/dialogs/TTFFontInfoDialog.xml | n19 | samplePointSize | TextInput |  |  |
Builder/dialogs/TTFFontInfoDialog.xml | n29 | renderMode | ComboBox |  |  | ['Smooth', 'Hinted Smooth', 'Hinted Raster', 'SDFAA']
Builder/dialogs/TTFFontInfoDialog.xml | n33_ws7c | italicStyle | NumericInput |  |  |
Builder/dialogs/TTFFontInfoDialog.xml | n35_ws7c | boldWeight | NumericInput |  |  |
Builder/dialogs/TTFFontInfoDialog.xml | n39_cp0j | atlasPadding | NumericInput |  |  |
Builder/dialogs/TTFFontInfoDialog.xml | n9 | save | Button | 保存 |  |
Builder/dialogs/TTFFontInfoDialog.xml | n10 | cancel | Button | 取消 |  |
Builder/dialogs/TTFFontInfoDialog.xml | n40_cp0j | reset | Button | 重置 |  |
Builder/dialogs/TextInputDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/TextInputDialog.xml | n45_p462 | input | TextArea |  | [{'controller': 'c1', 'pages': '0,1'}] |
Builder/dialogs/TextInputDialog.xml | n40 | ok | Button | 确定 |  |
Builder/dialogs/TextInputDialog.xml | n41 | cancel | Button | 取消 |  |
Builder/dialogs/TextInputDialog.xml | n47_o213 | preview | RichTextInput_Component1 |  |  |
Builder/dialogs/TextInputDialog.xml | n48_o213 | btnFontSize | FlatIconButton |  |  |
Builder/dialogs/TextInputDialog.xml | n51_o213 | btnBold | FlatIconButton_Check |  |  |
Builder/dialogs/TextInputDialog.xml | n52_o213 | btnItalic | FlatIconButton_Check |  |  |
Builder/dialogs/TextInputDialog.xml | n53_o213 | btnUnderline | FlatIconButton_Check |  |  |
Builder/dialogs/TextInputDialog.xml | n54_o213 | btnColor | ColorInput |  |  |
Builder/dialogs/TextInputDialog.xml | n55_o213 | btnLink | FlatIconButton |  |  |
Builder/dialogs/TextInputDialog.xml | n56_o213 | btnImg | FlatIconButton |  |  |
Builder/dialogs/TextInputDialog.xml | n59_ol8p | linkValue | TextInput |  |  |
Builder/dialogs/TextInputDialog.xml | n67_deg4 | fontSizeValue | NumericInput |  |  |
Builder/dialogs/TextInputDialog.xml | n75_deg4 | imgValue | ResourceInput |  |  |
Builder/dialogs/TextInputDialog.xml | n63_ol8p | btnInputOk | Button | 确定 |  |
Builder/dialogs/TextInputDialog.xml | n64_ol8p | btnInputCancel | Button | 取消 |  |
Builder/dialogs/ToggleColorSpaceDialog.xml | n0 | frame | WindowFrame |  |  |
Builder/dialogs/ToggleColorSpaceDialog.xml | n9 | save | Button | 确定 |  |
Builder/dialogs/ToggleColorSpaceDialog.xml | n10 | cancel | Button | 取消 |  |
Builder/dialogs/ToggleColorSpaceDialog.xml | n29 | colorspace | ComboBox |  |  | ['Gamma', 'Linear']
Builder/dialogs/WaitingDialog.xml | n4_ah2b | cancel | FlatIconButton |  |  |
