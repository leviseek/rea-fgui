## 批量写盘失败与外部修改（1535a09 工作区）

[官方](evidence/save-faults-official.tsv)与[GPUI](evidence/save-faults-native.tsv)各 8 组。三页已编辑，第二页在保存前被外部改文本或坐标：官方全部保存、关闭全部确认保存均覆盖外部值。第二页只读或被占用时，官方保存第一、三页；全部保存可保留第二页并重试，关闭全部则三页皆关，重开第二页仅见原文。GPUI 两个入口均保留三页与本地编辑，失败后磁盘字节与操作前一致，解决冲突或解除写入限制后可重试。保留原生保护行为。

## 关闭其他、关闭右侧与全部保存（47682aa 工作区）

[官方](evidence/batch-actions-official.tsv)和[GPUI](evidence/batch-actions-native.tsv)分别实测七个保存点、三种命令。两种关闭命令均保留干净的 GraphPropsPanel；官方列出 ImagePropsPanel 和 TextPropsPanel，GPUI 只列实际修改的 TextPropsPanel。全部保存保留三页。21 组中两端均保存真实修改，干净文档不变。返回保存点的 ImagePropsPanel 两端内容不变，官方修改时间更新，GPUI 保持原值，符合已确认的策略。

## 返回保存点后关闭全部（ac4862b 工作区）

[官方](evidence/batch-point-official.tsv)和[原生](evidence/batch-point-native.tsv)各验七次保存、一次取消。返回保存点的 ImagePropsPanel 七次均进入官方清单，保存后内容不变但修改时间更新；GPUI 将其排除，内容与修改时间均不变。实际修改的 TextPropsPanel 两端都列出并保存，干净的 GraphPropsPanel 两端均未列出或改写。第 1 组取消后均保留三页且文件不变。这是已确认保留的差异。

## 关闭时选择是与否（7a92804 工作区）

[官方关闭写盘记录](evidence/close-choice-official.tsv)：七个返回保存点场景都关闭了标签。选「是」的七次 XML 字节相同但修改时间更新，选「否」的七次字节和修改时间均不变。另有未保存修改的对照，只有选「是」才改变内容。各对起始 SHA-256 一致。时间戳变化可被依赖修改时间的工具观察到，未追踪底层写入调用。已决定保留 GPUI 按内容判断未保存状态的策略：文档内容恢复到磁盘版本后不再提示保存。与官方的提示差异继续记录为 DIFFERENT。

## 返回保存点后关闭当前文档（5d6c0fe 工作区）

[官方](evidence/close-point-official.tsv)与[原生](evidence/close-point-native.tsv)复现下表七处标记差异后请求关闭。官方七次提示保存 ImagePropsPanel，取消后保留文档；原生七次直接关闭。第 3 轮第 5 步刚保存时两端直接关闭，第 6 步追加修改后两端都弹窗，取消后保留文档。九组请求前后两端各自 XML 字节均未改变。

## 跨保存点十轮回放（f810e0b 工作区）

[官方](evidence/savepoints-official.tsv)与[原生](evidence/savepoints-native.tsv)108 步的磁盘对象几何、选区顺序、当前组及撤销重做可用性一致。38 步有打开组的边界刷新时机差异。下表列出未保存标记差异：官方仍为未保存，原生按文档内容清除。编号为各轮内部步骤。

轮次 | 场景 | 标记差异步骤
--- | --- | ---
1 | 同宽保存后撤销重做 | 7
2 | 双步跨保存点 | 10
3 | 保存后追加编辑并撤销 | 无
4 | 撤销中途再保存并重做 | 10
5 | 连续两次保存后往返 | 11
6 | 改选后撤销与重做 | 9
7 | 撤销后改选新编辑并重开 | 无
8 | 关组改选后跨保存点 | 11
9 | 相邻组连续保存后往返 | 15
10 | 回退版本保存、重开、再编辑保存重开 | 无

## 嵌套组保存与重开（29fd5fc 工作区）

[官方](evidence/nested-save-official.tsv)与[原生](evidence/nested-save-native.tsv)在两层都打开、只开外组、全部关闭三种情况下保存，内存、磁盘 XML 和重开后均为内组 100×84、外组 130×94。官方保存时刷新仍打开的组，保留编辑层级及撤销能力。上轮编辑中的边界差异未导致本样本写入过期尺寸。

## 嵌套组与跨组连续编辑（9603b3a 工作区）

[官方](evidence/nested-official.tsv)与[原生](evidence/nested-native.tsv)46 步选区顺序、当前组、成员几何和历史状态一致。相邻组 s 内跨组撤销保持 xy，根级保持 r。14 步仅打开的组边界不同：官方等待一秒仍保留入组尺寸，关闭 i 后它由 80×72 变为 100×84，再关闭 o 后外组由 110×82 变为 130×94。原生实时更新。第 39 步重新进入内组后撤销同高，官方保留重新入组时的尺寸。保留 PARTIAL。

## 改选与跨组连续撤销（9c43be4 工作区）

[官方记录](evidence/history-official.tsv)与[原生回放](evidence/history-native.tsv)49 步的选中顺序、组作用域、成员几何、脏标记和历史可用性一致。退出 g 后选中 c，撤销组内同宽仍保留 c。第 11、12、14 步组宽原生实时为 80，官方暂为 72；第 15 步关组后均为 80。此项保留 PARTIAL。

## 撤销后连续排版（9c43be4 工作区）

[官方记录](evidence/follow-up-official.tsv)与[原生回放](evidence/follow-up-native.tsv)共 8 组、56 个状态一致。撤销同宽同高保留首选并反转其余选中顺序，撤销交换位置按显示列表正序选中，重做则倒序。按 cadb 选中后撤销同宽，再同高，b 和 d 均为 20 而非 18。撤销四选交换再同宽，基准变成 a 的 23。

## 交换位置、阵列复制与多选尺寸限制（a1a20e7 工作区）

[官方记录](evidence/bounds-official.tsv)与[原生回放](evidence/bounds-native.tsv)：7 组双选到四选按显示列表首尾交换位置；单选官方可点但无变化，原生置灰。14 组同宽同高按选择顺序传递上限，所测下限没有抬高结果。对比逐对象坐标、尺寸及撤销，不要求撤销后选择顺序一致。

