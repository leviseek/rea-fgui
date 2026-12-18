## 批量写盘失败与外部修改（1535a09 工作区）

Windows 运行 `python scripts/gpui_parity_documents.py --faults`，每次复制工程并替换副本中的 Text、Graph、Image 三个面板。编辑三页文本后，在调用全部保存或点击关闭全部的“是”之前，将第二份 XML 文本改为 remote、坐标改为 14,6、设置只读或持有只共享读取的文件句柄。记录标签、文本和根节点子项数；disk 三列是注入后、操作后、退出时的文件（base/remote 表示字节相同，否则为文本@坐标）。失败后解除限制，全部保存重试或关页后重开。仅验证普通重开，未调查备份恢复。

原生设置 FGUI_UI 后运行 `batch_save_fault_window -- --ignored --nocapture`。核对失败原因、三份 XML 字节和三个脏标签内的编辑值。仅为验证重试，外改组在隔离副本手动恢复基线后再全部保存；未自动合并。未测最终复核至替换期间的并发写入、回滚本身失败或断电。

## 关闭其他、关闭右侧与全部保存（47682aa 工作区）

运行 `python scripts/gpui_parity_overlap.py --close-point 1 --batch-action closeOthers`，编号取 1、2、4、5、6、8、9，命令取 closeOthers、closeRight、saveAll。每次独立隔离工程。关闭右侧时先开干净页，另两页都在右侧；关闭其他时右键最后的干净页。确认保存后核对标签和文件。全部保存走文件菜单，列表栏记为 -。原生设置 FGUI_UI，运行 batch_savepoint_window -- --ignored --nocapture；按命令名提取 21 行。TSV 对象顺序同关闭全部，与标签排列无关。

## 返回保存点后关闭全部（ac4862b 工作区）

运行 `python scripts/gpui_parity_overlap.py --close-point 1 --batch-close yes`，轮换 1、2、4、5、6、8、9，另跑第 1 组 cancel。上轮保存点前缀逐步核对后打开真实修改和干净对照页，右键最后一页关闭全部，读取提示清单。原生设置 FGUI_UI 后运行 batch_savepoint_window -- --ignored --nocapture，核对实际渲染的清单项。TSV 按 ImagePropsPanel、TextPropsPanel、GraphPropsPanel 顺序记录操作后标签状态和文件变化（字节:修改时间），same 表示不变，changed 表示内容改变，new 表示修改时间改变。仅比较各端操作前后，不比较两端文件字节。

## 关闭时选择是与否（7a92804 工作区）

运行 `python scripts/gpui_parity_overlap.py --close-point 1 --choice yes`，轮换 1、2、4、5、6、8、9、dirty 及 yes、no。每次新建副本。进程内弹窗后通知 Python 读取 XML 字节与 st_mtime_ns，收到确认再点击按钮。核对历史前缀、提示文字、按钮、标签关闭和进程内字节比较；退出后再读文件。TSV 依次为事件、场景、选择、关闭状态、字节是否相同、修改时间差（纳秒）、操作前后 SHA-256。时间差是两次文件修改时间之差，不是点击耗时。未追踪操作系统写入次数。

## 返回保存点后关闭当前文档（5d6c0fe 工作区）

分别运行 `python scripts/gpui_parity_overlap.py --close-point 1` 和 2、4、5、6、8、9、clean、dirty。逐步比对上轮保存点前缀。官方进程内 QueryToCloseDocument 后检查文档是否保留，若出现对话框，核对标题、文档名和三个按钮后点取消。采样后才清除临时副本修改标记退出。原生设置 FGUI_UI 后运行 savepoint_close_window -- --ignored --nocapture；复用工作区夹具，核对采样点，GPUI 测试窗口实点文件菜单关闭当前，有提示时点取消。原生 TSV 列为类型、场景、关闭前脏标记、提示、操作后标签存在、磁盘字节不变。仅验证单文档关闭。

## 跨保存点十轮回放（f810e0b 工作区）

分别运行 `python scripts/gpui_parity_overlap.py --savepoint 1` 至 `--savepoint 10`。每轮独立隔离工程，进程内逐步采集内存及磁盘对象 ID、坐标、尺寸（以竖线分隔），另记录 isModified、CanUndo、CanRedo、选中顺序和当前组。结束时若仍标记未保存，最后一个采样点之后只对临时副本保存退出，不计作操作证据。原生 savepoint_sequences -- --nocapture 另验非保存步骤磁盘字节不变。verify_savepoint 复核历史深度、实时组边界和逐步磁盘几何，单列七处未保存标记差异。

## 嵌套组保存与重开（29fd5fc 工作区）

分别执行 `python scripts/gpui_parity_overlap.py --nested-save inner`、`--nested-save outer` 和 `--nested-save closed`。各用新隔离工程，选中内组 abc 同宽同高，关闭 0、1、2 层，保存并读 XML，确认关闭文档后重开。三份记录依次以 case 制表符及模式名分隔。原生 nested_save_round_trip -- --nocapture 提取 nested-save 行，保存前核对磁盘不变，保存后解析 XML，再用新工程实例重开。核对十个对象的 id、坐标、尺寸及历史可用性，不推断其他属性和焦点。

## 嵌套组与跨组连续编辑（9603b3a 工作区）

运行 `python scripts/gpui_parity_overlap.py --nested`。按 NESTED_STEPS 对内组 i 做同宽同高，逐层关闭后对相邻组 s 做同高，分别在 s、根级及重新进入 i 后撤销重做。wait 在官方进程内延迟一秒再采样，原生同步工作区只重复读取。运行 nested_group_history -- --nocapture 提取 nested 行。verify_nested 逐层记录入组尺寸，依子对象外接矩形独立计算实时边界，校验官方和原生两份原始记录。范围限无旋转的普通自动组，不含保存时机。

## 改选与跨组连续撤销（9c43be4 工作区）

