#!/usr/bin/env node
/**
 * List 控制器字段 + 滚动条资源验收：
 *   - ListPropsPanel 的 selectionController/pageController 用真实下拉写盘；
 *   - scrollEdit 打开官方 ScrollBarSettingDialog，vt/hz 资源写回 list.scrollBarRes；
 *   - 重新打开预填、取消不写盘、撤销恢复。
 *
 *   node scripts/shell_list_controller_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-list-controller-smoke'
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const capture = resolve('scripts/capture_stage.mjs')

const expr = `(async()=>{ try {
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const project=${JSON.stringify(project)};
  const post=async(url,body)=>{const r=await fetch(url,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});const t=await r.text();try{return JSON.parse(t)}catch{return {error:t,status:r.status}}};
  const getComp=async(pkg,name)=>await (await fetch('/api/component?project='+encodeURIComponent(project)+'&package='+encodeURIComponent(pkg)+'&component='+encodeURIComponent(name))).json();
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const s=window.__reaShell;
  if(!s)return JSON.stringify({noShell:true});
  await until(()=>s.ready,30000);

  const cr=await post('/api/create-component',{project,package:'Builder',name:'ListProbe.xml',width:300,height:200});
  if(!cr||cr.error)return JSON.stringify({createFailed:cr});
  const c1=await post('/api/controller',{project,package:'Builder',component:'ListProbe.xml',action:'add',name:'sel',pages:'0,A,1,B',selected:'0'});
  const c2=await post('/api/controller',{project,package:'Builder',component:'ListProbe.xml',action:'add',name:'page',pages:'0,P1,1,P2',selected:'0'});
  if(!c1||c1.error||!c2||c2.error)return JSON.stringify({controllerFailed:{c1,c2}});
  const ar=await post('/api/commands',{project,commands:[
    {type:'struct',op:'add',package:'Builder',component:'ListProbe.xml',kind:'list',name:'probeList',attrs:{xy:'10,10',size:'220,150',layout:'column',lineGap:'2',colGap:'3',overflow:'scroll'}},
  ]});
  if(!ar||ar.written!==true)return JSON.stringify({addFailed:ar});

  await s.openDocument('Builder','ListProbe.xml');
  if(!await until(()=>s.doc&&s.doc.component==='ListProbe.xml',20000))return JSON.stringify({openFailed:true});
  await sleep(600);
  const el=()=>s.doc?.elements?.find(e=>e.name==='probeList');
  const attrs=()=>({...el()?.attrs});
  const panelCanvas=()=>document.querySelector('.shell-type-panel canvas');
  const panelScene=()=>panelCanvas()?.__scene||[];
  const ctrl=(name)=>panelScene().find(x=>x.kind==='component'&&x.depth===0&&x.name===name);
  const waitPanel=async(key,required=[],ready=null)=>{for(let i=0;i<600;i++){const c=panelCanvas();const sc=c?.__scene||[];if(c&&c.dataset.key==='Builder/'+key&&sc.some(x=>x.kind==='component'&&x.depth===0)&&required.every(n=>sc.some(x=>x.kind==='component'&&x.depth===0&&x.name===n))&&(!ready||ready()))return sc;await sleep(100)}return []};
  const select=async(name)=>{const e=s.doc?.elements?.find(x=>x.name===name);if(!e)return false;s.selectDocIds([e.id]);await sleep(700);return true};
  const clickCtrl=async(name)=>{
    const r=s.typePanelControlRect(name);const c=panelCanvas();
    if(!r||!c)return false;
    const x=r.x+Math.min(10,Math.max(2,r.w/2)),y=r.y+Math.min(10,Math.max(2,r.h/2));
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(500);
    return true;
  };
  const setSelect=async(control,value)=>{
    for(let i=0;i<80;i++){
      const sel=document.querySelector('.shell-type-controller[data-control="'+control+'"]');
      if(sel){sel.value=value;sel.dispatchEvent(new Event('change',{bubbles:true}));await sleep(1200);return true}
      await sleep(120);
    }
    return false;
  };
  const clickRect=async(r)=>{
    if(!r)return false;
    const c=document.querySelector('.shell-scrollsettings canvas')||document.querySelector('.shell-scrollsettings .canvas-box canvas');
    if(!c)return false;
    const x=r.x+Math.min(12,Math.max(2,r.w/2)),y=r.y+Math.min(8,Math.max(2,r.h/2));
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(350);
    return true;
  };
  const typeScrollInput=async(name,value)=>{
    const r=s.scrollSettingsControlRect(name);
    if(!await clickRect(r))return false;
    const i=document.querySelector('.shell-scrollsettings .stage-input');
    if(!i)return false;
    i.value=value;
    i.dispatchEvent(new Event('input',{bubbles:true}));
    await sleep(220);
    i.blur();
    await sleep(350);
    return true;
  };
  const clickScrollButton=async(name)=>{
    const r=s.scrollSettingsControlRect(name);
    return await clickRect(r);
  };

  const res={};
  await select('probeList');
  // 检查器顶部有“可直接输入”的 .shell-quick 面板（第十五批），类型面板会被推到
  // 检查器可视区之外；滚到类型面板再等下拉覆盖层，否则 .shell-type-controller 永远不出现。
  {
    const insp=document.querySelector('.shell-inspector');
    const panel=document.querySelector('.shell-type-panel');
    if(insp&&panel){
      const top=panel.getBoundingClientRect().top-insp.getBoundingClientRect().top+insp.scrollTop-10;
      insp.scrollTop=Math.max(0,top);
      insp.dispatchEvent(new Event('scroll'));
      await sleep(400);
    }
  }
  await waitPanel('ListPropsPanel.xml',['selectionController','pageController','scrollEdit'],()=>s.typePanelValue('lineGap')==='2');
  res.initial={attrs:attrs(),selectors:await until(()=>document.querySelectorAll('.shell-type-controller').length===2?[...document.querySelectorAll('.shell-type-controller')].map(x=>({control:x.dataset.control,value:x.value})):null,10000)};

  // 1) selectionController / pageController 写盘
  res.setSelection=await setSelect('selectionController','sel');
  res.selectionSaved=!!(await until(()=>attrs().selectionController==='sel',12000));
  res.setPage=await setSelect('pageController','page');
  res.pageSaved=!!(await until(()=>attrs().pageController==='page',12000));
  res.afterControllers=attrs();
  res.undoCountBeforeScroll=s.docUndoCount;

  // 2) scrollEdit：官方 ScrollBarSettingDialog
  res.openScroll=await clickCtrl('scrollEdit');
  res.scrollOpen=!!(await until(()=>s.scrollSettings,10000));
  res.scrollInitial=s.scrollSettings;
  res.scrollType=await typeScrollInput('hzScrollBar','ui://2pshu6oij5yv94');
  res.scrollInput=s.scrollSettings?.hz;
  res.scrollOk=await clickScrollButton('n1');
  res.scrollSaved=!!(await until(()=>attrs().scrollBarRes&&attrs().scrollBarRes.includes('ui://2pshu6oij5yv94'),12000));
  res.afterScroll=attrs();
  res.scrollUndoAdded=s.docUndoCount>res.undoCountBeforeScroll;

  // 3) 重新打开应预填；取消不改
  res.reopenScroll=await clickCtrl('scrollEdit');
  res.reopenWait=!!(await until(()=>s.scrollSettings&&s.scrollSettings.hz==='ui://2pshu6oij5yv94',12000));
  res.cancelScroll=await clickScrollButton('n6');
  res.cancelKept=!!(await until(()=>attrs().scrollBarRes===res.afterScroll.scrollBarRes,8000));
  res.scrollClosed=!!(await until(()=>!s.scrollSettings,6000));

  // 4) 撤销 scroll / controller
  await s.dispatch('menu.edit.undo');
  res.scrollUndo=!!(await until(()=>attrs().scrollBarRes===undefined,12000));
  await s.dispatch('menu.edit.undo');
  res.pageUndo=!!(await until(()=>attrs().pageController===undefined,12000));
  await s.dispatch('menu.edit.undo');
  res.selectionUndo=!!(await until(()=>attrs().selectionController===undefined,12000));
  res.finalAttrs=attrs();

  const v=await (await fetch('/api/validate?project='+encodeURIComponent(project))).json();
  res.validate={errors:v.errors,total:v.total};
  return JSON.stringify(res);
} catch(err){ return JSON.stringify({exception:String(err&&err.stack||err)}) } })()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(
    process.execPath,
    [
      capture,
      '--selector',
      '.shell-library canvas',
      '--out',
      'C:/Temp/shell-list-controller-smoke.png',
      '--wait',
      '9000',
      '--timeout',
      '420000',
      '--eval',
      expr,
      '--url',
      url,
    ],
    { encoding: 'utf8', timeout: 420000 },
  )
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const xml = readFileSync(`${project}/assets/Builder/ListProbe.xml`, 'utf8')
  const listTag = (xml.match(/<list[^>]*name="probeList"[^>]*>/) ?? [''])[0]
  const required = [
    'initial',
    'setSelection',
    'selectionSaved',
    'setPage',
    'pageSaved',
    'openScroll',
    'scrollOpen',
    'scrollType',
    'scrollSaved',
    'scrollUndoAdded',
    'reopenScroll',
    'reopenWait',
    'cancelScroll',
    'cancelKept',
    'scrollClosed',
    'scrollUndo',
    'pageUndo',
    'selectionUndo',
  ]
  const missing = required.filter((k) => !got[k])
  const ok =
    !missing.length &&
    got.initial?.selectors?.length === 2 &&
    got.initial.selectors.every((x) => x.value === '') &&
    got.afterControllers?.selectionController === 'sel' &&
    got.afterControllers?.pageController === 'page' &&
    /ui:\/\/2pshu6oij5yv94/.test(got.afterScroll?.scrollBarRes ?? '') &&
    got.finalAttrs?.selectionController === undefined &&
    got.finalAttrs?.pageController === undefined &&
    got.finalAttrs?.scrollBarRes === undefined &&
    got.validate?.errors === 0 &&
    !/selectionController=|pageController=|scrollBarRes=/.test(listTag)
  if (!ok) throw new Error(`List 控制器/滚动条不对：${JSON.stringify({ missing, got, listTag }, null, 2)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}