阵列复制仅原生验证。8 次官方矩形右键菜单未见对应入口。原生覆盖多选负间距、尺寸限制保留、512 个新增对象预览上限、组和关联重映射、取消及撤销重做。

## 表格排列（ff4f2cc 工作区）

表格排列工具栏和对齐面板先预览，确认后整组提交。对照[普通矩形](evidence/table-official.tsv)、[边缘贴合及部分选中](evidence/table-touching.tsv)与[原生记录](evidence/table-native.tsv)，16 组默认列数、间距、逐对象位置和尺寸、撤销结果一致。逐行按实际宽度排列，换行按上一行最高对象推进。Shift+M 继续提供等大单元格的矩阵排列。

## 同宽同高与均匀行列距（21ce0ec 工作区）

[官方](evidence/spacing-official.tsv)和[原生](evidence/spacing-native.tsv)8 组坐标、尺寸及撤销一致。同宽同高取首选对象，修正 cadb 顺序时宽度 27 应为 35。均匀列距、行距先预填空间排序前两项之间的间距，再按确认值排列。工具栏打开时不修改文档，另保留横向、纵向等距分布。

## 三对象居中取整与调层边界（cee9498 工作区）

[官方](evidence/triple-layout-official.tsv)与[原生](evidence/triple-layout-native.tsv)的 16 组坐标、层序和历史结果一致。多选居中按最终坐标向零取整，修复 y=4 应为 3、x=69 应为 68 的偏差。只要选区触及移动方向的边界，单步调层整组停下，不标脏、不新增撤销；反方向仍可移动。置顶、置底仍能收拢不连续选区。12 组有效修改均可整组撤销，原生另验重做。

## 未锁定多选对齐与调层（ea039e8 工作区）

未锁定的两个不同尺寸矩形正反顺序各回放 11 项，移动、六种对齐、四种调层全部与官方一致，原生额外验证了整组撤销和重做。多选按先选对象对齐；上移、下移按相邻未选层逐步移动，置顶、置底保持相对层序。调层只交换 XML 元素槽位，避免格式变化导致撤销后仍显示未保存。混选锁定层仍拒绝，相关审计保留 DIFFERENT。

## 混选锁定层的布局操作（6c0866f 工作区）

[官方回放](evidence/mixed-layout-official.tsv)中，MoveSelection 同时移动普通层和锁定层。六个对齐工具栏按钮均改变锁定层坐标；右键四种调层命令移动整组选区。每步撤销后恢复坐标、顺序、锁定状态和干净基线。[原生工作区](evidence/mixed-layout-native.tsv)拒绝全部 11 项操作。六项对齐与四项调层按该混选样本记录 DIFFERENT，保留锁定保护。

## 混选锁定对象后的实际编辑（df1093d 工作区）

[官方编辑菜单](evidence/mixed-edits-official.tsv)混选普通层与锁定层后，复制粘贴新增两个未锁定副本；剪切和删除均移除两层。每次撤销都恢复原对象顺序、尺寸和锁定状态，并清除脏标记。[原生工作区](evidence/mixed-edits-native.tsv)拒绝三个命令，保留原选区、历史、草稿和旧剪贴板。POINTER-CONTEXT-STATE 继续记为有意 DIFFERENT。

## 画布右键菜单状态（8006cd6 工作区）

[官方菜单](evidence/canvas-menu-official.tsv) 与 [原生菜单](evidence/canvas-menu-native.tsv) 九组选择一致，六项命令合计 54 个状态，48 个一致。仅 mixed、copied-mixed 的剪切、复制、删除不同：右键已选的普通对象时，选区中还包含锁定对象；官方显示可用，原生保留整组保护。POINTER-CONTEXT-STATE 记为 DIFFERENT。未执行官方剪切或删除。

## 闭合组与多选右键（e2f6b85 工作区）

[官方进程内点击](evidence/group-clicks-official.tsv)和[原生窗口](evidence/group-clicks-native.tsv)八组最终选区成员与弹窗状态一致。闭合组已在多选中时，右键任一成员保留多选；右键未选组只选该组，右键空白清空。POINTER-CONTEXT-GROUP 在此范围内为 MATCH。

## 锁定层点击后的选区（b4b362f 工作区）

[官方进程内回放](evidence/overlap-clicks.tsv) 与 [原生窗口](evidence/overlap-native.tsv) 的七组命中和最终选区一致。锁定上层后，重叠处左右键都选中下层，只有锁定层时清空原选区。解锁后左键重新选中上层。POINTER-CONTEXT-LOCK 在该范围内为 MATCH。

## 重叠图层的坐标命中（8dc8e3e 工作区）

官方 Stage.HitTest 在重叠处依次命中上层、上锁后的下层、解锁后的上层。只有锁定层时无子对象。原生窗口七组悬停和选区测试通过。官方按坐标点击后的选区尚未验证，POINTER-CONTEXT-LOCK 保留 PARTIAL。

## 全选快捷键与名称框焦点（073bfe8 工作区）

原生窗口中 Ctrl+A 全选三个直接子项，Ctrl+Shift+A 清空选区。在名称框中先收起文字选区，Ctrl+A 全选文字，随后 Ctrl+Shift+A 保留文字选择；两次均保持画布单选、文档干净。官方进程内修饰位与实时状态不一致，BIND-0005/0006 保留 PARTIAL。

## 多选名称自动编号（c317432 工作区）

官方检查器和原生名称栏按选择先后从 0 编号。先选第 3、1、2 层，提交 a#，按层回读 a1、a2、a0。Shift+F2 的图层和空间排序不变。

## 文档首次打开的选区和根尺寸（5f54fed 工作区）

编辑器新建标签时选区为空，切回已打开标签保留既有选择。插件根高度跟随单一 bottomext-bottom 目标组的活动页位移，保留 XML 声明值。[双端回读](sweep.md) 中 282 个非空文档的选区差异和 FramePropsPanel 的根高度差异消除；288 个文档与 2687 个直接子项的六类同步检查均通过。

## 插件坐标回读（6f796d3 工作区）

[双端复扫](sweep.md) 中，FramePropsPanel.n73 的活动页将组和 8 个直接成员上移 99 像素，另有 6 个对象跟随复选框右边缘左移 1 像素。普通文本的初始测量保留关联对象的原坐标。288 个文档、2687 个直接子项的 x、y、width、height 和顺序均一致。