运行 `python scripts/gpui_parity_overlap.py --history`，按顺序执行两次根级排版、组内同宽、改选、关组、三次撤销、三次重做、再三次撤销。另对 cab 同宽后改选 a、b、c、ab、bc、g 分别撤销。原生 history_reselection_and_groups -- --nocapture 输出 sequence 行。逐行核对选中顺序、打开的组、几何和历史；原生保存前磁盘不变。组内宽度更新时间差异单列断言。范围限普通单层组及所测选择顺序。

## 撤销后连续排版（9c43be4 工作区）

运行 `python scripts/gpui_parity_overlap.py --follow-up`，沿用 --bounds 隔离夹具。首项同宽、同高各两组，交换位置四组。每组记录操作前、操作后、撤销、重做、再次撤销、不重选直接同高（首项同宽时）或同宽、末次撤销。原生 follow_up_after_layout_history -- --nocapture 的 follow 行逐项核对几何、选中顺序、脏标记和能否撤销；另验新操作清空重做及磁盘不变。限所测矩形，未验证中途改选或进入组内。

## 交换位置、阵列复制与多选尺寸限制（a1a20e7 工作区）

运行 `python scripts/gpui_parity_overlap.py --bounds`。在隔离工程给 a、b 分别设置 restrictSize 为 20,28,14,18 和 25,0,0,20。按记录顺序选中，进程内点击 n39/n40 或打开右键菜单调用 exchangePos，记录菜单、几何、选区、脏标记、撤销及原文件不变。cadb 同宽时 a 将 35 降至 28，d、b 也变为 28；cdba 时只有 a 降至 28。da 同宽、同高时 a 仍取 12。结论限所测工具栏命令，不外推缩放手柄、属性输入、运行时或保存规范化。

原生 restricted_size_and_exchange_round_trip -- --nocapture 输出 bounds 制表符行；按官方输入分别重建夹具，核对几何、选中集合、历史和原文件。撤销后顺序只记录官方值。array_copy_ 三项测试覆盖工作区及 GPUI 窗口（--include-ignored，设置 FGUI_UI），官方仅核对此次右键菜单名称。

## 表格排列（ff4f2cc 工作区）

`gpui_parity_overlap.py --table regular` 和 `--table touching` 各运行在新隔离工程，按指定顺序选择四或五个矩形，通过工具栏 n97 打开排列面板，记录列数、列距、行距及确认前脏标记和历史。验证默认参数和指定 1、2、3 列（列距 7、行距 4），记录包括未选对象在内的坐标尺寸与撤销。普通样本正反选默认 3/15/14，另一套五选 4/20/29、去掉 e 后四选 1/20/10。原生 `table_toolbar_round_trip -- --nocapture` 核对预填、重排和整组撤销重做，`matrix_layout_window` 另验预览、取消、无效列数和确认。结论限矩形样本。

## 同宽同高与均匀行列距（21ce0ec 工作区）

运行 `python scripts/gpui_parity_overlap.py --spacing`，对四个不同尺寸矩形分别按 cadb、dbac 选择，点击官方 n39、n40、n96、n41。验证同宽高基准、排列面板初值（列 15、行 6）、保留初值或设置 7 后点击排列、全体坐标尺寸和干净撤销。原生 `spacing_toolbar_round_trip -- --nocapture` 回放工作区命令并验证重做、磁盘不变。`exact_gap_window` 另测间距输入。仅对比这些操作结果；原生精确间距另支持负数重叠，未判定为官方一致。

## 三对象居中取整与调层边界（cee9498 工作区）

`python scripts/gpui_parity_overlap.py --triple` 在隔离工程按 base、other、cover（43×33、66×46、20×14）选择，点击六种对齐工具栏按钮，再以 cover 为首选复测两轴居中。目标坐标 21.5、-1.5、3.5、68.5 分别落在 21、-1、3、68。另以三种三选顺序覆盖顶底同时触边、仅顶、仅底，右键命中已选 base，校验菜单可用、选择顺序、操作前后与撤销状态。四个无变化样本等待历史稳定后核对干净基线。`triple_layout_boundaries -- --nocapture` 通过工作区命令回放，原生边界返回提示；只比较坐标、层序和历史效果，不推断提示或菜单呈现一致。已连续占满边缘时再次置顶、置底不在本组结论内。

## 未锁定多选对齐与调层（ea039e8 工作区）

运行 `python scripts/gpui_parity_overlap.py --layout forward` 和 `--layout reverse`，在七层隔离工程选中不连续的 base（42×32）、cover（20×14），两次选择顺序相反。移动、对齐工具栏和右键调层沿用混选采集入口，核对每步坐标、顺序、锁定、脏标记和撤销。两次 overlap.tsv 归档为 [正序](evidence/layout-forward.tsv) 和 [反序](evidence/layout-reverse.tsv)。原生 plain_layout_round_trip 加 --nocapture，摘录 [layout 行](evidence/layout-native.tsv)。原生以工作区命令回放，未覆盖物理输入、奇数尺寸取整或嵌套组。

## 混选锁定层的布局操作（6c0866f 工作区）

运行 `python scripts/gpui_parity_overlap.py --mixed-layout`，在四层隔离副本中依次选择中间的 base 和明确锁定的 cover。调用 MoveSelection(7,3)、点击六个对齐按钮、按坐标右键点选 base 后点击四个调层命令。每项记录操作前、执行后、撤销后的图层顺序、坐标、锁定状态、脏标记及 CanUndo，核对 XML 字节。输出 overlap.tsv 归档为 [官方记录](evidence/mixed-layout-official.tsv)。

原生运行 mixed_lock_layout_protection 并加 --nocapture，摘录 [mixed-layout 行](evidence/mixed-layout-native.tsv)。原生调层只支持单选。两个同尺寸矩形的结果不能证明对齐基准的一般规则；上下各只有一层，不能区分移动一层与移至边界的距离。

## 混选锁定对象后的实际编辑（df1093d 工作区）

