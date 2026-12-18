"""Join atomic observations and manual review notes. No network or third-party packages."""
from collections import Counter,defaultdict
from pathlib import Path
import csv,json,re

BASE=Path(__file__).resolve().parents[1]
OUT=BASE/'docs/parity'
SRC=BASE/'apps/gpui-viewer/src'

def read(p):return p.read_text(encoding='utf-8-sig')
def clean(s):return ' '.join(str(s).replace('|','／').splitlines())
def lines(rows):return '\n'.join(' | '.join(map(clean,r)).rstrip() for r in rows)
def table(headers,rows):return ' | '.join(headers)+'\n'+' | '.join(['---']*len(headers))+'\n'+lines(rows)+'\n'
def report(tables,check,assets):
    from gpui_parity_dimensions import dimensions
    files={}
    def page(name,body):files[name]=body.rstrip()+'\n'
    probe=OUT/'evidence/official.tsv'
    obs=list(csv.reader(read(probe).splitlines(),delimiter='\t',quoting=csv.QUOTE_NONE)) if probe.exists() else []
    if obs and (obs[-1]!=['PASS'] or obs[0]!=['version','6.1.4']):raise ValueError('review version/probe')
    menu={row[1]:row[2] for row in obs if row and row[0]=='menu'}
    hotkeys=[r for r in obs if r and r[0]=='hotkey']
    native={x['title']:x for x in tables['native-menu']}
    legacy={x['id']:x for x in tables['legacy']}
    if len(legacy)!=70 or not {'I06a','I07a'} <= legacy.keys():raise ValueError('review legacy index changes')
    groups=defaultdict(list)
    strings={r['key']:r for r in tables['strings']}
    refs={}
    for key,items in tables.items():
        for r in items:refs[r['id']]=key
    def source(path,token):
        file=BASE/path
        for n,line in enumerate(read(file).splitlines(),1):
            if token in line:return f'{path}:{n}'
        raise ValueError(f'cannot locate {token}: {path}')
    desk='apps/gpui-viewer/src/desktop'
    ws='apps/gpui-viewer/src/workspace'
    host='crates/plugin-host/src/'
    stage=source(desk+'/stage.rs','fn canvas_key(')
    actions=source(desk+'/official.rs','for (label, commands)')
    paste=source(ws+'/canvas.rs','pub fn paste(')
    props=source(ws+'.rs','fn property_for(')
    editable=source(ws+'.rs','pub fn editable(')
    lua=source(host+'editor.lua','local function document(')
    env=source(host+'lib.rs','fn submenu(')
    def add(row):
        if row['legacy_id'] not in legacy:raise ValueError(row)
        groups[row['legacy_id']].append(row['id'])
        tables['features'].append(row)
    def atom(key,old,title,entry,ref,steps,expected,actual,gap,code,status='UNKNOWN',priority='P1',oe='E1',ne='E2',test='',pre='已打开隔离工程副本'):
        if test.endswith('.py'):
            if not (BASE/'scripts'/test).is_file():raise ValueError(test)
        elif test.endswith('_window'):
            if 'fn '+test+'(' not in read(BASE/(desk+'/stage/window_tests.rs')):raise ValueError(test)
        elif test and test not in read(BASE/(ws+'/tests.rs')):raise ValueError(test)
        add(dict(id=key,legacy_id=old,module=legacy[old]['title'],feature=title,official_entry=entry,official_evidence=ref,prerequisites=pre,steps=steps,expected=expected,native_entry=legacy[old]['entry'],native_source=code,actual=actual,gap=gap,status=status,priority=priority,official_level=oe,native_level=ne,test_refs=test,acceptance=expected if oe in ('E3','E4') else steps+'；对照双方结果，补录官方实测后判定',dependencies=[]))
    # One action per localized command, with menu entries independent from shortcuts.
    cmdmap='''F01:34=新建工程 35=打开工程
F02:38=新建包 174=新建组件
F03:175 176 177 179 180
F04:178 240 381
F05:351=保存 352=全部保存
F06:107=撤销 108=重做
F07:13 14 15 353=关闭当前 428 475
F09:36 311 432 226
F10:37 42 89
F12:44=关于工作台 67 373 374 479
L01:360=搜索资源 417 478
L02:11 359 470
L04:20=导出标记 21=导出标记
L05:46=导入素材 181=导入素材
L06:17=重命名资源 194 245=移动资源 246=复制资源
L07:18=新建目录
L08:25=移入回收站
L09:27 29 334 335 416 418
L10:16 22 54 171 182
L11:39 320 321 339
C01:5 23
C02:356 357 358
C06:4=删除 6 7=上移 8=下移 9
C07:362 363
C08:1 2 3 104 105 336
C09:139 310 364 365 366 367 368 369 370 371 382 436
C10:471 472
C11:10 238 325
I02:372
A01:244
A04:19
P01:420 423
P03:183=多语言
P04:41=发布设置
P05:28=发布当前包 208=仅发布定义'''
    for line in cmdmap.splitlines():
        old,items=line.split(':')
        for pair in items.split():
            no,_,label=pair.partition('=');s=strings['text'+no];title=s['zh'] or s['en']
            candidate=native.get(label)
            known={'1':'Ctrl+X 剪切选区','2':'Ctrl+C 复制当前组件选区','3':'Ctrl+V 普通粘贴，可跨组件、跨包','104':'画布右键粘贴到视口中心','105':'Ctrl+Shift+V 原位粘贴，保留源坐标','5':'Ctrl+A 在当前层级全选','362':'Ctrl+G 成组','363':'Ctrl+Shift+G 解组'}
            actual=known.get(no,(candidate['menu']+' → '+label if candidate else f"{len(tables['native-menu'])} 个静态菜单标题中没有已审核的映射"))
            code=paste if no in ('104','105','3') else stage if no in known else actions
            gap='缺少指定位置参数，仍需核实官方锚点和选区规则' if no=='104' else '仅定位触发路径，需比对对象状态与副作用' if candidate or no in known else '需继续核对工具栏、快捷键、右键及禁用条件'
            atom('CMD-'+no,old,title,s['section']+' / '+s['key'],s['id'],'在 '+s['section']+' 分别从适用与不适用选区查找并执行「'+title+'」','记录可达位置、启用条件及执行结果（文案不能确认语义）',actual,gap,code,priority='P0' if old in ('F05','F07','L08') else 'P1')
    for i,r in enumerate(hotkeys):
        _,fid,key,desc,custom=r
        tables['hotkeys'].append(dict(id='KEY-'+fid,func=fid,key=key,description=desc,customized=custom,source='evidence/official.tsv',status='UNKNOWN'))
    # Only named inspector controls. Preserve decorations and auto-named rows for review.
    desktop_text=read(SRC/'desktop.rs')
    allowed_text=read(SRC/'workspace.rs').split('pub fn editable(')[-1]
    for r in tables['properties']:
        panel=Path(r['source']).stem
        r['candidate']=bool(r['name'] and not re.fullmatch(r'n\d+(?:_.*)?',r['name']) and r['kind'] not in ('group','image','graph'))
        if not r['candidate']:continue
        groups_by_panel={'Basic':'I01','Text':'I02','Input':'I02','Image':'I03','Graph':'I04','Loader3D':'A05','Loader':'I06','List':'I07','Tree':'I07','Gear':'I09','Relation':'I10','Group':'C07','Transition':'T01','Frame':'T01','MovieClip':'A01','Button':'V01','Label':'V01','Slider':'V01','Progress':'V01','Combo':'V01','Scroll':'I11','Com':'I11','Margin':'I11'}
        old=next((v for k,v in groups_by_panel.items() if panel.startswith(k)),'I01')
        k=r['name'];hint=r['tip'] or r['title'] or k
        r['legacy_hint']=old
        r['binding_hint']=k if re.fullmatch(r'[A-Za-z_]\w*',k) and ('"'+k+'"') in desktop_text else ''
        # Link every named candidate and retain its source node.
        native_key={'verticalAlign':'vAlign','x':'xy','y':'xy','width':'size','height':'size','scaleX':'scale','scaleY':'scale','pivotX':'pivot','pivotY':'pivot','skewX':'skew','skewY':'skew'}.get(k,k)
        text=allowed_text
        found='"'+native_key+'"' in text
        actual=('通用属性允许 '+native_key+'；需核对专用控件') if found else '通用 editable 未列同名键；专用面板待查'
        gap='核对默认值、联动条件与实际提交路径'
        if panel=='TextPropsPanel' and k in ('ubbEnabled','varsEnabled','strike','clearOnPublish','singleLine','autoSize'):
            gap='文本样式区未定位同名编辑入口；仅识别 XML 或运行时预览不足以通过'
        atom('FIELD-'+r['id'].split('-')[1],old,panel+' · '+k,panel+' / '+r['node'],r['id'],'打开 '+panel+' 适用对象，定位 '+r['kind']+'「'+hint+'」，改变一次并记录回显','核对字段 '+k+' 的真实含义及启用条件',actual,gap,editable,ne='E2' if found else 'E1')
    # Fine-grained manual cases have stable IDs independent of extraction order.
    font=next(r for r in tables['properties'] if r['source'].endswith('/TextPropsPanel.xml') and r['name']=='fontSize')
    fontcases=[('PRESET','打开字号下拉，逐项抄录并选末项','原位下拉含 8 至 96 的 21 个预设，当前窗口样本选 16，末项待验',source(desk+'/inline/special.rs','fn font_options(')),('RETURN','输入 19，按 Enter 后切换选区','验证结果以字段提交事件为准',source(desk+'/inline.rs','fn cell_key(')),('BLUR','输入 22，直接点另一图层','原位输入失焦行为需单独验证',source(desk+'.rs','fn leave(')),('ESC','把字号改成 28，按 Esc，重选并读回','原位输入 Esc 取消，字号用例待回放',source(desk+'/inline.rs','fn cell_key(')),('ZERO','输入 0 后提交','通用校验拒绝零',props),('NEG','输入 -3 后提交','u16 拒绝负数',props),('FRAC','输入 12.5 后提交','u16 拒绝小数',props),('LIMIT','输入 513 比较面板与 Lua 写入','属性面板正 u16；Lua 限制 1–512',ws+'/plugin.rs'),('MIX','多选字号 14 和 24 的文本，记录混合值','attribute_changes 有多选路径，显示待查',ws+'/attributes.rs'),('MULTI','多选两个文本并提交字号 18，检查两个对象','存在批量命令入口',ws+'/attributes.rs'),('GEAR','绑定 gearFontSize 后切换页面修改，检查另一页','页值与常规属性走不同入口',ws+'/controllers.rs'),('AUTO','自适应宽度文本字号翻倍，读取边界','需核对自动尺寸与命中框',desk+'.rs'),('UNDO','字号 14→18 后撤销一次再重做','模型可撤销，字段交互需复验',ws+'.rs'),('REOPEN','保存字号 18，官方重开并重新选择文本','仍缺该字段官方回读',ws+'/buffers.rs'),('PUBLISH','发布字号 18 的组件，在同一 SDK 读取字号','需对比定义与运行时', 'crates/fgui-publish/src/xmlpkg.rs')]
    for key,steps,actual,code in fontcases:
        atom('TXT-FONT-'+key,'I02',steps,'文本检查器 / 字号',font['id'],steps,'记录提交前后属性、画布与脏标记',actual,'控件存在；本条交互尚无双方同条件证据',code)
    for name,value in sorted(menu.items()):
        if name not in ('file','edit','view','tool','help','assets','resource'):continue
        supported='"'+name+'"' in read(BASE/(host+'lib.rs')).split('fn submenu(')[1].split('let table')[0]
        expected='返回子菜单' if value=='present' else '调用抛错' if value=='error' else '返回 nil'
        atom('MENU-'+name,'F13','GetSubMenu('+name+')','App.menu','evidence/official.tsv','调用 GetSubMenu 并记录返回或异常',expected,'返回子菜单' if supported else '未支持，抛错','检查同一 Lua 脚本的注册与回调','crates/plugin-host/src/lib.rs','DIFFERENT' if supported!=(value=='present') else 'UNKNOWN','P1','E3')
    for r in obs:
        if not r or r[0] not in ('doc','select'):continue
        if r[0]=='doc':
            atom('DOC-INIT','F13','首次打开的默认选区','OpenDocument','evidence/official.tsv','首次打开 TextPropsPanel 后读取 GetSelection().Count','Count='+r[-1],'Workspace::open 初始化 node=0；有首个直接子项时进入选区','初始焦点会影响依赖选区的批量插件',source(ws+'.rs','pub fn open(&mut self, index:'),'DIFFERENT' if r[-1]=='0' else 'UNKNOWN','P1','E3')
        elif len(r)>3 and r[2]=='1':
            atom('DOC-SELECT','F13','SelectObject 单选字号对象','Document','evidence/official.tsv','选择 fontSize，记录选区大小和首对象','1 个对象，ID '+r[3],'原生事务测试验证选区对象身份，未验证同一组件','复验选区滚动与打开组参数',lua,'PARTIAL','P1','E3','E3','lua_project_and_document_transaction')
    for owner in ['App','FProject','FPackage','FPackageItem','View.DocumentView','View.Document','FComponent','FObject','FController']:
        prefix={'App':'App','FProject':'project','FPackage':'p','FPackageItem':'info','View.DocumentView':'view','View.Document':'doc','FComponent':'root','FObject':'obj','FController':'c'}[owner]
        for r in tables['plugin-api']:
            if r['owner']!='CS.FairyEditor.'+owner:continue
            token='function '+prefix+':'+r['member']+'('
            if r['kind']=='method' and token in read(BASE/(host+'editor.lua')):
                r['native_hint']=source(host+'editor.lua',token)
            if owner=='App' and r['kind']=='field' and r['member'] not in ('project','docView','menu'):
                r['status']='MISSING';r['scope']='受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空'
    checks=[('DOC-ADDCTL','View.Document','AddController','传入官方 XML 数据对象','GPUI 仅接收控制器名称字符串','DIFFERENT'),('DOC-PASTE','View.Document','Paste','给定中心粘贴参数 true','断言拒绝 center；仅允许普通粘贴','DIFFERENT'),('DOC-SAVE','View.Document','Save','脚本请求保存活动文档','宿主要求人工保存，未暴露 Save','MISSING'),('DOC-CLOSE','View.DocumentView','CloseDocument','关闭指定文档','view 表未注册该方法','MISSING'),('DOC-SAVEALL','View.DocumentView','SaveAllDocuments','保存全部打开的文档','view 表未注册该方法','MISSING'),('DOC-MULTI','View.Document','SetSelection','设置对象集合','只提供 SelectObject','MISSING'),('DOC-UNSELECT','View.Document','UnselectAll','清空选区','doc 表未注册该方法','MISSING'),('DOC-MOVE','View.Document','MoveSelection','按偏移移动选区','只提供单对象 SetXY','MISSING'),('DOC-COPY','View.Document','CopySelection','复制当前文档的选区','依赖已有文档剪贴板；跨文档未验','PARTIAL'),('DOC-REMOVE','View.Document','RemoveObject','删除给定对象','转为单选后删除；引用保护需对照','PARTIAL'),('DOC-SWITCH','View.Document','SwitchPage','按索引切页','可切页，联动动作待对照','PARTIAL'),('DOC-OPEN','View.DocumentView','OpenDocument','按 URL 后台打开文档','仅组件资源，最多新开 16 个','PARTIAL'),('OBJ-SIZE','FObject','SetSize','传入 dontCheckLock=true','明确拒绝绕过锁定','DIFFERENT'),('OBJ-SET','FObject','SetProperty','更改任意属性名','白名单和类型校验，字段覆盖不完整','PARTIAL'),('OBJ-ADD','FComponent','AddChild','追加已有对象实例','只有从资源创建新对象的入口','MISSING'),('OBJ-INSERT','FComponent','AddChildAt','指定位置插入对象实例','root 表无该方法','MISSING'),('OBJ-PATH','FComponent','GetChildByPath','按嵌套路径查询','仅支持直接子项','MISSING'),('OBJ-DELETE','FComponent','RemoveChildren','删除指定范围','root 表无范围删除','MISSING'),('CTL-SWAP','FController','SwapPage','交换两个控制器页','控制器表无此方法','MISSING'),('CTL-ADD','FController','AddPageAt','指定位置插页','仅支持末尾新增','MISSING')]
    for key,owner,name,steps,actual,status in checks:
        api=next((r for r in tables['plugin-api'] if r['owner']=='CS.FairyEditor.'+owner and r['member']==name and r['kind']=='method'),None)
        if not api:raise ValueError((owner,name))
        api.update(status=status,review=key)
        atom(key,'F13',owner+':'+name,api['signature'],api['id'],steps,'按公开签名接受调用；返回与副作用另验',actual,'声明兼容性；不据此推断可视化入口',api.get('native_hint',lua),status,'P2')
    # Each row below is a distinct business checkpoint, not a claim about a menu label.
    for old,steps in WORK.items():
        info=legacy[old]
        for i,step in enumerate(steps.split('；'),1):
            atom('FLOW-'+old+'-'+str(i).zfill(2),old,step,'待定位 · '+info['title'],old,step,'记录官方结果并核对同一副本、相同前置状态下的差异',info['entry'],'旧表仅作检索线索，待双端复验',info['source']+':'+str(info['line']),priority='P0' if old in ('F05','F07','F08','L06','L08','P05','P06','P07') else 'P1',oe='E0',ne='E1')
    # Record actual shortcuts separately from command titles and do not assume dispatch.
    hotmap={
        '0002':('C08','Ctrl+C 调用 copy_selection','UNKNOWN'),
        '0003':('C08','Ctrl+V → paste，可跨组件、跨包','UNKNOWN'),
        '0004':('C08','Ctrl+X → cut → cut_selection','UNKNOWN'),
        '0005':('C01','画布按当前层级全选；名称框仅全选文字','UNKNOWN'),
        '0006':('C01','画布清空选区；名称框保留画布选择','UNKNOWN'),
        '0304':('C07','Ctrl+G 调用 group_selection','UNKNOWN'),
        '0305':('C07','Ctrl+Shift+G 调用 ungroup','UNKNOWN'),
        '0306':('C08','Ctrl+Shift+V → paste-in-place，跨组件保留坐标','UNKNOWN'),
        '0302':('C11','canvas_key 未见 F8 分支，需排查全局处理','UNKNOWN'),
        '0301':('C06','canvas_key 未见 F4 分支，需排查全局处理','UNKNOWN'),
        '0317':('T01','画布 Ctrl+D 复制副本，另核对时间轴焦点','UNKNOWN'),
        '0318':('T01','画布分发未见 Ctrl+K，另核对时间轴焦点','UNKNOWN'),
        '0319':('T01','画布分发未见 Ctrl+I，另核对时间轴焦点','UNKNOWN')}
    for h in tables['hotkeys']:
        if h['func'] not in hotmap:continue
        old,detail,status=hotmap[h['func']]
        h.update(native_hint=detail,status=status)
        atom('BIND-'+h['func'],old,h['key']+' '+h['description'],'HotkeyManager.functions #'+h['func'],'evidence/official.tsv','画布聚焦时按 '+h['key']+'，再在文本输入及时间轴焦点复测','官方登记为 '+h['description']+'；逐焦点实测派发仍待补',detail,'仅评价画布分发分支，不外推全局或实际落点',stage,status,'P1','E3')
    for row in tables['features']:
        if row['id']=='FLOW-T06-01':
            row.update(status='DIFFERENT',runtime_status='DIFFERENT',official_level='E3',native_level='E3',official_evidence='evidence/strict.md',native_source=source('crates/fgui-render/tests/nested_testview.rs','fn mixed_fps_strict_parity'),feature='混合帧率第二子实例逐帧坐标',steps='执行 evidence/strict.md 中的严格测试，检查两组第二列',actual='两组均为 20/22，其他列 22/22',expected='两组四列均 22/22',gap='四个采样点相差 1px；SDK 与 TestView 分开判定',acceptance='两组四列都满足 22/22，保留 SDK 独立回归',test_refs='mixed_fps_strict_parity')

        if row['id'].startswith('CMD-'):
            row['native_entry']=row['actual'] if '→' in row['actual'] or row['actual'].startswith('Ctrl') else '待逐入口定位'
        if row['id'].startswith(('DOC-','OBJ-','CTL-','MENU-')):row['native_entry']='Lua 插件回调；见 native_source'
        if row['id'].startswith('BIND-'):row['native_entry']='画布聚焦 → canvas_key'
        row['submodule']=row['id'].split('-')[0]
        row['object_type']=row['official_entry'].split(' / ')[0] if row['id'].startswith('FIELD-') else 'UNKNOWN'
        row['impact']={'P0':'先排除保存、发布或工程阻断风险','P1':'影响常用制作路径或结果','P2':'影响扩展兼容或效率'}[row['priority']]
        row['notes']='状态仅针对所列操作和证据范围'
    # Compare model observations only for this stock component, not general parity.
    if (OUT/'evidence/native.tsv').exists():
        native_obs=[line.split('\t') for line in read(OUT/'evidence/native.tsv').splitlines()]
        def rows(stream,kind):return [r for r in stream if r and r[0]==kind]
        nd,=rows(native_obs,'doc');od,=rows(obs,'doc')
        if nd[1]!=od[1] or nd[1]!='ui://2pshu6oiau3n2s':raise ValueError('different document')
        def normalized(items):
            return [float(x) if re.fullmatch(r'-?\d+(?:\.\d+)?',x) else x for x in items]
        def pair(key,feature,a,b):
            state='MATCH' if normalized(a)==normalized(b) else 'DIFFERENT'
            target=next((r for r in tables['features'] if r['id']==key),None)
            if target is None:
                atom(key,'F13',feature,'Builder/TextPropsPanel.xml','evidence/official.tsv','对同一 URL 比较 '+feature,'','','',lua)
                target=tables['features'][-1]
            target.update(expected=' / '.join(a),actual=' / '.join(b),status=state,model_status=state,official_level='E4',native_level='E4',official_version='6.1.4',native_evidence='evidence/native.tsv',native_source=source(ws+'/tests.rs','fn parity_text_props_probe('),test_refs='parity_text_props_probe',acceptance='同一资源双端查询值一致',gap='仅对比该样本的查询值；不推断其他状态',native_entry='插件 App.docView:OpenDocument')
        pair('DOC-INIT','首次同步读取选区',od[-1:],nd[-1:])
        pair('DOC-SELECT','选择字号对象',rows(obs,'select')[0][1:],rows(native_obs,'select')[0][1:])
        pair('PAIR-COUNT','子项数',od[3:4],nd[3:4])
        pair('PAIR-SIZE','设计尺寸',od[4:6],nd[4:6])
        pair('PAIR-DIRTY','初始脏标记',od[2:3],nd[2:3])
        left=rows(obs,'child');right=rows(native_obs,'child')
        if len(left)!=len(right) or len(left)!=int(od[3]):raise ValueError('child coverage changed')
        for k,title,start,end in [('ORDER','子项 ID 顺序',2,3),('NAME','子项名称',3,4),('XY','设计坐标',4,6),('WH','子项宽高',6,8)]:
            def values(ls):return [v for row in ls for v in row[start:end]]
            pair('PAIR-'+k,title,values(left),values(right))
        files['paired.md']='# TextPropsPanel 同资源模型回读\n\n[官方](evidence/official.tsv) · [GPUI](evidence/native.tsv)。nil 表示没有读到属性，不能推断实际绘制为零。\n\n'+table(['ID','名称','官方 x,y,w,h','原生 x,y,w,h','几何值'],[(a[2],a[3],','.join(a[4:]),','.join(b[4:]),'相同' if normalized(a[4:])==normalized(b[4:]) else '差异') for a,b in zip(left,right)])
    classes={'FProject':'project','FPackage':'p','FPackageItem':'info','View.DocumentView':'view','View.Document':'doc','FComponent':'root','FObject':'obj','FController':'c'}
    facade=read(BASE/(host+'editor.lua'))
    for r in tables['plugin-api']:
        owner=r['owner'].removeprefix('CS.FairyEditor.')
        if owner not in classes or r['kind']!='method' or r.get('review') or ':' not in r['signature']:continue
        token='function '+classes[owner]+':'+r['member']+'('
        if token in facade or re.search(r'\b'+re.escape(r['member'])+r'\s*=\s*function',facade):continue
        r.update(status='MISSING',scope='对应 Lua 表未注册该实例方法；不代表同等原生功能缺失',native_source=host+'editor.lua')
    for f in tables['features']:
        if f['status']=='MATCH' and not (OUT/f.get('native_evidence','')).is_file():raise ValueError(f['id'])
        if f['id'].startswith('PAIR-'):f.update(submodule='模型回读',object_type='TextPropsPanel',impact='插件读取对象位置和大小',notes='仅本样本')
    def sweep(side):
        documents={}
        for line in read(OUT/f'evidence/sweep-{side}.tsv').splitlines():
            row=line.split('\t')
            if row[0]=='doc':
                if row[1] in documents or len(row)!=7:raise ValueError(row)
                documents[row[1]]=(row,[])
            elif row[0]=='child':
                children=documents[row[1]][1]
                if len(row)!=8 or int(row[2])!=len(children):raise ValueError(row)
                children.append(row)
            elif row not in (['version','6.1.4'],['PASS']):raise ValueError(row)
        for url,(doc,rows) in documents.items():
            if int(doc[2])!=len(rows):raise ValueError('truncated '+url)
        return documents
    official=sweep('official');gpui=sweep('native')
    current=sweep('xy')
    if current.keys()!=official.keys():raise ValueError('coordinate sweep document mismatch')
    for url,(_,expected) in official.items():
        observed=current[url][1]
        if len(observed)!=len(expected) or any(
                left[2:4]!=right[2:4] or 'nil' in right[4:] or
                list(map(float,left[4:]))!=list(map(float,right[4:]))
                for left,right in zip(expected,observed)):
            raise ValueError('review child positions and sizes: '+url)
    opened=sweep('open')
    if opened.keys()!=official.keys():raise ValueError('opening sweep document mismatch')
    for url,(expected,children) in official.items():
        observed,rows=opened[url]
        if (expected[2]!=observed[2] or expected[5:]!=observed[5:] or
                list(map(float,expected[3:5]))!=list(map(float,observed[3:5])) or
                any(a[2:4]!=b[2:4] or list(map(float,a[4:]))!=list(map(float,b[4:]))
                    for a,b in zip(children,rows))):
            raise ValueError('review initial selection, dirty flag or geometry: '+url)
    resources={'ui://'+r['uid']:r for r in tables['windows']}
    if not official.keys()==gpui.keys()==resources.keys():raise ValueError('resource set mismatch')
    totals=Counter(); summary=[]
    def nums(values):return [float(v) if v!='nil' else None for v in values]
    for url in sorted(resources,key=lambda u:resources[u]['source']):
        item=resources[url];name=item['source'];od,oset=official[url];nd,nset=gpui[url]
        equal_order=[r[3] for r in oset]==[r[3] for r in nset]
        stats=Counter(children=len(oset),selection=int(od[5]!=nd[5]),dirty=int(od[6]!=nd[6]),root=int(nums(od[3:5])!=nums(nd[3:5])),order=int(not equal_order))
        if equal_order:
            for left,right in zip(oset,nset):
                a,b=nums(left[4:]),nums(right[4:])
                stats['compared']+=1
                stats['xy']+=int(a[:2]!=b[:2]);stats['wh']+=int(a[2:]!=b[2:]);stats['nil']+=int(None in b[2:])
                if a!=b:
                    tables['geometry'].append(dict(id='GEO-'+item['uid']+'-'+left[3],source=name,url=url,node=left[3],official=left[4:],native=right[4:]))
        totals.update(stats)
        summary.append((name,len(oset),len(nset),od[5]+'/'+nd[5],stats['xy'] if equal_order else '待配对',stats['wh'] if equal_order else '待配对',stats['nil'] if equal_order else '待配对'))
    for key,title in [('selection','首次同步选区数量'),('dirty','初始脏标记'),('root','根组件宽高'),('order','子对象 ID 顺序'),('xy','子对象坐标'),('wh','子对象宽高')]:
        count=totals['compared'] if key in ('xy','wh') else len(resources)
        state='DIFFERENT' if totals[key] else 'MATCH'
        atom('SWEEP-'+key.upper(),'F13',title,'Builder / Basic / Test','evidence/sweep-official.tsv','运行 gpui_parity_sweep.py，按 URL 和子对象顺序比较 '+title,'同样本应逐值相同',f'{count} 项中的 {totals[key]} 项不同','仅指同步模型读取，见 sweep.md',source(ws+'/tests.rs','fn parity_component_sweep('),state,'P1','E4','E4','parity_component_sweep')
        tables['features'][-1].update(native_evidence='evidence/sweep-native.tsv',model_status=state,submodule='跨组件模型查询',object_type='Component',impact='插件读取和布局',notes='样本按资源登记枚举')
        unit='个直接子项' if key in ('xy','wh') else '个文档'
        tables['features'][-1].update(status='MATCH',model_status='MATCH',native_evidence='evidence/sweep-open.tsv',
            actual=f'本轮 {count} {unit}逐项一致，历史基线 {totals[key]} 项不同',
            gap='限本批首次打开后同步回读，见 sweep.md；不外推交互编辑、重开或像素')
    files['inherited-size.md']=dimensions(assets,tables,official,gpui,table)
    from gpui_parity_stable_sizes import verify_samples
    stable_ref='evidence/stable-sizes.tsv'
    explicit={(row['url'],row['node']):row for row in tables['explicit-size']}
    stable=verify_samples(read(OUT/stable_ref).splitlines(),explicit)
    if (len(explicit)!=125 or len({url for url,node in explicit})!=59 or
            any(values != [list(explicit[key]['official'])] * 3 for key, values in stable.items())):
        raise ValueError('review delayed explicit-size measurements')
    content_cases={
        ("Builder/dialogs/DownloadDialog.xml", "n9"),
        ("Builder/dialogs/MultiImageEditDialog.xml", "n39"),
        ("Builder/RecentItem.xml", "n0_et85"),
        ("Builder/inspectors/RelationLabel.xml", "n12_gj1q"),
        ("Builder/inspectors/RelationLabel.xml", "n14_gj1q"),
        ("Builder/inspectors/RelationLabel.xml", "n15_erjf")
    }
    content_keys={key for key,row in explicit.items() if (row['source'],key[1]) in content_cases}
    content=verify_samples(read(OUT/'evidence/size-content.tsv').splitlines(),content_keys)
    content_rows=[]
    for key,values in content.items():
        before=stable[key][0]
        after=values[0]
        if values!=[after]*3 or before==after:
            raise ValueError('review content-dependent size '+str(key))
        content_rows.append((explicit[key]['source'],key[1],f'{before[0]:g}×{before[1]:g}',f'{after[0]:g}×{after[1]:g}'))
    if len(content_rows)!=6:raise ValueError('incomplete content comparison')
    from gpui_parity_regression import baseline, evaluate, read_sweep
    current_size='evidence/sweep-inherited.tsv'
    measured=evaluate(baseline(),read_sweep(OUT/current_size))
    text_size='evidence/sweep-text.tsv'
    text_result=evaluate(baseline(),read_sweep(OUT/text_size))
    if (text_result['reordered'] or text_result['counts']!={'resolved':662,'unchanged':63} or
        text_result['cases']['SIZE-EXPLICIT-TEXT-WIDTH']!={'resolved':46,'unchanged':1} or
        text_result['cases']['SIZE-EXPLICIT-TEXT-HEIGHT']!={'resolved':58}):
        raise ValueError('review plain text measurement')
    if measured['reordered'] or measured['counts']!={'resolved':558,'unchanged':167}:
        raise ValueError('review size recapture')
    relation_size='evidence/sweep-relations.tsv'
    relation_result=evaluate(baseline(),read_sweep(OUT/relation_size))
    if (relation_result['reordered'] or relation_result['counts']!={'resolved':724,'unchanged':1} or
        relation_result['cases']['SIZE-EXPLICIT-TEXT-WIDTH']!={'resolved':46,'unchanged':1}):
        raise ValueError('review button title, relation and rich text size measurements')
    page_size='evidence/sweep-pages.tsv'
    page_result=evaluate(baseline(),read_sweep(OUT/page_size))
    if page_result['reordered'] or page_result['counts']!={'resolved':725}:
        raise ValueError('review controller page dimensions')
    opening=read(OUT/'evidence/controller-pages.tsv').splitlines()
    if (opening[0]!='version\t6.1.4' or opening[-1]!='PASS' or
            'label\tui://2pshu6oitvg7u72\tn30\t在动效列表界面双击动效进入编辑模式\t208.0\t19.0' not in opening):
        raise ValueError('review initial gearText capture')
    pages=[line.split('\t') for line in opening[1:-1] if line.startswith('page\t')]
    if (len(opening)!=217 or len(pages)!=214 or len({row[1] for row in pages})!=148 or
            len({(row[1],row[2]) for row in pages})!=214 or
            any(len(row)!=8 or row[4]!='0' or row[5]!=row[7] for row in pages) or
            sum(row[5]!=row[6] for row in pages)!=22):
        raise ValueError('review opening page selection')
    # Keep per-kind regression cases independent of the aggregate sweep: the
    # reference source for a registered SVG need not be its SVG viewport.
    size_cases=[
        ('COMPONENT','组件省略尺寸','inherited-size','component','.xml','源组件根 size'),
        ('PNG','位图省略尺寸','inherited-size','image','.png','PNG 像素宽高'),
        ('SVG','矢量图省略尺寸','inherited-size','image','.svg','package.xml 登记宽高'),
        ('EXPLICIT-COMPONENT','显式尺寸组件','explicit-size','component','','组件实例 XML'),
        ('EXPLICIT-TEXT','显式尺寸普通文本','explicit-size','text','','文本 XML'),
        ('EXPLICIT-RICH','显式尺寸富文本','explicit-size','richtext','','富文本 XML'),
        ('EXPLICIT-GRAPH','显式尺寸图形','explicit-size','graph','','图形 XML')]
    breakdown=[]
    for suffix,title,dataset,tag,ext,ref in size_cases:
        group=[r for r in tables[dataset] if r['kind']==tag and (not ext or r['target'].lower().endswith(ext))]
        if not group:continue
        inherited=dataset=='inherited-size'
        for axis,key in enumerate(('WIDTH','HEIGHT')):
            label=('宽度','高度')[axis]
            mismatches=[r for r in group if r['official'][axis]!=r['native'][axis]]
            # The explicit subset was selected by a width OR height difference.
            # A clean axis there is informational, never an independent MATCH.
            if not mismatches:
                breakdown.append((title,label,len(group),0,'—','仅指本批子集'))
                continue
            ident='SIZE-'+suffix+'-'+key
            ref_key='package_size' if ext=='.svg' else 'source_size' if inherited else 'xml_size'
            side='official' if inherited else 'native'
            agrees=sum(bool(r[ref_key]) and r[side][axis]==r[ref_key][axis] for r in mismatches)
            absent=sum(r['native'][axis] is None for r in mismatches)
            outcome=f'{len(mismatches)} 个{label}差异，原生 nil {absent} 个；'+('官方' if inherited else '原生')+f'与{ref}相等 {agrees} 个'
            sample=mismatches[0]
            for r in mismatches:r.setdefault('features',[]).append(ident)
            step='打开相同 URL，按直接子项 ID 配对，立即读取 '+key.lower()+'；复采时按原 ID 逐条核对，不能仅筛选仍有差异的对象'
            expected='本批每个子项的'+label+'等于官方同步值；保存前核对 XML 未因查询改写'
            atom(ident,'F13',title+'：'+label,'App.docView / 直接子项 '+key.lower(),'evidence/sweep-official.tsv',step,expected,outcome,'见 inherited-size.md；仅同步查询，稳定帧、保存和渲染分开复验',source(ws+'/tests.rs','fn parity_component_sweep('),'DIFFERENT','P1','E4','E4','parity_component_sweep')
            tables['features'][-1].update(native_evidence='evidence/sweep-native.tsv',model_status='DIFFERENT',object_type=tag,submodule='尺寸查询',notes='SWEEP-WH 子项，样本可交叠；不计作新增差异对象',impact='脚本测量与布局',sample_index='data/'+dataset+'.jsonl',sample_id=sample['id'])
            if inherited:
                if measured['cases'][ident] != {'resolved':len(mismatches)}:
                    raise ValueError('review '+ident)
                outcome=f'原 {len(mismatches)} 个差异轴全部与官方同步读值一致'
                tables['features'][-1].update(native_evidence=current_size,status='MATCH',model_status='MATCH',
                    actual=outcome,gap='只验同步查询；未验稳定帧和渲染',native_source=source(ws+'/plugin.rs','fn inherited_size('))
            elif tag=='text':
                outcome=f'原 {len(mismatches)} 个{label}差异全部与官方同步读值一致'
                tables['features'][-1].update(native_evidence=page_size,native_source=source(ws+'/plugin.rs','fn effective_text'),
                    status='MATCH',model_status='MATCH',actual=outcome,
                    test_refs='parity_component_sweep; plugin_plain_label_auto_size_is_read_only; plugin_opening_page_and_gear_text_follow_preview',
                    gap='限本批首次打开的普通文本尺寸读回，不外推运行时或像素渲染',
                    notes='TimelineView.n30 读取 status 首个页面，见 evidence/controller-pages.tsv')
            else:
                if relation_result['cases'][ident]!={'resolved':len(mismatches)}:
                    raise ValueError('review '+ident)
                outcome=f'原 {len(mismatches)} 个{label}差异全部与官方同步读值一致'
                tables['features'][-1].update(status='MATCH',model_status='MATCH',native_evidence=relation_size,
                    native_source=source(ws+'/plugin.rs','fn read_size('),actual=outcome,
                    gap='限本批同步回读；不外推多级关联、复杂富文本或渲染',
                    notes='按 URL 和子项 ID 比对本轮回读，含原已一致的轴，未回写 XML')
            breakdown.append((title,label,len(group),0,ident,outcome))
    files['size-cases.md']='# 分类型复验宽高\n\n[逐项来源](inherited-size.md) · [原生基线](evidence/sweep-native.tsv) · [继承修复后](evidence/sweep-inherited.tsv) · [官方记录](evidence/sweep-official.tsv)\n\n[普通文本测量后](evidence/sweep-text.tsv) 解决 662 个差异轴；[按钮和关联复测](evidence/sweep-relations.tsv) 覆盖 288 个文档、2687 个子项，历史 725 个差异轴已解决 724 个，当时仅 TimelineView.n30 宽度不同。[控制器首次打开复测](evidence/controller-pages.tsv) 后，[原生全量回读](evidence/sweep-pages.tsv) 的 725 个历史差异轴全部解决，无新增差异或重排。\n\n[6.1.4 延迟复测](evidence/stable-sizes.tsv)：59 个文档的 125 个显式尺寸对象在打开时、约 100 ms、约 300 ms 回读全部一致，均复现原始差异。\n\n下表细分 SWEEP-WH，宽高可同时出错。显式尺寸仅取至少一维不同的基线对象。0 不表示该类型全工程通过。复验时用本次数据中的 URL 和子项 ID 作为固定输入，比较同一时点的 width、height。对象清单见 [省略尺寸](data/inherited-size.jsonl) 和 [显式尺寸](data/explicit-size.jsonl) 的 features 字段。\n\n'+table(['类型','轴','样本数','差异数','调查 ID','取值关系'],breakdown)
    files['size-cases.md']+='\n## 内容变化对照\n\n[只改文本或标题为 A](evidence/size-content.tsv)，XML 尺寸不变。RelationLabel 只修改 n12_gj1q，另两项通过 width-width 关联跟随。结果为官方读值，不等于原生已对齐。\n\n'+table(['文档','子项','原内容','改后'],content_rows)
    categories=Counter();affected=Counter();aggregates=defaultdict(Counter)
    nodes={(r['uid'],r['node']):r for r in tables['nodes']}
    roots=[]
    for url,(od,children) in official.items():
        nd,nchildren=gpui[url]
        item=resources[url]
        if nums(od[3:5])!=nums(nd[3:5]):roots.append((item['source'],item['size'],','.join(od[3:5]),','.join(nd[3:5])))
        if [r[3] for r in children]!=[r[3] for r in nchildren]:continue
        for left,right in zip(children,nchildren):
            n=nodes[(item['uid'],left[3])]
            agg=aggregates[n['tag']]
            agg['all']+=1
            a,b=nums(left[4:]),nums(right[4:])
            if a[:2]!=b[:2]:agg['xy']+=1
            if a[2:]!=b[2:]:
                agg['wh']+=1
                if None in b[2:]:agg['nil']+=1
                if n['size'] is None:agg['omitted']+=1
    for r in tables['geometry']:
        n=nodes[(r['url'][5:],r['node'])]
        a,b=nums(r['official']),nums(r['native'])
        if a[2:]==b[2:]:category='仅坐标'
        elif None in b[2:]:category='原生未返回宽高 / '+('省略 size' if n['size'] is None else '有 size')
        else:category='两侧均有宽高但数值不同 / '+('省略 size' if n['size'] is None else '有 size')
        categories[category]+=1
        affected[r['source']]+=1
        r.update(category=category,tag=n['tag'],kind=n['kind'],name=n['name'],xml_size=n['size'],xml_xy=n['xy'],auto_size=n['auto_size'],relations=n['relations'],gears=n['gears'])
    files['geometry.md']='# 尺寸和坐标的差异样本\n\n按源组件标签分组。统计的是同步 API 回读，坐标和宽高差异可重叠。省略 size 与 nil 之间的关联不等于根因已确认。\n\n'+table(['标签','配对总数','坐标差异','宽高差异','宽高差异中省略 size','原生缺宽高'],[(tag,v['all'],v['xy'],v['wh'],v['omitted'],v['nil']) for tag,v in sorted(aggregates.items(),key=lambda x:-x[1]['wh'])])+'\n## 根组件尺寸差异\n\n'+table(['组件','源 XML','官方','原生'],roots)+'\n## 按子项分类（互斥）\n\n'+table(['分类','数量'],categories.most_common())+f'\n共涉及 {len(affected)} 个组件。优先复验以下组件，并记录首帧、稳定后、保存重开三个时点。\n\n'+table(['组件','差异子项'],affected.most_common(12))+'\n## 全部差异\n\n'+table(['组件','ID','类型','名称','XML size','官方 x,y,w,h','原生 x,y,w,h'],[(x['source'],x['node'],x['tag'],x['name'],x['xml_size'] or '省略',','.join(x['official']),','.join(x['native'])) for x in tables['geometry']])
    files['sweep.md']=f'''# 官方 UI 工程双端逐组件回读

**当前复测**：[原生首次打开记录](evidence/sweep-open.tsv) 与 [官方](evidence/sweep-official.tsv) 逐文档比对，288 个文档的根尺寸、选区数量和脏标记一致；2687 个直接子项的顺序、坐标、宽高一致。首次打开时选区均为空。FramePropsPanel 的根高度跟随 n73 的底部扩展关联从 164 变为 65。

[前轮坐标复测](evidence/sweep-xy.tsv)：原有 15 个坐标差异包括受控组及 8 个成员的纵向位移、6 个按钮关联对象的横向位移。详见[尺寸复验](size-cases.md)。

## 首次采集的历史基线

{len(resources)} 个文档，官方 {totals['children']} 个直接子项，按 ID 顺序成功配对 {totals['compared']} 个。初始选区数量差异 {totals['selection']} 个文档；脏标记差异 {totals['dirty']}；根尺寸差异 {totals['root']}；子项顺序或数量差异 {totals['order']}。直接子项坐标差异 {totals['xy']}，宽高差异 {totals['wh']}，其中原生宽高含 nil 的子项 {totals['nil']}。数值按精确相等比较，未施加像素容差。只测打开后同步 API 返回，不推断画布、点击或重开表现。

[尺寸差异分类](geometry.md) · [逐项差异](data/geometry.jsonl) · [官方证据](evidence/sweep-official.tsv) · [原生证据](evidence/sweep-native.tsv)。原生按 50 项分段，控制台上限 64 条。对比前逐文档校验行数和索引。

'''+table(['组件','官方子数','原生子数','选区 官/原生','坐标差异','尺寸差异','原生缺宽高'],summary)
    # Attach native evidence only to the phase actually exercised by each regression.
    checks_by_step={
        'FLOW-I09-01':('p0_percent_page_drag_preserves_sibling_and_disk','原生回归切到第二页，拖动至 (110,70)，撤销重做、保存并核查 XML；官方同手势待验'),
        'FLOW-I08-02':('controller_middle_page_keeps_links_and_rejects_dangling_references','原生有中间页引用保护回归；需核对官方拒绝或自动修复策略'),
        'FLOW-I10-03':('relation_change_percent_remove_and_protect','原生有关联保护回归，需核对官方引用清理策略'),
        'FLOW-C04-01':('resize_handles_keep_the_opposite_edge_and_limit_crossing','现有回归覆盖通常手柄越界，不能证明旋转 30° 的同手势结果'),
        'FLOW-T04-03':('native_path_save_reopen_reedit_and_clear','路径清除有原生回归，撤销和官方重开仍需配对'),
        'FLOW-P02-02':('branch_review_uses_ids_rechecks_both_files_and_undoes_as_one','原生分支回归复核两端文件，正式工程合并待验'),
        'FLOW-I07-03':('controller_actions_and_list_fields_roundtrip','有列表字段回归，默认项替换时覆盖值待查'),
        'FLOW-C03-01':('marquee_layout_keyboard_and_clipboard_round_trip','原生画布方向键非 Shift 步长为 1，撤销与焦点待核对'),
        'FLOW-C03-02':('marquee_layout_keyboard_and_clipboard_round_trip','原生画布 Shift 步长为 10，官方步长待核对')}
    for row in tables['features']:
        key=row['id']
        if key in checks_by_step:
            test,actual=checks_by_step[key]
            row.update(native_source=source(ws+'/tests.rs','fn '+test+'('),actual=actual,native_level='E2',test_refs=test,gap='原生相邻行为有证据，需按该步骤单独对照')
        if key=='CMD-352':
            row.update(native_source=source(desk+'/drafts.rs','fn save_tabs('),actual='逐标签 check_disk 并验证草稿，再依次应用属性，最后 flush_tabs；需双端验证第二标签冲突时的结果',native_level='E2')
        if key=='TXT-FONT-MULTI':
            row.update(native_source=source(ws+'/attributes.rs','fn attribute_changes('),actual='多选白名单含 fontSize，锁定和无 ID 对象会拒绝整组提交；相同值跳过',native_level='E2')
    info=next((r for r in tables['properties'] if 'a#' in r['tip'] and '自动添加数字序列' in r['tip']),None)
    if info:
        serial='evidence/serial-official.tsv'
        rows=read(OUT/serial).splitlines()
        if (len(rows)!=8 or rows[0]!='version\t6.1.4' or rows[-1]!='PASS' or
                rows[2]!='after1\tn3,n1,n2\ta1\ta2\ta0\ttrue' or
                rows[6]!='saved\tn2,n1,n3\titem_1\titem_0\titem_2\tfalse'):
            raise ValueError('review inspector serial naming')
        native_serial='evidence/serial-native.tsv'
        expected_serial=['serial\t3,1,2\ta#\t'+'\t'.join(rows[2].split('\t')[2:5]),
                         'serial\t2,1,3\titem_#\t'+'\t'.join(rows[6].split('\t')[2:5])]
        if read(OUT/native_serial).splitlines()!=expected_serial:
            raise ValueError('review native serial assignment')
        atom('BASIC-RENAME-SERIAL','I01','多选名称 # 自动编号','BasicPropsPanel / '+info['node'],serial,'选择第 3、1、2 层，名称栏提交 a#，按对象核对名称','按选择顺序从 0 编号，按图层读为 a1、a2、a0','原生检查器按选择顺序编号；整组撤销、重做和保存通过','限单个 # 和未锁定的直接子对象；官方通过名称控件 onChanged 提交',source(ws+'/batch_rename.rs','pub fn rename_serial('),'MATCH','P1','E4','E4','serial_name_window')
        tables['features'][-1].update(official_version='6.1.4',official_evidence=serial,native_evidence=native_serial,model_status='MATCH',test_refs='serial_name_window',submodule='多选命名',object_type='直接子对象',impact='批量建立连续名称',native_entry='检查器 → 多选 → 名称',notes='官方固定图层与位置，变更选择顺序后复测 item_# 并检查 XML。Shift+F2 仍支持图层和空间排序。')
    # Pair the official function registry and the localized command catalogue by
    # explicit semantics. No inference about shortcut dispatch from label matches.
    key_to_command={
        '0002':2,'0003':3,'0004':1,'0005':5,'0006':23,'0007':107,'0008':108,
        '0101':174,'0102':175,'0103':176,'0104':177,'0105':178,'0106':179,
        '0107':180,'0108':240,'0109':244,'0110':19,'0111':181,'0112':351,
        '0113':352,'0114':353,'0115':354,'0116':38,'0118':41,'0119':37,
        '0120':182,'0121':355,'0122':28,'0123':208,'0124':356,'0125':357,
        '0126':358,'0127':14,'0128':15,'0129':471,'0130':472,'0132':475,'0133':478,
        '0201':17,'0202':18,'0203':20,'0204':21,'0205':192,'0206':24,'0207':359,
        '0208':11,'0209':470,'0301':361,'0302':238,'0303':10,'0304':362,
        '0305':363,'0306':105,'0308':364,'0309':365,'0310':366,'0311':367,
        '0312':368,'0313':369,'0314':370,'0315':371,'0316':310,'0320':436,'0321':139}
    extra_commands={354:'F07',355:'V01',192:'L10',24:'L10',361:'C06'}
    cmdindex={r['id']:r for r in tables['features']}
    for h in tables['hotkeys']:
        num=key_to_command.get(h['func'])
        if num is None:continue
        label=strings['text'+str(num)]
        item='CMD-'+str(num)
        if item not in cmdindex:
            atom(item,extra_commands[num],label['zh'] or label['en'],label['section']+' / '+label['key'],label['id'],'在对应焦点执行 '+h['description'],'记录官方选项、状态及副作用','待查原生独立触发路径','快捷键管理器确认功能登记；需实际操作',actions,oe='E1',ne='E0')
            cmdindex[item]=tables['features'][-1]
            cmdindex[item].update(submodule='CMD',object_type='UNKNOWN',official_version='UNKNOWN',impact='日常编辑入口',notes='取证时区分功能登记和实际派发')
        h['command_id']=item
        cmdindex[item].update(registered_function=h['func'],registered_key=h['key'],registration_source='evidence/official.tsv')
    for record in tables['features']:
        if not record.get('id','').startswith('FIELD-'):continue
        # The component path is authoritative; token matches are navigational hints only.
        record['object_type']=record['feature'].split(' · ')[0]
    native_files=['desktop.rs','desktop/official.rs','desktop/docks.rs','desktop/inline.rs','desktop/inline/special.rs','desktop/inline/effects.rs','desktop/inline/instance.rs','desktop/resource_picker.rs','workspace.rs','workspace/attributes.rs','workspace/controllers.rs','workspace/lists.rs','workspace/plugin.rs']
    occurrences=defaultdict(list)
    for path in native_files:
        symbol=''
        for n,line in enumerate(read(SRC/path).splitlines(),1):
            name=re.search(r'\bfn (\w+)',line)
            if name:symbol=name[1]
            for token in set(re.findall(r'"([a-zA-Z_]\w*)"',line)):
                occurrences[token].append((path,n,symbol))
    aliases={'verticalAlign':'vAlign','x':'xy','y':'xy','width':'size','height':'size','scaleX':'scale','scaleY':'scale','pivotX':'pivot','pivotY':'pivot','skewX':'skew','skewY':'skew','btnAlignCenter':'align','btnAlignRight':'align','btnAlignMiddle':'vAlign','btnAlignBottom':'vAlign'}
    for f in tables['properties']:
        if not f.get('candidate'):continue
        k=aliases.get(f['name'],f['name']);hits=occurrences[k]
        f['lookup_key']=k
        f['lookup']={}
        for path,n,fn in hits:
            f['lookup'].setdefault(path,f'{fn}:{n}')
        f['lookup_scope']=f'索引中限定的 {len(native_files)} 个源文件，不证明可达性'
    for h in tables['hotkeys']:
        if h.get('command_id') and h['command_id'] not in cmdindex:raise ValueError(h)
    # Audit canvas dispatch separately from global actions. The official registry
    # provides a binding, not proof of execution in any particular focus context.
    canvas_text=read(SRC/'desktop/stage.rs').split('fn canvas_key(',1)[1].split('fn start_rotation(',1)[0]
    for key,shift,action in [('v',False,'paste'),('v',True,'paste-in-place'),('x',False,'cut'),('c',False,'copy'),
                             ('d',False,'duplicate'),('a',False,'all'),('g',False,'group'),('g',True,'ungroup')]:
        token=f'(true, {str(shift).lower()}, "{key}") => Some("{action}")'
        if token not in canvas_text:raise ValueError('recheck canvas focus: '+token)
    if 'self.editing.is_some()' not in canvas_text:raise ValueError('review canvas editing guard')
    focus_notes={
        '0002':'画布 Ctrl+C → copy_selection；和输入框复制分开复验',
        '0003':'画布 Ctrl+V → paste；保存前复核副本坐标、组和关联',
        '0004':'画布 Ctrl+X → cut；核对输入焦点下是否只剪切文本',
        '0005':'原生已验画布和名称框；官方按键分发待核实',
        '0006':'原生已验画布取消全选；官方按键分发待核实',
        '0007':'分别在输入框有未提交文本、画布和时间轴测试撤销对象',
        '0008':'分别在输入框和文档历史可重做时测试目标栈',
        '0101':'确认新建组件的目标包、默认目录及模板',
        '0111':'打开文件选择器后取消，检查资源树与工程状态',
        '0112':'当前标签有草稿、另一标签有冲突时只保存当前',
        '0114':'有未提交输入时关闭当前标签，检查取消路径',
        '0115':'已有三个标签且最近访问顺序不同于排列顺序，核对目标文档',
        '0121':'焦点分别落在画布与动效面板，检查测试入口和返回状态',
        '0122':'在隔离副本中核对目标包、输出目录与覆盖提示',
        '0123':'记录图集哈希，检查仅定义发布是否改写图集',
        '0124':'分别用主键盘等号和数字键盘加号，检查缩放中心',
        '0125':'焦点分别落在画布和数字输入，检查缩放与文本输入',
        '0126':'核对 100% 与适合画布是否被错误合并',
        '0129':'保留原始键字符；切换输入法后确认物理键映射及网格状态',
        '0133':'资源库、画布分别按键，确认搜索域和焦点恢复',
        '0201':'资源列表与图层树分别按 F2，核对被重命名对象',
        '0301':'加载设计图后核对前景、背景切换及重开状态',
        '0302':'多选含控制器对象后转换为组件，核查引用 ID 和撤销',
        '0304':'画布 Ctrl+G → group_selection；验证锁定或已分组成员',
        '0305':'画布 Ctrl+Shift+G → ungroup；验证还原成员和选区',
        '0306':'画布 Ctrl+Shift+V 原位粘贴；官方落点、输入和时间轴焦点待验',
        '0317':'时间轴焦点与画布焦点各执行一次，核对删除的是帧还是对象',
        '0318':'普通帧与已有关键帧各测试一次转换',
        '0319':'选中多轨插入帧，核对后续关键帧的时间偏移'}
    focus=[]
    for h in tables['hotkeys']:
        if not h['key']:continue
        fid=h['func']
        hint=focus_notes.get(fid,'需为新增按键登记焦点与验收对象')
        h['focus_review']=hint
        site='canvas_key 有对应路径' if fid in ('0002','0003','0004','0005','0304','0305','0306','0317') else '画布未定位独立分支'
        focus.append((fid,h['key'],h['description'],site,hint))
    refs_save=[(ws+'/tests.rs','fn buffered_structure_move_history_and_conflict('),(desk+'/stage/window_tests.rs','fs::write(&second,format!'),(desk+'/drafts.rs','fn save_tabs(')]
    refs_save=[source(path,token) for path,token in refs_save]
    for f in tables['features']:
        if f['id']=='CMD-352':
            f.update(native_level='E3',native_source=refs_save[2],native_evidence='focus-save.md',test_refs='buffered_structure_move_history_and_conflict; native_canvas_window',actual='第二标签出现外部改动时，原生批量保存拒绝写入；首个文件保持原字节，两份草稿仍脏。窗口另测冲突处理后重新保存。',gap='原生冲突样本已过；官方冲突策略、取消路径和真正写入阶段失败需独立复验',status='UNKNOWN')
    files['focus-save.md']='# 保存冲突与快捷键焦点\n\n## 两个脏文档，第二个被外部改写\n\n原生结果：第二个文件与基线不符时，批量保存报错，第一个文件保持原字节，两份草稿仍脏。窗口用例另验证冲突后恢复磁盘基线再执行全部保存。两项均在临时工程中执行通过。[同回调 API 取证](evidence/save.tsv)：官方直接覆盖；第二个文件锁定则部分成功，原生回滚，两端解锁重试成功。[延迟 3 秒直接保存](evidence/save-delayed.tsv)仍有同样差异；菜单、监听器触发与取消按钮仍待测，CMD-352 保留 UNKNOWN。\n\n'+table(['层次','定位'],list(zip(['工作区冲突回归','窗口全部保存冲突场景','先检查再提交的入口'],refs_save)))+'\n在仓库根分别执行：\n\n    cargo test --offline --locked --manifest-path apps/gpui-viewer/Cargo.toml buffered_structure_move_history_and_conflict\n    cargo test --offline --locked --manifest-path apps/gpui-viewer/Cargo.toml native_canvas_window -- --ignored --test-threads=1\n\n## 当前绑定按键的逐焦点复验\n\n官方依据为 [快捷键管理器实录](evidence/official.tsv)，原生画布分发见 '+stage+'。编辑中、手势中及部分修饰键会提前返回。这里只标注画布分支，不能把未定位的按键判为全局缺失；输入区、资源库和时间轴需要单独派发验证。\n\n'+table(['函数','官方绑定','描述','原生画布','复验条件'],focus)
    # Compare artifact axes independently. A missing generator blocks each consumer contract.
    from gpui_parity_publish_check import validate
    pubref='evidence/publish.json'
    capture=json.loads(read(OUT/pubref))
    validate(capture)
    a,b=capture['official'],capture['native']
    pubsrc=source(ws+'/catalog.rs','fn publish_into(')
    pubtest='parity_basic_publish_probe'
    def artifact(key,title,expected,actual,status,scope,old='P05'):
        entry='PublishHandler.Run / Unity Basic'
        steps='同一工程副本完整发布后仅发定义；核查'+title
        row=next((x for x in tables['features'] if x['id']==key),None)
        if row is None:
            atom(key,old,title,entry,pubref,steps,expected,actual,scope,pubsrc,status,'P0','E4','E4',pubtest)
            row=tables['features'][-1]
        row.update(official_entry=entry,official_evidence=pubref,native_evidence=pubref,
                   native_entry='publish_package → publish_definition',native_source=pubsrc,
                   prerequisites='Unity Basic；官方 genCode=true；两份相同 Publish.json；原生 allowGenCode=true 且 codePath 非空',
                   steps=steps,expected=expected,actual=actual,gap=scope,acceptance=expected,
                   status=status,publish_status=status,official_level='E4',native_level='E4',
                   test_refs=pubtest,notes='仅 Unity Basic 发布产物；'+scope,
                   submodule='发布产物',object_type='Basic',impact='商业工程发布与绑定')
        if old=='P07' and key!='FLOW-P07-01':row['dependencies']=['FLOW-P07-01']
    artifact('FLOW-P05-01','完整发布定义字节',a['full_sha'],b['full_sha'],'MATCH','Basic_fui.bytes，52516 B，SHA-256')
    artifact('PUB-DESC-BYTES','仅定义发布字节',a['desc_sha'],b['desc_sha'],'MATCH','仅定义模式也与完整定义相同')
    artifact('PUB-ATLAS-RGBA','完整图集 RGBA 摘要',a['rgba'],b['rgba'],'MATCH','1024×512，PNG 解码后逐通道 SHA-256')
    artifact('PUB-ATLAS-PNG','PNG 文件字节',str(a['png_bytes'])+' B',str(b['png_bytes'])+' B','DIFFERENT','仅文件编码不同，不推断像素损失')
    artifact('FLOW-P05-03','旧图集时间戳与内容','旧 PNG 时间戳和字节不变','旧 PNG 时间戳和字节不变','MATCH','仅检查上一次完整输出，目录策略另计')
    artifact('PUB-DESC-DIR','仅定义发布目录策略','原目录更新定义并保留图集','固定更新模式在原目录更新定义并保留图集','MATCH','仅主干固定更新模式；默认仍每次新建')
    for key,title,expected in [
        ('FLOW-P07-01','生成 C# 文件','code/Basic 下 39 个组件类和 BasicBinder.cs'),
        ('PUB-CS-NS','命名空间','namespace Parity.Basic'),
        ('PUB-CS-BASE','扩展组件继承','public partial class UI_XYInput : GLabel'),
        ('PUB-CS-URL','组件 URL','public const string URL = "ui://nk9ejx23wqe79a";'),
        ('PUB-CS-FACTORY','组件创建工厂','return (UI_XYInput)UIPackage.CreateObject("Basic", "XYInput");'),
        ('PUB-CS-CONTROLLER','控制器索引','m_xy = GetControllerAt(1);'),
        ('PUB-CS-CHILD','跳过匿名成员后保留子项索引','m_holder = (GGraph)GetChildAt(2);'),
        ('PUB-CS-BINDER','Binder 注册完整性','39 个注册与 39 个类逐名对应'),
        ('PUB-CS-DESC','仅定义模式重生成代码','40 个文件时间戳更新，内容均未变')]:
        if key not in ('FLOW-P07-01','PUB-CS-BINDER','PUB-CS-DESC') and expected not in a['sample']:
            raise ValueError('review generated sample '+key)
        desc=key=='PUB-CS-DESC'
        artifact(key,title,expected,'固定更新重新生成后跳过 40 个内容相同的文件，时间戳不变' if desc else expected,
                 'DIFFERENT' if desc else 'MATCH','有意跳过内容相同的代码，避免触发重新编译' if desc else '逐类正文及注册集合；不含注册顺序、SDK 编译和运行时','P07')
    if not (b['full_binder_order_equal'] and b['desc_binder_order_equal']):raise ValueError('review binder order')
    artifact('PUB-CS-ORDER','Binder 注册顺序','按组件资源 ID 升序','按组件资源 ID 升序','MATCH','Basic 39 项，完整与仅定义均逐行一致；未验运行时','P07')
    pubref='evidence/rename.json'
    rename=json.loads(read(OUT/pubref))
    if rename['official']!=rename['native'] or rename['native']['old_in_current'] or not rename['native_previous_build_retained']:raise ValueError('review rename capture')
    artifact('FLOW-P07-02','改名后的旧文件','原目录移除旧类','固定更新移除旧类，Binder 指向新类','MATCH','仅主干固定更新模式；XYInput → XYRenamed，旧类未经外部修改','P07')
    incremental='evidence/incremental.json'
    inc=json.loads(read(OUT/incremental))
    if inc!=dict(full=a['full_sha'],renamed=rename['official']['sha256'],unchanged_cs=40,
                 atlas_unchanged=True,old_in_current=False,new_in_binder=True):raise ValueError('review incremental output')
    for row in tables['features']:
        if row['id'] in ('PUB-DESC-DIR','PUB-CS-DESC','FLOW-P07-02'):
            row.update(native_evidence=incremental,native_entry='主干 / 固定更新 / publish_incremental',
                       native_source=source(ws+'/incremental.rs','pub fn publish_incremental('),test_refs='incremental_basic_probe',
                       steps='完整发布 Basic → 原目录仅定义 → XYInput 改为 XYRenamed 后再发定义')
    for key,label,field in [('URL','改名后 URL','url'),('HASH','改名后定义 SHA-256','sha256')]:
        artifact('PUB-RENAME-'+key,label,rename['official'][field],rename['native'][field],'MATCH','仅 Basic 同包改名；不代表跨包移动','P07')
    ref='evidence/cross-refs.tsv'
    atom('REF-CROSS-SRC','L10','反查跨包 src','ImagePropsPanel.color.resourceURL',ref,'打开 ImagePropsPanel 后反查 Basic/p06b7x','n72 指向 ui://nk9ejx23p06b7x','find_refs 包含 ImagePropsPanel.xml n72；XML 逐项核对 15 个命中','仅 n72 的目标关系有双端取证；未验证官方依赖面板',source('crates/fgui-model/src/lib.rs','pub fn find_refs('),'MATCH','P0','E4','E4','parity_cross_refs_probe')
    tables['features'][-1].update(native_evidence=ref,model_status='MATCH',notes='仅验证 n72 关联方向；其余 14 项按 XML 校验')
    save='evidence/save.tsv'
    for key,title,official,native in [
        ('SAME','Save 同字段','覆盖 remote','拒绝写入；未决定时磁盘与草稿均保留'),
        ('SPLIT','Save 不同字段','覆盖 xy=14,6，恢复 4,6','拒绝直接写；显式合并后保留 14,6 和本地文本'),
        ('ALL','SaveAll 第二标签冲突','两份均写入，第二份覆盖 remote','拒绝整批，两份仍脏'),
        ('LOCK','SaveAll 第二文件锁定','第一份已保存，第二份仍脏','回滚第一份，两份仍脏')]:
        atom('SAVE-API-'+key,'F08',title,'Document.Save / SaveAllDocuments',save,'打开 TextPropsPanel 和 ImagePropsPanel；修改 n17、n71 后同回调保存',official,native,'仅进程内直接保存；菜单、文件监听及取消按钮未验',source(ws+'/buffers.rs','pub fn flush_tabs('),'DIFFERENT','P0','E4','E4','parity_save_probe')
        tables['features'][-1].update(native_evidence=save,persistence_status='DIFFERENT',notes=official+'；原生：'+native+'。仅同回调直接调用')
    save='evidence/save-delayed.tsv'
    atom('SAVE-API-DELAY','F08','外改 3 秒后直接保存','Document.Save',save,'修改 n71 文本，外写 remote 后延迟 3 秒保存','覆盖 remote','拒写；取消保留草稿和磁盘，选择本地重试后撤销回 remote','有意保护；未证明监听器触发或菜单弹窗',source(ws+'/buffers.rs','pub fn flush_tabs('),'DIFFERENT','P0','E4','E4','parity_save_probe')
    tables['features'][-1].update(native_evidence=save,persistence_status='DIFFERENT')
    builder='evidence/builder.json'
    for capture in json.loads(read(OUT/builder)).values():
        if not all(capture[k]['binder_order_equal'] for k in ('official_full','official_desc','native_full','native_desc')):
            raise ValueError('review Builder binder order')
        if capture['bindings']!=179 or len(capture['atlases'])!=7 or any(a['official']['rgba']!=a['native']['rgba'] for a in capture['atlases'].values()):
            raise ValueError('review Builder capture')
    for key,title,expected in [('CROSS','跨包扩展类型','ImagePropsPanel.m_color 为 GButton'),
                               ('SUFFIX','控制器与子项重名','m_scaleMode 和 m_scaleMode_2'),
                               ('NAME','按名字绑定','GetChild("scaleMode") 保留原名'),
                               ('ATLAS','多图集像素','7 张图集尺寸和 RGBA 摘要一致')]:
        atom('PUB-BUILDER-'+key,'P07' if key!='ATLAS' else 'P05',title,'PublishHandler',builder,'Builder 按索引和名称各做完整与仅定义发布',expected,expected,'仅发布产物；179 项 Binder 注册顺序一致',pubsrc,'MATCH','P0','E4','E4','gpui_parity_builder_check.py')
        tables['features'][-1].update(native_evidence=builder,publish_status='MATCH')
    compile_ref='evidence/unity-compile.json'
    for mode, count in [('index',220),('name',180)]:
        report=json.loads(read(OUT/compile_ref))[mode]
        if report['FairyGUI']!=158 or any(report[k]!=count for k in ('official-full','official-desc','native-full','native-desc')):
            raise ValueError('review SDK compilation')
    atom('PUB-SDK-COMPILE','P07','真实 Unity SDK 编译全部类','Roslyn / Unity 2018.4 Player',compile_ref,'编译 SDK 5.1.0 及两端完整和仅定义生成类','索引 220、按名称 180 文件编译通过','索引 220、按名称 180 文件编译通过','未进 Unity Editor 或 Player 实例化',pubsrc,'MATCH','P0','E4','E4','gpui_parity_unity_compile.py')
    tables['features'][-1].update(native_evidence=compile_ref,publish_status='MATCH')
    bindings_ref='evidence/unity-bindings.json'
    bindings=json.loads(read(OUT/bindings_ref))
    for mode,expected in [('index',218),('name',179)]:
        group=bindings[mode]
        if (set(group)!={'official-full','official-desc','native-full','native-desc'} or
            any(item!=group['official-full'] or item['registrations']!=expected or len(item['sha256'])!=64
                for item in group.values())):raise ValueError('review SDK BindAll '+mode)
    atom('PUB-SDK-RUNTIME','P07','BindAll 后创建组件并逐成员回读','Unity SDK 5.1.0',bindings_ref,
         '分别执行官方与原生生成的 BindAll；进入 Unity Play Mode 后加载主干包并执行 ParityRuntimeProbe.Run',
         '注册 URL、创建类型及实例成员均一致','真实 SDK 注册已执行：索引 218、名称 179，四组 URL 和类型一致',
         '缺 Unity 引擎宿主，尚未实例化或读回成员',pubsrc,'PARTIAL','P0','E4','E4','gpui_parity_unity_compile.py')
    tables['features'][-1].update(native_evidence=bindings_ref,runtime_status='PARTIAL',
        notes='仅 .NET 8 托管注册，UnityEngine 内部调用不可用；不计为 Unity 实例化通过')
    pointer='evidence/pointer-official.tsv'
    native_pointer='evidence/pointer-native.txt'
    observed=read(OUT/pointer).splitlines()
    if ('right\t2\ttrue' not in observed or 'tab\t2\ttrue' not in observed or
            'popup\t1\ttitle\t文本\tfalse' not in observed or observed[-1]!='PASS' or
            'pointer_menu_window ... ok' not in read(OUT/native_pointer)):
        raise ValueError('review pointer evidence')
    for key,legacy_id,title,expected,actual,gap in [
        ('CANVAS','C08','画布右键命令','官方空白处 15 个命令','支持剪切、复制、粘贴、删除、全选、取消全选及四种调层；另有组合和取消组合','空白处粘贴条件不同；交换、替换、转换及定位见各自 POINTER 记录'),
        ('TAB','F07','标签页右键关闭','关闭、关闭其他、关闭右侧、关闭全部','四项有入口；批量关闭确认清单和三种选择见 CMD-14、15、428','单标签关闭右侧原生置灰；右键单关见 CMD-13'),
        ('HINT','C05','工具栏悬浮提示','文本按钮悬停出现文本提示','GPUI 悬浮后读到文本提示布局；拖动模式未宣称空格支持','未逐个复验其余图标、消失时序和真实窗口像素')]:
        atom('POINTER-'+key,legacy_id,title,'DocumentView',pointer,'在隔离工程打开 TextPropsPanel，按 methodology.md 运行指针探针',expected,actual,gap,source(desk+'/pointer.rs','pub(super) fn rail(' if key=='HINT' else 'pub(super) fn context_popup('),'PARTIAL','P1','E3','E3','pointer_menu_window')
        tables['features'][-1].update(native_evidence=native_pointer,native_entry='GPUI VisualTestContext')
    ref='evidence/reveal-official.tsv'
    got='evidence/reveal-native.txt'
    probe=read(OUT/ref).splitlines()
    native=read(OUT/got)
    if ('library\tui://nk9ejx23p06b7x\tColorInputWithPreset' not in probe or 'out\t1' not in probe or
            probe[-1]!='PASS' or 'reveal_source_window ... ok' not in native or
            any('REVEAL split='+mode not in native for mode in ('true','false')) or
            native.count('REVEAL opened=Basic/ColorPicker/ColorInputWithPreset.xml')!=2 or
            native.count('REVEAL tooltip=文本 over=true out=false')!=2):
        raise ValueError('review reveal and tooltip captures')
    for key,module,title,expected,actual,method in [
        ('REVEAL','L02','跨包实例右键在库中显示','选中 ui://nk9ejx23p06b7x，原文档未变脏','单栏和双栏定位并打开源组件，定位不修改文档','fn reveal_resource('),
        ('TEXT-EXIT','C05','文本工具悬停及移出','悬停出现文本提示、移出消失','两种布局在移入后绘制，移出后新帧无该提示绘制','fn hint(')]:
        atom('POINTER-'+key,module,title,'ImagePropsPanel / 文本工具',ref,'运行 --reveal 及 reveal_source_window；按 methodology.md 复验',expected,actual,'只验 n72 或文本按钮的稳定状态；非所有控件和像素时序',source(desk+('.rs' if key=='REVEAL' else '/pointer.rs'),method),'PARTIAL','P1','E3','E3','reveal_source_window')
        tables['features'][-1].update(native_evidence=got,native_entry='GPUI VisualTestContext')
    libref='evidence/library-official.tsv'
    libnative='evidence/library-native.txt'
    direct=read(OUT/libref).splitlines()
    replay=read(OUT/libnative)
    if direct[-1]!='PASS' or 'library_context_window ... ok' not in replay or 'LIBRARY reopen=component+folders' not in replay or 'LIBRARY cancel=Basic/ColorPicker/AfterCancel.xml' not in replay:
        raise ValueError('review library captures')
    for tag,item,command,label,proof,actual in [
        ('FILE','ColorInput','rename','组件右键重命名','adjacent=ColorInput.xml','从 ColorInputWithPreset 右击相邻文件，选中并带出 ColorInput.xml'),
        ('IMAGE','hue_arrow','rename','图片右键重命名','image=hue_arrow.png','带出 hue_arrow.png；取消从图片新建后普通创建回到当前文档目录'),
        ('FOLDER','ColorPicker','newCom','目录右键新建组件','created=Basic/ColorPicker/ContextChild.xml','保存后打开 ContextChild.xml，重开核对组件和子目录'),
        ('PACKAGE','Basic','newFolder','包右键新建文件夹','package=Basic/PackageFolder','保存并重开确认新文件夹在包根目录')]:
        if ('direct\t'+item+'\tShow' not in direct or 'popup\t'+item+'\ttrue\ttrue' not in direct or
                not any(line.startswith('command\t'+item+'\t'+command+'\t') for line in direct) or 'LIBRARY '+proof not in replay):
            raise ValueError('review library menu '+item)
        atom('POINTER-LIB-'+tag,'L02',label,'LibraryView / '+item,libref,'按 methodology.md 运行 --library 和 library_context_window','直接显示官方菜单可见 '+command,actual,'官方手动选行并调用 Show；未证实右击选区、动态置灰及命令执行结果',source(desk+'/pointer.rs','fn choose_context('),'PARTIAL','P1','E3','E3','library_context_window')
        tables['features'][-1].update(native_evidence=libnative,native_entry='GPUI VisualTestContext')
    hover_ref='evidence/hover-official.tsv'
    hover_capture='evidence/hover-native.txt'
    hovered=read(OUT/hover_ref).splitlines()
    painted=read(OUT/hover_capture)
    if (hovered[-1]!='PASS' or 'image_hover_window ... ok' not in painted or
            'HOVER decoded=hue_arrow.png 12x13' not in painted or 'HOVER decoded=color_table.png 301x181' not in painted or
            'HOVER exit=hidden selection=au3n3t' not in painted or any(
                'out\t'+name+'\t1\tui://nk9ejx23au3n3t' not in hovered or 'HOVER '+name+'.png Bounds' not in painted
                for name in ('hue_arrow','color_table'))):
        raise ValueError('review library image hover captures')
    atom('POINTER-LIB-HOVER','L02','图片悬停切换及移出','LibraryView / ColorPicker/images',hover_ref,'按 methodology.md 运行 --hover 和 image_hover_window','直接触发行、图标、标题移入移出，选区不变，未见根弹层增加','原生悬浮预览随行切换，移出新帧无预览，保留原选区','原生增强；官方自然指针路径、缩略图像素、时序待验',source(desk+'/pointer.rs','fn resource_hint('),'PARTIAL','P1','E3','E3','image_hover_window')
    tables['features'][-1].update(native_evidence=hover_capture,native_entry='GPUI VisualTestContext')
    stage_ref='evidence/stage-hover-official.tsv'
    stage_trace=read(OUT/stage_ref).splitlines()
    stage_native='evidence/stage-hover-native.txt'
    stage_run=read(OUT/stage_native)
    if (stage_trace[-1]!='PASS' or any(not any(line.startswith(phase+'\t0\tfalse\t') for line in stage_trace) for phase in ['before','over','out']) or
            any(part not in stage_run for part in ('STAGE canvas=', 'STAGE layer=', 'exit=clear','stage_hover_window ... ok'))):
        raise ValueError('review stage hover captures')
    atom('POINTER-STAGE-HOVER','C05','画布与图层双向悬停','ImagePropsPanel.n72',stage_ref,'按 methodology.md 运行 --stage-hover 和 stage_hover_window','悬停前后无选区，文档未修改','画布命中高亮图层，图层悬停绘制同一矩形，移出清除，不改变选区','官方未取轮廓和图层视觉证据，仅校验单个直接子项',source(desk+'/stage.rs','fn layer_hover('),'PARTIAL','P1','E3','E3','stage_hover_window')
    tables['features'][-1].update(native_evidence=stage_native,native_entry='GPUI VisualTestContext')
    handle_ref='evidence/handles-official.tsv'
    handle_trace=read(OUT/handle_ref).splitlines()
    handle_native='evidence/handles-native.txt'
    handle_run=read(OUT/handle_native)
    if (handle_trace[-1]!='PASS' or 'selected\t1\tfalse\t4.0\t6.0\t80.0\t19.0' not in handle_trace or
            'resize_handles_window ... ok' not in handle_run or 'FIXTURE id=n71' not in handle_run or
            'ZOOM 25% east=[4, 6, 96, 19] exit=clear undo=ok' not in handle_run or
            any(f'HANDLE {x},{y} {style} actual=[{4+min(0,x)*4}, {6+min(0,y)*4}, {80+abs(x)*4}, {19+abs(y)*4}] undo=ok' not in handle_run
                for x in (-1,0,1) for y in (-1,0,1) if x or y
                for style in [('ResizeUpDown' if not x else 'ResizeLeftRight' if not y else 'ResizeUpLeftDownRight' if x==y else 'ResizeUpRightDownLeft')])):
        raise ValueError('review resize handle captures')
    atom('POINTER-RESIZE','C05','八向缩放手柄悬停与拖动','ImagePropsPanel.n71',handle_ref,'按 methodology.md 运行 --handles 与 resize_handles_window','选中 n71 后仍为 4,6,80,19，未修改文档','八向悬停绘制高亮，拖动后边界正确，逐次撤销恢复','官方仅取选区与原始尺寸；未采到手柄绘制、实际光标或拖动结果',source(desk+'/stage.rs','fn resize_hit('),'PARTIAL','P1','E3','E3','resize_handles_window')
    tables['features'][-1].update(native_evidence=handle_native,native_entry='GPUI VisualTestContext')
    inherit_ref='evidence/resize-inherited-official.tsv'
    inherit_capture='evidence/resize-inherited-native.txt'
    resize_rows=read(OUT/inherit_ref).splitlines()
    resized=read(OUT/inherit_capture)
    if (resize_rows[-1]!='PASS' or any(row+'\tui://nk9ejx23p06b7x' not in resize_rows for row in (
            'before\tn72\t55.0\t16.0\tfalse\tomitted','draft\tn72\t63.0\t16.0\ttrue\tomitted','saved\tn72\t63.0\t16.0\tfalse\t63,16')) or
            any(token not in resized for token in ('INHERIT n72 55x16 -> 63x16 disk=unchanged','undo=omitted redo=63,16 reopen=63,16 source=unchanged','resize_inherited_window ... ok'))):
        raise ValueError('review inherited resize captures')
    atom('POINTER-RESIZE-INHERITED','C05','跨包组件缺省尺寸缩放','ImagePropsPanel.n72',inherit_ref,'按 methodology.md 运行 --resize-inherited 和 resize_inherited_window','初始 55×16，宽改为 63 后保存才落盘 size=63,16','右侧手柄拖动，撤销恢复缺省；重做保存重开后为 63×16，源组件字节未变','官方使用属性 API；未核对官方指针和撤销，原生仅验证无变换的单选实例',source(ws+'.rs','fn instance_target('),'PARTIAL','P1','E3','E3','resize_inherited_window')
    tables['features'][-1].update(native_evidence=inherit_capture,native_entry='GPUI VisualTestContext')
    context_ref='evidence/context-official.tsv'
    context_capture='evidence/context-native.txt'
    after_copy=read(OUT/'evidence/context-copy-official.tsv').splitlines()
    initial=after_copy
    def context_commands(rows,case):
        fields,=[line.split('\t') for line in rows if line.startswith('menu\t'+case+'\t')]
        if rows[-1]!='PASS' or fields[2]!='0':raise ValueError('review context selection '+case)
        return set(fields[3].split(',')),set(fields[4].split(','))
    before_enabled,before_disabled=context_commands(initial,'locked')
    after_enabled,after_disabled=context_commands(after_copy,'lockedAfterCopy')
    if (before_enabled!={'selectAll'} or after_enabled!={'paste','selectAll'} or
            before_disabled!=after_disabled|{'paste'} or 'paste' in after_disabled):
        raise ValueError('review paste availability on locked canvas')
    states=read(OUT/context_ref).splitlines()
    replay=read(OUT/context_capture)
    if (states[-1]!='PASS' or 'selection\tlocked\tctxlock\ttrue\t-' not in states or
            not any(line.startswith('menu\tlocked\t0\tpaste,selectAll\t') for line in states) or
            'locked=included members=collapsed' not in replay or 'context_targets_window ... ok' not in replay):
        raise ValueError('review locked and grouped context menus')
    for tag,title,proof,actual in [
        ('LOCK','锁定层下的画布命中','hover=click=right=ctxback','重叠命中下层，单独锁定时清空旧选区；全选包含两处锁定层'),
        ('GROUP','组合成员鼠标命中','target=ctxgroup','点选和右击两个成员落到同一组合；含锁定层的多选禁用剪切、删除、复制、副本和批量重命名'),
        ('STATE','锁定对象菜单动态置灰','blocked=delete,cut,copy,down,up','锁定图层可定位；点击禁用项菜单仍打开，文档未修改')]:
        if proof not in replay:raise ValueError('review menu state '+tag)
        atom('POINTER-CONTEXT-'+tag,'C05',title,'ImagePropsPanel / ctx fixture',context_ref,'运行 --context 和 context_targets_window，详见 methodology.md','官方显式上锁后右键清空选区，全选可用；粘贴存在置灰和可用两种记录，复制后可用；组成员事件后选区为一项',actual,'官方通过显示对象冒泡，未验证自然重叠命中；复制后见 evidence/context-copy-official.tsv，原生按文档剪贴板和引用保护置灰',source(desk+'/pointer.rs','pub(super) fn context_popup(') if tag=='STATE' else source(ws+'/groups.rs','pub fn canvas_hit('),'PARTIAL','P1','E3','E3','context_targets_window')
        tables['features'][-1].update(native_evidence=context_capture,native_entry='GPUI VisualTestContext')
    overlap_ref='evidence/overlap-official.tsv'
    overlap_native='evidence/overlap-native.tsv'
    hits=read(OUT/overlap_ref).splitlines()
    if hits!=[
        'version\t6.1.4',
        'hit\tlower\t20\t30\tfalse\tbase',
        'hit\tupper\t55\t35\tfalse\tcover',
        'hit\tlocked\t55\t35\ttrue\tbase',
        'hit\tonly\t95\t35\ttrue\t-',
        'hit\trestored\t55\t35\tfalse\tcover',
        'PASS',
    ]:
        raise ValueError('review stage overlap hit tests')
    hit_targets={line.split('\t')[1]:line.split('\t')[-1] for line in hits[1:-1]}
    checks=[]
    for step in ('lower','upper','locked','only','right','right-only','restored'):
        target=hit_targets[{'right':'locked','right-only':'only'}.get(step,step)]
        checks.append('\t'.join(('overlap',step,target,target)))
    if read(OUT/overlap_native).splitlines()!=checks:
        raise ValueError('review native hover and selected object')
    lock_case=next(row for row in tables['features'] if row['id']=='POINTER-CONTEXT-LOCK')
    from gpui_parity_overlap import verify_clicks
    clicks_ref='evidence/overlap-clicks.tsv'
    clicks=read(OUT/clicks_ref).splitlines()
    verify_clicks(clicks)
    paired=[]
    for line in clicks[1:-1]:
        _,step,_,_,_,_,hit,_,selected,_,_=line.split('\t')
        paired.append('\t'.join(('overlap',step,hit,selected)))
    if paired!=read(OUT/overlap_native).splitlines():
        raise ValueError('review final selections for locked layers')
    lock_case.update(status='MATCH',model_status='MATCH',official_level='E4',native_level='E4',
                official_evidence=clicks_ref,native_evidence=overlap_native,official_version='6.1.4',
                steps='运行 gpui_parity_overlap.py --clicks，同一副本运行 overlap_hit_window。每次先选 other。',
                expected='锁定上层后，重叠处左右键均选中下层，只有锁定层时清空选区；解锁后左键选中上层',
                actual='七组命中和最终选区一致，右键均弹出菜单',
                test_refs='overlap_hit_window; context_targets_window',
                gap='限两个矩形的进程内点击与最终选区；不含物理鼠标、拖拽和菜单项状态',
                notes='官方用 Stage.HitTest 确定事件目标，右键按下仍保留旧选区，最终选区在派发后读取。按下瞬间未作双端比对。')
    from gpui_parity_overlap import verify_group_clicks
    group_ref='evidence/group-clicks-official.tsv'
    group_native='evidence/group-clicks-native.tsv'
    group_rows=read(OUT/group_ref).splitlines()
    verify_group_clicks(group_rows)
    expected_group=[]
    for line in group_rows[1:-1]:
        _,step,_,_,initial,_,_,_,final,popup,_=line.split('\t')
        # GPUI reports selection in layer order. Compare members, not primary focus.
        members=','.join(sorted(final.split(','),key=['-','pair','other','third'].index))
        expected_group.append('\t'.join(('group-click',step,initial,members,popup)))
    if read(OUT/group_native).splitlines()!=expected_group:
        raise ValueError('review closed group clicks and selected members')
    group_case=next(row for row in tables['features'] if row['id']=='POINTER-CONTEXT-GROUP')
    group_case.update(status='MATCH',model_status='MATCH',official_level='E4',native_level='E4',
                official_evidence=group_ref,native_evidence=group_native,official_version='6.1.4',
                steps='运行 gpui_parity_overlap.py --groups，同一隔离工程运行 closed_group_click_window',
                expected='闭合组按整体选择，右键已选对象保留多选，右键未选组仅选组，右键空白清空',
                actual='八组点击的最终选区成员和弹窗状态一致，文档未标脏',
                test_refs='closed_group_click_window; context_targets_window',
                gap='限单层闭合组的进程内单击；不比较主选对象、选择顺序或菜单项状态',
                notes='两种多选顺序均覆盖，官方记录按下与最终状态；原生选区按图层顺序列出。')
    from gpui_parity_overlap import verify_menus
    menu_ref='evidence/canvas-menu-official.tsv'
    menu_native='evidence/canvas-menu-native.tsv'
    menu_rows=read(OUT/menu_ref).splitlines()
    verify_menus(menu_rows)
    # Both archived sessions started with paste disabled. A fresh capture may
    # have inherited clipboard data, so require a matched baseline here.
    if menu_rows[1].split('\t')[-1][2]!='0':
        raise ValueError('use a paired capture with paste initially unavailable')
    paired_menus=[]
    for line in menu_rows[1:-1]:
        _,step,before,selected,bits=line.split('\t')
        if step in ('mixed','copied-mixed'):
            # Keep lock protection on cut, copy and delete, even after copying.
            bits='00'+bits[2]+'0'+bits[4:]
        paired_menus.append('\t'.join(('menu',step,before,selected,bits)))
    if read(OUT/menu_native).splitlines()!=paired_menus:
        raise ValueError('review canvas menu enablement or lock protection')
    menu_state=next(row for row in tables['features'] if row['id']=='POINTER-CONTEXT-STATE')
    menu_state.update(status='DIFFERENT',model_status='DIFFERENT',official_level='E4',native_level='E4',
                official_evidence=menu_ref,native_evidence=menu_native,official_version='6.1.4',
                steps='运行 gpui_parity_overlap.py --menus，在同一隔离工程运行 menu_states_window',
                expected='右键普通层且混选锁定层时，官方剪切、复制和删除均可用；复制后粘贴可用',
                actual='九组中七组完全一致；两组混选保留锁定保护，禁用剪切、复制和删除，粘贴状态一致',
                test_refs='menu_states_window; context_targets_window; mixed_lock_commands_preserve_selection_and_clipboard',
                gap='保留混选锁定保护。右键菜单核对六项状态，实际操作另由官方编辑菜单和原生工作区命令验证。',
                notes='位序：剪切、复制、粘贴、删除、全选、取消全选。1 为可用；两端初始粘贴均不可用。')
    from gpui_parity_overlap import verify_mixed_edits
    mixed_ref='evidence/mixed-edits-official.tsv'
    mixed_native='evidence/mixed-edits-native.tsv'
    verify_mixed_edits(read(OUT/mixed_ref).splitlines())
    rejected=[f'mixed\t{action}\trejected\tselection=0,1\tunchanged' for action in ('copy','cut','delete')]
    if read(OUT/mixed_native).splitlines()!=rejected+['mixed\tpaste-undo\tprior=other\tlocked=true']:
        raise ValueError('review lock protection and clipboard preservation')
    menu_state['notes']+=' 编辑菜单混选复制后粘贴两个未锁定副本，剪切或删除同时移除两层，撤销恢复原锁定状态。原生拒绝三项操作并保留旧剪贴板。见 '+mixed_ref+' 和 '+mixed_native
    from gpui_parity_overlap import verify_mixed_layout
    layout_ref='evidence/mixed-layout-official.tsv'
    layout_native='evidence/mixed-layout-native.tsv'
    actions_checked=verify_mixed_layout(read(OUT/layout_ref).splitlines())
    if read(OUT/layout_native).splitlines()!=[f'mixed-layout\t{action}\trejected\tunchanged' for action in actions_checked]:
        raise ValueError('review protection for mixed selection layout')
    from gpui_parity_overlap import verify_plain_layout, verify_triple_layout
    triple_ref='evidence/triple-layout-official.tsv'
    triple_native='evidence/triple-layout-native.tsv'
    if verify_triple_layout(read(OUT/triple_ref).splitlines())!=read(OUT/triple_native).splitlines():
        raise ValueError('review three-object alignment, boundaries and undo')
    plain_native='evidence/layout-native.tsv'
    expected_plain=[]
    for direction in ('forward','reverse'):
        layout_rows=read(OUT/f'evidence/layout-{direction}.tsv').splitlines()
        verify_plain_layout(layout_rows, reverse=direction=='reverse')
        for line in layout_rows[2:-1:3]:
            action,state,_,_=line.split('\t')
            expected_plain.append('\t'.join(('layout',direction,action,state,'undo-redo')))
    if read(OUT/plain_native).splitlines()!=expected_plain:
        raise ValueError('review unlocked layout, layer order and undo')
    layout_commands={364:'left',365:'center',366:'right',367:'top',368:'middle',369:'bottom',
                     6:'moveTop',7:'moveUp',8:'moveDown',9:'moveBottom'}
    for number,action in layout_commands.items():
        command=next(row for row in tables['features'] if row['id']=='CMD-'+str(number))
        align=number>=364
        command.update(status='DIFFERENT',model_status='DIFFERENT',official_level='E4',native_level='E4',
            official_version='6.1.4',official_evidence=layout_ref,native_evidence=layout_native,
            native_source=source(ws+('/canvas.rs' if align else '/structure.rs'),'pub fn arrange(' if align else 'pub fn move_layer('),
            test_refs='mixed_lock_layout_protection; plain_layout_round_trip; triple_layout_boundaries',steps='运行 gpui_parity_overlap.py --mixed-layout，核对 '+action+' 与撤销',
            expected='官方对齐工具栏移动锁定层，撤销还原' if align else '官方右键调层同时移动两层，撤销还原',
            actual='原生拒绝该混选操作，选区、草稿、历史长度和磁盘不变',
            gap='未锁定双选正反顺序均一致；混选锁定对象保留拒绝操作的安全差异',
            notes='普通双选见 evidence/layout-forward.tsv、evidence/layout-reverse.tsv、'+plain_native+'。三选见 '+triple_ref+'、'+triple_native+'。以首选对象对齐，居中坐标向零取整；单步触边整组不动，置顶置底仍可收拢间隔。')
    menu_state['notes']+=' 混选移动、对齐、调层另见 '+layout_ref+' 和 '+layout_native
    from gpui_parity_overlap import verify_bounds, verify_spacing, verify_follow_up, verify_history
    from gpui_parity_overlap import SAVEPOINTS, verify_savepoint, verify_nested, verify_nested_save
    from gpui_parity_overlap import CLOSE_POINTS, verify_close_point, verify_close_choices
    choice_ref='evidence/close-choice-official.tsv'
    verify_close_choices(read(OUT/choice_ref).splitlines())
    from gpui_parity_documents import verify_faults
    faults='evidence/save-faults-official.tsv'
    native_faults='evidence/save-faults-native.tsv'
    verify_faults(read(OUT/faults).splitlines(),read(OUT/native_faults).splitlines())
    for key,legacy_id,name,result in [
        ('SAVE-FAULTS','F05','全部保存','官方覆盖外部更改，写失败保留单页可重试'),
        ('CLOSE-FAULTS','F07','关闭全部','官方覆盖外部更改，写失败仍关页，重开只见原文')]:
        atom(key,legacy_id,name+'遇到外部更改或写入失败',name,faults,
             '运行 gpui_parity_documents.py --faults 与 batch_save_fault_window',
             '三页已修改，第二页外改文本、外改坐标、只读或被锁',
             result+'；原生保留三份草稿及磁盘原文，解除故障后可重试',
             '仅 Windows 隔离工程，保存前注入故障，未覆盖崩溃或并发竞态',
             source(desk+'/drafts.rs','fn save_selected_tabs('),'DIFFERENT','P1','E4','E4','batch_save_fault_window')
        tables['features'][-1].update(native_evidence=native_faults,native_entry=name,official_version='6.1.4')
    from gpui_parity_overlap import BATCH_ACTIONS, verify_batch_action, verify_batch_point
    action_ref='evidence/batch-actions-official.tsv'
    action_native='evidence/batch-actions-native.tsv'
    action_cases=[(key,action) for key in CLOSE_POINTS if key.isdigit() for action in BATCH_ACTIONS]
    expected_actions=[verify_batch_action(row,key,action) for row,(key,action) in
                      zip(read(OUT/action_ref).splitlines(),action_cases,strict=True)]
    if read(OUT/action_native).splitlines()!=expected_actions:
        raise ValueError('review mixed batch command results')
    for action, legacy_id, name in [('closeOthers','F07','关闭其他'),('closeRight','F07','关闭右侧'),('saveAll','F05','全部保存')]:
        saving=action=='saveAll'
        atom('SAVEPOINT-'+action.upper(),legacy_id,'返回保存点后'+name,name,action_ref,
             '对七个编号运行 --close-point 配 --batch-action '+action+'，再运行 batch_savepoint_window',
             '核对操作范围、真实修改写盘及返回保存点文档的修改时间',
             ('保留三页' if saving else '关闭目标两页；官方列两项，原生仅列实际修改项')+'。官方更新返回保存点文件的修改时间，原生保留',
             '有意保留按内容判断的差异；限三页混合样本',
             source(desk+'/drafts.rs','fn save_selected_tabs(' if saving else 'pub(super) fn request_close_tabs('),
             'DIFFERENT','P1','E4','E4','batch_savepoint_window')
        tables['features'][-1].update(native_evidence=action_native,native_entry=name,official_version='6.1.4',
            notes='七组均只改写真正修改的文档内容。时间戳差异见 progress.md。')
    batch_ref='evidence/batch-point-official.tsv'
    batch_native='evidence/batch-point-native.tsv'
    cases=[(key,'yes') for key in CLOSE_POINTS if key.isdigit()]+[('1','cancel')]
    paired=[verify_batch_point(row,key,choice) for row,(key,choice) in
            zip(read(OUT/batch_ref).splitlines(),cases,strict=True)]
    if read(OUT/batch_native).splitlines()!=paired:
        raise ValueError('review native batch save list and file timestamps')
    atom('SAVEPOINT-BATCH','F07','返回保存点后关闭全部文档','标签右键关闭全部',batch_ref,
         '运行 --close-point 1、2、4、5、6、8、9 配 --batch-close yes；另验 1 配 cancel',
         '核对三文档保存清单、关闭状态、文件内容和修改时间',
         '官方七次均列入返回保存点的文档，保存时更新其修改时间；原生仅列出并写入实际修改的文档',
         '按内容判断是已确认的有意差异；限关闭全部，取消仅验第 1 组',
         source(desk+'/drafts.rs','pub(super) fn request_close_tabs('),'DIFFERENT','P1','E4','E4','batch_savepoint_window')
    tables['features'][-1].update(native_evidence=batch_native,native_entry='标签右键关闭全部',
        official_version='6.1.4',notes='取消后均保留三页，磁盘不变。另见 SAVEPOINT-CLOSE。')
    close_ref='evidence/close-point-official.tsv'
    close_native='evidence/close-point-native.tsv'
    expected_close=[]
    for key, case in zip(CLOSE_POINTS,read(OUT/close_ref).split('case\t')[1:],strict=True):
        name,*rows=case.splitlines()
        if name!=key: raise ValueError('close checkpoint order')
        expected_close.append(verify_close_point(rows,key))
    if read(OUT/close_native).splitlines()!=expected_close:
        raise ValueError('review close checkpoint window results')
    atom('SAVEPOINT-CLOSE','F07','返回保存点后的关闭提示','QueryToCloseDocument',close_ref,
         '运行 --close-point 1、2、4、5、6、8、9、clean、dirty 及 savepoint_close_window',
         '核对保存提示、取消后标签及磁盘字节',
         '七处官方提示保存，取消后保留标签；原生直接关闭。干净和未保存对照一致，磁盘字节均不变',
         '限单文档关闭；另验官方是与否，原生七处直接关闭。未验证关闭整个窗口',
         source(desk+'/drafts.rs','pub(super) fn close_tab('),'DIFFERENT','P1','E4','E4','savepoint_close_window')
    tables['features'][-1].update(native_evidence=close_native,native_entry='文件 / 关闭当前',
        official_version='6.1.4',notes='对应 SAVEPOINT-HISTORY 的七个标记差异；另有两个对照。官方选是后七次字节相同但修改时间更新，选否均不变，见 '+choice_ref)
    checkpoint_ref='evidence/savepoints-official.tsv'
    checkpoint_native='evidence/savepoints-native.tsv'
    expected_checkpoints=[]
    for number, case in zip(SAVEPOINTS,read(OUT/checkpoint_ref).split('case\t')[1:],strict=True):
        key,*rows=case.splitlines()
        if key!=str(number):raise ValueError('savepoint order')
        expected_checkpoints.extend(verify_savepoint(rows,number))
    if read(OUT/checkpoint_native).splitlines()!=expected_checkpoints:
        raise ValueError('review savepoint history and disk snapshots')
    atom('SAVEPOINT-HISTORY','F06','跨保存点的撤销与重做','Document.Save / ActionHistory',checkpoint_ref,
         '运行 gpui_parity_overlap.py --savepoint 1 至 10，再运行 savepoint_sequences',
         '逐步核对磁盘几何、组内选区、历史可用性及未保存标记',
         '108 步磁盘几何、选区和历史可用性一致；7 步官方保留未保存标记，原生已清除',
         '编辑中打开组的边界刷新时机另有差异；仅核对所测矩形及组，不外推任意 XML',
         source(ws+'/buffers.rs','pub fn flush_tabs('),'DIFFERENT','P1','E4','E4','savepoint_sequences')
    tables['features'][-1].update(native_evidence=checkpoint_native,native_entry='Workspace::history / flush_tabs',
        official_version='6.1.4',persistence_status='MATCH',notes='逐轮场景和差异见 progress.md。')
    save_ref='evidence/nested-save-official.tsv'
    save_native='evidence/nested-save-native.tsv'
    save_cases=read(OUT/save_ref).split('case\t')[1:]
    expected_save=[]
    for mode, case in zip(('inner','outer','closed'),save_cases,strict=True):
        key,*rows=case.splitlines()
        if key!=mode: raise ValueError('review nested save mode')
        expected_save.extend(verify_nested_save(rows,mode))
    if read(OUT/save_native).splitlines()!=expected_save:
        raise ValueError('review nested save geometry and reopened history')
    atom('NESTED-SAVE','F05','嵌套组保存与重开','Document.Save / OpenDocument',save_ref,
         '分别运行 gpui_parity_overlap.py --nested-save inner、outer、closed 并回放原生测试',
         '内外组打开、只开外组、全部关闭时，保存后的内存、XML 和重开几何一致',
         '三组均写入内组 100×84、外组 130×94；保存保留编辑层级和历史，重开清空历史',
         '限普通自动组及所测几何字段，不比较 XML 字节、重开焦点或编辑中边界刷新时机',
         source(ws+'/buffers.rs','pub fn flush_tabs('),'MATCH','P1','E4','E4','nested_save_round_trip')
    tables['features'][-1].update(native_evidence=save_native,native_entry='Workspace::flush_tabs / Project::open',
        model_status='MATCH',official_version='6.1.4')
    nested_ref='evidence/nested-official.tsv'
    nested_native='evidence/nested-native.tsv'
    if verify_nested(read(OUT/nested_ref).splitlines()) != read(OUT/nested_native).splitlines():
        raise ValueError('review nested auto bounds and cross-group history')
    history_ref='evidence/history-official.tsv'
    history_native='evidence/history-native.tsv'
    if verify_history(read(OUT/history_ref).splitlines()) != read(OUT/history_native).splitlines():
        raise ValueError('review group scope and multi-step undo/redo')
    atom('LAYOUT-HISTORY','F06','改选与跨组连续撤销','同宽、同高与文档历史',history_ref,
         '运行 gpui_parity_overlap.py --history 和 history_reselection_and_groups',
         '逐步核对几何、选中顺序、当前组、脏标记及撤销重做状态',
         '49 步选区、当前组、历史状态及成员几何一致；关闭组后保留外部选区',
         '组内第 11、12、14 步原生组宽实时为 80，官方暂为 72，关组后均为 80',
         source(ws+'.rs','pub fn history('),'PARTIAL','P1','E4','E4','history_reselection_and_groups')
    tables['features'][-1].update(native_evidence=history_native,native_entry='Workspace::history',
        notes='另验两层嵌套与相邻组 46 步。选区与历史一致，14 步组边界时机不同。见 '+nested_ref+' 和 '+nested_native+'。',
        test_refs='history_reselection_and_groups; nested_group_history',
        steps='运行 gpui_parity_overlap.py --history 和 --nested，再运行两项原生回放')
    follow_ref='evidence/follow-up-official.tsv'
    follow_native='evidence/follow-up-native.tsv'
    if verify_follow_up(read(OUT/follow_ref).splitlines())!=read(OUT/follow_native).splitlines():
        raise ValueError('review selection order and subsequent layout after undo/redo')
    bounds_ref='evidence/bounds-official.tsv'
    bounds_native='evidence/bounds-native.tsv'
    if verify_bounds(read(OUT/bounds_ref).splitlines())!=read(OUT/bounds_native).splitlines():
        raise ValueError('review position exchange and restricted sizing')
    spacing_ref='evidence/spacing-official.tsv'
    spacing_native='evidence/spacing-native.tsv'
    if verify_spacing(read(OUT/spacing_ref).splitlines())!=read(OUT/spacing_native).splitlines():
        raise ValueError('review native spacing and size results')
    for number,button,action in ((370,'n39','width'),(371,'n40','height'),(139,'n96','columns'),(436,'n41','rows')):
        command=next(row for row in tables['features'] if row['id']=='CMD-'+str(number))
        resize=number in (370,371)
        outcome='按首选对象统一所选轴尺寸，坐标和另一轴不变' if resize else '按位置排序，列距默认 15、行距默认 6，默认值和指定 7 px 两组坐标均一致'
        command.update(status='MATCH',model_status='MATCH',official_level='E4',native_level='E4',
            official_version='6.1.4',official_evidence=spacing_ref,native_evidence=spacing_native,
            native_source=source(ws+'/canvas.rs','fn same_size(' if resize else 'pub fn initial_gap('),
            native_entry='对齐工具栏 '+button+' / Workspace::arrange',test_refs='spacing_toolbar_round_trip',
            steps='运行 gpui_parity_overlap.py --spacing，核对 '+action+'、撤销及原生重做',
            expected=outcome,actual=outcome,acceptance='四个不同尺寸矩形，cadb 与 dbac 两种选择顺序，逐节点核对坐标、尺寸及整组撤销',
            gap='只对比未锁定矩形的排版结果及撤销，不外推其他入口、输入范围或弹窗外观',
            notes='官方对齐工具栏进程内点击，原生工作区命令。固定间距与保留两端的等距分布为不同入口。')
        if resize:
            command['actual']='无约束取首选尺寸；所测 restrictSize 上限按选择顺序向后传递，下限未抬高结果'
            command['test_refs']+='; restricted_size_and_exchange_round_trip'
            command['steps']+='；另运行 --bounds'
            command['notes']+=' 限制样本见 '+bounds_ref+' 和 '+bounds_native+'，只比同宽同高，不含拖拽。'
    swap=next(row for row in tables['features'] if row['id']=='CMD-382')
    swap.update(status='PARTIAL',model_status='MATCH',official_level='E4',native_level='E4',
        official_version='6.1.4',official_evidence=bounds_ref,native_evidence=bounds_native,
        official_entry='画布右键 / exchangePos',native_entry='画布右键 / 交换位置',
        native_source=source(ws+'/canvas.rs','pub fn exchange_positions('),
        test_refs='restricted_size_and_exchange_round_trip; exchange_position_window',
        steps='运行 gpui_parity_overlap.py --bounds 并回放原生测试',
        expected='按显示列表顺序反转所选对象的位置，不改尺寸、层级及未选对象',
        actual='双选到四选的 7 组坐标、尺寸及一次撤销一致，单选均不修改',
        acceptance='普通矩形，正反序、非连续、奇偶数选区、单选',
        gap='单选官方可点但无修改，原生置灰；撤销顺序另验四组普通矩形',
        notes='原生工作区回放；双选菜单实点和重开见 POINTER-EXCHANGE。')
    for item in tables['features']:
        if item['id'] in ('CMD-370','CMD-371','CMD-382'):
            item['notes']+=' 连续操作及撤销顺序见 '+follow_ref+' 和 '+follow_native+'。'
            item['test_refs']+='; follow_up_after_layout_history'
            item['steps']+='；另运行 --follow-up'
    atom('ARRAY-COPY','C08','阵列复制','所测画布右键菜单无对应项',bounds_ref,
         '运行 array_copy_ 测试，核对行列、负间距、整组复制和撤销',
         '原件占首格，副本独立引用，按选区外框推进',
         '原生支持 Shift+D，多选保留尺寸限制，新增 512 个对象可预览，超限拒绝',
         '仅原生验证；所测官方矩形右键菜单未见阵列命令，其他入口未知',
         source(ws+'/canvas.rs','pub fn begin_array('),'UNKNOWN','P1','E1','E4','array_copy_multi_bounds_and_limits')
    tables['features'][-1].update(native_entry='Shift+D / 画布右键',
        test_refs='array_copy_multi_bounds_and_limits; array_copy_keeps_group_and_relation_local_to_each_cell; array_copy_window')
    from gpui_parity_overlap import verify_table
    table_ref='evidence/table-official.tsv'
    touching_ref='evidence/table-touching.tsv'
    table_native='evidence/table-native.tsv'
    expected_table=verify_table(read(OUT/table_ref).splitlines())
    expected_table+=verify_table(read(OUT/touching_ref).splitlines(),touching=True)
    if read(OUT/table_native).splitlines()!=expected_table:
        raise ValueError('review table dialog defaults, positions, sizes and undo')
    table_command=next(row for row in tables['features'] if row['id']=='CMD-310')
    table_command.update(status='MATCH',model_status='MATCH',official_level='E4',native_level='E4',
        official_version='6.1.4',official_evidence=table_ref,native_evidence=table_native,
        native_source=source(ws+'/canvas.rs','pub fn table_defaults('),native_entry='对齐工具栏 n97 / 表格排列',
        test_refs='table_toolbar_round_trip; matrix_layout_window',
        steps='运行 gpui_parity_overlap.py --table regular 和 --table touching，核对初值、排列与撤销',
        expected='按位置分行、行内从左向右，按实际宽度及每行最大高度推进，尺寸不变',
        actual='16 组预填值、逐对象坐标尺寸、干净撤销一致，原生另验重做',
        acceptance='两套矩形夹具，默认参数与指定 1、2、3 列、列距 7 行距 4',
        gap='限所测普通矩形，不外推旋转、组、同位排序或弹窗外观',
        notes='官方工具栏进程内点击，另见 '+touching_ref+'。原生工作区回放及窗口预览、取消和确认。')
    exchange_ref='evidence/exchange-official.tsv'
    exchange_capture='evidence/exchange-native.txt'
    exchanged=read(OUT/exchange_ref).splitlines()
    replay=read(OUT/exchange_capture)
    if (exchanged[-1]!='PASS' or 'command\texchangePos\t交换位置\tfalse\t2' not in exchanged or
            'saved\tn71\t87.0\t30.0\t80.0\t19.0\tfalse\t2\t87,30' not in exchanged or
            'saved\tn76\t4.0\t6.0\t42.0\t20.0\tfalse\t2\t4,6' not in exchanged or
            any(part not in replay for part in ('single=disabled n71=87,30 n76=4,6 sizes=unchanged selection=2 disk=unchanged','undo=one-step redo=ok reopen=ok','exchange_position_window ... ok'))):
        raise ValueError('review exchange position captures')
    atom('POINTER-EXCHANGE','C05','双选右键交换位置','ImagePropsPanel / n71 n76',exchange_ref,'运行 --exchange 和 exchange_position_window，详见 methodology.md','交换 xy，保留尺寸、双选，保存前磁盘不变','菜单实点交换两项，一次撤销，重做保存重开坐标正确','仅验两个普通未变换对象；单选原生禁用，官方可点但无修改，多选见 CMD-382',source(ws+'/canvas.rs','pub fn exchange_positions('),'PARTIAL','P1','E3','E3','exchange_position_window')
    tables['features'][-1].update(native_evidence=exchange_capture,native_entry='GPUI VisualTestContext')
    replace_ref='evidence/replace-official.tsv'
    replace_capture='evidence/replace-native.txt'
    replaced=read(OUT/replace_ref).splitlines()
    replay=read(OUT/replace_capture)
    if not replaced or replaced[-1]!='PASS' or any(part not in replay for part in (
            'self=blocked escape=clean','cancel=clean n76 brightness 87,30 42,20 ui://nk9ejx23au3n5y disk=unchanged',
            'undo=ok redo=ok reopen=ColorPicker/ColorInput.xml','n72 inherited=55x16->30x16 undo=55x16 redo=30x16 reopen=size-omitted',
            'replace_instance_window ... ok')):
        raise ValueError('review replace instance captures')
    for ident,name,y,old,w,h,new_w in [('n76','brightness',30,'au3n69',42,20,42),('n72','color',6,'p06b7x',55,16,30)]:
        for phase in ('before','after','saved'):
            url=old if phase=='before' else 'au3n5y'
            disk='au3n5y' if phase=='saved' else old
            fields=[phase,ident,name,'87.0',f'{y}.0',f'{w if phase=="before" else new_w}.0',f'{h}.0',
                    'ui://nk9ejx23'+url,str(phase=='after').lower(),'1']
            if not any(line.split('\t')[:-1]==fields and f'src="{disk}"' in line and
                       ('size="42,20"' in line if ident=='n76' else 'size=' not in line) for line in replaced):
                raise ValueError(f'review replacement {ident} {phase}')
    atom('POINTER-REPLACE','C05','右键替换组件实例','ImagePropsPanel / n76 n72',replace_ref,'运行 --replace 和 replace_instance_window，详见 methodology.md','显式尺寸保持，缺省尺寸跟随新组件，保存前不写盘','共用选择器搜索、预览后确认，取消、Esc、自引用保护、撤销重做、保存重开通过','官方通过 ReplaceSelection 调用；未验官方选择器、组、控制器、带子项覆盖的实例或不同资源类型',source(ws+'/structure.rs','pub fn replace_instance('),'PARTIAL','P1','E3','E3','replace_instance_window')
    tables['features'][-1].update(native_evidence=replace_capture,native_entry='GPUI VisualTestContext')
    boundary=replaced.index('roundtrip\tui://2pshu6oiau3n2s\tui://nk9ejx23au3n5y')
    steps=replaced[boundary+1:-1]
    if len(steps)!=6:raise ValueError('review package transition count')
    basic_ref=('nk9ejx23','au3n5y','ColorPicker/ColorInput.xml')
    local_ref=('2pshu6oi','au3n2s','inspectors/TextPropsPanel.xml')
    for leg,(old_ref,new_ref) in enumerate([(basic_ref,local_ref),(local_ref,basic_ref)]):
        for i,phase in enumerate(('before','after','saved')):
            pkg,key,_=old_ref if phase=='before' else new_ref
            disk_pkg,disk_key,path=new_ref if phase=='saved' else old_ref
            fields=steps[leg*3+i].split('\t')
            node=fields[-1]
            if (fields[:-1]!=[phase,'n76','brightness','87.0','30.0','42.0','20.0',
                             'ui://'+pkg+key,str(phase=='after').lower(),'1'] or f'src="{disk_key}"' not in node or
                    f'fileName="{path}"' not in node or 'size="42,20"' not in node or
                    ('pkg=' in node if disk_pkg=='2pshu6oi' else 'pkg="nk9ejx23"' not in node)):
                raise ValueError(f'review package transition {leg} {phase}')
    for key,pkg in [('au3n2s','omitted'),('au3n5y','nk9ejx23')]:
        if f'REPLACE n76 src={key} pkg={pkg} undo=ok redo=ok disk=deferred reopen=ok' not in replay:
            raise ValueError('review native package transition '+key)
    atom('POINTER-REPLACE-PACKAGE','C05','替换元件时切换包引用','ImagePropsPanel / n76',replace_ref,'复验 --replace 及 replace_instance_window 的第二段','换回 Builder 时删除 pkg，换到 Basic 时补回 pkg','两次菜单替换均核对源资源、尺寸、撤销重做、保存及独立重开','官方为 ReplaceSelection 调用，未验官方自然入口和其他类型',source(ws+'/structure.rs','pub fn replace_instance('),'PARTIAL','P1','E3','E3','replace_instance_window')
    tables['features'][-1].update(native_evidence=replace_capture,native_entry='GPUI VisualTestContext')
    button_ref='evidence/button-official.tsv'
    button_capture='evidence/button-native.txt'
    button_rows=read(OUT/button_ref).splitlines()
    button_replay=read(OUT/button_capture)
    if (not button_rows or button_rows[-1]!='PASS' or len(button_rows)!=15 or
            not button_rows[7].startswith('dependent\t') or 'target="n73"' not in button_rows[7] or
            any(part not in button_replay for part in ('n74=rm0l7v title=上下 relation=n73:left-right undo=ok redo=ok disk=deferred',
                'n73=rm0l7v title=左右 dependent=n74 reopen=ok','n74=au3n5y title=上下 relation=n73:left-right reopen=ok',
                'replace_button_window ... ok'))):
        raise ValueError('review replacement button captures')
    for start,ident,old,new,title in [(1,'n74','dp4f7u','rm0l7v','上下'),(4,'n73','dp4f7u','rm0l7v','左右'),(8,'n74','rm0l7v','au3n5y','上下')]:
        for i,phase in enumerate(('before','after','saved')):
            fields=button_rows[start+i].split('\t')
            node=fields[-1]
            if (fields[:2]!=[phase,ident] or fields[5:10]!=['47.0','19.0','ui://nk9ejx23'+(new if i else old),str(i==1).lower(),'1'] or
                    f'src="{new if i==2 else old}"' not in node or f'<Button title="{title}"' not in node or
                    (ident=='n74' and 'target="n73" sidePair="left-right"' not in node)):
                raise ValueError(f'review replacement {ident} {phase}')
    atom('POINTER-REPLACE-BUTTON','C05','替换带标题和关联的按钮','ImagePropsPanel / n74 n73',button_ref,'运行 --replace-button 和 replace_button_window','保留标题覆盖、关联及实例身份','两按钮换皮，再把 n74 换为 ColorInput，保存后独立重开保留标题 XML 与关联','官方通过 API；换普通组件时官方删除按钮覆盖，原生拒绝有损操作',source(ws+'/structure.rs','fn replace_target('),'PARTIAL','P1','E3','E3','replace_button_window')
    tables['features'][-1].update(native_evidence=button_capture,native_entry='GPUI VisualTestContext')
    binding_ref='evidence/bindings-official.tsv'
    binding_capture='evidence/bindings-native.txt'
    bindings=read(OUT/binding_ref).splitlines()
    bind_replay=read(OUT/binding_capture)
    if (len(bindings)!=15 or bindings[-1]!='PASS' or 'controller="button,1"' not in bindings[1] or
            'controller=' in bindings[3] or 'icon="ui://nk9ejx23au3n3t"' not in bindings[3] or
            'icon="ui://nk9ejx23au3n3t"' not in bindings[10] or
            'BUTTON plain=TextPropsPanel blocked=button-override clean' not in button_replay or
            any(part not in bind_replay for part in ('controller=button,1 icon=ui://nk9ejx23au3n3t title=上下 relation=n73',
                'undo=ok redo=ok reopen=ok','missing-controller=blocked clean','replace_bindings_window ... ok'))):
        raise ValueError('review button binding captures')
    for rows in (bindings,button_rows):
        if (not rows[13].startswith('saved\tn74\t') or 'src="au3n2s"' not in rows[13] or
                '<Button ' in rows[13] or 'target="n73"' not in rows[13]):
            raise ValueError('review incompatible replacement')
    atom('POINTER-REPLACE-BINDINGS','C05','按钮图标与控制器替换保护','ImagePropsPanel / n74',binding_ref,'运行 --replace-bindings 和 replace_bindings_window','官方保留按钮图标，首次保存省略样本控制器属性，换普通组件移除按钮覆盖','原生保留兼容单绑定、标题、图标与关联；目标缺少控制器或非按钮时拒绝有损替换','有意保留原始绑定；未测多控制器、运行时页效果和官方为何省略该属性',source(ws+'/structure.rs','pub fn replace_instance('),'PARTIAL','P1','E3','E3','replace_bindings_window')
    tables['features'][-1].update(native_evidence=binding_capture,native_entry='GPUI VisualTestContext')
    extract_ref='evidence/confirm-component-official.tsv'
    extract_native='evidence/extract-native.txt'
    cancelled=read(OUT/'evidence/create-component-official.tsv')
    confirmed=read(OUT/extract_ref)
    extracted=read(OUT/extract_native)
    if ('closed\t2\t3\tfalse\t2' not in cancelled or not cancelled.rstrip().endswith('PASS') or
            not confirmed.rstrip().endswith('PASS') or any(part not in confirmed for part in (
                'command\tcreateCom\t转换为组件\tfalse\t2','created\ttrue\t1\ttrue\ttrue',
                'saved\tfalse\t1\tfalse\ttrue','inspectors/Component1.xml','size="125,44"','xy="0,0"','xy="83,24"')) or
            any(part not in extracted for part in ('escape=clean conflict=preserved external-parent=blocked registry=unchanged',
                'cancel=clean created=Component1.xml parent=draft n71=4,6 selection=1','undo=ok redo=ok reopen=125x44 n71=0,0 n76=83,24 pkg=nk9ejx23',
                'rejected-parent=rolled-back reference=blocked','2 passed; 0 failed'))):
        raise ValueError('review component extraction captures')
    atom('POINTER-EXTRACT','C05','右键转换为组件','ImagePropsPanel / n71 n76',extract_ref,'详见 methodology.md，回放 extract_component_window 和 extract_rollback_window','双选提取成 125×44 的同包组件，子文件先写、父文档待保存','确认、取消、资源冲突、回滚、撤销重做及重开验证通过','主干同目录，另验组件继承尺寸；另验内部关联；变换、复杂组及跨边界关联受限。撤销保留新资源，未对比官方撤销',source(ws+'/extract.rs','pub fn extract_component('),'PARTIAL','P1','E3','E3','extract_component_window')
    tables['features'][-1].update(native_evidence=extract_native,native_entry='GPUI VisualTestContext')
    inherited_ref='evidence/extract-inherited-official.tsv'
    inherited_replay='evidence/extract-inherited-native.txt'
    converted=read(OUT/inherited_ref)
    playback=read(OUT/inherited_replay)
    if (not converted.rstrip().endswith('PASS') or 'created\ttrue\t1\ttrue\ttrue' not in converted or
            'saved\tfalse\t1\tfalse\ttrue' not in converted or 'size="138,19"' not in converted or
            'id="n72" name="color" src="p06b7x" fileName="ColorPicker/ColorInputWithPreset.xml" pkg="nk9ejx23" xy="83,0"/>' not in converted or
            'extract=138x19 n72=83,0 size=omitted source=unchanged undo=ok redo=ok reopen=ok' not in playback or
            'extract_inherited_window ... ok' not in playback):
        raise ValueError('review inherited extraction captures')
    atom('POINTER-EXTRACT-INHERITED','C05','转换含继承尺寸实例的选区','ImagePropsPanel / n71 n72',inherited_ref,'运行 --extract-inherited 和 extract_inherited_window','新组件 138×19，n72 局部坐标 83,0 且省略 size','窗口操作、撤销重做与保存重开通过，源组件字节未变','仅验无变换的跨包组件；图片、复杂变换未验',source(ws+'/extract.rs','fn extraction_size('),'PARTIAL','P1','E3','E3','extract_inherited_window')
    tables['features'][-1].update(native_evidence=inherited_replay,native_entry='GPUI VisualTestContext')
    relation_ref='evidence/extract-relations-official.tsv'
    relation_native='evidence/extract-relations-native.txt'
    rel_capture=read(OUT/relation_ref)
    rel_replay=read(OUT/relation_native)
    for key,case,size,expected in [('INTERNAL','internal','105,19','内部关联一起迁入子组件'),
                                  ('INCOMING','incoming','130,70','外部对象失去关联'),
                                  ('OUTGOING','outgoing','188,70','子组件引用留在父级的目标')]:
        block=rel_capture.split('case\t'+case+'\n',1)[1].split('case\t',1)[0].splitlines()
        parent=next(l for l in block if l.startswith('parent\tsaved\t'))
        child=next(l for l in block if l.startswith('child\tsaved\t'))
        link='<relation target="n73" sidePair="left-right"/>'
        if (block[-1]!='PASS' or link in parent or (link in child)!=(case!='incoming') or f'size="{size}"' not in child or
                ('id="n73"' in child)!=(case!='outgoing') or ('id="n74"' in child)!=(case!='incoming') or
                'extract_relations_window ... ok' not in rel_replay):
            raise ValueError('review relation extraction '+case)
        member='n73' if case=='incoming' else 'n74'
        inside=case=='internal'
        marker='internal=n74->n73 side=left-right size=105x19 n74=58,0 title=上下 undo=ok redo=ok reopen=ok' if inside else f'boundary=n71+{member} menu=disabled execution=blocked parent=clean registry=unchanged'
        if marker not in rel_replay:raise ValueError('review native relation '+case)
        atom('POINTER-EXTRACT-'+key,'C05','转换组件：'+{'internal':'选区内部关联','incoming':'外部对象引用选区','outgoing':'选区引用外部对象'}[case],'ImagePropsPanel / '+case,relation_ref,'运行 --extract-relation '+case+' 和 extract_relations_window',expected,'新组件保留关联、标题，撤销重做与重开通过' if inside else '菜单禁用，调用拒绝，文件与清单不变','仅验 left-right，编辑器联动另见 POINTER-EXTRACT-LAYOUT' if inside else '有意拒绝有损转换，不自动改绑',source(ws+'/extract.rs','fn check_extraction_links('),'PARTIAL','P1','E3','E3','extract_relations_window')
        tables['features'][-1].update(native_evidence=relation_native,native_entry='GPUI VisualTestContext')
    layout_ref='evidence/extract-layout-official.tsv'
    layout_replay='evidence/extract-layout-native.txt'
    layout_rows=read(OUT/layout_ref).splitlines()
    layout_native=read(OUT/layout_replay)
    if (layout_rows[-1]!='PASS' or 'layout\tbefore\t0.0\t47.0\t58.0\t47.0\t11.0\tfalse\t58,0' not in layout_rows or
            'layout\twidened\t0.0\t59.0\t70.0\t47.0\t11.0\ttrue\t58,0' not in layout_rows or
            'layout\tsaved\t0.0\t59.0\t70.0\t47.0\t11.0\tfalse\t70,0' not in layout_rows or
            'LAYOUT n73=47->59 n74=58->70 gap=11 hit=ok undo=ok redo=ok reopen=ok' not in layout_native or
            'extract_layout_window ... ok' not in layout_native):
        raise ValueError('review extracted layout captures')
    atom('POINTER-EXTRACT-LAYOUT','C05','提取后右边缘关联联动','NumericInput n73 / n74',layout_ref,'--extract-relation layout 与 extract_layout_window','目标加宽 12，关联对象右移 12，间距保持 11','手柄拖动、命中范围、一步撤销、重做和重开通过','官方 SetProperty，未验官方手柄；原复选框未能改宽，使用 NumericInput 对照',source(ws+'/relations.rs','fn linked_transform('),'PARTIAL','P1','E3','E3','extract_layout_window')
    tables['features'][-1].update(native_evidence=layout_replay,native_entry='GPUI VisualTestContext')
    group_ref='evidence/extract-group-official.tsv'
    group_replay='evidence/extract-group-native.txt'
    grouped=read(OUT/group_ref).splitlines()
    group_native=read(OUT/group_replay)
    group_child=next(l for l in grouped if l.startswith('child\tsaved\t'))
    if (grouped[-1]!='PASS' or group_child.count('group="ctxgroup"')!=2 or 'target="n73" sidePair="left-right"' not in group_child or
            '<group id="ctxgroup" name="checks" xy="0,0" size="105,19"' not in group_child or
            'GROUP member-only=blocked locked-member=blocked registry=unchanged' not in group_native or
            'GROUP instance=n73 size=105x19 members=0,0;58,0 group=preserved relation=ok undo=ok redo=ok reopen=ok' not in group_native or
            'extract_group_window ... ok' not in group_native):
        raise ValueError('review group extraction captures')
    atom('POINTER-EXTRACT-GROUP','C05','整组转换为组件','ImagePropsPanel / ctxgroup',group_ref,'--extract-group 与 extract_group_window','整组提取，保留组节点、成员属性及关联','画布点成员选择组，右键提取、撤销重做、保存重开通过','限普通单层组；官方预选组，未验自然点选或自动布局',source(ws+'/extract.rs','fn extraction('),'PARTIAL','P1','E3','E3','extract_group_window')
    tables['features'][-1].update(native_evidence=group_replay,native_entry='GPUI VisualTestContext')
    advanced_ref='evidence/extract-advanced-official.tsv'
    advanced_capture='evidence/extract-advanced-native.txt'
    advanced=read(OUT/advanced_ref)
    replay=read(OUT/advanced_capture)
    variants=[('nested','嵌套组','105,19','58,0','group="innerGroup"','extract_nested_group_window'),
              ('horizontal','横向布局组','105,19','58,0','layout="hz" colGap="11"','extract_horizontal_group_window'),
              ('vertical','纵向布局组','47,43','0,24','layout="vt" lineGap="5"','extract_vertical_group_window'),
              ('rotate','旋转实例','125,44','83,24','rotation="30"','extract_rotation_window'),
              ('scale','缩放实例','125,44','83,24','scale="1.5,2"','extract_scale_window')]
    for case,title,size,xy,attribute,test in variants:
        lines=advanced.split('case\t'+case+'\n',1)[1].split('case\t',1)[0].splitlines()
        child=next(l for l in lines if l.startswith('child\tsaved\t'))
        if case in ('rotate','scale'):
            marker='TRANSFORM '+attribute.replace('"','')+' component=125x44 n76=83,24 size=42,20 history=ok reopen=ok'
        else:
            marker=f'GROUP mode={case} size={size} n74={xy} hierarchy=ok relation=ok history=ok reopen=ok'
        if (lines[-1]!='PASS' or f'<component size="{size}">' not in child or f'xy="{xy}"' not in child or
                attribute not in child or marker not in replay or test+' ... ok' not in replay):
            raise ValueError('review extraction '+case)
        atom('POINTER-EXTRACT-'+case.upper(),'C05',title+'转换为组件','ImagePropsPanel / '+case,advanced_ref,'见 methodology.md，运行 '+test,'保留层级或变换，提取尺寸 '+size,'画布右键提取，撤销重做及保存重开通过','已验固定样本的文档结构和坐标，未验布局重排和变换后像素',source(ws+'/extract.rs','fn extraction('),'PARTIAL','P1','E3','E3',test)
        tables['features'][-1].update(native_evidence=advanced_capture,native_entry='GPUI VisualTestContext')
    menuref='evidence/assets-menu.tsv'
    events=['asset-added','asset-click:string:rea_parity_asset','asset-removed']
    if read(OUT/menuref).splitlines() != (['official\tversion\t6.1.4']+['official\t'+s for s in events+['PASS']]+['native\t'+s for s in events]):
        raise ValueError('review assets menu trace')
    for key,title,result in [('MENU-assets','查询资源菜单','返回 assets 子菜单'),
                             ('MENU-assets-ADD','注册资源命令','AddItem 成功，注册命令可派发'),
                             ('MENU-assets-ARG','菜单回调参数','string:rea_parity_asset'),
                             ('MENU-assets-REMOVE','撤销菜单注册','RemoveItem 调用正常返回')]:
        if key!='MENU-assets':
            atom(key,'F13',title,'App.menu',menuref,'运行 parity_assets.lua',result,result,'同一 Lua 插件',env)
        row=next(r for r in tables['features'] if r['id']==key)
        row.update(official_evidence=menuref,native_evidence=menuref,expected=result,actual=result,
                   status='MATCH',model_status='MATCH',test_refs='official_assets_menu_lifecycle',
                   native_source=env,native_entry='Plugin::load / click / unload',official_level='E4',native_level='E4',
                   acceptance=result,submodule='资源插件菜单',object_type='assets',impact='插件命令兼容',
                   gap='官方 Invoke 与原生 click；未核对鼠标入口或卸载后菜单外观')
    # The same saved XML and 6.1.4 readback are paired only on the persisted fields.
    from xml.etree import ElementTree as ET
    saved='evidence/resources-native.xml'
    reopened='evidence/resources-official.tsv'
    display=ET.parse(OUT/saved).getroot().find('displayList')
    button=display.find("component[@name='sourceButton']")
    listing=display.find("list[@name='choices']")
    item,=listing.findall('item')
    icon=button.find('Button').attrib['icon']
    template=listing.attrib['defaultItem']
    if (icon,template,listing.attrib['selectionMode'],listing.attrib['autoItemSize'],item.attrib['title']) != (
            'ui://nk9ejx23gcza19','ui://nk9ejx23au3n6q','multiple','false','Sample') or 'url' in item.attrib:
        raise ValueError('review resource fixture and item inheritance')
    if read(OUT/reopened).splitlines()!=['version=6.1.4',
            '\t'.join(['button','ui://'+button.attrib['pkg']+button.attrib['src'],icon,icon]),
            '\t'.join(['list',template,'multiple','false','1']),
            '\t'.join(['item',template,item.attrib['title']]),'PASS']:
        raise ValueError('resource readback differs from saved XML')
    for key,old,title,value in [
            ('ICON','I06a','跨包按钮图标与内部装载器',icon),
            ('ITEM','I07a','列表默认模板和无独立 URL 条目的实例化',template+' · Sample'),
            ('MODE','I07a','列表多选模式','multiple'),
            ('SIZE','I07a','关闭列表项自动尺寸','autoItemSize=false → autoResizeItem=false')]:
        atom('REOPEN-'+key,old,title,'Builder/RefreshButton',reopened,
             '执行 gpui_p0_reopen.py --resources，在同一副本读回 '+title,value,value,
             '仅限本样本的保存与官方对象读回；未核对像素、官方选择器或运行时',
             source(ws+'/tests.rs','fn p0_prepare_resources('),'MATCH','P1','E4','E4','p0_prepare_resources')
        tables['features'][-1].update(native_evidence=saved,model_status='MATCH',reopen_status='MATCH',
            notes=tables['features'][-1]['gap'],submodule='REOPEN',object_type=button.tag if old=='I06a' else 'list',
            impact='跨包引用保存后能否正确解析',native_entry='GPUI Workspace → flush_tabs')

    # Recheck existing P0 rows in place. Publish evidence is scoped to the named files.
    trash='evidence/p0-refs-native.txt'
    protection=read(OUT/trash)
    if 'PROTECTED ' not in protection or 'parity_cross_refs_probe ... ok' not in protection or 'asset files unchanged' not in protection:
        raise ValueError('review cross-package trash protection')
    cmdindex['CMD-25'].update(actual='Builder/ImagePropsPanel.n72 引用 Basic/p06b7x 时移入回收站被拒绝，assets 文件清单和内容不变',
        native_level='E3',native_evidence=trash,native_source=source(ws+'/tests.rs','fn parity_cross_refs_probe('),
        test_refs='parity_cross_refs_probe',gap='原生引用保护通过；待官方资源菜单删除、提示与还原对照',
        notes='隔离副本调用 trash_resource，未点击官方菜单')
    artref='evidence/p0-artifacts.tsv'
    artifacts={(sample,name):(size,digest) for sample,name,size,digest in
               (line.split('\t') for line in read(OUT/artref).splitlines()[1:])}
    from hashlib import sha256
    for sample,name in artifacts:
        size,digest=artifacts[sample,name]
        if len(digest)!=64 or not all(c in '0123456789abcdef' for c in digest):raise ValueError(name)
        if sample in ('branch','branch2') and name.endswith('.bytes'):
            raw=(BASE/'crates/fgui-publish/tests/fixtures'/sample/'golden'/name).read_bytes()
            if (str(len(raw)),sha256(raw).hexdigest())!=(size,digest):raise ValueError(name)
    if (sum(s=='CocosCreator' and n.endswith('.png') for s,n in artifacts)!=8 or
        not {('CocosCreator','Basic.bytes'),('CocosCreator','Builder.bytes'),('branch','merged.bytes'),
             ('branch','merged_atlas0.png'),('branch','separate.bytes'),('branch2','separate.bytes')}<=artifacts.keys()):
        raise ValueError('incomplete P0 publish evidence')
    for key,test,entry,expected,scope in [
        ('FLOW-P05-02','p1_official_ui_packages','CocosCreator Basic / Builder',
         '两份定义逐字节一致，8 张图集解码 RGBA 一致','非方形旋转切片 Basic 23、Builder 120；不含运行时'),
        ('FLOW-P06-01','p1_branch_matches_official_definition_and_atlas','Branch / dev merged',
         'dev 覆盖主干，merged.bytes 与图集 RGBA 一致','仅 dev 单分支同名覆盖；未验 SDK 取图')]:
        row=cmdindex[key]
        row.update(official_entry='PublishHandler / '+entry,official_evidence=artref,native_evidence=artref,
                   native_source=source(ws+'/tests.rs','fn '+test+'('),expected=expected,actual=expected,
                   prerequisites=entry,steps='单包和全部包分别完整发布、仅发定义；对照官方基准文件',
                   acceptance=expected,gap=scope,notes='沿用官方产物，原生重跑；见 methodology.md',
                   status='MATCH',publish_status='MATCH',official_level='E4',native_level='E4',test_refs=test)
    separate=cmdindex['FLOW-P06-02']
    separate.update(official_entry='PublishHandler / separate',official_evidence=artref,native_evidence=artref,
                    native_source=source(ws+'/catalog.rs','pub fn publish_separate('),
                    steps='切换独立发布，分别测试当前包、全部包、完整及仅定义输出',
                    acceptance='单、双分支定义和主干、分支图集与官方一致',
                    expected='主干与分支引用保留在独立发布定义中',actual='单、双分支定义逐字节一致，5 张图集 RGBA 一致',
                    gap='仅限仓库分支基准；未验证 SDK 加载',native_entry='发布设置 → 分支：独立发布主干和全部分支',
                    status='MATCH',publish_status='MATCH',official_level='E4',native_level='E4',
                    notes='只判定产物；基准版本未重新采集',test_refs='separate_branch_official_outputs; separate_publish_window')
    menu_ref='evidence/menus-official.tsv'
    menu_native='evidence/menus-native.tsv'
    menu_trace={}
    for line in read(OUT/menu_ref).splitlines():
        case,role,stage,*values=line.split('\t')
        if stage=='edit':continue
        if (case,stage) in menu_trace:raise ValueError('duplicate menu sample '+case)
        menu_trace[case,stage]=values
    results={}
    for line in read(OUT/menu_native).splitlines():
        tag,case,*values=line.split('\t')
        if tag not in ('MENU','TRASH') or case in results:raise ValueError('invalid native menu sample')
        results[case]=values
    for no,cmd,cases,scope in [
        ('13','close',('close-clean','close-btnCancel','close-btnNo','close-btnYes'),'右键第二页，关闭激活页；取消保留，确认后回到第一页'),
        ('351','save',('save',),'仅保存激活的第二页，其余三份仍脏'),
        ('352','saveAll',('saveAll',),'四份修改全部保存，仍激活第二页')]:
        for case in cases:
            if (menu_trace[case,'start'][:2]!=['6.1.4',case] or menu_trace[case,'PASS']!=[] or
                menu_trace[case,'command'][0]!=cmd or menu_trace[case,'command'][-1]!='false' or
                menu_trace[case,'before'][0]!='dirty,dirty,dirty,dirty,clean' or
                results.pop(case)!=[*menu_trace[case,'after'],*menu_trace[case,'final']]):
                raise ValueError('review menu outcome '+case)
            if case.startswith('close-btn') and (menu_trace[case,'prompt'][1]!='ImagePropsPanel' or
                    menu_trace[case,'pending']!=menu_trace[case,'before']):raise ValueError(case)
        row=cmdindex['CMD-'+no]
        row.update(official_entry='Document View / close' if no=='13' else 'file.'+cmd,official_evidence=menu_ref,
            native_entry='标签右键 → 关闭' if no=='13' else '文件 → '+('保存' if no=='351' else '全部保存'),
            native_source=source(desk+'/stage/window_tests.rs','async fn batch_close_window('),
            official_level='E4',native_level='E4',native_evidence=menu_native,test_refs='batch_close_window',
            prerequisites='五个标签，前四个修改，第五个干净',steps=scope,expected=scope,actual=scope,
            acceptance='标签存留、脏标记、激活项与磁盘文本相同',status='MATCH',model_status='MATCH',persistence_status='MATCH',
            notes='仅正常菜单操作，外改与文件锁见 SAVE-API 和 FLOW-F08',gap='仅五标签样本；外部冲突单列')
    if (menu_trace['delete-no','final']!=['True','True','True','-'] or
        menu_trace['delete-yes','final'][:3]!=['False','False','True'] or
        any(menu_trace[k,'command'][0]!='ui://nk9ejx23p06b7x' or menu_trace[k,'PASS']!=[] for k in ('delete-no','delete-yes')) or
        '正在引用该资源' not in results.pop('blocked')[0] or results):raise ValueError('review cross-package trash')
    cmdindex['CMD-25'].update(official_entry='LibraryView.contextMenu.delete',official_evidence=menu_ref,official_level='E4',
        native_source=source(desk+'/stage/window_tests.rs','async fn cross_package_trash_window('),
        native_level='E4',native_evidence=menu_native,test_refs='cross_package_trash_window; parity_cross_refs_probe',
        status='DIFFERENT',persistence_status='DIFFERENT',expected='取消不写盘；确认删除文件及登记，Builder 仍引用该 ID',
        actual='拒绝移入回收站，提示引用包、组件与节点；文件和登记保留',
        steps='选中 Basic/ColorInputWithPreset，分别取消和确认删除；读回登记和 ImagePropsPanel.n72',
        acceptance='保留原生引用保护，拒绝产生悬空引用',gap='有意保护跨包引用',notes='仅主干隔离样本，不代表分支与运行时')
    tabs='evidence/tabs-official.tsv'
    native_tabs='evidence/tabs-native.tsv'
    samples={}
    for line in read(OUT/tabs).splitlines():
        case,role,stage,*values=line.split('\t')
        if stage=='edit':continue
        if (case,stage) in samples:raise ValueError('duplicate tab sample '+case)
        samples[case,stage]=values
    results={}
    for line in read(OUT/native_tabs).splitlines():
        tag,case,*values=line.split('\t')
        if tag!='TABS' or case in results:raise ValueError('invalid native tab sample '+case)
        results[case]=values
    for no,cmd,scope in [('14','closeOthers','保留当前激活的第五页，询问前四页'),
                         ('15','closeAll','关闭全部，询问前四页'),
                         ('428','closeRight','以右键第二页为界，仅询问右侧的第三、四页')]:
        for choice in ('btnCancel','btnNo','btnYes'):
            case=cmd+'-'+choice
            if (samples[case,'start'][:2]!=['6.1.4',case] or samples[case,'command'][0]!=cmd or
                samples[case,'PASS']!=[] or samples[case,'before']!=samples[case,'pending'] or
                results.pop(case)!=[samples[case,'prompt'][1],*samples[case,'after'],*samples[case,'final']]):
                raise ValueError('review batch close '+case)
        cmdindex['CMD-'+no].update(official_entry='Document View / '+cmd,official_evidence=tabs,official_level='E4',
            native_entry='标签右键',native_source=source(desk+'/stage/window_tests.rs','async fn batch_close_window('),
            actual=scope,expected=scope,acceptance='确认清单、标签存留、脏标记、激活文档与写盘范围一致',
            prerequisites='五个标签，前四个有修改，第五个激活，右键第二个',steps='依次独立回放取消、放弃和保存',
            native_level='E4',test_refs='batch_close_window',native_evidence=native_tabs,status='MATCH',
            model_status='MATCH',persistence_status='MATCH',gap='仅五标签三种选择；外改拒写为原生专项',
            notes='逐项核对确认清单、标签、激活项和磁盘文本；不含保存失败时的官方行为')
    if results:raise ValueError('unexpected batch cases')
    for i,actual,gap in [('01','同字段外改后拒写，磁盘与本地输入均保留','待双进程及官方提示实测'),
                         ('02','显式合并保留本地文本和磁盘坐标，保存前不改磁盘','官方直接保存覆盖坐标；显式合并入口未验'),
                         ('03','选择本地再撤销恢复磁盘文本，磁盘字节未改','待官方解决冲突后同手势撤销')]:
        row=cmdindex['FLOW-F08-'+i]
        row.update(actual=actual,gap=gap,native_entry='Workspace::merge_external / flush_tabs',
                   native_source=source(ws+'/tests.rs','fn conflict_merge_rebases_without_overwriting_disk('),
                   native_level='E3',native_evidence='evidence/save.tsv',test_refs='parity_save_probe; conflict_merge_rebases_without_overwriting_disk',
                   notes='外写模拟，不能代替双进程或官方菜单')
    documents='evidence/documents.tsv'
    trace={}
    for line in read(OUT/documents).splitlines():
        mode,role,stage,*values=line.split('\t')
        if (mode,role,stage) in trace:raise ValueError('duplicate document sample')
        trace[mode,role,stage]=values
    for mode in ('same','split','btnCancel','btnNo','btnYes','revert'):
        for role in ('A','B') if mode in ('same','split') else ('local',):
            if trace[mode,role,'start'][:3]!=['6.1.4',mode,role] or trace[mode,role,'PASS']!=[]:
                raise ValueError('incomplete document probe '+mode)
            if trace[mode,role,'open'][:6]!=['true','false','颜色','4.0','颜色','4,6']:
                raise ValueError('unexpected starting document '+mode)
        final='edit-B' if mode in ('same','split') else 'edit-local' if mode=='btnYes' else '颜色'
        if trace[mode,'disk','final']!=[final,'4,6']:raise ValueError('review disk '+mode)
        if mode in ('same','split'):
            first=['edit-A','4,6'] if mode=='same' else ['颜色','14,6']
            if (trace[mode,'A','start'][-1]==trace[mode,'B','start'][-1] or
                trace[mode,'A','after-save'][4:6]!=first or trace[mode,'B','before-save'][4:6]!=first or
                trace[mode,'B','after-save'][:7]!=['true','false','edit-B','4.0','edit-B','4,6','1']):
                raise ValueError('review concurrent save '+mode)
        elif mode=='revert':
            if any(trace[mode,'local',k][:7]!=['true','false','颜色','4.0','颜色','4,6','1'] for k in ('invoked','after-revert')):
                raise ValueError('review revert')
        else:
            expected=['true','true','edit-local'] if mode=='btnCancel' else ['false','nil','nil']
            if trace[mode,'local','prompt'][2]!=mode or trace[mode,'local','after-close'][:3]!=expected:
                raise ValueError('review close '+mode)
    for key,expected in [('FLOW-F08-01','B 后保存覆盖 A 文本，未见冲突提示'),('FLOW-F08-02','B 仅改文本，后保存仍把 A 的 14,6 恢复为 4,6')]:
        cmdindex[key].update(official_entry='两个官方进程 / file.save',official_evidence=documents,official_level='E4',
            expected=expected,status='DIFFERENT',persistence_status='DIFFERENT',gap='官方后写覆盖；原生拒写保护并提供显式合并',
            steps='同时打开同一副本，双方修改后 A 先保存，B 等待 3 秒再保存',acceptance='保留原生防覆盖策略，核对双方写盘结果',
            notes='官方真实双进程；原生使用隔离外写模拟，未对比窗口焦点')
    undo_ref='evidence/undo-official.tsv'
    undo_native='evidence/undo-native.tsv'
    moves={}
    for line in read(OUT/undo_ref).splitlines():
        mode,role,step,*values=line.split('\t')
        if mode!='undo' or (role,step) in moves:raise ValueError('duplicate undo sample')
        moves[role,step]=values
    if (moves['A','start'][-1]==moves['B','start'][-1] or moves['A','PASS'] or moves['B','PASS'] or
        moves['A','after-save'][5]!='14,6' or moves['B','before-save'][5]!='14,6' or
        moves['B','after-save'][5]!='24,6' or moves['disk','final']!=['颜色','24,6'] or
        moves['B','after-undo']!=moves['B','settled'] or moves['B','after-undo'][1:6]!=['true','颜色','4.0','颜色','24,6'] or
        moves['B','reopened'][1:6]!=['false','颜色','24.0','颜色','24,6']):raise ValueError('review official undo')
    stages=[line.split('\t') for line in read(OUT/undo_native).splitlines()]
    if stages!=[['MOVE',*row] for row in [('before-save','24,6','true','14,6'),('conflict','24,6','true','14,6'),
            ('after-save','24,6','false','24,6'),('after-undo','14,6','true','24,6'),('reopened','24,6','false','24,6')]]:
        raise ValueError('review native undo')
    cmdindex['FLOW-F08-03'].update(official_entry='两个官方进程 / file.save → history.Undo',official_evidence=undo_ref,
        native_entry='两个 Workspace / 冲突选择本地 → 保存 → 撤销',native_evidence=undo_native,
        native_source=source(ws+'/tests.rs','fn concurrent_move_undo_uses_external_baseline('),
        prerequisites='两端在 n71 原始 x=4 时分别移动 +10 和 +20',steps='A 先保存，B 保留本地并保存，撤销一次后放弃未保存修改并重开',
        expected='官方直接覆盖，撤销到 x=4；磁盘和重开均为 24',actual='原生先拒写，选择本地后保存，撤销到 x=14；磁盘和重开均为 24',
        gap='撤销基线不同；官方样本没有显式解决对话框',acceptance='原生保留外部基线，撤销不改磁盘',status='DIFFERENT',
        undo_status='DIFFERENT',reopen_status='MATCH',official_level='E4',native_level='E4',test_refs='concurrent_move_undo_uses_external_baseline',
        notes='比较同字段竞争保存后撤销结果；官方双进程，原生两个独立工作区。未验证官方手选冲突解决')
    native_doc='evidence/documents-native.tsv'
    outcomes={}
    for line in read(OUT/native_doc).splitlines():
        tag,mode,opened,dirty,text_value,disk=line.split('\t')
        if tag!='DOCUMENT' or mode in outcomes:raise ValueError('invalid document result '+mode)
        outcomes[mode]=[opened,dirty,text_value,disk]
    for mode in ('btnYes','btnNo','btnCancel','revert'):
        state=trace[mode,'local','after-revert' if mode=='revert' else 'after-close']
        if outcomes[mode]!=state[:3]+[state[4]]:raise ValueError('review document outcome '+mode)
    if outcomes['revert-cancel']!=outcomes['btnCancel'] or outcomes['save-conflict']!=['true','true','edit-local','remote']:
        raise ValueError('review unsaved document protection')
    for key,entry,label in [('CMD-353','QueryToCloseDocument','关闭当前'),('CMD-475','file.discardChanges','还原文件')]:
        if not any(m['menu']=='文件' and m['title']==label for m in tables['native-menu']):
            raise ValueError('missing document menu '+label)
        row=cmdindex[key]
        row.update(official_entry=entry,official_evidence=documents,official_level='E4',
                   native_entry='文件 → '+label,native_level='E4',native_evidence=native_doc,
                   native_source=source(desk+'/stage/window_tests.rs','fn document_confirm_window('),
                   test_refs='document_confirm_window',model_status='MATCH',persistence_status='MATCH',
                   prerequisites='ImagePropsPanel.n71 文本从颜色改为 edit-local，尚未保存',
                   steps='执行'+label+'，逐项核对标签是否存在、脏标记、内存文本和磁盘文本')
    closed='取消保留脏标签；放弃关闭不写盘；保存写盘后关闭'
    cmdindex['CMD-353'].update(status='MATCH',expected=closed,actual=closed,acceptance=closed,
        gap='仅单标签关闭结果；不含多标签、未提交输入和按钮文案',notes='官方 QueryToCloseDocument 与原生文件菜单；三种选择逐项比较')
    cmdindex['CMD-475'].update(status='DIFFERENT',interaction_status='DIFFERENT',
        expected='立即恢复原文并清除脏标记，未见确认框',actual='有修改时先确认；取消保留输入，确认后恢复原文并清除脏标记',
        acceptance='确认后与官方最终状态一致，取消或读盘失败时保留草稿',gap='原生有意增加放弃修改确认',
        notes='还原后模型和磁盘结果一致；原生保留二次确认，损坏 XML 不清除草稿')

    # Preserve the official evidence level: exercising a GPUI field does not verify its official counterpart.
    windows=read(SRC/'desktop/stage/window_tests.rs')
    observations={}
    def observed(ids,test,actual):
        if 'fn '+test+'(' not in windows:raise ValueError('missing window test '+test)
        for key in ids.split():
            if key in observations:raise ValueError('duplicate observation '+key)
            observations[key]=(test,actual)
    def panel(name,keys,test,actual):
        for key in keys.split():
            observed(name+'PropsPanel.'+key,test,actual)
    observed('BIND-0306 CMD-105','component_path_window','Ctrl+Shift+V 跨组件原位粘贴，缩放 1.5 下坐标仍为 0,0，撤销重做通过')
    observed('BIND-0004 CMD-1','mouse_ux_window','Ctrl+X 剪切选区，撤销恢复干净状态')
    observed('CMD-10','replace_instance_window','组件右键 → 替换元件，搜索预览后 Enter 确认；覆盖保护另见 POINTER-REPLACE 系列')
    observed('CMD-238','extract_component_window','画布右键 → 转换为组件；层级、变换和关联边界见 POINTER-EXTRACT 系列')
    observed('FLOW-I06-01','instance_controls_window','装载器按包名和图片名搜索，绑定跨包 URL 后解绑，撤销恢复原 URL')
    observed('FLOW-I06-02','instance_controls_window','实例初始页切换为 state,q，源组件未变')
    panel('Loader','url','instance_controls_window','图片来源选择器：搜索、绑定、解除与撤销')
    panel('Button','title icon','instance_controls_window','按钮实例标题和图标局部覆盖，恢复跟随及保存重开；仅实例入口')
    panel('List','defaultItem selectionMode','instance_controls_window','默认模板按包搜索、预览选用；选择模式切换为多选，字段读回见 REOPEN 系列')
    panel('ListItem','icon selectedIcon','instance_controls_window','第二项独立设置普通与选中图标，解除普通图标后撤销、保存重开')
    panel('Basic','width height aspectLocked','inspector_special_window','单选显式尺寸比例锁，宽高联动、越界拒绝与撤销')
    panel('Basic','pivotX pivotY','inspector_special_window','九点轴心选择，回读 pivot=1,0.5')
    panel('Text','font fontSize','inspector_special_window','字号预设选 16，字体恢复默认')
    panel('Text','singleLine autoSize','inspector_text_effects_window','单行开关、缩小适应、自动高度及默认尺寸切换')
    panel('TextEffect','stroke strokeSize strokeColor shadow shadowX shadowY','inspector_text_effects_window','描边宽度 2、颜色 #FF0000，阴影偏移 6,-4；检查预览、撤销及重开')
    clip_menu='evidence/clipboard-menu-official.tsv'
    menu_trace=read(OUT/clip_menu).splitlines()
    if menu_trace!=[
        "version\t6.1.4\t200.0\t120.0\t106.0\t66.000030517578",
        "menu-all\t7\t5\tfirst:10,10;second:50,30;locked:120,10;hidden:150,10;pair:15,80",
        "menu-copy\t7\t2\tsecond:50,30;first:10,10",
        "menu-paste\t9\t2\tfirst:66,46;second:106,66",
        "menu-repeat\t11\t2\tfirst:66,46;second:106,66",
        "PASS",
        "disk\t11\t10,10;50,30;120,10;150,10;15,80;45,80;15,80;66,46;106,66;66,46;106,66"
    ]:
        raise ValueError('review edit menu selection and paste')
    clip_ref='evidence/clipboard-official.tsv'
    clip={line.split('\t')[0]:line.split('\t')[1:] for line in read(OUT/clip_ref).splitlines()}
    if (clip['version'][:3]!=['6.1.4','200.0','120.0'] or [round(float(x)) for x in clip['version'][3:]]!=[106,66] or
            clip['all']!=['4','4','first:10,10;second:50,30;locked:120,10;hidden:150,10'] or
            clip['copy']!=['4','2','second:50,30;first:10,10'] or
            clip['paste']!=['6','2','first:10,10;second:50,30'] or clip['repeat']!=['8','2',clip['paste'][2]] or
            clip['center']!=['10','2','first:66,46;second:106,66'] or clip['center']!=clip['settled'] or
            clip['undo'][:2]!=['4','0'] or clip['disk']!=['4','10,10;50,30;120,10;150,10'] or 'PASS' not in clip):
        raise ValueError('review clipboard capture')
    # Distinguish the observable scope of an assertion from a confirmed parity result.
    for row in tables['features']:
        key=row['id']
        if key=='BIND-0005':
            row.update(status='UNKNOWN')
        if key.startswith('CMD-') and '没有已审核的映射' in row['actual']:
            row.update(native_level='E1',notes='未定位静态标题，不能排除其他入口')
        if key.startswith('FIELD-'):
            row['native_level']='E1'
            row['notes']='字符串、属性白名单与控件对应关系需单独确认'
        if key.startswith('BIND-'):
            row['notes']='E3 只证明快捷键注册，GPUI 侧仅限定 canvas_key 分发路径'
        if key.startswith('MENU-'):
            row['notes']=row['gap'] if key.startswith('MENU-assets') else '本条对比子菜单内部名称查询，不涉及菜单点击'
        if key.startswith(('PAIR-','SWEEP-')) or key in ('DOC-INIT','DOC-SELECT'):
            row['notes']='仅比较同一批资源打开时的同步 API 回读，不计入视觉或交互通过数'
        if key=='CMD-104':
            row.update(official_entry='Document.Paste(nil,true)',official_evidence=clip_ref,official_level='E4',
                       native_entry='画布右键 → 粘贴到中心位置',native_source=source(ws+'/canvas.rs','pub fn paste_centered('),
                       prerequisites='200×120；两矩形 10,10 / 50,30，尺寸 20×20 / 40×20',
                       steps='逆序选中两个矩形复制，以画布坐标 106,66 为视口中心粘贴',
                       expected='两副本选中，坐标 66,46 和 106,66',actual='副本选中与坐标一致；支持视口平移、缩放',
                       native_level='E4',status='PARTIAL',test_refs='clipboard_official_geometry; clipboard_center_window',
                       gap='官方经 API 验证，菜单和快捷键未对照；原生限明确尺寸、无受控变换',
                       notes='仅比较两矩形的坐标和副本选区，不含新名称及多次粘贴的撤销合并',acceptance='同视口中心的副本位置及选区一致')
        if key in ('CMD-5','CMD-3','CMD-2'):
            action={'CMD-5':'selectAll','CMD-3':'paste','CMD-2':'copy'}[key]
            result={'CMD-5':'7 层选中 5 项，包含隐藏和锁定对象，闭合组只选组本身',
                    'CMD-3':'视口中心 106,66；两次粘贴各选中两个副本，均落在 66,46 与 106,66',
                    'CMD-2':'反序选择的两个矩形均进入剪贴板，两次粘贴后相对位置不变'}[key]
            row.update(official_entry='编辑菜单 / '+action,official_evidence=clip_menu,official_level='E4',
                       native_entry='画布 / '+action,native_level='E3',native_evidence='progress.md',
                       test_refs='clipboard_edit_menu_scope; clipboard_center_window',status='PARTIAL',
                       native_source=source(ws+'/tests.rs','fn clipboard_edit_menu_scope('),
                       steps='七层组件全选，再选第二、第一矩形，复制并连续粘贴两次',expected=result,actual=result,
                       acceptance=result,gap='编辑菜单与原生工作区样本一致，未核对官方键盘焦点和其他选区',
                       notes='仅比较成员集合与坐标；不含副本命名和历史合并')
        if key in ('BIND-0005','BIND-0003','BIND-0002'):
            row.update(actual={'BIND-0005':'Ctrl+A 在当前层级全选，包含隐藏和锁定层','BIND-0003':'Ctrl+V 在视口中心粘贴，无法确定外框时保留原坐标','BIND-0002':'Ctrl+C 复制当前选区'}[key],
                       native_level='E3',test_refs='clipboard_center_window',gap='官方编辑菜单已验，未验证按键分发',notes=clip_menu)
        if key in ('CMD-105','BIND-0306'):
            row.update(test_refs='clipboard_center_window',gap='官方 Paste(nil,false) 保留原坐标，待核对原位命令与按键',notes=clip_ref+'；原生 Ctrl+Shift+V 保留原坐标')
        if key in ('CMD-23','BIND-0006'):
            row.update(actual='画布 Ctrl+Shift+A 清空选区，保留文档剪贴板',native_source=source(desk+'/stage.rs','(true, true, "a") => Some("clear")'),native_level='E3',test_refs='clipboard_center_window',gap='原生窗口已验，待官方同手势对照')
        if key in ('BIND-0005','BIND-0006'):
            trace='evidence/focus-keys-native.tsv'
            diagnostic='evidence/focus-keys-official.tsv'
            if (read(OUT/trace).splitlines()!=["focus-key\tcanvas\tctrl-a\t3\t-","focus-key\tcanvas\tctrl-shift-a\t0\t-","focus-key\tinput\tctrl-a\t1\t0:4:4","focus-key\tinput\tctrl-shift-a\t1\t0:4:4"] or
                read(OUT/diagnostic).splitlines().count('unavailable\tlive-modifiers')!=4):
                raise ValueError('review keyboard focus evidence')
            row.update(status='PARTIAL',native_evidence=trace,native_level='E3',
                       test_refs='selection_shortcut_focus_window; clipboard_center_window',
                       actual=('画布全选三项；名称框全选文字，画布保留单选' if key=='BIND-0005' else '画布清空选区；名称框按键后文字仍全选，画布保留单选'),
                       gap='官方进程内事件修饰位与实时按键状态不同，未验证实际键盘分发',
                       notes=diagnostic+' 仅为修饰键诊断，不作为快捷键结果')
        lookup=row['feature'].replace(' · ','.') if key.startswith('FIELD-') else key
        if lookup in observations:
            test,actual=observations.pop(lookup)
            row.update(actual=actual,native_level='E3',test_refs=test,native_evidence='progress.md',
                       native_source=source(desk+'/stage/window_tests.rs','fn '+test+'('),
                       gap='原生样本已验证；待官方同操作对照',notes='仅原生窗口结果，参见 progress.md')
            if key.startswith('CMD-'):row['native_entry']=actual
        if lookup=='Loader3DPropsPanel.url':
            row.update(actual='骨骼来源选择器限定 Spine 和 DragonBones，支持解除绑定',native_level='E2',
                       native_source=source(desk+'/resource_picker.rs','Self::Skeleton => matches!'),
                       gap='待核对选择、依赖缺失提示和重开',notes='静态入口与资源过滤')
        if row['status']=='MATCH':
            if (row['official_level'],row['native_level'])!=('E4','E4'):raise ValueError('unpaired MATCH '+key)
            for ref in ('native_evidence','official_evidence'):
                if not row.get(ref) or not (OUT/row[ref]).is_file():raise ValueError('missing pair evidence '+key)
            axis='publish_status' if row['legacy_id'] in ('P05','P06','P07') else 'model_status'
            if row.get(axis)!='MATCH' or not row.get('test_refs'):raise ValueError('needs paired regression '+key)
        if row['status'] in ('MISSING','DIFFERENT','PARTIAL') and row['native_level'] not in ('E2','E3','E4'):
            raise ValueError('unsupported native claim '+key)
        if row['status']!='UNKNOWN' and row['official_level']=='E0':raise ValueError('no official evidence '+key)
        if row['status']=='UNKNOWN' and '没有已审核的映射' in row['actual']:
            row['gap']='需核对工具栏、右键、快捷键、动态菜单及其触发条件'
    if observations:raise ValueError('unmapped window evidence: '+str(list(observations)))
    files['decisions.md']='# 已给判断的逐项证据\n\n仅展示有状态判断的条目。匹配仅指列出的同样本查询、插件调用或发布轴；缺失包括明确限制的插件接口。来源 ID 需在 data 目录相应索引查找，路径相对于本目录或仓库根。\n\n'+table(['编号','操作','判断','依据 官/原生','官方证据','原生证据','适用范围'],[(x['id'],x['feature'],x['status'],x['official_level']+'/'+x['native_level'],x['official_evidence'],x.get('native_evidence') or x['native_source'],x.get('notes','')) for x in tables['features'] if x['status']!='UNKNOWN'])
    for k in legacy:
        if not groups[k]:raise ValueError('missing legacy mapping '+k)
    for k,v in groups.items():legacy[k]['items']=v
    for r in tables['features']:
        if r['official_evidence'] not in refs and not (OUT/r['official_evidence']).is_file():raise ValueError(r['id'])
        if not (BASE/r['native_source'].split(':')[0]).is_file():raise ValueError(r['native_source'])
        if r['status']=='MATCH' and (r['official_level']!='E4' or r['native_level']!='E4'):raise ValueError(r['id'])
    summarize(tables,files,probe,obs,check,native_files)