## 控制器首次打开与 gearText（a2604e7 工作区）

[官方记录](evidence/controller-pages.tsv) 覆盖 148 个文档、214 个控制器，初始索引均为 0，其中 22 项 XML selected 与首个页面 ID 不同或缺省。原生编辑器首次打开选取首个实际页面 ID，保留序列化默认值。插件文本和尺寸使用同一活动页；切页后读值随之更新。TimelineView.n30 为 208×19。

[全工程回读](size-cases.md)：288 个文档、2687 个直接子项，历史 725 个宽高差异轴全部解决，无新差异和重排。范围限同步宽高查询，不包含坐标、运行时或像素。

## 按钮标题、宽度关联及简单富文本（8dae150 工作区）

插件回读按标题的实际宽度计算按钮的根关联，等宽标题替换保留实例宽度，直接 width-width 关联按目标宽度增量调整。简单富文本测量去除配对的 UBB 链接标记。仅处理可确认的单级关联。按控制器当前页取 gearText 测量，不强制改写工程默认页。

[全量复扫](size-cases.md) 解决 59 个组件宽度、1 个图形宽度、2 个富文本宽高差异。剩余 TimelineView.n30：官方首次读到 status 第 0 页，宽度 208；原生 268，待核查初始页面规则。

## 普通文本自动尺寸（38be87f 工作区）

插件读取显式尺寸的普通文本时按内置字形 advance、字距和行高测量；autoSize=height 保留原宽，固定尺寸、自定义字体、换行及受控属性等无法可靠计算时保留 XML 值。缺字的纯汉字仅在该字库已有汉字均为全字宽时按一字一 em 估算。读取不修改 XML。

[双端复扫](size-cases.md)：原 47 个普通文本宽度差异解决 46 个，58 个高度差异全部解决；TimelineView.n30 的 gearText 宽度仍需复核。

## P1 显式尺寸复测（692bb58 工作区）

59 个文档的 125 个子项（普通文本 63、富文本 2、组件实例 59、图形 1）在打开及两次延迟后读值一致，复现 167 个差异轴。仅修改四个文本或标题，六个对象的官方读值随之变化。详见[分类型复验](size-cases.md)。六项显式尺寸调查保留 DIFFERENT。

## 画布右键与锁定层混选（4a6f06e 工作区）

同一隔离进程中，锁定对象右键清空选区，复制前只有全选可用，复制文本对象后粘贴也可用。见 [官方复制对照](evidence/context-copy-official.tsv)。

Ctrl+A 包含锁定层，闭合组只选组本身。画布悬停、单击、右键仍穿过锁定层，只有锁定层时右键清空旧选区。含锁定层的选区禁用批量重命名；右键组内另一成员保留已有多选。见 [窗口回放](evidence/context-native.txt) 和 [官方事件记录](evidence/context-official.tsv)。官方通过显示对象冒泡，未验证自然重叠命中。

## 编辑菜单全选、复制和粘贴（c7a7b4b 工作区）

运行 `python scripts/gpui_parity_clipboard.py <官方 UI 工程目录> --menus`。在新副本通过编辑菜单执行 selectAll、copy 和两次 paste，独立解析保存后的 XML。[官方菜单记录](evidence/clipboard-menu-official.tsv) 与原生 clipboard_edit_menu_scope 的 7 层样本一致：选中第 1、2、3、4、7 层，隐藏和锁定层也在选区内，闭合组只选组本身。锁定对象仍受保护；打开组后原生仅全选该组直接成员。

原生画布 Ctrl+V 在视口中心粘贴，连续两次落点相同，外框无法确定时整批保留原坐标。Ctrl+Shift+V 始终保留原坐标。clipboard_center_window 覆盖缩放和平移，clipboard_inherited_size_falls_back_to_original_position 覆盖缺省尺寸。官方菜单与 Document.Paste(nil,false) 落点不同，尚未实测官方键盘分发。

## 画布粘贴与选区（7d28aa8 工作区）

画布右键 → 粘贴到中心位置：按整个选区的外框对准当前视口中心，保留相对位置。仅支持明确尺寸且不含锚点、倾斜或受控几何的可复制对象。Ctrl+Shift+A 取消全选。原生窗口测试 clipboard_center_window 和同样本 clipboard_official_geometry 检查复制、选区、平移缩放、撤销及两类粘贴的偏移计数。

运行 `python scripts/gpui_parity_clipboard.py <官方 UI 工程目录>`，在 out/ 新副本替换测试面板。[6.1.4 记录](evidence/clipboard-official.tsv) 中 GetCenterPos 为 (106,66)，两矩形副本落在 (66,46)、(106,66)。SelectAll 包含隐藏和锁定层；Paste(nil,false) 连续调用两次均保留原坐标，同一回调的三次粘贴被一次撤销。未实测官方按键到 API 的映射。

## P1 多选名称自动编号（705c42c 工作区）

在检查器名称栏输入 `a#`，按图层顺序从 0 编号。窗口测试 `serial_name_window` 依次选择第 3、1、2 层，验证缺失和重复占位符不写入，正确名称整组撤销、重做并核对保存 XML。配合 `batch_rename_window`、`inline_properties_window` 回归。官方依据为 BasicPropsPanel/n53 提示，顺序尚未实测，BASIC-RENAME-SERIAL 记 PARTIAL。

## 主干发布固定更新（c99bb40 工作区）

文件 → 发布设置 → 目录：固定更新（仅主干）。选择同一父目录，单包写入 `FGUI-pkg-包名`，全部包写入 `FGUI-all`。默认每次新建。按清单核对文件，外改、非托管同名文件或其他工程占用时拒写，写入失败尝试回滚。

[隔离 Basic 样本](evidence/incremental.json)：仅定义保留图集，改名后清理旧类并更新 Binder。P0 共 33 项一致、12 项差异、1 项部分验证。差异包括 10 项数据保护、PNG 编码、相同 C# 不重写。Unity 实例化待验。

# 竞争保存后的撤销与 BindAll（26c7315 工作区）