运行 `python scripts/gpui_parity_overlap.py --mixed-edits`，只在新建副本中执行。混选 base、显式锁定的 cover，调用官方编辑菜单 copy、paste、cut、delete。每次修改后等待 CanUndo 成立再撤销，下一项从干净状态开始。记录每一步的 ID、锁定状态、宽高、脏标记和 CanUndo，新增 ID 统一记为 new。脚本核对隔离 XML 字节，输出 overlap.tsv 归档为 [官方记录](evidence/mixed-edits-official.tsv)。未测试右键菜单直接执行或快捷键。

原生运行 `mixed_lock_commands_preserve_selection_and_clipboard -- --nocapture`，摘录 [mixed 行](evidence/mixed-edits-native.tsv)。先复制 20×20 的 other，再连续尝试混选复制、剪切、删除；比较草稿、选区、撤销条数及磁盘字节，最后粘贴并撤销，确认粘贴对象是旧剪贴板的单个 20×20 对象。

## 画布右键菜单可用状态

运行  60python scripts/gpui_parity_overlap.py --menus 60，官方进程内右键命中后读取菜单命令的 grayed。将 REA_PARITY_OVERLAP 指向该副本，设置 FGUI_UI，运行 menu_states_window（--ignored --test-threads=1 --nocapture）。原生窗口右键后读取弹出菜单使用的 canvas_commands。官方 overlap.tsv 和原生以 menu 开头的记录分别归档为 [官方](evidence/canvas-menu-official.tsv) 和 [原生](evidence/canvas-menu-native.tsv)。

列为 menu、场景、初选、右键后选区和六位状态。1 表示可用，顺序为剪切、复制、粘贴、删除、全选、取消全选。两端在 copied 之前粘贴均不可用；之后均可用。官方初始粘贴可能受既有剪贴板影响，归档只比较初始状态相同的样本。只观察菜单状态，不由此推断执行结果。

## 闭合组与多选右键（e2f6b85 工作区）

运行 `python scripts/gpui_parity_overlap.py --groups`，将 REA_PARITY_OVERLAP 指向输出目录，设置 FGUI_UI 后运行 closed_group_click_window，参数 `--ignored --test-threads=1 --nocapture`。两端先按指定顺序选择，再按同一局部坐标点击。官方 overlap.tsv 归档为 evidence/group-clicks-official.tsv（场景、坐标、初选、按钮、命中、按下选区、最终选区、弹窗、脏标记）。截取原生 group-click 行归档为 evidence/group-clicks-native.tsv（场景、初选顺序、按图层列出的最终成员、右键弹窗）。比较最终成员和弹窗，按下时点、主选及顺序不作双端结论。

## 锁定层点击后的选区（b4b362f 工作区）

运行 `python scripts/gpui_parity_overlap.py --clicks`。每次预选 other，以 Stage.HitTest 得到的显示对象作为事件目标；校验事件坐标、按钮、单击次数与修饰键，依次冒泡 onTouchBegin、onTouchEnd 和 onClick 或 onRightClick，延迟回读。隔离工程 XML 必须保持原字节。默认不带参数仍只取命中。

[官方记录](evidence/overlap-clicks.tsv) 的 click 列：场景、局部 x/y、锁定状态、按钮（0 左、1 右）、命中、按下选区、最终选区、弹窗、脏标记。按下时点仅官方记录。将 REA_PARITY_OVERLAP 指向该副本，按下节运行 overlap_hit_window；审计按顺序核对场景、命中及最终选区。两端各自断言仅右键出现弹窗。

## 重叠图层的坐标命中（8dc8e3e 工作区）

运行 `python scripts/gpui_parity_overlap.py`，在隔离工程通过 LocalToGlobal 将组件局部坐标转换成舞台坐标，调用 Stage.HitTest(point, true)，沿父级识别直接子项。上层由进程内显式上锁再解锁。[官方记录](evidence/overlap-official.tsv) 列为阶段、局部 x/y、上层锁定状态、命中 ID（- 表示无子项）。不派发鼠标输入。

将 REA_PARITY_OVERLAP 指向输出目录，设置 FGUI_UI，运行 GPUI 的 overlap_hit_window，参数 `--ignored --test-threads=1 --nocapture`。截取 [overlap 行](evidence/overlap-native.tsv)：阶段、悬停 ID、选中 ID。每次预选 other，right 和 right-only 使用右键，其他用左键。原生点击结果与官方命中分别记录。

## 全选快捷键与名称框焦点（073bfe8 工作区）

运行 `python scripts/gpui_parity_focus_keys.py` 获取[官方诊断](evidence/focus-keys-official.tsv)。在文档视图和检查器名称输入框分别检查焦点与 InputEvent；修饰位为 2、3 时实时 ctrl、shift 均为 false，跳过派发。END 表示诊断结束，不代表实际快捷键通过。运行 selection_shortcut_focus_window 并加 `--ignored --test-threads=1 --nocapture`，保留 [focus-key 行](evidence/focus-keys-native.tsv)：焦点、按键、选中对象数、文字起止及总长度。

## 多选名称自动编号（c317432 工作区）

运行 `python scripts/gpui_parity_serial.py`。在隔离副本通过 SelectObject 切换三层选择顺序，对检查器名称控件派发 onChanged，再核对保存的 XML。记录为 [官方证据](evidence/serial-official.tsv)，列为阶段、选区 ID 顺序、按图层排列的三个名称、脏标记。原生运行 serial_name_window；官方证据不覆盖自然输入或快捷键。 运行窗口测试时加 `--ignored --test-threads=1 --nocapture`，将两条 serial 行（从 serial 开始）归档为 [原生证据](evidence/serial-native.tsv)，依次为选择层序、输入模式、按图层读出的三个名称。

## 新开文档的选区、根尺寸和脏标记

运行 `python scripts/gpui_parity_sweep.py`，按 URL 核对新 official.tsv 和归档官方记录的文档行、全部直接子项及索引，再将 native.tsv 以 LF 归档为 evidence/sweep-open.tsv。审计逐项比较文档根宽高、选区数量、脏标记、直接子项顺序、坐标与宽高。editor_open_starts_empty_and_reactivation_preserves_selection 单独验证原生切回已打开的标签；plugin_group_gear_coordinates_follow_page_without_writes 验证组切页与根高度联动。

