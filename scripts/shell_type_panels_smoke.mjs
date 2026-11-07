#!/usr/bin/env node
/**
 * 专用属性面板验收：Graph / List / Group / Loader / MovieClip / Com + Text/Image 补齐字段。
 *
 * 在临时工程里新建 Builder/TypePanelsProbe.xml，放入六类元素；逐项：
 *   - 选中元素 → 官方面板加载并预填（输入框/下拉标题/颜色框）；
 *   - 改输入框 → 应用 → /api/component 确认写盘；
 *   - 下拉/复选框/单选框/颜色 → 立即写盘；
 *   - 重新选中元素 → 预填值仍在（重载后仍在）。
 *
 *   node scripts/shell_type_panels_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-type-panels-smoke'
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const capture = resolve('scripts/capture_stage.mjs')

const expr = `(async()=>{
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const project=${JSON.stringify(project)};
  const post=async(url,body)=>{const r=await fetch(url,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});const t=await r.text();try{return JSON.parse(t)}catch{return {error:t,status:r.status}}};
  const getComp=async(pkg,name)=>await (await fetch('/api/component?project='+encodeURIComponent(project)+'&package='+encodeURIComponent(pkg)+'&component='+encodeURIComponent(name))).json();
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=fn();if(v)return v;await sleep(120)}return null};
  const s=window.__reaShell;
  if(!s)return JSON.stringify({noShell:true});
  await until(()=>s.ready,30000);

  const cr=await post('/api/create-component',{project,package:'Builder',name:'TypePanelsProbe.xml',width:420,height:320});
  if(!cr||cr.error)return JSON.stringify({createFailed:cr});
  const cmds=[
    {type:'struct',op:'add',package:'Builder',component:'TypePanelsProbe.xml',kind:'graph',name:'probeGraph',attrs:{xy:'10,10',size:'80,60',type:'rect',lineSize:'1',lineColor:'#ff000000',fillColor:'#ff00ff00',corner:'3'}},
    {type:'struct',op:'add',package:'Builder',component:'TypePanelsProbe.xml',kind:'list',name:'probeList',attrs:{xy:'100,10',size:'120,80',layout:'column',lineGap:'3',colGap:'4',margin:'1,2,3,4',defaultItem:'ui://nk9ejx23gcza1b'}},
    {type:'struct',op:'add',package:'Builder',component:'TypePanelsProbe.xml',kind:'group',name:'probeGroup',attrs:{xy:'10,90',size:'120,80',advanced:'true',layout:'hz',lineGap:'3',colGap:'4',excludeInvisibles:'true',mainGridIndex:'2'}},
    {type:'struct',op:'add',package:'Builder',component:'TypePanelsProbe.xml',kind:'loader',name:'probeLoader',attrs:{xy:'150,90',size:'40,40',url:'ui://nk9ejx23au3n38',fill:'scale',shrinkOnly:'true',align:'center',vAlign:'middle',frame:'0'}},
    {type:'struct',op:'add',package:'Builder',component:'TypePanelsProbe.xml',kind:'movieclip',name:'probeMc',attrs:{xy:'220,10',size:'21,19',src:'jkkbiubt',frame:'0'}},
    {type:'struct',op:'add',package:'Builder',component:'TypePanelsProbe.xml',kind:'component',name:'probeCom',attrs:{xy:'220,60',size:'57,25',src:'xualm',fileName:'Button/Button.xml',pkg:'nk9ejx23'}},
  ];
  const ar=await post('/api/commands',{project,commands:cmds});
  if(!ar||ar.written!==true)return JSON.stringify({addFailed:ar});

  const openProbe=async()=>{await s.openDocument('Builder','TypePanelsProbe.xml');return await until(()=>s.doc&&s.doc.component==='TypePanelsProbe.xml',15000)};
  if(!await openProbe())return JSON.stringify({openFailed:true});

  const panelCanvas=()=>document.querySelector('.shell-type-panel canvas');
  const panelScene=()=>panelCanvas()?.__scene||[];
  const ctrl=(name)=>panelScene().find(x=>x.kind==='component'&&x.depth===0&&x.name===name);
  const waitPanel=async(key,required=[],ready=null)=>{for(let i=0;i<600;i++){const c=panelCanvas();const sc=c?.__scene||[];if(c&&c.dataset.key==='Builder/'+key&&sc.some(x=>x.kind==='component'&&x.depth===0)&&required.every(n=>sc.some(x=>x.kind==='component'&&x.depth===0&&x.name===n))&&(!ready||ready()))return sc;await sleep(100)}return []};
  const select=async(name)=>{const el=(s.doc.elements||[]).find(e=>e.name===name);if(!el)return false;s.selectDocIds([el.id]);await sleep(300);return true};
  const rectOf=(name)=>s.typePanelControlRect(name);
  const scrollToCtrl=async(name)=>{
    let r=rectOf(name);const ins=document.querySelector('.shell-inspector');
    if(!r||!ins)return null;
    const ir=ins.getBoundingClientRect();
    if(r.y<ir.top+8||r.y+r.h>ir.bottom-8){ins.scrollTop+=r.y-(ir.top+ir.height/2);await sleep(350);r=rectOf(name)}
    return r;
  };
  const clickCtrl=async(name)=>{
    const r=await scrollToCtrl(name);if(!r)return false;
    const x=r.x+Math.min(10,Math.max(2,r.w/2));
    const y=r.y+Math.min(10,Math.max(2,r.h/2));
    const c=panelCanvas();
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(250);
    return true;
  };
  const inputVal=async(name,value)=>{
    if(!await clickCtrl(name))return false;
    const i=document.querySelector('.shell-type-panel .stage-input');
    if(!i)return false;
    i.value=value;i.dispatchEvent(new Event('input',{bubbles:true}));
    await sleep(220);
    return true;
  };
  const apply=async()=>{
    const b=[...document.querySelectorAll('.shell-official-actions button')].find(x=>x.textContent.includes('应用类型'));
    if(!b)return false;
    b.dispatchEvent(new MouseEvent('click',{bubbles:true}));
    await sleep(1300);
    return true;
  };
  const chooseCombo=async(name,index)=>{
    if(!await clickCtrl(name))return false;
    let pc=null;
    for(let i=0;i<60;i++){pc=document.querySelector('.shell-combo-popup canvas');const its=pc?(pc.__scene||[]).filter(x=>String(x.component||'').includes('ComboBoxItem')):[];if(its.length>index)break;await sleep(120)}
    if(!pc)return false;
    const its=(pc.__scene||[]).filter(x=>String(x.component||'').includes('ComboBoxItem'));
    const it=its[index];if(!it)return false;
    const pr=pc.getBoundingClientRect();
    pc.dispatchEvent(new PointerEvent('pointerdown',{clientX:pr.left+it.x+3,clientY:pr.top+it.y+3,bubbles:true}));
    pc.dispatchEvent(new PointerEvent('pointerup',{clientX:pr.left+it.x+3,clientY:pr.top+it.y+3,bubbles:true}));
    await sleep(1300);
    return true;
  };
  const toggle=async(name)=>{const ok=await clickCtrl(name);await sleep(1000);return ok};
  const setColor=async(attr,value)=>{
    const el=document.querySelector('.shell-type-color[data-attr="'+attr+'"]');
    if(!el)return false;
    el.value=value;el.dispatchEvent(new Event('input',{bubbles:true}));
    await sleep(1100);
    return true;
  };
  const attrsOf=(c,name)=>c&&c.elements?c.elements.find(e=>e.name===name)?.attrs||null:null;

  // 预热官方 Text/Image 面板：它们包含 FontInput/TextArea/ColorInput 等重资源，
  // 冷启动在 6 个面板之后可能超过 30s；预热后 typePanelCache 与 Stage 资源缓存都命中。
  await s.openDocument('Basic','Button.xml');
  await until(()=>s.doc&&s.doc.component==='Button.xml',15000);
  const warmTitle=(s.doc.elements||[]).find(e=>e.name==='title');
  if(warmTitle){s.selectDocIds([warmTitle.id]);await waitPanel('TextPropsPanel.xml',['fontSize','autoSize'],()=>s.typePanelValue('fontSize')==='12')}
  const warmImg=(s.doc.elements||[]).find(e=>e.name==='n5');
  if(warmImg){s.selectDocIds([warmImg.id]);await waitPanel('ImagePropsPanel.xml',['brightness','fillAmount','fillMethod'])}
  await openProbe();
  await sleep(500);

  const res={};

  // Graph
  await select('probeGraph');
  await waitPanel('GraphPropsPanel.xml',['lineSize','cornerRadius','type'],()=>s.typePanelValue('lineSize')==='1');
  res.graphPanel={key:s.panels.typeKey,line:s.typePanelValue('lineSize'),corner:s.typePanelValue('cornerRadius'),combo:ctrl('type')?.comboSelected,colors:s.typePanelColors.map(c=>[c.attr,c.value])};
  res.graphInputs=await inputVal('lineSize','3')&&await inputVal('cornerRadius','6')&&await apply();
  res.graphColor=await setColor('lineColor','#123456');
  res.graphCombo=await chooseCombo('type',2);
  const gc=await getComp('Builder','TypePanelsProbe.xml');const ag=attrsOf(gc,'probeGraph');
  res.graphSaved=!!ag&&ag.lineSize==='3'&&ag.corner==='6'&&ag.lineColor==='#ff123456'&&ag.type==='ellipse';
  await select('probeList');await waitPanel('ListPropsPanel.xml',['lineGap','layout']);
  await select('probeGraph');await waitPanel('GraphPropsPanel.xml',['lineSize','cornerRadius','type'],()=>s.typePanelValue('lineSize')==='3'&&s.typePanelValue('cornerRadius')==='6');
  await sleep(500);
  res.graphReload={line:s.typePanelValue('lineSize'),corner:s.typePanelValue('cornerRadius'),color:(s.typePanelColors.find(c=>c.attr==='lineColor')||{}).value};

  // List
  await select('probeList');await waitPanel('ListPropsPanel.xml',['lineGap','layout','repeatX'],()=>s.typePanelValue('lineGap')==='3');
  res.listPanel={line:s.typePanelValue('lineGap'),col:s.typePanelValue('columnGap'),layout:ctrl('layout')?.comboSelected,overflow:ctrl('overflow2')?.comboSelected};
  res.listInputs=await inputVal('lineGap','5')&&await inputVal('columnGap','6')&&await apply();
  res.listLayout=await chooseCombo('layout',2);
  res.listTree=await toggle('treeViewEnabled');
  res.listRepeat=await inputVal('repeatX','3')&&await apply();
  const lc=await getComp('Builder','TypePanelsProbe.xml');const al=attrsOf(lc,'probeList');
  res.listSaved=!!al&&al.lineGap==='5'&&al.colGap==='6'&&al.layout==='flow_hz'&&al.treeView==='true'&&al.lineItemCount==='3';

  // Group
  await select('probeGroup');await waitPanel('GroupPropsPanel.xml',['name','layout','mainGridIndex'],()=>s.typePanelValue('name')==='probeGroup'&&s.typePanelValue('lineGap')==='3'&&s.typePanelValue('columnGap')==='4');
  res.groupPanel={name:s.typePanelValue('name'),line:s.typePanelValue('lineGap'),col:s.typePanelValue('columnGap'),layout:ctrl('layout')?.comboSelected,pages:panelCanvas()?.dataset.pages};
  res.groupInputs=await inputVal('name','probeGroupRenamed')&&await inputVal('mainGridIndex','4')&&await apply();
  res.groupLayout=await chooseCombo('layout',2);
  const rg=await getComp('Builder','TypePanelsProbe.xml');const agr=attrsOf(rg,'probeGroupRenamed');
  res.groupSaved=!!agr&&agr.name==='probeGroupRenamed'&&agr.layout==='vt'&&agr.mainGridIndex==='4'&&agr.advanced==='true';
  res.groupPlain=await toggle('n78');

  // Loader
  await select('probeLoader');await waitPanel('LoaderPropsPanel.xml',['frame','fill','playing'],()=>s.typePanelValue('frame')==='0');
  res.loaderPanel={frame:s.typePanelValue('frame'),fill:ctrl('fill')?.comboSelected,playing:ctrl('playing')?.comboSelected};
  res.loaderInputs=await inputVal('frame','2')&&await apply();
  res.loaderPlaying=await toggle('playing');
  res.loaderShrink=await toggle('shrinkOnly');
  res.loaderFill=await chooseCombo('fill',4);
  const ld=await getComp('Builder','TypePanelsProbe.xml');const ald=attrsOf(ld,'probeLoader');
  res.loaderSaved=!!ald&&ald.frame==='2'&&ald.playing==='false'&&ald.shrinkOnly===undefined&&ald.fill==='scaleFree';

  // MovieClip
  await select('probeMc');await waitPanel('MovieClipPropsPanel.xml',['frame','brightness'],()=>s.typePanelValue('frame')==='0');
  res.mcPanel={frame:s.typePanelValue('frame'),playing:ctrl('playing')?.comboSelected,color:(s.typePanelColors.find(c=>c.attr==='color')||{}).value};
  res.mcInputs=await inputVal('frame','2')&&await inputVal('brightness','30')&&await apply();
  res.mcPlaying=await toggle('playing');
  res.mcColor=await setColor('color','#336699');
  const mc=await getComp('Builder','TypePanelsProbe.xml');const amc=attrsOf(mc,'probeMc');
  res.mcSaved=!!amc&&amc.frame==='2'&&amc.brightness==='30'&&amc.playing==='false'&&amc.color==='#ff336699';

  // Com
  await select('probeCom');await waitPanel('ComPropsPanel.xml',['width','margin','pivotX'],()=>s.typePanelValue('width')==='57'&&s.typePanelValue('height')==='25');
  res.comPanel={w:s.typePanelValue('width'),h:s.typePanelValue('height'),minW:s.typePanelValue('minWidth'),maxW:s.typePanelValue('maxWidth'),pivotX:s.typePanelValue('pivotX'),overflow:ctrl('overflow2')?.comboSelected,opaque:ctrl('opaque')?.comboSelected};
  res.comInputs=await inputVal('width','60')&&await inputVal('height','30')&&await inputVal('minWidth','10')&&await inputVal('maxWidth','40')&&await inputVal('pivotX','0.25')&&await inputVal('margin','1,2,3,4')&&await apply();
  res.comOverflow=await chooseCombo('overflow2',2);
  res.comBg=await toggle('bgColorEnabled');
  res.comColor=await setColor('bgColor','#445566');
  const cx=await getComp('Builder','TypePanelsProbe.xml');const ac=attrsOf(cx,'probeCom');
  res.comSaved=!!ac&&ac.size==='60,30'&&ac.restrictSize==='10,40,0,0'&&ac.pivot==='0.25,0.5'&&ac.margin==='1,2,3,4'&&ac.overflow==='scroll'&&ac.bgColorEnabled==='true'&&ac.bgColor==='#ff445566';

  // Text (Basic/Button.xml)
  await s.openDocument('Basic','Button.xml');
  await until(()=>s.doc&&s.doc.component==='Button.xml',15000);
  await select('title');await waitPanel('TextPropsPanel.xml',['fontSize','autoSize'],()=>s.typePanelValue('fontSize')==='12');
  res.textPanel={font:s.typePanelValue('fontSize'),auto:ctrl('autoSize')?.comboSelected,color:(s.typePanelColors.find(c=>c.attr==='color')||{}).value};
  res.textInputs=await inputVal('fontSize','20')&&await apply();
  res.textColor=await setColor('color','#112233');
  res.textAuto=await chooseCombo('autoSize',1);
  res.textClear=await toggle('clearOnPublish');
  const bt=await getComp('Basic','Button.xml');const at=attrsOf(bt,'title');
  res.textSaved=!!at&&at.fontSize==='20'&&at.color==='#ff112233'&&at.autoSize==='none'&&at.clearOnPublish==='true';

  // Image (Basic/Button.xml，n5)
  await select('n5');await waitPanel('ImagePropsPanel.xml',['brightness','fillAmount','fillMethod']);
  res.imagePanel={brightness:s.typePanelValue('brightness'),fillAmount:s.typePanelValue('fillAmount'),method:ctrl('fillMethod')?.comboSelected};
  res.imageInputs=await inputVal('brightness','20')&&await inputVal('fillAmount','50')&&await apply();
  res.imageColor=await setColor('color','#223344');
  const bti=await getComp('Basic','Button.xml');const ai=attrsOf(bti,'n5');
  res.imageSaved=!!ai&&ai.brightness==='20'&&ai.fillAmount==='50'&&ai.color==='#ff223344';

  const fin=await getComp('Builder','TypePanelsProbe.xml');
  res.final={graph:attrsOf(fin,'probeGraph'),list:attrsOf(fin,'probeList'),group:attrsOf(fin,'probeGroup'),loader:attrsOf(fin,'probeLoader'),mc:attrsOf(fin,'probeMc'),com:attrsOf(fin,'probeCom')};
  return JSON.stringify(res);
})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(
    process.execPath,
    [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-type-panels-smoke.png', '--wait', '9000', '--timeout', '420000', '--eval', expr, '--url', url],
    { encoding: 'utf8', timeout: 360000 },
  )
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const probeXml = (
    await import('node:fs')
  ).readFileSync(`${project}/assets/Builder/TypePanelsProbe.xml`, 'utf8')
  const groupTag = (probeXml.match(/<group[^>]*name="probeGroupRenamed"[^>]*>/) ?? [''])[0]
  const groupPlainSaved = !!groupTag && !/advanced=/.test(groupTag)
  const required = [
    'graphPanel',
    'graphInputs',
    'graphColor',
    'graphCombo',
    'graphSaved',
    'graphReload',
    'listPanel',
    'listInputs',
    'listLayout',
    'listTree',
    'listRepeat',
    'listSaved',
    'groupPanel',
    'groupInputs',
    'groupLayout',
    'groupPlain',
    'groupSaved',
    'loaderPanel',
    'loaderInputs',
    'loaderPlaying',
    'loaderShrink',
    'loaderFill',
    'loaderSaved',
    'mcPanel',
    'mcInputs',
    'mcPlaying',
    'mcColor',
    'mcSaved',
    'comPanel',
    'comInputs',
    'comOverflow',
    'comBg',
    'comColor',
    'comSaved',
    'textPanel',
    'textInputs',
    'textColor',
    'textAuto',
    'textClear',
    'textSaved',
    'imagePanel',
    'imageInputs',
    'imageColor',
    'imageSaved',
  ]
  const missing = required.filter((k) => !got[k])
  const ok =
    !missing.length &&
    groupPlainSaved &&
    got.graphReload?.line === '3' &&
    got.graphReload?.color === '#123456'
  if (!ok) throw new Error(`类型面板不对：${JSON.stringify({ missing, got }, null, 2)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}