- [官方双进程](evidence/undo-official.tsv) 与 [原生双工作区](evidence/undo-native.tsv)：x=4，A 保存 14，B 保存 24。官方直接覆盖后撤销到 4；原生拒写、保留本地再保存，撤销到 14。两端撤销后均脏，磁盘和重开均为 24。FLOW-F08-03 的差异仅指该操作序列。
- [真实 SDK 注册](evidence/unity-bindings.json)：官方和原生完整、仅定义两种输出共 8 次独立进程执行。按索引 218、按名称 179 个 URL 全部注册为预期类型。PUB-SDK-RUNTIME 部分验证，缺少可用 Unity 引擎宿主，实例化和成员回读仍未执行。

# 右键单关、保存菜单和跨包删除（9bf62cb 工作区）

- [官方](evidence/menus-official.tsv) 和 [原生](evidence/menus-native.tsv) 对照：五标签右键第二页，关闭激活的第四或第五页；未修改直接关，已修改分别回放取消、放弃、保存。操作成功后激活第一页。保存写第二页，全部保存写前四页，仍激活第二页。外改冲突原生另测，保留全部标签和草稿。
- 按官方资源菜单删除 ColorInputWithPreset，取消时 assets 全部不变；确认后移除 XML 与包登记，ImagePropsPanel.n72 仍引用 p06b7x。原生拒绝移入回收站并报告引用的包、组件、节点。该差异有意保留。

# 多文档关闭（554b82b 工作区）

- [官方 6.1.4](evidence/tabs-official.tsv) 与 [原生窗口](evidence/tabs-native.tsv)：五个标签，前四个有修改，激活第五个，右键第二个。关闭其他保留第五个；关闭右侧仅询问第三、四个，确认后保留前两个并激活第一个；关闭全部询问四个。三项各测取消、放弃、保存，9 组逐项核对。
- 原生另测三组保存冲突：确认后发现第四份文件已被改动时，其他文件保持原字节，所有标签和本地修改保留。官方失败路径尚未对照。

# 文件菜单关闭与还原（8d718b3 工作区）

- [原生窗口](evidence/documents-native.tsv) 与 [官方 6.1.4](evidence/documents.tsv) 对比 ImagePropsPanel.n71 的标签、脏标记、内存和磁盘文本。CMD-353 三种关闭选择一致。CMD-475 还原结果一致，原生额外确认，按交互差异登记。磁盘 XML 损坏时还原失败保留本地改动；保存冲突时标签未关闭，外部文本保留。

# 独立分支与官方文档实测（1019886 工作区）

- 文件 → 发布设置 → 分支：独立发布主干和全部分支。可记住设置。当前包和全部包分别测试完整和仅定义，单、双分支共 8 组，定义字节、5 张图集 RGBA 和输出清单通过。未运行 SDK。
- [官方文档实测](evidence/documents.tsv)：两个 6.1.4 进程打开同一组件，A 先保存、B 后保存。B 覆盖同字段，也覆盖 A 单独改动的坐标。原生继续保护外部修改。未出现冲突解决流程，无法验证解决后撤销。
- 关闭确认：取消保留脏文档，否关闭不保存，是保存并关闭。文件菜单还原后立即恢复原文，脏标记清除，未观察到确认弹窗。

# P0 保存、标签与发布（b10b8c8 工作区）

- [跨包删除](evidence/p0-refs-native.txt)：在新的隔离工程中，Builder/ImagePropsPanel.n72 对 Basic/p06b7x 的引用阻止移入回收站，assets 全量文件路径与 SHA-256 未变。官方资源菜单操作待验。
- 本轮 26 项：PUB-CS-ORDER 修复；FLOW-P05-02、FLOW-P06-01 复核通过；FLOW-P06-02 仅底层可用。其余 9 项差异和 13 项待查保留原判定。
- [Basic](evidence/publish.json) 39 项、[Builder](evidence/builder.json) 179 项按资源 ID 注册。重跑 3 组完整与仅定义发布，差异限于 6 个顺序标志转为通过。CocosCreator Basic/Builder 分别 23/120 个旋转非方形切片，两份定义和 8 张图集的 RGBA 对照通过。dev 合并定义与图集通过；独立单、双分支定义通过，GPUI 仅支持合并。
- pointer_menu_window：关闭右侧保留目标和左侧；关闭其他在待关文档有改动时整批拒绝，保留脏目标时可关干净兄弟；单关脏标签出现确认；关闭全部先拒绝，撤销后成功。native_canvas_window 覆盖暂存属性、确认提示及保存。buffered_structure_move_history_and_conflict 覆盖工作区重载和批量冲突。官方关闭菜单只核到入口。
- 五项保存差异复跑原生通过：外改拒写、锁定时回滚、草稿可重试。conflict_merge_rebases_without_overwriting_disk 验证不同字段合并，同字段保留本地后撤销回磁盘基线。尚缺双进程、官方菜单和取消交互。新建输出目录、保留历史构建与 PNG 编码差异继续独立记录。Unity 运行时仍待实测。

# 2026-12-18：检查器、资源选择和画布快捷键（9a28c39）

- 原 807 个调查 ID 保留。新增 4 个仅针对官方重开读值的 MATCH：REOPEN-ICON、REOPEN-ITEM、REOPEN-MODE、REOPEN-SIZE。对照 [GPUI 保存的 XML](evidence/resources-native.xml) 与 [FairyGUI 6.1.4 同副本对象读回](evidence/resources-official.tsv)。查看 [逐项证据](decisions.md)。
- BIND-0306 从 DIFFERENT 转回 UNKNOWN。原生已有独立原位粘贴，跨组件、缩放 1.5、撤销重做后坐标仍为 0,0；官方只取得快捷键登记，待同手势对照。普通粘贴与居中粘贴另验。
- 原生单侧窗口复验：component_path_window、mouse_ux_window 覆盖原位粘贴及剪切；inline_properties_window、inspector_special_window、inspector_text_effects_window 覆盖原位编辑、比例联动、轴心、字体、描边与阴影；instance_controls_window 覆盖按钮覆盖、Loader 图片来源、列表模板及两种条目图标，包括跨包同名资源和解绑。batch_rename_window、batch_skin_window、grid_draft_manager_window、batch_grid_autosave_window、grid_bulk_migration_window 分别复查批量命名、换肤、草稿管理、自动恢复和迁移。11 项均通过（鼠标测试单独复跑）。仅原生证据的项目继续待对照。
- 此前同版本 replace_instance_window、replace_button_window、replace_bindings_window 在隔离工程通过；extract_component_window 的历史证据见[转换记录](evidence/extract-native.txt)。窗口通过不代表官方选择器交互、运行时或像素一致。P07 按主干 Unity C# 发布与编译证据修正为部分支持。