## 坐标与尺寸联合复测

运行 `python scripts/gpui_parity_sweep.py`，先核对新 official.tsv 与归档官方记录的子项顺序、ID、坐标和宽高，再将 native.tsv 以 LF 归档为 evidence/sweep-xy.tsv。审计逐文档比对索引、ID 与四个数值，不设像素容差。原始 sweep-native.tsv 和 geometry.jsonl 继续记录历史基线。原生测试 plugin_group_gear_coordinates_follow_page_without_writes 覆盖切页、默认值和无效绑定；plugin_button_title_and_width_relation_are_read_only 覆盖单级关联和百分比回退。

## 控制器初始页和尺寸回读

运行 `python scripts/gpui_parity_pages.py`，仅在新隔离副本逐文档打开并读取选中索引，确认未标脏后关闭。verified.tsv 归档为 evidence/controller-pages.tsv；page 列依次为 URL、控制器索引、名称、实际页索引、首个页面 ID、XML selected（缺省为 -）、实际页面 ID。再运行 gpui_parity_sweep.py，核对官方基线后归档 native.tsv 为 evidence/sweep-pages.tsv。执行 `python scripts/gpui_parity_regression.py --native docs/parity/evidence/sweep-pages.tsv` 应返回 0。

## 按钮实例和宽度联动

按普通文本读回流程执行 gpui_parity_sweep.py，验证本次 official.tsv 全部宽高和对象顺序等于原基线后，将 native.tsv 归档为 evidence/sweep-relations.tsv。要求无新增差异或重排，724 个轴解决，剩余一个普通文本宽度。另以 plugin_button_title_and_width_relation_are_read_only 与 plugin_equal_width_title_keeps_instance_width 验证覆盖标题 A、直接关联、百分比回退及等宽替换。

## 普通文本自动尺寸读回

运行 `python scripts/gpui_parity_sweep.py`，校验本次 official.tsv 与归档的 sweep-official.tsv 的宽高和顺序完全相同，再以 gpui_parity_regression.py --native 比对本次 native.tsv，归档为 evidence/sweep-text.tsv。仍有未解决轴时命令返回 2；审核 counts、cases、reordered，新增差异或重排不接受。plugin_plain_label_auto_size_is_read_only 验证自动、固定、仅高度、字体与折行回退，以及无脏标记和原文件字节不变。

## 显式尺寸延迟与内容对照（692bb58 工作区）

运行 `python scripts/gpui_parity_stable_sizes.py`，再追加 `--content-probe` 单独重跑。每次创建 out/ 隔离副本，按 URL 和直接子项 ID 读取打开时、延迟约 100 ms 及再延迟约 200 ms 的官方宽高；每次确认文档未标脏，关闭后再开下一页。两份 stable.tsv 分别归档为 evidence/stable-sizes.tsv 和 evidence/size-content.tsv。后者只在副本将普通文本、富文本、复选按钮标题及 RelationLabel 标题改为 A，保留尺寸属性；另查两个宽度关联对象。比较范围不含保存、渲染或 SDK。

## 主干固定更新（c99bb40 工作区）

将 `REA_INCREMENTAL_SAMPLE` 指向 `gpui_parity_publish.py` 的 Unity Basic 原生样本（`basic/native`，未改名）。运行 `cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml incremental_basic_probe -- --ignored --nocapture`。测试在 `out/` 内另建工程，完整发布后两次仅发定义，第二次先将 XYInput 改名。将 INCREMENTAL 行与 `evidence/publish.json`、`evidence/rename.json` 的官方定义摘要及目录记录对照。窗口测试 `separate_publish_window` 只验证模式选择和保存。

## 竞争保存后撤销与 SDK 注册（26c7315 工作区）

运行 `python scripts/gpui_parity_documents.py undo`。两个 6.1.4 进程打开同一隔离组件，均使用 MoveSelection 建立历史。A 保存 x=14，B 读到该磁盘值后等待 3 秒保存 x=24，再撤销一次。记录内存、脏标记和磁盘，放弃未保存的撤销后重开。对照 GPUI 测试 concurrent_move_undo_uses_external_baseline -- --nocapture 的 MOVE 行。原生两个独立工作区模拟同样竞争，先确认拒写，再显式保留本地。两条路径的冲突决策不同。

按下文 SDK 编译命令加 --bindings（需要 .NET 8 运行时，仅运行可信生成代码）。每组进程独立调用生成类 BindAll，读取 SDK 5.1.0 的 packageItemExtensions 和委托捕获类型，逐个核对 URL、类型与数量，摘要包含全部注册及 Binder 名称。索引与名称两组 bindings.json 分别对应归档的 index、name 键。

引擎内复验：在空白 Unity 工程配置 FairyGUI 5.1.0，加入 scripts/unity/ParityRuntimeProbe.cs 和一套 Basic、Builder 生成的 C# 源文件。进入 Play Mode，在主线程调用 ParityRuntimeProbe.Run(basicDirectory, builderDirectory)，两个目录分别提供完整定义和图集。每种输出用全新会话；仅定义产物须配套同一来源的完整图集。检查 XYInput、ImagePropsPanel、ProjectSettings_adaptation 共 22 个字段引用及工厂类型。普通 .NET 执行 AddPackage 会在 LoadPackage 遇到 Unity 引擎内部调用，不能作为实例化证据。

## 右键单关与文件、资源菜单（9bf62cb 工作区）

运行 `python scripts/gpui_parity_documents.py --menus`，8 组各在新副本中进行。前六组复用五标签工程，右键第二页，或激活第二页调用 file.save / file.saveAll。退出后解析前四份 XML。删除用库菜单 delete，核对唯一选中项 URL 和弹窗名称后触发是、否。磁盘记录为文件存在、登记存在、Builder 引用存在以及全部 assets 变化路径。见 [官方证据](evidence/menus-official.tsv)。

