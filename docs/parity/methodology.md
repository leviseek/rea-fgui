# 采集与复验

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

## 固定回归样本：6.1.4 同步尺寸

[固定基线](evidence/size-baseline.jsonl) 锁定 404 个子项、725 个有差异的宽高值及 12 个 SIZE 编号。它与原始双端 TSV 一起保留，不随报告重建。重采请输出到独立目录，先对照基线，避免覆盖历史值。

- 自检：`python scripts/gpui_parity_regression.py --self-check` 核对首次记录、样本数、原始读值。
- 复验：`python scripts/gpui_parity_regression.py --native out/<本次采样目录>/native.tsv`。输入须来自同一 UI 工程版本，按 URL、子项 ID、宽高配对，并检查原来相等的轴是否出现新差异。
- JSON 的 resolved 表示该轴现已等于参考，unchanged 表示仍与旧值相同，still_different 表示已变化但仍不等于官方，new_difference 表示新出现的差异。返回码 0 表示本次尺寸全部相同，2 表示仍有旧差异，1 表示有新增差异、顺序变化或输入错误。仅检查这批直接子项的宽高和顺序。
