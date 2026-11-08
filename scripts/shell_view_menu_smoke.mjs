#!/usr/bin/env node
/**
 * View 菜单剩余项验收（真实命令）：
 *   Toggle show grid / Toggle snap to grid（文档画布网格与拖拽吸附）、
 *   面板显隐（Library/Favorites/Search/Console/Inspector/Timeline）、Reset Layout、
 *   TextArea 的大文本编辑入口（官方 TextInputDialog，保存/取消/撤销）、
 *   Canvas Settings 面板的 gridSize 即时写回。
 *
 *   node scripts/shell_view_menu_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-view-menu-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`

const expr = `(async()=>{ try {
  const s=window.__reaShell;
  if(!s)return JSON.stringify({shell:false});
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const until=async(fn,ms=20000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const canvasOf=(sel)=>document.querySelector(sel);
  const clickAt=(c,x,y)=>{const r=c.getBoundingClientRect();const px=r.left+x,py=r.top+y;c.dispatchEvent(new PointerEvent('pointerdown',{clientX:px,clientY:py,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:px,clientY:py,bubbles:true}))};
  const clickClient=(c,x,y)=>{c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};
  const clickItem=(c,text)=>{const it=(c.__scene||[]).find(e=>e.kind==='text'&&String(e.text||'').trim().replace(/^✓ /,'')===text);if(!it)return false;clickAt(c,it.x+5,it.y+5);return true};
  const overlayAlpha=()=>{const c=document.querySelector('.shell-doc-canvas canvas.overlay');if(!c)return null;const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=4)if(d[i])n++;return n};
  const out={};
  out.ready=await until(()=>s.ready,20000);

  // 0) 归零：去掉上一次 localStorage 留下的 workspace 状态。
  if(s.workspace.showGrid) await s.dispatch('menu.view.toggleGrid');
  if(s.workspace.snapToGrid) await s.dispatch('menu.view.toggleSnapToGrid');
  await s.dispatch('menu.view.resetLayout');
  await sleep(300);

  // 1) 打开一个含根级文本的组件，等类型面板就绪。
  await s.openDocument('Builder','AboutDialog.xml');
  out.doc=await until(()=>s.doc&&s.doc.component==='AboutDialog.xml',20000);
  const target=s.doc?.elements?.find(e=>e.kind==='text'&&e.depth===1&&String(e.attrs.text??'').trim());
  out.target=target?{id:target.id,text:target.attrs.text,xy:target.attrs.xy}:null;
  s.selectDocIds([target.id]);
  await sleep(900);
  out.typePanel=await until(()=>s.typePanelKey==='TextPropsPanel.xml',8000);
  out.typePrefill=await until(()=>s.typePanelValue('text')===target.attrs.text,12000);

  // 2) View 菜单实际项（官方 Toggle show grid / Toggle snap to grid + 面板显隐）。
  const main=canvasOf('.shell-stage canvas');
  const view=(main.__scene||[]).find(e=>e.kind==='text'&&String(e.text||'').trim()==='View');
  out.viewMenu=!!view;
  clickAt(main,view.x+5,view.y+5);
  const pop=await until(()=>s.popup,8000);
  out.viewItems=(pop?.items||[]).map(x=>x.title);
  out.hasGridItem=out.viewItems.some(t=>t.replace(/^✓ /,'')==='Toggle show grid');
  out.hasSnapItem=out.viewItems.some(t=>t.replace(/^✓ /,'')==='Toggle snap to grid');
  out.hasLibraryItem=out.viewItems.some(t=>t.replace(/^✓ /,'')==='Library');
  out.hasInspectorItem=out.viewItems.some(t=>t.replace(/^✓ /,'')==='Inspector');
  out.hasTimelineItem=out.viewItems.some(t=>t.replace(/^✓ /,'')==='Timeline');
  out.hasConsoleItem=out.viewItems.some(t=>t.replace(/^✓ /,'')==='Console');
  out.hasResetLayout=out.viewItems.some(t=>t==='Reset Layout');

  // 3) 真实点击 Toggle show grid：先清选中，确认 overlay 从 0 变网格。
  s.selectDocIds([]);
  await sleep(400);
  const offAlpha=overlayAlpha();
  const popReady=await until(()=>{
    const c=canvasOf('.shell-popup canvas');
    return c&&(c.__scene||[]).some(e=>e.kind==='text'&&String(e.text||'').trim()==='Toggle show grid')?c:null;
  },8000);
  out.gridClick=popReady?clickItem(popReady,'Toggle show grid'):false;
  out.gridOn=await until(()=>s.workspace.showGrid,5000);
  await sleep(500);
  const onAlpha=overlayAlpha();
  out.gridAlpha={off:offAlpha,on:onAlpha};
  // 再点一次关掉，验证菜单勾选前缀随状态变化。
  await until(()=>!s.popup,5000);
  clickAt(main,view.x+5,view.y+5);
  await until(()=>s.popup,6000);
  const pop2=await until(()=>{
    const p=s.popup;
    return p&&p.items.some(t=>String(t.title||'').startsWith('✓ Toggle show grid'))?p:null;
  },8000);
  out.gridItemChecked=!!pop2;
  const popReady2=await until(()=>{
    const c=canvasOf('.shell-popup canvas');
    return c&&(c.__scene||[]).some(e=>e.kind==='text'&&String(e.text||'').trim().startsWith('✓ Toggle show grid'))?c:null;
  },8000);
  out.gridClickOff=popReady2?clickItem(popReady2,'Toggle show grid'):false;
  out.gridOff=await until(()=>!s.workspace.showGrid,5000);
  await sleep(400);
  out.gridAlphaOff=overlayAlpha();

  // 4) Toggle snap to grid：拖 13 设计 px，落点应对齐网格。
  await s.dispatch('menu.view.toggleGrid');
  await s.dispatch('menu.view.toggleSnapToGrid');
  await sleep(500);
  out.gridSize=s.workspace.gridSize;
  s.selectDocIds([target.id]);
  await sleep(700);
  const docCanvas=canvasOf('.shell-doc-canvas canvas');
  const sc=(docCanvas.__scene||[]).find(e=>e.id===target.id&&e.depth===0);
  if(sc){
    const r=docCanvas.getBoundingClientRect();
    const sx=r.width/docCanvas.width, sy=r.height/docCanvas.height;
    const px=r.left+(sc.x+sc.w/2)*sx, py=r.top+(sc.y+sc.h/2)*sy;
    const d=13*sx;
    const mk=(t,x,y)=>new PointerEvent(t,{clientX:x,clientY:y,bubbles:true,pointerId:1,buttons:1});
    docCanvas.dispatchEvent(mk('pointerdown',px,py));
    docCanvas.dispatchEvent(mk('pointermove',px+d,py));
    docCanvas.dispatchEvent(mk('pointerup',px+d,py));
    out.snapMoved=await until(()=>{const el=s.doc?.elements?.find(e=>e.id===target.id);return el&&el.attrs.xy!==target.attrs.xy?el.attrs.xy:null},12000);
    if(out.snapMoved){
      const nums=out.snapMoved.split(',').map(Number);
      out.snapMod=nums.map(n=>((n%s.workspace.gridSize)+s.workspace.gridSize)%s.workspace.gridSize);
    }
    await s.dispatch('menu.edit.undo');
    await until(()=>s.doc?.elements?.find(e=>e.id===target.id)?.attrs?.xy===target.attrs.xy,10000);
  }
  out.snapRestored=s.doc?.elements?.find(e=>e.id===target.id)?.attrs?.xy===target.attrs.xy;
  await s.dispatch('menu.view.toggleSnapToGrid');
  await s.dispatch('menu.view.toggleGrid');

  // 5) 面板显隐：右栏 Inspector / 底栏 Timeline / 左栏四页。
  const visible=(q)=>{const el=document.querySelector(q);return !!el&&getComputedStyle(el).display!=='none'&&el.getBoundingClientRect().width>0};
  await sleep(400);
  out.panelInitial={lib:visible('.shell-library'),insp:visible('.shell-inspector'),tl:visible('.shell-timeline-wrap')};
  await s.dispatch('menu.view.inspector'); await sleep(350); out.inspOff=!visible('.shell-inspector');
  await s.dispatch('menu.view.inspector'); await sleep(350); out.inspOn=visible('.shell-inspector');
  await s.dispatch('menu.view.timeline'); await sleep(350); out.tlOff=!visible('.shell-timeline-wrap');
  await s.dispatch('menu.view.timeline'); await sleep(350); out.tlOn=visible('.shell-timeline-wrap');
  await s.dispatch('menu.view.console'); await sleep(450);
  out.consoleTab=s.workspace.leftTab==='console'&&visible('.shell-library');
  await s.dispatch('menu.view.library'); await sleep(350);
  out.libraryTab=s.workspace.leftTab==='library';
  await s.dispatch('menu.view.library'); await sleep(350);
  out.libraryHidden=!visible('.shell-library')&&!s.workspace.leftPanel;
  await s.dispatch('menu.view.resetLayout'); await sleep(450);
  out.resetLayout=visible('.shell-library')&&visible('.shell-inspector')&&visible('.shell-timeline-wrap')&&s.workspace.leftTab==='library';
  out.libraryRowsAfterReset=(window.__reaLibraryRows||[]).length;

  // 6) 大文本编辑：TextArea 的 textEdit 图标 → 官方 TextInputDialog。
  s.selectDocIds([target.id]);
  await sleep(900);
  const openBig=async()=>{
    const rect=s.typePanelControlRect('text');
    const icon=s.typePanelScene().find(e=>e.name==='textEdit');
    const c=canvasOf('.shell-type-panel canvas');
    if(!rect||!icon||!c)return null;
    const x=rect.x+(icon.x-5)*rect.sx+10*rect.sx;
    const y=rect.y+(icon.y-4)*rect.sy+10*rect.sy;
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    return await until(()=>s.bigText?.rendered,12000);
  };
  const clickBig=(name)=>{const r=s.bigTextControlRect(name);const c=canvasOf('.shell-bigtext canvas');if(!r||!c)return false;clickClient(c,r.x+r.w/2,r.y+r.h/2);return true};
  out.bigOpened=!!(await openBig());
  out.bigInitial=s.bigTextValue();
  out.bigTarget=s.bigText?.targetId;
  out.bigSet=s.setBigText('BIG LINE 1\\nBIG LINE 2');
  await sleep(250);
  out.bigValue=s.bigTextValue();
  out.bigOk=clickBig('ok');
  out.bigClosed=await until(()=>!s.bigText,10000);
  out.bigApplied=await until(()=>String(s.doc?.elements?.find(e=>e.id===target.id)?.attrs?.text??'').includes('BIG LINE 1'),10000);
  out.undoAfterBig=s.docUndoCount;
  await s.dispatch('menu.edit.undo');
  out.bigUndone=await until(()=>s.doc?.elements?.find(e=>e.id===target.id)?.attrs?.text===target.attrs.text,10000);

  await sleep(400);
  out.bigOpened2=!!(await openBig());
  s.setBigText('CANCELLED');
  await sleep(250);
  out.bigCancel=clickBig('cancel');
  out.bigClosed2=await until(()=>!s.bigText,8000);
  out.bigCancelKept=s.doc?.elements?.find(e=>e.id===target.id)?.attrs?.text===target.attrs.text;
  out.undoAfterCancel=s.docUndoCount;

  // 7) Canvas Settings：showGrid 复选 + gridSize 数字输入即时生效。
  await s.dispatch('menu.tool.canvas');
  out.canvasOpen=!!(await until(()=>s.canvasSettings,8000));
  await sleep(900);
  const cs=canvasOf('.shell-canvas canvas');
  const beforeGrid=s.workspace.showGrid;
  const showRect=s.canvasSettingsControlRect('showGrid');
  out.canvasRect=!!showRect;
  if(showRect&&cs) clickClient(cs,showRect.x+showRect.w/2,showRect.y+showRect.h/2);
  out.canvasGridToggled=await until(()=>s.workspace.showGrid!==beforeGrid,5000);
  const sizeRect=s.canvasSettingsControlRect('gridSize');
  out.canvasSizeRect=!!sizeRect;
  if(sizeRect&&cs){
    clickClient(cs,sizeRect.x+sizeRect.w/2,sizeRect.y+sizeRect.h/2);
    const inp=await until(()=>document.querySelector('.shell-canvas .stage-input'),5000);
    out.canvasInput=!!inp;
    if(inp){inp.value='40';inp.dispatchEvent(new Event('input',{bubbles:true}));inp.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}))}
  }
  out.canvasGridSize=await until(()=>s.workspace.gridSize===40,5000);
  const modal=document.querySelector('.shell-modal');
  if(modal)modal.dispatchEvent(new PointerEvent('pointerdown',{clientX:5,clientY:5,bubbles:true}));
  out.canvasClosed=await until(()=>!s.canvasSettings,5000);

  // 8) 收尾：默认视图，避免把临时状态留在同一浏览器的 localStorage 里。
  await s.dispatch('menu.view.resetLayout');
  if(s.workspace.showGrid) await s.dispatch('menu.view.toggleGrid');
  if(s.workspace.snapToGrid) await s.dispatch('menu.view.toggleSnapToGrid');
  return JSON.stringify(out)
} catch(e){ return JSON.stringify({error:String(e&&e.stack||e)}) } })()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const beforeXml = readFileSync(`${project}/assets/Builder/dialogs/AboutDialog.xml`, 'utf8')

  const cap = spawnSync(
    process.execPath,
    [
      capture,
      '--selector', '.shell-stage canvas',
      '--out', 'C:/Temp/shell-view-menu.png',
      '--wait', '9000',
      '--eval', expr,
      '--url', url,
      '--timeout', '240000',
    ],
    { encoding: 'utf8', timeout: 300000 },
  )
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  if (got.error) throw new Error(got.error)

  const afterXml = readFileSync(`${project}/assets/Builder/dialogs/AboutDialog.xml`, 'utf8')
  const validate = await fetch(
    `${base}/api/validate?project=${encodeURIComponent(project)}`,
  ).then((r) => r.json())

  const ok =
    got.ready &&
    got.doc &&
    got.target &&
    got.typePanel &&
    got.typePrefill &&
    got.viewMenu &&
    got.hasGridItem &&
    got.hasSnapItem &&
    got.hasLibraryItem &&
    got.hasInspectorItem &&
    got.hasTimelineItem &&
    got.hasConsoleItem &&
    got.hasResetLayout &&
    got.gridClick &&
    got.gridOn &&
    got.gridAlpha &&
    got.gridAlpha.off === 0 &&
    got.gridAlpha.on > 1000 &&
    got.gridItemChecked &&
    got.gridClickOff &&
    got.gridOff &&
    got.gridAlphaOff === 0 &&
    got.gridSize > 1 &&
    got.snapMoved &&
    Array.isArray(got.snapMod) &&
    got.snapMod.every((n) => n === 0) &&
    got.snapRestored &&
    got.panelInitial?.lib &&
    got.panelInitial?.insp &&
    got.panelInitial?.tl &&
    got.inspOff &&
    got.inspOn &&
    got.tlOff &&
    got.tlOn &&
    got.consoleTab &&
    got.libraryTab &&
    got.libraryHidden &&
    got.resetLayout &&
    got.libraryRowsAfterReset > 100 &&
    got.bigOpened &&
    got.bigInitial === got.target.text &&
    got.bigSet &&
    got.bigValue.includes('BIG LINE 1') &&
    got.bigOk &&
    got.bigClosed &&
    got.bigApplied &&
    got.undoAfterBig > 0 &&
    got.bigUndone &&
    got.bigOpened2 &&
    got.bigCancel &&
    got.bigClosed2 &&
    got.bigCancelKept &&
    got.undoAfterCancel === got.undoAfterBig - 1 &&
    got.canvasOpen &&
    got.canvasRect &&
    got.canvasGridToggled &&
    got.canvasSizeRect &&
    got.canvasInput &&
    got.canvasGridSize &&
    got.canvasClosed &&
    beforeXml === afterXml &&
    validate.errors === 0

  if (!ok) {
    throw new Error(
      `View 菜单验收失败：${JSON.stringify({
        got,
        xmlRestored: beforeXml === afterXml,
        validateErrors: validate.errors,
      })}`,
    )
  }
  console.log(JSON.stringify({ ok: true, ...got, xmlRestored: true, validateErrors: validate.errors }))
} finally {
  rmSync(project, { recursive: true, force: true })
}