设置 FGUI_UI 与 REA_PARITY_POINTER（含 probe.tsv、Basic/Builder 的未改写副本），执行 batch_close_window 和 cross_package_trash_window 过滤的 GPUI 窗口测试，追加 --ignored --nocapture --test-threads=1。提取 MENU 和 TRASH 记录到 [原生证据](evidence/menus-native.tsv)。只比较正常单关与菜单保存的激活项、标签及磁盘文本；保存冲突与锁文件另计。原生资源用二次复制的独立目录，断言资源、登记、引用方字节未变且没有产生回收站目录。

## 批量关闭（554b82b 工作区）

运行 `python scripts/gpui_parity_documents.py --tabs`。每个选择使用独立工程，按 Text、Graph、Loader、Image、Label 顺序打开属性面板，修改前四个的首个非空文本，右键第二个标签，触发菜单列表 onClickItem 并回读确认框与选择前后的文档状态。退出后重新解析四份 XML。首次 closeOthers-btnYes 启动超时，无样本；在新目录重跑成功。合并成功场景到 [官方记录](evidence/tabs-official.tsv)，每个场景一次，PID 随运行变化。

设置 FGUI_UI 后运行 GPUI 测试 batch_close_window -- --ignored --nocapture。用同名最小组件、相同文本和标签顺序点击菜单与确认按钮。提取 TABS 行到 [原生记录](evidence/tabs-native.tsv)，列为场景、当前确认范围中的已修改文档、标签状态、激活项、前四份文件是否保存。三组冲突只在原生执行，不记为双端一致。

## 原生文档确认窗口（8d718b3 工作区）

设置 FGUI_UI 指向编辑器 UI 工程，运行 `cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml document_confirm_window -- --ignored --nocapture`。使用临时工程内的最小 ImagePropsPanel，经 GPUI 菜单和确认按钮操作。仅提取以 DOCUMENT 和制表符开头的行到 [documents-native.tsv](evidence/documents-native.tsv)，字段为标识、场景、标签存在、脏标记、内存文本、磁盘文本。关闭三种选择及确认还原后，逐列对比官方同名场景。还原取消、外改拒写和损坏文件保护为原生专项，不外推到官方。

## 双进程与关闭确认（1019886 工作区）

运行 `python scripts/gpui_parity_documents.py`。每个场景新建副本。same、split 用不同 PID 打开同一工程；两端先修改，A 保存，B 收到信号后延迟 3 秒调用文件菜单 save。btnCancel、btnNo、btnYes 对 QueryToCloseDocument 产生的实际按钮调用 onClick。revert 调用文件菜单 discardChanges，立即和 1 秒后取样。仅代表这些采样点和已修改文档，不代表焦点切换、未提交输入或操作系统弹窗。退出后另用 Python 解析磁盘 XML。

[记录](evidence/documents.tsv) 前三列为模式、角色和阶段；状态列为文档存在、脏标记、内存文本、x、磁盘文本、xy、根子项数、可撤销。进程 ID 每次变化。独立分支使用 GPUI 测试 separate_branch_official_outputs 对照两个历史基准，定义逐字节、完整发布图集逐像素，定义模式无附带文件。

## P0 复验（b10b8c8 工作区）

- 跨包删除保护：将全新隔离副本放在 out 下，根目录带 probe.tsv，REA_PARITY_REFS 指向该副本，执行 parity_cross_refs_probe -- --ignored --nocapture。调用前后递归比较 assets 下文件的相对路径和 SHA-256。
- 重跑 `python scripts/gpui_parity_save.py` 五种隔离场景。官方仍用 save.tsv 和 save-delayed.tsv；直接 API、双进程交互、文件菜单分别判定。窗口用例按下文配置 FGUI_UI、REA_PARITY_POINTER，运行 pointer_menu_window 与 native_canvas_window；单关只断言确认出现，未点击取消。
- 发布按下文分别采集 Basic、Builder 索引、Builder 名称。此次沿用未改写的官方完整和仅定义副本，在新目录用相同源文件重跑 parity_basic_publish_probe。两套 check 脚本除类清单、成员和重数外，逐模式校验 Binder 注册顺序。不得混入 delayed 或 rename 副本。
- [发布基准](evidence/p0-artifacts.tsv) 记录官方定义字节或按行解码的 RGBA8 的 SHA-256。CocosCreator 参考目录见 ../gpui-editor-parity.md 的 P05，运行 p1_official_ui_packages -- --ignored --nocapture；断言存在非方形旋转切片，完整/仅定义、单包/全部包都对照文件。合并用 p1_branch_matches_official_definition_and_atlas，独立用 cargo test --locked --offline -p fgui-publish --test branch_publish -- --test-threads=1。分支基准来自 crates/fgui-publish/tests/fixtures/{branch,branch2}/golden，独立模式只核对定义，未核对独立图集或 SDK；以上复用历史官方文件，未重新采集编辑器版本。

# 采集与复验

## 资源与检查器（9a28c39）

在仓库根执行以下命令。第一条新建隔离工程并启动官方编辑器，后两条仅派发 GPUI 进程内事件。

```bash
python scripts/gpui_p0_reopen.py D:/ai-work/fgui-agent/FairyGUI-Editor/ui --resources
cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml -- --ignored --test-threads=1 component_path_window inspector_text_effects_window inspector_special_window inline_properties_window instance_controls_window batch_rename_window grid_draft_manager_window batch_grid_autosave_window grid_bulk_migration_window batch_skin_window
cargo test --locked --offline --manifest-path apps/gpui-viewer/Cargo.toml -- --ignored --test-threads=1 mouse_ux_window
```

同一次运行的 assets/Builder/basic/RefreshButton.xml 与 official.tsv 分别存为 evidence/resources-native.xml 和 evidence/resources-official.tsv。脚本通过 Workspace 保存，官方插件使用内部装载器 URL 和实际列表子项回读，不依赖同名文件。仅这四条保存值按同样本 E4 判断，不外推到像素和选择器操作。替换元件窗口另需下文的 REA_PARITY_POINTER 隔离副本。