## 历史：嵌套组、布局组与变换提取：802 → 807 条

- [官方五组](evidence/extract-advanced-official.tsv) / [原生窗口](evidence/extract-advanced-native.txt)：保留双层组、横向列间距 11 及纵向行间距 5。n76 单独旋转 30° 或缩放 1.5,2 时，均按未变换尺寸提取到 125×44，保留局部坐标 83,24 和变换属性。仅验证这些样本，未验运行时重排与最终像素。均为 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、38 忽略；另 24 项专项测试通过。

## 历史：提取后布局联动与整组转换：800 → 802 条

- [联动官方](evidence/extract-layout-official.tsv) / [原生](evidence/extract-layout-native.txt)：原复选框写宽度后仍为 47，改用 NumericInput 作为 n73。抽取后宽度 47 → 59，n74 从 58 跟随至 70，间距 11，原生验证裁剪命中、撤销、重做、重开。官方属性 API，原生画布拖动。
- [整组官方](evidence/extract-group-official.tsv) / [原生](evidence/extract-group-native.txt)：普通组提取保留组节点、两处 group 引用及 left-right 关联。父实例 n73，子组件 105×19。未对齐自动布局、嵌套组，两项登记 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、33 忽略；另 19 项专项测试通过。

## 历史：关联迁移：797 → 800 条

- [官方三组](evidence/extract-relations-official.tsv) / [原生回放](evidence/extract-relations-native.txt)：同时提取 n73 和 n74 时，子组件 105×19，n74 保留指向 n73 的 left-right 关联。只提取目标时官方删除父文档关联，只提取依赖方时官方保留了指向外部的目标 ID；原生两种情况均禁用菜单且执行拒绝。验证 XML、历史和文件状态，未验运行时联动，均登记 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、31 忽略；另 17 项专项测试通过。

## 历史：转换含继承尺寸的组件：796 → 797 条

- [官方](evidence/extract-inherited-official.tsv) / [原生](evidence/extract-inherited-native.txt)：双选 n71、n72，读取跨包源组件尺寸 55×16，创建 138×19 子组件。n72 局部坐标 83,0，重开后仍省略 size，源文件字节未变。未验图片、变换或关联迁移，登记 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、30 忽略；另 16 项专项测试通过。

## 历史：右键转换为组件：795 → 796 条

- [官方](evidence/confirm-component-official.tsv) / [原生](evidence/extract-native.txt)：双选 n71、n76，创建同目录 Component1.xml，尺寸 125×44，局部坐标 0,0 和 83,24。新资源立即登记，父文档替换为 4,6 的 n71 实例，延迟保存。撤销恢复原对象并保留独立子资源。拒绝外部冲突、关联目标，父编辑失败回滚登记与新文件。仅主干、同目录、显式整数尺寸的普通选区，登记 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、29 忽略；另 15 项专项测试通过。

## 历史：按钮标题、图标、关联与控制器：793 → 795 条

- workspace 236 通过、2 忽略；GPUI 135 通过、27 忽略；另 13 项鼠标窗口测试通过。

- [按钮官方](evidence/button-official.tsv) / [原生](evidence/button-native.txt)：n74、n73 换为 Checkbox_as，保留上下、左右及关联；ColorInput 也是按钮。换为普通组件 TextPropsPanel 时官方删除 Button 子项，原生拒绝有损替换。
- [控制器官方](evidence/bindings-official.tsv) / [原生](evidence/bindings-native.txt)：注入图标及 button,1。官方首次保存保留图标、未写出该控制器属性，原因未确认；原生对兼容目标保留单绑定，缺控制器时拒绝并保持干净。多重绑定与运行时效果未验，均为 PARTIAL。

## 历史：跨包替换往返：792 → 793 条

- [官方记录](evidence/replace-official.tsv) / [原生回放](evidence/replace-native.txt)：n76 从 Basic/ColorInput 换到 Builder/TextPropsPanel，再换回 Basic/ColorInput。回到本包时删除 pkg，跨包时恢复 nk9ejx23；两次均保持 42×20、位置及名称。原生每步验证撤销、重做、保存前磁盘字节和独立重开。官方经接口调用，登记 PARTIAL。
- 现有替换逻辑通过该样本。本批扩展探针、验收和审计。workspace 236 通过、0 失败、2 忽略；GPUI 135 通过、0 失败、25 忽略；另单独回放 replace_instance_window 通过。

## 历史：右键替换组件实例：791 → 792 条

- [官方实测](evidence/replace-official.tsv) / [原生窗口回放](evidence/replace-native.txt)：Builder 的 n76 与 n72 分别换为 Basic/ColorPicker/ColorInput.xml。显式 42×20 保持，继承 55×16 变为 30×16，重开仍省略 size。原生验证取消、Esc、自引用拒绝、撤销重做和保存重开。官方走 ReplaceSelection API，未验选择器自然操作。限普通单选组件实例，组、控制器绑定及子项覆盖等暂不开放，登记 PARTIAL。
- GPUI 135 通过、25 忽略；另 11 项窗口回放通过。workspace 首轮 fgui-http 端口绑定报 Windows 10013，单测复跑通过，全量复跑 236 通过、0 失败、2 忽略。

## 历史：右键交换位置 790 → 791 条

- [官方实测](evidence/exchange-official.tsv) / [原生回放](evidence/exchange-native.txt)：ImagePropsPanel.n71 与 n76 互换 xy，尺寸和双选保持不变，保存前磁盘不变。原生单选禁用，双选实点后一步撤销、重做、保存重开通过。仅验该对象对，未验证组、变换和官方单选执行，登记 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、24 忽略；另十项窗口回放通过。

## 历史：右键状态与锁定、组合命中 787 → 790 条