WORK = dict(line.split('|',1) for line in '''F08|两个进程依次改同一属性后保存，检查是否提示冲突；修改互不重叠字段后合并，检查是否保留双方改动；解决冲突后撤销一次，核对磁盘基线
F11|重启后检查面板宽度；切换专注模式后还原选区；切换 125% DPI 检查拖拽命中
L03|双栏切换后保持当前文件夹；缩放缩略图后比较首个可见项
C03|方向键微调 1 像素并撤销；Shift 方向键比较步长；拖动中按 Esc 确认不记历史；按住 Alt 比较吸附
C04|旋转 30° 后拖右下手柄测宽高；移动锚点后检查世界坐标；非等比缩放后测试左上手柄
C05|拖入跨包未导出资源检查拒绝原因；拖入祖先组件检查循环保护
I03|切换平铺与九宫格后核对源图边界；调整径向填充起点后重开
I04|设置四个不同圆角后核对顶点顺序；调整描边颜色时保留透明度
I05|删除多边形顶点至最小数量；锁住顶点后修改坐标
I06|替换 Loader 来源后核对 URL；切换嵌套实例初始控制器页
I07|复制列表项后单独修改其标题；树折叠后重开检查深度；更换默认项目后验证已有覆盖值
I08|重命名控制器后检查所有 Gear；删除被动作引用的中间页；交换页面顺序检查默认页 ID；保存后重开子控制器联动；切换回原页核对前页覆盖值
I09|百分比 GearXY 切换第二页再平移；删除 GearSize 后检查基础尺寸；绑定 GearDisplay2 并比对组合逻辑；修改 GearAnimation 帧号时保留播放位；修改 GearColor 后核对描边值；开启缓动后重开核对时长；取消绑定后撤销并核对原始页值
I10|父组件扩宽后检查百分比关系；建立循环关系核对拒绝策略；删除被引用对象检查关联保护
I11|设置遮罩后重开检查目标 ID；修改 hitTestSource 后运行点击测试；切换滚动方向后检查滚动条引用
T01|指定帧率新建动效后重开；插入同一轨道同帧关键帧；删除最后关键帧检查轨道
T02|录制模式拖动图层后检查落帧；切换往返检查结束值；设定循环次数测试中断后重入
T03|跨轨多选后整体平移到第 0 帧；复制到已有关键帧处检查冲突；缩放多轨后撤销核对相对时间
T04|插入二次贝塞尔控制点并重开；移动终点后检查路径坐标；清除路径再撤销
T05|重播父动画检查子动画复位；同帧音效重复触发次数；停止父动画时检查子实例
T06|分别采集父子实例时钟并与参考帧对齐
V01|按钮切换按下状态并记录标题；打开下拉菜单后点空白；拖动滑块越界再释放；输入密码后切换焦点
V02|内层滚动到底后继续滚轮；虚拟列表滚出视口再回滚检查选择；折叠树父节点检查隐藏选区
V03|暂停序列帧后单步检查附加延迟；静音后检查帧音效
A01|复制序列帧后替换贴图；调整帧延迟后重开
A02|非整除宽度网格切帧；导出透明 PNG 核对边缘
A03|调整序列帧间隔后重开；往返播放检查端点重复
A04|单页图集修改字形水平偏移；改步进后官方重开；添加新字形时核查裁切越界；TTC 切换第二字面
A05|换装后切换骨骼动画名；重开 Loader3D 核对皮肤名
A06|加载二进制 skel；比对多页图集换页；检查 IK 末端位置；采样网格变形；核对遮罩裁切边界
P01|切换分支后检查未覆盖资源回退；修改主干只读对象验证写保护
P02|合并分支中同一字段的冲突；合并前改动磁盘检查拒绝陈旧结果
P03|导出语言表后换行文本回导；切换缺少译文的语言检查回退
P04|不同工程类型切换图集旋转开关；设置代码输出目录错误路径
P05|Unity 发布时比较定义字节；CocosCreator 发布旋转图集比较 RGBA；仅发布定义时核对旧图集时间戳
P06|合并分支发布核对覆盖优先级；独立分支发布检查主干引用
P07|启用代码生成并核对输出文件与类名；修改组件名后检查旧代码处理策略'''.splitlines())