## 鼠标交互

复杂提取：隔离工程分别运行 `--extract-group nested`、`--extract-group horizontal`、`--extract-group vertical`、`--extract-transform rotate`、`--extract-transform scale`。组布局需 advanced=true。原生用未修改 --handles 副本，运行 extract_nested_group_window、extract_horizontal_group_window、extract_vertical_group_window、extract_rotation_window、extract_scale_window，核对父子 XML、坐标、关联、布局与变换，含撤销重做和重开。纵向组的第二个成员与 n86 重叠，窗口回放在第一成员上右击，核对组 ID。

提取后联动：`--extract-relation layout` 在副本中用 NumericInput 替换 n73，保留原 47×19，官方创建后打开子文档，通过 SetProperty 加宽 12。GPUI `extract_layout_window` 使用相同样本，Alt 拖动右侧手柄，核对对象位置、实际命中宽度（105−70=35）、撤销重做与重开。原 EmCheckbox_as 未能通过属性改宽，不能视为通过。

整组：`--extract-group` 给 n73、n74 添加组 ctxgroup，官方 API 预选组，在成员上冒泡右键并创建。GPUI `extract_group_window` 点击成员选组、右键转换，核对父子 XML 与历史。

关联迁移：在隔离副本分别执行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --extract-relation internal`、`incoming`、`outgoing`，选区依次为 n73+n74、n71+n73、n71+n74。保存后对照父子 XML 中 n74 指向 n73 的 left-right 关联。原生以未改写的 --handles 副本运行 `extract_relations_window`，验证两种跨边界操作禁用且直接调用拒绝，内部关联随选区迁入新组件，撤销重做及重开后复核。

继承尺寸转换：`PYTHONUTF8=1 python scripts/gpui_parity_probe.py --extract-inherited` 在新副本选择 n71、n72。用未改写的 --handles 副本运行 `extract_inherited_window`，核对新组件包围框、实例坐标、撤销重做、保存重开及源组件字节。

原生转换：用未修改的 --handles 副本配置 REA_PARITY_POINTER 与 FGUI_UI，GPUI 测试过滤 `extract_component_window -- --ignored --nocapture` 和 `extract_rollback_window -- --ignored --nocapture`。窗口测试临时复制 Basic/Builder，实点菜单，确认取消、冲突与成功后重开。另一个测试在已登记资源后注入父编辑失败，核对清单原始字节与文件回滚，再验证被关联的 n73 不能提取。

转换为组件：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --create-component`，对 ImagePropsPanel 的 n71、n76 双选后冒泡右键，调用 createCom，在进程内读取弹窗并点取消，检查弹层数量、双选、文档修改状态及面板文件。见 [官方记录](evidence/create-component-official.tsv)。另用 `--confirm-component` 在新副本里点创建，记录保存父文档之前和之后的修改状态、选区数、父文件是否未改、子文件是否存在及 XML，见 [确认创建](evidence/confirm-component-official.tsv)。

按钮替换：官方隔离副本执行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --replace-button`，记录 ReplaceSelection 处理 n74、n73、n74、n74 的四次调用及保存结果。原生在未修改的 --handles 副本上运行 `replace_button_window`，检查右键搜索、替换关联两端、撤销重做、冷重开后的标题及关联。ColorInput 为按钮扩展，继续换成普通组件 TextPropsPanel 观察是否移除按钮覆盖。另运行 `--replace-bindings`、`replace_bindings_window`，在同一初始副本的 n74 加入图标和 button,1；官方先后完成四次替换，原生另验从保留绑定的 Checkbox_as 直接换为缺少对应控制器的 TextPropsPanel 被拒。

替换元件：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --replace`，在隔离工程用官方 Document.ReplaceSelection 将 n76、n72 依次换成 ui://nk9ejx23au3n5y，记录替换前、替换后、保存后的对象与磁盘 XML。原生用未改写的 --handles 副本运行 `replace_instance_window`，另复制 Basic 与 Builder，右键、搜索 ID、点选后核对实例属性及继承命中框，测试取消、Esc、直接自引用拒绝、撤销重做和重开。随后对 n76 继续执行 Basic → Builder/inspectors/TextPropsPanel.xml → Basic/ColorPicker/ColorInput.xml，核对每步的运行时 URL 及磁盘 src、fileName、pkg。原生每次换包均做撤销、重做和保存后独立重开。

交换位置：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --exchange`，官方在隔离副本对 n71 和 n76 双选后冒泡右键，Invoke exchangePos，记录保存前后坐标。原生以未改写的 --handles 工程副本运行 `exchange_position_window`，测试另复制 Basic 和 Builder 到临时目录，验证单选置灰、双选实点、撤销重做和重开。

右键状态：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --context`，仅在隔离副本追加重叠、锁定、组合对象。逐例 UnselectAll，显式设置锁定后冒泡右键，menu 列为事件后选区数、启用命令、禁用命令。将 REA_PARITY_POINTER 设为本次副本运行 `context_targets_window`；其他回放仍用未增加样本的副本。

缺省尺寸缩放：用 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --resize-inherited` 在独立副本记录 n72 宽度修改前、草稿及保存后的 XML。原生 `resize_inherited_window` 需将 REA_PARITY_POINTER 指向未改写的 --handles 工程副本；测试另复制 Basic、Builder 到临时目录，核对手柄单击、拖动、历史、保存重开及源文件。

缩放手柄：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --handles`，官方选中 n71 记录边界及文档状态。用下述环境变量运行 `resize_handles_window`，原生选中后从各手柄中心向外拖动，Alt 暂停吸附，读取每次渲染边界并撤销。检查绘制帧中的高亮方向和传入 GPUI 的指针类型，不推断操作系统实际光标。