- [官方实录](evidence/context-official.tsv) / [原生回放](evidence/context-native.txt)：原生重叠对象悬停、单击、右击都跳过锁定前景；仅有锁定对象时清空旧选区；图层列表仍可选锁定层。成员点击和右击映射到同一组，含组多选禁剪切和删除。点击锁定图层禁用命令后菜单保持，文档未变脏。
- 官方副本 XML 写 locked=true，运行时初读为 false；显式上锁后冒泡右键，选区归零，只剩粘贴和全选。未实测自然命中或组成员最终 ID；原生无可用文档剪贴板时禁粘贴。三项 PARTIAL。workspace 236 通过、2 忽略；GPUI 135 通过、23 忽略；另九项窗口测试通过。

## 历史：缺省尺寸组件缩放 786 → 787 条

- [官方保存](evidence/resize-inherited-official.tsv) / [原生回放](evidence/resize-inherited-native.txt)：修复跨包组件 n72 省略 size 时无手柄。单击手柄不写属性；向右拖 8 px 后宽 55 → 63，撤销恢复省略，重做保存重开后 size 为 63,16，Basic 源组件未改。官方以属性 API 调整宽度，未采集官方拖动与撤销，登记 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、22 忽略，另八项窗口回放单独通过。

## 历史：八向缩放反馈 785 → 786 条

- [官方选区](evidence/handles-official.tsv) / [GPUI 回放](evidence/handles-native.txt)：ImagePropsPanel.n71 八个方向分别悬停、向外拖动 4 px、检查边界并撤销。悬停与按下共用最近手柄命中，绘制高亮并为画布指定方向指针。25% 缩放时右边中点与角点命中区重叠，拖动实测宽 80 → 96、高 19 不变，移出清除高亮。官方仅校验选区、尺寸和文档状态，未验证实际系统光标或官方拖动，登记 PARTIAL。
- 新差异：跨包实例 n72 未写 size，渲染有 55×16，但原生 resize_box 要求可写尺寸，手柄不可用。暂未修改继承与写回规则。
- workspace 236 通过、2 忽略；GPUI 135 通过、21 忽略，另七项窗口回放单独通过。

## 历史：画布图层悬停 784 → 785 条

- [官方事件](evidence/stage-hover-official.tsv) / [原生回放](evidence/stage-hover-native.txt)：ImagePropsPanel.n72 双向悬浮绘制同一矩形，离开两端新帧均无轮廓，选区为空且文档未修改。官方仅确认移入移出事件无选区和文档变化；未采到轮廓像素，登记 PARTIAL。
- workspace 236 通过、2 忽略；GPUI 135 通过、20 忽略，另六项窗口回放单独通过。

## 历史：资源库图片悬浮 783 → 784 条

- [官方记录](evidence/hover-official.tsv) / [原生窗口](evidence/hover-native.txt)：原生资源行增加图片预览，保留路径和 URL。单栏从 hue_arrow.png 移到 color_table.png，预览切换，移出后新帧不再绘制，选区保持 au3n3t。已从 GPUI 读取解码结果，两张 PNG 的尺寸及 BGRA 字节均与源图一致；未核对最终屏幕像素。
- 官方对行、标题和图标调用移入移出，选区未变，根节点子项数不变；未确定自然悬浮行为。按原生增强登记 PARTIAL。workspace 236 通过、2 忽略；GPUI 135 通过、19 忽略，另五项窗口回放单独通过。

## 历史：资源库右键 779 → 783 条

- [官方菜单](evidence/library-official.tsv) / [原生窗口回放](evidence/library-native.txt)：组件、图片、目录、包四项 PARTIAL。官方直接选行并 Show 对应菜单，未采到自然右击的自动选中和置灰判断。原生右击相邻文件切换选中，组件和图片验证到重命名输入框，未提交改名。
- 从 ColorPicker 右键新建组件和子目录，从 Basic 右键创建根目录，临时工程重开验证通过。创建位置独立于发布目标；取消从图片新建后再普通创建，实际文件落在当前文档目录。复制、移动、导出、图片缩放等新增入口未逐项验收。
- workspace 236 通过、2 忽略；GPUI 135 通过、18 忽略，另四项窗口回放单独通过。

## 历史：鼠标交互 777 → 779 条

- [官方实测](evidence/reveal-official.tsv) / [GPUI 窗口](evidence/reveal-native.txt)：补上画布、图层的“在库中显示”，修正单栏选中高亮与双栏定位标记。Builder/ImagePropsPanel.n72 跨包定位到 Basic/ColorPicker/ColorInputWithPreset.xml；原文档保持干净，两个布局均从定位后的行打开了目标组件。官方校验到选中资源 URL，未实测双栏切换。
- 文本提示移入出现、移出消失，原生以新帧绘制核对，旧帧持有实体不代表仍在显示。仅此按钮两个稳定状态；未对比精确延迟。两项均按 E3/E3 部分通过登记。常规回归 workspace 236 通过、2 忽略，GPUI 135 通过、17 忽略；右键、资源库及跨包定位三项窗口回放单独通过。

## 历史：鼠标交互 774 → 777 条

- [官方进程内实录](evidence/pointer-official.tsv)：6.1.4 TextPropsPanel 工具栏 22 个提示声明；文本悬浮弹层、画布背景 15 个命令和标签页 4 个关闭命令实际弹出。原生首次回放找不到复制项和置顶项，修复后见 [GPUI 回放](evidence/pointer-native.txt)。
- 画布和图层共用右键菜单，支持剪切、复制、粘贴、删除、全选、取消全选、四种调层、组合与取消组合。标签页支持四种关闭；批量关闭若涉及未保存文档，整批保留。资源行增加打开组件和复制 URL、悬停显示路径和 URL。独立资源库回放已验证右击打开 c2。
- 窗口回放覆盖复制、Esc 后全选、多选保留、空白禁删、外点关闭、图层置顶与撤销、关闭右侧及脏标签保护。按 GPUI 测试时钟复验“文本”提示。尚缺菜单命令与禁用条件全量对照、资源包与目录菜单、其余提示时序、原生可见窗口像素和真实鼠标手感。不能据此把整项改为 MATCH。

## 历史：Builder、延迟保存与继承尺寸