def summarize(tables,files,probe,obs,check,native_files):
    features=tables['features']
    reviewed=Counter(x['status'] for x in features)
    keys=tables['hotkeys']
    bridge=tables['plugin-api']
    fields=tables['properties']
    linked=Counter(x['official_evidence'] for x in features)
    bygroup=defaultdict(list)
    status={'UNKNOWN','MISSING','PARTIAL','MATCH','DIFFERENT','BLOCKED','BACKEND_ONLY','UI_ONLY','READ_ONLY','EXTENSION','N/A'}
    ids={r['id'] for r in features}
    for r in features:
        if not r['feature'] or not r['steps'] or not r['acceptance'] or r['status'] not in status or any(d not in ids for d in r['dependencies']):raise ValueError(r['id'])
        historical=r.get('official_evidence')=='evidence/p0-artifacts.tsv'
        r['official_version']='6.1.4' if not historical and r['official_level'] in ('E3','E4') else 'UNKNOWN'
        for axis in ('ui','interaction','model','persistence','undo','reopen','publish','runtime'):
            r.setdefault(axis+'_status','UNKNOWN')
        bygroup[r['legacy_id'][0]].append(r)
    def save(name,s):files[name]=s.strip()+'\n'
    def md(name,title,headers,rows):save(name,'# '+title+'\n\n'+table(headers,rows))
    names=dict(F='工程与工作台、插件',L='资源管理',C='画布与层级',I='属性、控制器和关系',T='时间轴',A='专用资源',P='分支、语言与发布',V='运行预览')
    for k,group in sorted(bygroup.items()):
        md('modules/'+k+'.md',names[k],['编号','旧项','操作','我方观察','差异或待查','状态','证据 官/原生','源码'],[(x['id'],x['legacy_id'],x['feature'],x['actual'],x['gap'],x['status'],x['official_level']+'/'+x['native_level'],x['native_source']) for x in group])
    md('legacy.md','历史行到调查项（只映射，不继承完成度）',['旧 ID','范围','旧结论','调查项'],[(r['id'],r['title'],r['previous'],', '.join(r['items'])) for r in tables['legacy']])
    md('commands.md','语言资源中的命令候选（位置和可执行性仍需校准）',['ID','文案区段','命令','GPUI 线索','检查'],[(r['id'],r['official_entry'],r['feature'],r['actual'],r['gap']) for r in features if r['id'].startswith('CMD-')])
    md('hotkeys.md','官方当前工程快捷键定义（空值代表未绑定；非实际按键回放）',['ID','按键','功能','自定义','原生画布线索'],[(r['func'],r['key'] or '—',r['description'],r['customized'],r.get('native_hint','待查')) for r in keys])
    md('inspectors.md','有名称的检查器控件候选（含按钮，不等于可编辑字段）',['面板','节点','名称','控件','提示','GPUI 同名词法线索','调查项'],[(Path(x['source']).stem,x['node'],x['name'],x['kind'],x['tip'],x.get('binding_hint',''),linked[x['id']]) for x in sorted(fields,key=lambda x:x['source']) if x['candidate']])
    md('windows.md','UI 工程组件目录（包括皮肤零件、对话框子项和 Test 包）',['相对路径','包 ID + 资源 ID','设计尺寸','直接子项数'],[(x['source'],x['uid'],x['size'],x['controls']) for x in sorted(tables['windows'],key=lambda x:x['source'])])
    md('plugins.md','插件 API 已审条目及同名线索（按类型，不把扩展当官方重载）',['官方类型','成员','状态','GPUI 说明或定位','声明'],[(x['owner'],x['member'],x['status'],x.get('scope') or x.get('native_hint') or x.get('review'),x['source']+':'+str(x['line'])) for x in bridge if x['status']!='UNKNOWN' or x.get('native_hint')])
    md('xml.md','官方 UI 样本中观察到的 XML 键（非模式全集）',['标签','字段','出现次数','不同取值数','样本组件'],[(x['tag'],x['attribute'],x['uses'],x['distinct'],x['source']) for x in tables['xml']])
    md('priorities.md','按生产影响排序的复验队列（含未确认的风险）',['优先级','状态','ID','验收动作','差异或阻塞'],[(x['priority'],x['status'],x['id'],x['feature'],x['gap']) for x in sorted(features,key=lambda x:(x['priority'],x['status']=='UNKNOWN',x['id']))])
    order=[line.split('\t') for line in read(OUT/'review-order.tsv').splitlines() if line]
    index={x['id']:x for x in features}
    if len(set(x[0] for x in order))!=30:raise ValueError('review order must have 30 different ids')
    md('top30.md','30 项生产风险复验顺序（UNKNOWN 仅表示待查）',['顺序','ID','状态','生产风险','复验动作'],[(i,key,index[key]['status'],impact,action) for i,(key,impact,action) in enumerate(order,1)])
    unmapped=[]
    for name in ('properties','strings','plugin-api','windows','controls','hotkeys'):
        group=tables[name]
        def mapped(x):
            if name in ('properties','strings'):return bool(linked[x['id']])
            if name=='hotkeys':return bool(x.get('native_hint'))
            return x.get('status','UNKNOWN')!='UNKNOWN'
        unmapped.append((name,len(group),sum(mapped(x) for x in group),sum(not mapped(x) for x in group)))
    md('coverage.md','来源反查（命名节点和文案仅计直接引用；窗口与控件尚无逐项结论）',['来源','已收集','直接关联或已审','尚未直接关联或待审'],unmapped)
    # The control inventory is broader than the candidate inspector set. Keep original
    # IDs, labels, display dependencies and options available for manual verification.
    areas=defaultdict(list)
    for c in tables['controls']:
        if c['source'].endswith(('Toolbar.xml','MenuBar.xml')):area='工具栏和菜单条'
        elif '/dialogs/' in c['source']:area='弹窗与子模板'
        elif '/timeline/' in c['source'].lower() or 'Transition' in c['source']:area='动效区'
        else:area='其他 Builder 组件'
        c['area']=area
        if c['tip'] or c['options'] or (c['name'] and not re.fullmatch(r'n\d+(_.*)?',c['name']) and c['kind'] not in ('text','graph','image','group')):
            areas[area].append(c)
    files['controls.md']='# Builder 控件复核队列\n\n按所在资源分类，保留具名候选、提示和含选项的控件。隐藏条件取自源 XML，非实测。完整索引见 [controls.jsonl](data/controls.jsonl)。\n'
    for area,cs in sorted(areas.items()):
        files['controls.md']+='\n## '+area+'（'+str(len(cs))+'）\n\n'+table(['组件','节点','名称','控件','文案或提示','显隐绑定','选项'],[(r['source'],r['node'],r['name'],r['kind'],r['tip'] or r['title'],r['gear'] or '',r['options'] or '') for r in sorted(cs,key=lambda x:x['source'])])
    files['sources.md']='# 来源与证据定位\n\n'+table(['证据','覆盖范围','限制'],[
        ('[双语文案](data/strings.jsonl)','Locales/{en,zh-CN}/strings2.xml，按 name 合并','命令、提示、历史文案混合'),
        ('[组件](windows.md)','ui/assets/*/package.xml 的 resources/component','包括 Test 和基础零件'),
        ('[节点](data/nodes.jsonl)','组件 displayList 的直接子项；按 uid + node 定位','结构节点、图层和控件混合'),
        ('[官方插件声明](data/plugin-api.jsonl)','plugin/LuaAPI/CS_FairyEditor_*.lua，保留成员和行号','签名存在不保证运行时可达'),
        ('[快捷键实录](evidence/official.tsv)','官方 6.1.4 App.hotkeyManager.functions 和 GetSubMenu','只确认登记及查询，不等于键盘回放'),
        ('[原生实现线索](data/native-menu.jsonl)','desktop/official.rs 菜单标题','未含动态插件项与右键'),
        ('[原生按键线索](data/shortcut-sites.jsonl)','含快捷键字符串的源行','不是完整键位集合'),
        ('[逐组件对照](sweep.md)','隔离工程双端 Lua 同步读取','未覆盖稳定后、交互编辑和发布'),
        ('[动效严格回归](evidence/strict.md)','既有 TestView 参考采样','新一轮时钟待采集')])
    md('registry.md','官方已登记功能与本地化命令的映射（没有默认键也保留；具体按键仍需双端回放）',['函数 ID','官方登记描述','当前快捷键','命令候选','原生复验线索'],[(h['func'],h['description'],h['key'] or '未绑定',h.get('command_id','待查'),h.get('native_hint','待复验')) for h in keys])
    ordered=sorted((r for r in fields if r['candidate']),key=lambda r:(bool(r['lookup']),r['source'],r['node']))
    def locations(x,category):
        return '、'.join(f'{p} → {where}' for p,where in x['lookup'].items() if p.startswith(category)) or '未命中'
    miss=sum(not r['lookup'] for r in ordered)
    files['field-paths.md']=f'''# 检查器字段逐项源码导航

{len(ordered)} 个命名候选中，{miss} 个在限定检索范围没有同名或已登记别名的字符串常量。先看这些行。未命中可能源于控件别名、动态构造、装饰或独立面板；命中也可能只是预览、读取或错误提示。不能用此表判断缺失或完成。

源目录为 apps/gpui-viewer/src，扫描 {'、'.join(native_files)}。每文件只展示首个符号及行号。别名只用于导航，尤其要核查宽高、比例、锚点的分量与组合字段。

'''+table(['面板','控件','检索键','桌面候选','工作区及插件候选'],[(Path(x['source']).stem,x['name'],x['lookup_key'],locations(x,'desktop'),locations(x,'workspace')) for x in ordered])
    summary_counts=Counter(x['status'] for x in bridge)
    panels=defaultdict(list)
    for x in ordered:panels[x['source']].append(x)
    files['field-summary.md']='# 属性面板复核索引\n\n[逐控件导航](field-paths.md)。按未命中数排序，属于复验优先级，不能当作缺陷数。\n\n'+table(['组件','具名候选','桌面文件有线索','仅工作区文件有线索','无词法线索'],[(k,len(v),sum(any(p.startswith('desktop') for p in x['lookup']) for x in v),sum(bool(x['lookup']) and not any(p.startswith('desktop') for p in x['lookup']) for x in v),sum(not x['lookup'] for x in v)) for k,v in sorted(panels.items(),key=lambda kv:(-sum(not x['lookup'] for x in kv[1]),kv[0]))])
    overview=table(['模块','调查项','已给差异判断','仍需核对'],[(f'[{names[k]}](modules/{k}.md)',len(g),sum(x['status']!='UNKNOWN' for x in g),sum(x['status']=='UNKNOWN' for x in g)) for k,g in sorted(bygroup.items())])
    count=lambda key:len(tables[key])
    counts=table(['索引','条数','统计边界'],[(f'[{k}](data/{k}.jsonl)',count(k),v) for k,v in {'windows':'登记的组件，不是窗口总数','nodes':'全部直接子项，含 Basic 和 Test','geometry':'坐标或宽高不同的已配对子项','controls':'Builder 非检查器的直接子节点','properties':'检查器区域直接子节点，含装饰','xml':'观察到的标签与属性组合','strings':'中英文字符串键并集','api-types':'FairyEditor 命名空间声明文件','plugin-api':'字段、方法及重载，按声明计','legacy':'原清单行','hotkeys':'官方快捷键管理器函数','native-menu':'原生菜单标题，含互斥标题','shortcut-sites':'原生快捷键相关词法线索，不作分母','features':'调查项，包括未确认假设'}.items()])
    save('README.md',f'''# FairyGUI 6.1.4 与原生 GPUI：逐项调查

首轮基线 cbe4883 + 工作区每周活动面板；续查基线 a742238，含保存与 Unity 发布取证。2026-12-18 按 9a28c39 刷新原生源码、窗口测试和资源重开记录；本轮在 b10b8c8 上复验 P0 保存、标签及发布，历史官方样本沿用原基线。只审计编辑器，不计 Vue。原始项见 [历史映射](legacy.md)，每个旧 ID 至少拆出一条，不能据此推断范围穷尽。

**{len(features)} 条调查项**：{dict(reviewed)}。包含 {sum(x['official_level']=='E0' for x in features)} 条待采样工作流步骤。官方已实测证据关联 {sum(x['official_level'] in ('E3','E4') for x in features)} 条。未给出官方功能总量或替代率。{len(keys)} 个快捷键函数中 {sum(bool(x['key']) for x in keys)} 个已绑定。

{overview}

优先阅读 [前 30 项生产风险](top30.md) · [反查遗漏](coverage.md) · [关键差异与复验](progress.md) · [按生产影响排序](priorities.md) · [工作流](workflows.md) · [口径](methodology.md)。

[全工程同步回读](sweep.md) · [尺寸差异分类](geometry.md) · [源尺寸对照](inherited-size.md) · [分类型复验](size-cases.md) · [逐项判断](decisions.md) · [双端模型回读](paired.md) · [保存冲突和快捷键焦点](focus-save.md) · [官方命令映射](registry.md) · [命令候选](commands.md) · [快捷键实录](hotkeys.md) · [来源索引](sources.md) · [组件目录](windows.md) · [Builder 控件](controls.md) · [属性复核索引](field-summary.md) · [检查器矩阵](inspectors.md) · [插件声明对照](plugins.md) · [XML 键](xml.md)。

{counts}

{sum(x['candidate'] for x in fields)} 个命名控件候选中 {sum(bool(linked[x['id']]) for x in ordered)} 个关联调查项。API 已明确标注状态 {sum(x['status']!='UNKNOWN' for x in bridge)} 条，剩余 {sum(x['status']=='UNKNOWN' for x in bridge)} 条。两个数字都不是功能通过率。插件 API 表和调查项部分重叠，不可相加。''')
    for name,body in sorted(files.items()):
        for link in re.findall(r'\]\(([^)]+)\)',body):
            if link.endswith('.md') and link not in files and not (OUT/link).is_file():raise ValueError('missing doc '+link)
        path=OUT/name
        body=body.replace('\r\n','\n').replace('\r','\n')
        if check:
            if read(path)!=body:
                lhs=read(path)
                i=next((i for i,(a,b) in enumerate(zip(lhs,body)) if a!=b),min(len(lhs),len(body)))
                raise ValueError(f'stale {path} at {i}: {lhs[i:i+25]!r} != {body[i:i+25]!r}')
        else:
            path.parent.mkdir(parents=True,exist_ok=True)
            path.write_text(body,encoding='utf-8',newline='\n')