画布图层：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --stage-hover`，官方对 n72 的显示对象冒泡移入移出。原生以 `stage_hover_window` 回放，核对选区、文档修改状态、图层高亮和每次新帧的轮廓绘制位置。

图片悬停：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --hover`，官方仅直接调用行和子控件 onRollOver/Out，观察根节点及选区。按下述环境变量运行 `image_hover_window`，原生两次悬停与移出后分别等待 850 ms，以新帧绘制确认预览切换和消失。已从 GPUI 读取解码结果，两张 PNG 的尺寸及 BGRA 字节均与源图一致；未核对最终屏幕像素。

资源库：运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --library`。官方通过 tree.selectedIndex 指定行，再直接调用 contextMenu、contextMenu_Folder 或 contextMenu_Package 的 Show。记录弹层顺序和原始 grayed，不推断右击事件路由和动态置灰。使用下述环境变量和过滤名 `library_context_window`；测试只复制 Basic 到临时工程。右击行、点击命令和保存/取消由窗口派发，保存前直接设置输入值，重开核对创建结果。

运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --reveal`；设置下述环境变量后以 `reveal_source_window` 为测试过滤名。官方以 ImagePropsPanel.color 显示对象冒泡右键，核对 showInLib 非灰并 Invoke，再用 GetSelectedResource 验证。原生从只看 Builder 的折叠树开始，单栏与双栏各定位一次，并通过选中行的右键打开源组件。悬停、移出均等 850 ms 后取样，GPUI 强制新帧用绘制计数判定。

运行 `PYTHONUTF8=1 python scripts/gpui_parity_probe.py --pointer`，保留输出目录的 probe.tsv。官方使用工具按钮 onRollOver/Out 与显示对象 BubbleEvent 触发背景和标签右键，popup 最后一列为 grayed。仅文本工具真正触发悬停；hint 行为提示文案和事件登记。背景事件不能代表点在具体子项上。

Git Bash 设置 REA_PARITY_POINTER 为该输出目录绝对路径、FGUI_UI 为官方 UI 工程路径，运行 `cargo test --offline --locked --manifest-path apps/gpui-viewer/Cargo.toml pointer_menu_window -- --ignored --nocapture`。再将过滤名换为 library_mouse。原生使用 GPUI 测试窗口派发本进程鼠标和按键，记录命中位置、状态与撤销结果；不代表系统窗口截图。

## Builder、真实 SDK 与延迟保存复验

- 在根目录运行 `python scripts/gpui_parity_publish.py --builder`，再加 `--by-name` 另跑一份。用 `python scripts/gpui_parity_builder_check.py <索引副本> <名称副本>` 比较两端各 180 个文件，忽略生成注释、空白；注册集合含重数，顺序另记。与 [builder.json](evidence/builder.json) 比较本次生成的摘要及各图集通道。
- 用独立 Basic 默认捕获与上述目录运行 `python scripts/gpui_parity_unity_compile.py --sdk <含Scripts的FairyGUI-unity目录> --managed <2018.4.36f1的Win64/Data/Managed> <Basic副本> <索引副本>`；最后两个参数改成单个名称副本再跑。需本机 dotnet SDK、未裁剪到缺 API 的真实 Player 引用。输出在 out/unity-compile-*，参照 [编译记录](evidence/unity-compile.json)；该命令不运行 Player。
- `python scripts/gpui_parity_probe.py --save delayed` 和 `python scripts/gpui_parity_save.py`（设置 PYTHONUTF8=1）分别采集官方和原生，按 n71 逐步对照外部改写、延迟和保存后的磁盘与内存。原生另验取消取舍、重试和历史。
- 沿用上述两端保存结果运行 `python scripts/gpui_parity_publish.py --builder --ui <官方延迟副本> --saved-native <原生延迟副本>`。核对 reopen.tsv 两行及两端 assets 相对未编辑副本的改动；四份 Builder_fui.bytes 按 SHA-256 比较，去掉 9 字节、两段 u16 大端长度前缀字符串和 20 字节保留头后按压缩位解原始 DEFLATE，统计 local-n71。见 [实录](evidence/save-publish.json)。
- `python scripts/gpui_parity_sweep.py` 后用下文固定回归脚本对新 native.tsv 复验；[当前样本](evidence/sweep-inherited.tsv) 应退出 2（558 resolved、167 unchanged，无新增和换序）。

审计基线 cbe4883，含尚未提交的每周面板样例、宿主与对应测试；对照 Windows 官方进程报告的 6.1.4。Unity 的文件版本不用于产品判断。官方 UI 源工程、声明与安装版本未逐文件证明一致。

1. 在仓库根用 Python 3.10+ 执行 `python scripts/gpui_parity_audit.py --check`。默认从 D:/ai-work/fgui-agent/FairyGUI-Editor 下的 ui/assets 和 plugin/LuaAPI，以及 C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/StreamingAssets/Locales 读取。可传 --editor 和 --locales 更换只读源。检查不启动官方应用。
2. `python scripts/gpui_parity_probe.py` 会复制官方 UI 工程的 assets、settings 和工程描述文件到 out/parity-probe-*，只装本仓探针，单独启动官方实例。审阅 probe.tsv 的版本、快捷键、菜单、选区及错误行后再更新 [官方实录](evidence/official.tsv)。PASS 仅表示采集结束。没有用 OS 输入。菜单 error 表示查询抛错，不能推断整个菜单不存在。
原生同样本复验（只读，Git Bash）：

    REA_PARITY_UI=D:/ai-work/fgui-agent/FairyGUI-Editor/ui cargo test --offline --locked --manifest-path apps/gpui-viewer/Cargo.toml parity_text_props_probe -- --ignored --nocapture

将以 OBS 开头的行去掉前缀后按空白分隔，保存为制表符格式的 evidence/native.tsv。仅适用于该样本无空格的字段。PAIR 仅覆盖同一资源的模型查询。插件 API 矩阵另含八个显式 Lua 对象表未暴露的实例签名，不包括静态构造和无关命名空间。

