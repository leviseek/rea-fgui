#!/usr/bin/env node
/**
 * 编辑器工作区验收：Library → 文档 → 层级/检查器/控制器/舞台联动。
 * - 双击 Button.xml 打开文档；
 * - 层级选 title，改 text 并保存；
 * - 画布拖拽 title，确认 xy 写回；
 * - 新增文本并撤销；
 * - 打开 MainView，改第一条 transition 的 time 并保存动效。
 *
 *   node scripts/shell_editor_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-editor-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{
  const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');
  if(!s||!lib)return JSON.stringify({shell:false});
  for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(r=>setTimeout(r,100));
  const rows=window.__reaLibraryRows||[];
  const rowIndex=(pkg,name)=>rows.findIndex(r=>r.resource&&r.resource.package===pkg&&r.resource.name===name);
  const lr=lib.getBoundingClientRect();
  const clickRow=(idx)=>{const x=lr.left+70,y=lr.top+28+22*idx;lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};
  const open=(pkg,name)=>{const idx=rowIndex(pkg,name);clickRow(idx);return new Promise(r=>setTimeout(r,150)).then(()=>{clickRow(idx);return new Promise(r=>setTimeout(r,1400))})};
  const getComp=async(pkg,name)=>(await (await fetch('/api/component?project='+encodeURIComponent(${JSON.stringify(project)})+'&package='+pkg+'&component='+name)).json());
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=fn();if(v)return v;await new Promise(r=>setTimeout(r,150))}return null};

  await open('Basic','Button.xml');
  // 官方 DocumentView/层级/检查器是各自独立的 Stage；冷启动时首帧可能超过 2s。
  await until(()=>(document.querySelector('.shell-doc-frame canvas')?.__scene||[]).length>50,30000);
  await until(()=>((document.querySelector('.shell-hierarchy-official canvas')?.__scene||[]).filter(x=>x.listIndex!==undefined).length>3),30000);
  await until(()=>!!document.querySelector('.shell-type-panel canvas'),30000);
  await new Promise(r=>setTimeout(r,600));
  const ins=document.querySelector('.shell-inspector');
  const hasInspector=!!ins;
  const tabTitles=()=>((document.querySelector('.shell-doc-frame canvas')?.__scene||[]).filter(x=>x.component&&x.component.includes('FileTabButton')&&x.name==='title').map(x=>x.text));
  const tabsButton=tabTitles();
  const officialBasic=!!document.querySelector('.shell-basic-props canvas');
  const officialHierarchy=!!document.querySelector('.shell-hierarchy-official canvas');
  const cp=document.querySelector('.shell-controller-panel canvas');
  const officialController=!!cp&&cp.width===672&&cp.height===32;
  let pageOn='';
  if(cp){
    const down=(cp.__scene||[]).find(x=>x.text==='down');
    if(down){const cr=cp.getBoundingClientRect();cp.dispatchEvent(new PointerEvent('pointerdown',{clientX:cr.left+down.x+4,clientY:cr.top+down.y+4,bubbles:true}));cp.dispatchEvent(new PointerEvent('pointerup',{clientX:cr.left+down.x+4,clientY:cr.top+down.y+4,bubbles:true}));await new Promise(r=>setTimeout(r,400));pageOn=[...document.querySelectorAll('.shell-controller .shell-page-btn.on')].map(b=>b.textContent).join(',')}
  }
  const hierCanvas=document.querySelector('.shell-hierarchy-official canvas');
  const hierScene=hierCanvas?.__scene||[];
  const hierRows=hierScene.filter(x=>x.listIndex!==undefined);
  const titleItem=hierScene.find(x=>x.listIndex!==undefined&&x.text==='title'&&x.name==='title');
  if(titleItem){
    const hr=hierCanvas.getBoundingClientRect();
    hierCanvas.dispatchEvent(new PointerEvent('pointerdown',{clientX:hr.left+titleItem.x+4,clientY:hr.top+titleItem.y+4,bubbles:true}));
    hierCanvas.dispatchEvent(new PointerEvent('pointerup',{clientX:hr.left+titleItem.x+4,clientY:hr.top+titleItem.y+4,bubbles:true}));
  }
  await new Promise(r=>setTimeout(r,600));
  const bp=document.querySelector('.shell-basic-props canvas');
  let basicApplied=false;
  if(bp){
    const br=bp.getBoundingClientRect();
    const press=(x,y)=>{bp.dispatchEvent(new PointerEvent('pointerdown',{clientX:br.left+x,clientY:br.top+y,bubbles:true}));bp.dispatchEvent(new PointerEvent('pointerup',{clientX:br.left+x,clientY:br.top+y,bubbles:true}))};
    press(120,42);await new Promise(r=>setTimeout(r,250));
    const bi=document.querySelector('.stage-input');if(bi){bi.value='20';bi.dispatchEvent(new Event('input',{bubbles:true}))}
    await new Promise(r=>setTimeout(r,200));
    [...document.querySelectorAll('.shell-official-actions button')].find(b=>b.textContent.includes('应用'))?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
    await new Promise(r=>setTimeout(r,1200));
    const c0=await getComp('Basic','Button.xml');
    const t0=c0.elements.find(e=>e.name==='title');
    basicApplied=!!t0&&String(t0.attrs.xy||'').startsWith('20,');
  }
  const tp=document.querySelector('.shell-type-panel canvas');
  const officialType=!!tp&&tp.width===270&&tp.height===255;
  let typeTextSaved=false;
  if(tp){
    const tr=tp.getBoundingClientRect();
    const press=(x,y)=>{tp.dispatchEvent(new PointerEvent('pointerdown',{clientX:tr.left+x,clientY:tr.top+y,bubbles:true}));tp.dispatchEvent(new PointerEvent('pointerup',{clientX:tr.left+x,clientY:tr.top+y,bubbles:true}))};
    press(100,34);await new Promise(r=>setTimeout(r,300));
    const ti=document.querySelector('.shell-type-panel .stage-input');if(ti){ti.value='EditorProbe';ti.dispatchEvent(new Event('input',{bubbles:true}))}
    await new Promise(r=>setTimeout(r,200));
    [...document.querySelectorAll('.shell-official-actions button')].find(b=>b.textContent.includes('应用类型'))?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
    await new Promise(r=>setTimeout(r,1200));
    const c1=await getComp('Basic','Button.xml');
    typeTextSaved=c1.elements.some(e=>e.name==='title'&&e.attrs.text==='EditorProbe');
  }
  let comp=await getComp('Basic','Button.xml');
  const textSaved=typeTextSaved;

  const docCanvas=document.querySelector('.shell-doc-canvas canvas');
  const item=(docCanvas.__scene||[]).find(e=>e.name==='title');
  const dr=docCanvas.getBoundingClientRect();
  const px=dr.left+item.x+20,py=dr.top+item.y+8;
  docCanvas.dispatchEvent(new PointerEvent('pointerdown',{clientX:px,clientY:py,bubbles:true}));
  await new Promise(r=>setTimeout(r,80));
  docCanvas.dispatchEvent(new PointerEvent('pointermove',{clientX:px+12,clientY:py+8,bubbles:true}));
  await new Promise(r=>setTimeout(r,80));
  docCanvas.dispatchEvent(new PointerEvent('pointerup',{clientX:px+12,clientY:py+8,bubbles:true}));
  await new Promise(r=>setTimeout(r,1200));
  comp=await getComp('Basic','Button.xml');
  const title=comp.elements.find(e=>e.name==='title');
  const moved=title&&title.attrs.xy!=='0,0';

  const beforeCount=comp.elements.filter(e=>e.depth===1).length;
  const addBtn=[...ins.querySelectorAll('.shell-structbar button')].find(b=>b.textContent==='新增');
  addBtn?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1200));
  comp=await getComp('Basic','Button.xml');
  const afterAdd=comp.elements.filter(e=>e.depth===1).length;
  await s.dispatch('menu.edit.undo');
  await new Promise(r=>setTimeout(r,1200));
  comp=await getComp('Basic','Button.xml');
  const afterUndo=comp.elements.filter(e=>e.depth===1).length;

  await open('Builder','MainView.xml');
  await until(()=>tabTitles().includes('MainView.xml'),30000);
  await until(()=>((document.querySelector('.shell-timeline-frame canvas')?.__scene||[]).some(x=>x.text==='newVersionShow')),30000);
  await new Promise(r=>setTimeout(r,700));
  const tabsMain=tabTitles();
  const timelineTexts=((document.querySelector('.shell-timeline-frame canvas')?.__scene||[]).filter(x=>x.text).map(x=>x.text));
  const officialTimeline=timelineTexts.includes('newVersionShow');
  const blocks=[...document.querySelectorAll('.shell-transition-block')];
  const firstTime=blocks[0]?.querySelector('.shell-transition-item input[title="time"]');
  if(firstTime){firstTime.value='7';firstTime.dispatchEvent(new Event('input',{bubbles:true}))}
  await new Promise(r=>setTimeout(r,150));
  [...document.querySelectorAll('.shell-transition-actions button')].find(b=>b.textContent.includes('保存动效'))?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1500));
  const main=await getComp('Builder','MainView.xml');
  const trans=main.transitions?.find(t=>t.name==='newVersionShow');
  const transSaved=trans?.items?.some(i=>i.time==='7');

  return JSON.stringify({hasInspector,hier:hierRows.length,tabsButton,officialBasic,officialHierarchy,officialController,pageOn,officialType,basicApplied,textSaved,moved,beforeCount,afterAdd,afterUndo,tabsMain,officialTimeline,transBlocks:blocks.length,transSaved})
})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-editor-smoke.png', '--wait', '9000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 240000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const ok =
    got.hasInspector &&
    got.hier > 3 &&
    got.officialBasic &&
    got.officialHierarchy &&
    got.officialController &&
    String(got.pageOn).includes('down') &&
    got.officialType &&
    got.basicApplied &&
    got.textSaved &&
    got.moved &&
    got.afterAdd === got.beforeCount + 1 &&
    got.afterUndo === got.beforeCount &&
    got.tabsMain.includes('MainView.xml') &&
    got.officialTimeline &&
    got.transBlocks === 3 &&
    got.transSaved
  if (!ok) throw new Error(`编辑器工作区不对：${JSON.stringify(got)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}