- 跨包复验：[官方重开原生移动结果](evidence/move-reopen.tsv)。原生副本移动 Basic/p06b7x 到 Builder 根，传入已打开引用列表时拒绝，清空列表后成功，重开后反查和删除保护通过。官方另开副本核对 12 个组件、15 个对象 ID 和目标 URL，旧 URL 是否可解析见 old 行。[官方自行移动](evidence/move-official.tsv) 在 Copy(dst,0,true) 参数处受阻，仅验证了原生产物的官方可读性；未测中断恢复。

769 → 774 条。新增 5 个检查点，实际修复 3 个根因（重名、跨包类型、缺省尺寸读取）。当前尚不能验收为商业项目替代。命令和证据见[复验方法](methodology.md)。

- [Builder](evidence/builder.json)：修复前官方发布成功，原生报 UI_ProjectSettings_adaptation 重复成员 m_scaleMode；现在字段 m_scaleMode_2 与原始查找名 scaleMode 分离，20 个 _2 字段。跨包扩展类型从目标资源读取。按名称、按索引两组，各含完整、仅定义两次发布；179 类和 1 个 Binder，注册集合一致、顺序不同。7 张图集解码 RGBA 和定义 SHA-256 均匹配。
- [SDK](evidence/unity-compile.json)：Roslyn 编译真实 Unity 2018.4.36f1 Win64 Player 引用与 FairyGUI Unity 5.1.0 的 158 个源码，SDK 有 CS0649 警告。双端索引模式 Basic 和 Builder 共 220 文件、名称模式 Builder 180 文件，完整与仅定义均通过。未找到 Unity.exe，未运行 BindAll、CreateInstance 或逐字段读值。
- [延迟保存](evidence/save-delayed.tsv)：外改后等待 3 秒再直接 Save，官方仍覆盖 remote。原生检测外改后拒写，未选取舍时保留两份草稿和原文件；选本地重试，撤销回 remote，重做及新工作区重开得到 local-n71。只验直接 API，不说明监听器是否触发。未验菜单取消或异常终止恢复。
- [保存后发布](evidence/save-publish.json)：两端分别沿用上述副本的 assets；官方新进程两次重开确认 n71=local-n71，原生新工作区回读后另进程发布。两端完整及仅定义四份 Builder_fui.bytes 逐 SHA-256 一致，解压各含一次 local-n71。限编辑器 UI 工程这次文本修改。
- [新采样](evidence/sweep-inherited.tsv)：全量重采两遍，官方与原基线一致。原生 725 → 167 个同步宽高差异轴，无新增或换序；组件 438、PNG 80、SVG 40 轴解决。剩余显式组件宽度 59、普通文本 105、富文本 2、图形 1。历史 sweep、geometry、inherited-size 保留首次观察，勿作为当前差异数。未覆盖稳定帧、画布和保存重开。
- 常规回归 workspace 236 通过 2 忽略，GPUI 135 通过 14 忽略。T06 仍严格失败，Mixed 14/18、Control 14/16 第二实例共四处差 1 px；SDK 与 TestView 不一致，待实测子时钟，不放宽阈值。跨包移动、分支合并、真实业务工程全链路和焦点派发继续待验。

## 历史：a742238 续查

759 → 769 条。P0 保存、Unity 发布与同包改名已做双端隔离实测。复验命令见[取证方法](methodology.md)。

- [保存实录](evidence/save.tsv)：官方 6.1.4 同回调 Save 覆盖外部文本，也覆盖非重叠坐标；SaveAllDocuments 第二个文件锁定时首个已提交，解锁重试成功。GPUI 遇外改拒绝写入；未选择冲突取舍时草稿、磁盘保留；显式合并保留外部坐标 14,6。锁定触发实际替换失败，原生恢复首文件、保留两份草稿，重试、撤销重做、重新打开已从快照核对。官方菜单取消、监听器延迟、撤销和重开仍待验，FLOW-F08-01/02、CMD-352 不据此结案。
- 修正 BatchWrite：批次开始后外部写入的回归先失败再通过。每次替换前校验旧值，回滚前校验本批写入值；冲突时保留外部内容并继续恢复其他文件。不是跨进程 CAS，最后读与 rename 间仍有窗口；未验断电恢复。
- [Unity Basic](evidence/publish.json)：完整和仅定义发布分别逐行核对 39 类与 Binder，注册集合一致，顺序不同。仅主干 Unity、allowGenCode=true 且 codePath 非空；新目录 code/<包>，不向配置路径覆盖或清理。[改名](evidence/rename.json)后当前输出不含旧类，URL 和定义摘要一致；旧构建独立保留，部署时不可叠加复制。找到 FairyGUI-unity 源码，在已查安装目录未找到 Unity.exe 或 UnityEngine.CoreModule.dll；真实 SDK 编译、实例化、跨包绑定待验。
- [跨包引用](evidence/cross-refs.tsv)：官方 ImagePropsPanel.n72 → Basic/p06b7x。修正 Project::find_refs 把 pkg 与引用方比较的问题，0 → 15 处，独立 XML 扫描逐项一致。原生回收站拒绝删除；官方删除入口、跨包移动仍待测。用 --save split 副本路径设置 REA_PARITY_REFS，运行 GPUI parity_cross_refs_probe -- --ignored --nocapture。
- 常规回归 workspace 236 通过 2 忽略，GPUI 135 通过 14 忽略；隔离保存和发布探针另跑通过。混合帧率严格用例仍为两组 [22,20,22,22] 对 [22,22,22,22]，退出 101。

## 历史：75f2106 续查

744 → 759 条，新增 15 条；[清单](README.md)里的数字是检查点，多个检查点可能由一个缺口导致。两份全新副本均完成官方 6.1.4 与 GPUI 发布复验。命令见[采集与复验](methodology.md)。