全工程探针：运行 `python scripts/gpui_parity_sweep.py`，隔离副本中双端按同一清单顺序读取，审阅 out/parity-sweep-*/official.tsv 与 native.tsv 后分别保存至 evidence/sweep-official.tsv 和 evidence/sweep-native.tsv。只使用脚本生成的可信副本。每次原生调用最多打印 50 个子项，超过后分段重新打开。结果按资源 URL、索引、ID 检查完整性。

3. 修改提取逻辑用 [audit](../../scripts/gpui_parity_audit.py)，修订结论、优先级与工作流用 [report](../../scripts/gpui_parity_report.py)。无 --check 时再生 data/*.jsonl 和汇总页；不要手改派生数据。每个 ID 在所属表唯一。引用按 ID 查来源表；原生路径相对于仓库或 apps/gpui-viewer/src，官方组件路径相对于 ui/assets，语言键来自 Locales/{en,zh-CN}/strings2.xml。
4. 校验包括重复 ID、旧行遗漏、源码路径、证据、依赖、基本必填字段、状态以及生成差异。重跑后检查 Git 差异，核实已审核结论是否仍适用。校验不证明人工判断正确。

E0 为候选假设；E1 为静态线索或声明；E2 为实现路径；E3 为单侧实测或既有实测记录；E4 为双方同条件对照。UNKNOWN 未判，MISSING 为所列范围缺失，PARTIAL 为部分能力，DIFFERENT 为可定位差异，MATCH 要求双端 E4。轴状态缺证据保留 UNKNOWN。插件的主动限制另行标注，不自动视作应放开的功能。

命名检查器节点是候选，可能为按钮、装饰或运行时隐藏控件。语言条目可能是提示、遗留或平台限定命令。官方快捷键表是可配置函数目录，静态标题和源代码命中均不能代表已触发。XML 键来自 UI 工程组件样本，不代表全格式。公共 API 只收 CS_FairyEditor_*.lua，其他命名空间不计入。没有全量官方分母，禁止折算总体百分比。

## a742238 续查：保存、发布和改名

- 在 Windows 仓库根分别执行 `python scripts/gpui_parity_probe.py --save same`，将模式换为 split、all、locked 重跑。只在隔离副本中写盘。打开两个标签，延迟 0.8 秒修改首个文本对象，外部写入或锁定第二个文件后同回调调用保存。锁定模式使用 FileShare.Read。先记录结果再清除未保存标记退出。官方行依次为对象、脏标记、内存文本和 x、磁盘文本和 xy。一次早期单文档探针已完成采样但退出超时，清理未保存标记后新副本重跑通过。
- `python scripts/gpui_parity_save.py` 独立复制五份（含 delayed），原生 Workspace 调用 flush_tabs；Python 解析每一步 XML 快照并比较原始字节。原生行是场景、步骤、对象、脏标记、内存文本和 xy、磁盘文本和 xy。cancel 为未提交字段选择，非 GUI 点取消。合并后 retry 写盘，undo / redo 只改内存；reopen 从磁盘新建工作区。对照 [save.tsv](evidence/save.tsv)。另执行 `cargo test --offline --locked -p fgui-model --lib batch_preserves_late`。
- 仍按下节运行发布与验收脚本。当前基线额外要求两套 40 个 C# 文件正文（忽略首部生成注释、空行和行首尾空白）；Binder 注册按集合、重数和顺序核对。原生生成位置固定为本次输出 code/<包>，不自动同步外部路径。再用 `python scripts/gpui_parity_publish.py --rename` 新建一组，运行 `python scripts/gpui_parity_rename_check.py out/<本次目录>` 对照 [rename.json](evidence/rename.json)。两套采集不能混用；改名模式会改变官方最终目录。SDK 编译、运行与注册顺序未作等同判断。

## 75f2106 续查：发布和资源菜单

1. 在仓库根执行 `python scripts/gpui_parity_publish.py`。脚本在 out 下建立两个独立的 Unity UI 副本，共用相同的相对路径配置；只在官方副本安装探针。官方 PublishHandler 强制 genCode=true，先全量再仅定义，等待任务成功并在两次之间保留含时间戳的快照。GPUI 直接调用当前包发布和当前包定义，测试在两次调用间核对原图字节及修改时间。两边输出目录策略不同。
2. 用已装 Pillow 的 Python 单独运行 `python scripts/gpui_parity_publish_check.py out/<本次目录>`。它直接读取落盘定义、图集和 C#，将 publish.json 写入采样目录，与[固定证据](evidence/publish.json)比较。通过表示复现当前已审结果。C# 内容、编码漂移或其他变化均须复审；勿自动覆盖基线。PNG 压缩字节与解码通道分别计。MATCH 只给已验轴，发布结果不代替模型或运行时结论。
3. 执行 `python scripts/gpui_parity_probe.py --assets-menu` 和 `cargo test --offline --locked -p plugin-host official_assets_menu_lifecycle -- --nocapture`。双方读同一份 crates/plugin-host/src/parity_assets.lua，核对[事件顺序与参数](evidence/assets-menu.tsv)。官方通过 Invoke 派发，原生通过宿主 click 派发，未合成桌面输入。

## 固定回归样本：6.1.4 同步尺寸

[固定基线](evidence/size-baseline.jsonl) 锁定 404 个子项、725 个有差异的宽高值及 12 个 SIZE 编号。它与原始双端 TSV 一起保留，不随报告重建。重采请输出到独立目录，先对照基线，避免覆盖历史值。

- 自检：`python scripts/gpui_parity_regression.py --self-check` 核对首次记录、样本数、原始读值。
- 复验：`python scripts/gpui_parity_regression.py --native out/<本次采样目录>/native.tsv`。输入须来自同一 UI 工程版本，按 URL、子项 ID、宽高配对，并检查原来相等的轴是否出现新差异。
- JSON 的 resolved 表示该轴现已等于参考，unchanged 表示仍与旧值相同，still_different 表示已变化但仍不等于官方，new_difference 表示新出现的差异。返回码 0 表示本次尺寸全部相同，2 表示仍有旧差异，1 表示有新增差异、顺序变化或输入错误。仅检查这批直接子项的宽高和顺序。