- P0 [发布实录](evidence/publish.json)：Unity Basic 完整和仅定义发布的四份定义均为 52,516 B 且 SHA-256 一致。PNG 文件编码不同，解码 1024×512 RGBA 一致。仅定义发布保留原 PNG 字节和时间戳；官方更新原目录，原生每次返回独立目录。旧图集不变不等于新目录能直接替换全量输出。
- FLOW-P07-01 仍缺失。官方强制 genCode=true 生成 39 个类及 BasicBinder，逐名验证 39 个注册；仅定义重发后 40 个时间戳更新，内容相同。原生无生成入口，两个输出和配置目标均未见 C#。PUB-CS-* 共享这一阻断；下次验收需覆盖改名清理、真实 SDK 编译和运行时绑定。未验证 GUI 默认开关或其他目标语言。
- P1 [资源插件实录](evidence/assets-menu.tsv)：修复 assets 查询和资源菜单挂接，回调传字符串 ID，保留原 resource 扩展和既有回调。官方 Invoke 对原生 click，已验注册、派发和 RemoveItem 返回；物理点击和卸载后可见性未验。
- GPUI 常规 135 通过、12 忽略，其中隔离发布探针另跑通过；plugin-host 3 通过。尺寸 725 轴仅自检原基线。下一批优先 FLOW-F08-01/02、CMD-352，分别记录官方取消、合并和第二标签冲突时的磁盘与草稿。

## 第一轮历史记录

已索引官方 UI、双语文案、FairyEditor Lua 声明、原生菜单与旧表，运行官方隔离探针。结果见 [实录](evidence/official.tsv)、[报告](README.md)、[完整待办](priorities.md)。GPUI 常规回归 135 通过，另有依赖工程的跳过项。T06 严格测试单独失败。

[全工程回读](sweep.md) 已覆盖工程中登记的 288 个组件。首轮原生日志受限于 64 行，已分批重采，完整性校验见生成脚本。

优先核查的差异：

- [保存冲突和快捷键焦点](focus-save.md)：原生两标签预检冲突通过；29 个当前绑定键有逐焦点复验条件。除静态路径外仍需实际派发，保留未审状态。

- BIND-0306：官方登记 Ctrl+Shift+V 为粘贴到当前位置。原生画布按 Ctrl+V 处理，走次数偏移。需用不同画布原点、复制次数及缩放比确认官方实际放置锚点。
- MENU-assets / MENU-resource：官方资源子菜单以 assets 可取，resource 抛错；当前 Lua 宿主匹配 resource。先用同一无副作用菜单插件双端确认。
- DOC-INIT：官方新打开 TextPropsPanel 立即读取选区为 0；GPUI 默认 node=0。已用原生同资源同步探针对照，见 [逐对象回读](paired.md)；下一帧及稳定后状态待验。首次探针在初始化期间读取选区对象抛错，延迟后 SelectObject(n55) 返回单选且未变脏。
- FLOW-P07-01：代码生成缺口可能阻断依赖生成类的工程，优先核对目标语言和产物路径。FLOW-T06-01：严格差异见 [记录](evidence/strict.md)。
- 文本面板发现 clearOnPublish、varsEnabled、ubbEnabled、strike、singleLine、autoSize。它们在官方组件定义存在；逐个测试实际写回，避免误把预览支持当编辑入口。

下一批按 [优先队列](priorities.md) 落地：先处理保存与外部冲突、工程迁移和发布，再逐焦点回放组合键。已关联命名节点，继续复核动态条件、自动命名及装饰节点；时间轴、专用编辑器、扩展组件继续采集。未完成右键菜单递归枚举、动态禁用条件、全字段联动、插件所有重载、业务工程全流程和性能调查。新增证据先更新审核规则再重新生成。

## 源文件复核

[逐项对照](inherited-size.md)：省略 size 的组件和图片共 279 个，原生至少一维为 nil 的有 279 个。在这批 nil 样本中，官方读值等于源尺寸 259 个，不等 20 个，未解析 0 个；跨包 169 个，去重后涉及 75 个源资源。另有 125 个显式 size 读值不同，其中原生与 XML 相等 125 个。 20 个 SVG 实例的官方值全部等于 package.xml 的 width/height。此处只比较登记值与同步回读值。

[分类型验收](size-cases.md)：按组件、PNG、SVG、显式组件、普通文本、富文本、图形拆出独立轴。125 个显式差异中，59 个组件实例全部只有宽度差异；63 个普通文本中 42 个宽高均不同，16 个仅高度不同，5 个仅宽度不同。回归输入取本轮固定 URL 与子项 ID。

Ctrl+Shift+A 未定位独立画布路径，已改回待查。优先复验文本自动尺寸与布局关联，按相同 ID 采集稳定帧和重开值。

## 本轮定位顺序

从 [尺寸分类](geometry.md) 中挑选跨包组件、PNG、SVG 作为省略 size 的复验样本，分别核对资源登记与文件尺寸；显式 size 另查文本、布局及 Gear。首批检查三个时点：打开后同步返回、下一帧、保存重开。配合 [控件队列](controls.md) 记录实际可达性。按 [取证方法](methodology.md) 再生成双端结果。

## 当前证据边界与接续

[已给判断的逐项证据](decisions.md) 区分源码范围与同样本对照。BIND-0005 已降为待查：官方登记 Ctrl+A，并不能回答隐藏和锁定对象是否进入选区。

- 288/288 组件完成 **同步模型回读**；2,687 个直接子项一一配对。该数字不代表可视化窗口审计覆盖率。282 个文档选区数量不同，1 个根尺寸不同（FramePropsPanel.xml），坐标或尺寸差异涉及 154 个组件内的 411 个子项。
- 宽高不同的 404 项里，219 个组件实例和 60 张图片没有显式 size，原生返回 nil；另 125 个有显式 size 但值不同，其中普通文本 63、组件实例 59、富文本 2、图形 1。先跟踪源资源取值，再分别查文本测量和控制器作用。对 15 个坐标差异按时点复验，不要把重叠项重复计数。
- 官方登记的 68 项功能见 [命令关联](registry.md)。绑定状态和实际焦点派发分开记录。优先检查 Ctrl+Shift+V、Ctrl+Shift+A、Ctrl+X，以及已登记但默认未绑定的操作。
- 逐字段复核从 [面板索引](field-summary.md) 开始。每个候选检查编辑器实际控件、选区、提交与落盘链路，确认独立路径后再更新条目。资料只支持部分层次时保留其他轴为 UNKNOWN。
- 现有状态、证据和下一批高风险任务分别见 [总表](README.md)、[来源](sources.md)、[生产风险复验顺序](top30.md)。本轮没有修改业务工程或修正编辑器行为。

[固定样本复验](methodology.md)：已保留原始 725 个差异轴，独立脚本可对新采样报告修复、残留和新增。自检与模拟变化通过；这是基线工具验证，产品差异仍在。
