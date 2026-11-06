#!/usr/bin/env node
/**
 * 文档操作/对齐工具验收（官方 AlignToolbar + Edit 菜单命令）：
 *   Align ×6 / Same Width/Height / Uniform Row/Column / Grid layout / Exchange /
 *   Paste In Center / Replace Element / Show In Library / Convert To Component/Bitmap。
 *
 *   node scripts/shell_layout_smoke.mjs
 *
 * 使用临时工程副本，不触碰正式工程。文档操作全部走 /api/commands，验证写盘后的 XML。
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-layout-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`

const expr = `(async()=>{ try {
  const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');
  if(!s||!lib)return JSON.stringify({shell:false});
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=fn();if(v)return v;await sleep(150)}return null};
  for(let i=0;i<150&&(!window.__reaLibraryRows||!lib.__scene);i++)await sleep(100);
  const rows=window.__reaLibraryRows||[];
  const lr=lib.getBoundingClientRect();
  const open=async(name)=>{
    const idx=rows.findIndex(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name===name);
    if(idx<0)return null;
    const offset=Math.max(0,idx*22-200);
    lib.scrollListTo?.('treeView',offset);
    await sleep(350);
    const cur=Number((lib.__listScroll?.()||[]).find(x=>String(x[0]).endsWith(':treeView'))?.[1]||0);
    const rowY=28+idx*22-cur;
    const x=lr.left+70,y=lr.top+rowY;
    const click=()=>{lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};
    click();await sleep(250);click();
    return until(()=>s.doc&&s.doc.component===name,12000);
  };
  const byName=(n)=>s.doc.elements.find(e=>e.depth===1&&e.name===n);
  const box=(e)=>{const [x,y]=(e.attrs.xy||'0,0').split(',').map(Number);const [w,h]=(e.attrs.size||'0,0').split(',').map(Number);return {x,y,w,h,right:x+w,bottom:y+h,cx:x+w/2,cy:y+h/2}};
  const close=(a,b,eps=0.01)=>Math.abs(a-b)<=eps;
  const out={};
  const opened=await open('ButtonWithIcon.xml');
  if(!opened)return JSON.stringify({error:'open doc'});
  await sleep(800);
  const n11=()=>byName('n11'),n12=()=>byName('n12'),title=()=>byName('title'),icon=()=>byName('icon');
  const ids=(...els)=>els.map(e=>e().id);

  // 1) Align / Same Width / Same Height
  s.selectDocIds(ids(n11,title));
  out.alignRight=await s.docAlign('right');
  out.rightOk=close(box(n11()).right,box(title()).right);
  out.alignBottom=await s.docAlign('bottom');
  out.bottomOk=close(box(n11()).bottom,box(title()).bottom);
  out.sameWidth=await s.docSameSize('width');
  out.widthOk=close(box(n11()).w,box(title()).w);
  out.sameHeight=await s.docSameSize('height');
  out.heightOk=close(box(n11()).h,box(title()).h);

  // 2) Uniform row / column + Grid layout（直接调文档操作层，等价于面板 ok）
  s.selectDocIds(ids(n11,title));
  out.row=await s.docArrangeApply(0,4,4,2);
  const rowA=box(n11()),rowB=box(title());
  out.rowGapOk=rowB.y-(rowA.y+rowA.h)===4;
  s.selectDocIds(ids(n11,title));
  out.column=await s.docArrangeApply(1,4,6,2);
  const colA=box(n11()),colB=box(title());
  out.columnGapOk=colB.x-(colA.x+colA.w)===6;
  s.selectDocIds(ids(n11,n12,title,icon));
  out.grid=await s.docArrangeApply(2,3,5,2);
  const g11=box(n11()),g12=box(n12()),gt=box(title()),gi=box(icon());
  out.gridOk=close(g12.x,g11.x+g11.w+5)&&close(g12.y,g11.y)&&close(gt.y,g11.y+g11.h+3)&&close(gi.y,gt.y);

  // 3) Exchange Position
  s.selectDocIds(ids(n11,title));
  const before=[box(n11()),box(title())];
  out.exchange=await s.docExchangePosition();
  const after=[box(n11()),box(title())];
  out.exchangeOk=close(after[0].x,before[1].x)&&close(after[0].y,before[1].y)&&close(after[1].x,before[0].x)&&close(after[1].y,before[0].y);

  // 4) Paste In Center（复制 graph，粘贴后中心对齐容器中心）
  s.selectDocIds(ids(n11));
  await s.dispatch('menu.edit.copy');
  out.pasteCenter=await s.pasteDocClipboard('center');
  const pasted=s.doc.elements.find(e=>e.id===s.selectedDocIds[0]);
  const [cw,ch]=s.doc.size.split(',').map(Number);
  out.pasteCenterOk=!!pasted&&close(box(pasted).cx,cw/2)&&close(box(pasted).cy,ch/2);
  await s.dispatch('menu.edit.undo');
  await until(()=>!s.doc.elements.some(e=>e.id===pasted?.id));
  out.pasteUndoOk=!s.doc.elements.some(e=>e.id===pasted?.id);

  // 5) Show In Library：loader 的 ui:// url
  s.selectDocIds(ids(icon));
  out.find=await s.docShowInLibrary();
  out.findOk=out.find.revealed===true&&s.selectedLibraryIndex>0&&String(s.status).includes('Library');

  // 6) Arrange 对话框：官方 CustomArrangePanel，等 scene 就绪后点 ok
  s.selectDocIds(ids(n11,title,icon));
  out.arrangeOpen=await s.dispatch('menu.edit.gridLayout');
  const arrangeCanvas=await until(()=>{const c=document.querySelector('.shell-arrange canvas');return c&&(c.__scene||[]).length>10?c:null},15000);
  out.arrangeDialogOk=!!arrangeCanvas&&s.arrange?.mode===2;
  let arrangeClicked=false;
  if(arrangeCanvas){
    const ok=(arrangeCanvas.__scene||[]).find(x=>x.name==='ok');
    if(ok){
      const r=arrangeCanvas.getBoundingClientRect();
      const px=r.left+(ok.x+ok.w/2),py=r.top+(ok.y+ok.h/2);
      arrangeCanvas.dispatchEvent(new PointerEvent('pointerdown',{clientX:px,clientY:py,bubbles:true}));
      arrangeCanvas.dispatchEvent(new PointerEvent('pointerup',{clientX:px,clientY:py,bubbles:true}));
      arrangeClicked=true;
      await until(()=>!s.arrange,15000);
    }
  }
  out.arrangeClicked=arrangeClicked;
  out.arrangeClosedOk=!s.arrange;

  // 7) Replace Element：跨类型（graph -> image）
  s.selectDocIds(ids(n11));
  await s.dispatch('menu.edit.replace');
  await sleep(250);
  const sel=document.querySelector('.shell-replace select');
  let replaceOpt=null;
  if(sel){
    replaceOpt=[...sel.options].find(o=>o.text.includes('button_up.png'));
    if(replaceOpt){sel.value=replaceOpt.value;sel.dispatchEvent(new Event('change',{bubbles:true}));await sleep(100)}
  }
  const replaceBtn=[...document.querySelectorAll('.shell-replace button')].find(b=>b.textContent.trim()==='Replace');
  if(replaceBtn)replaceBtn.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await until(()=>byName('n11')?.kind==='image',15000);
  out.replaceCrossOk=byName('n11')?.kind==='image'&&byName('n11')?.attrs.fileName==='button_up.png'&&close(box(byName('n11')).w,62)&&close(box(byName('n11')).h,25);
  await s.dispatch('menu.edit.undo');
  await until(()=>byName('n11')?.kind==='graph',15000);
  out.replaceUndoOk=byName('n11')?.kind==='graph';

  // 8) Replace Element：同类型（image -> image）
  await open('Button.xml');
  await sleep(500);
  s.selectDocIds([byName('n5').id]);
  await s.dispatch('menu.edit.replace');
  await sleep(250);
  const sel2=document.querySelector('.shell-replace select');
  if(sel2){
    const opt=[...sel2.options].find(o=>o.text.includes('button_down.png'));
    if(opt){sel2.value=opt.value;sel2.dispatchEvent(new Event('change',{bubbles:true}));await sleep(100)}
  }
  const replaceBtn2=[...document.querySelectorAll('.shell-replace button')].find(b=>b.textContent.trim()==='Replace');
  if(replaceBtn2)replaceBtn2.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await until(()=>byName('n5')?.attrs.src==='phl68z',15000);
  out.replaceSameOk=byName('n5')?.attrs.src==='phl68z'&&byName('n5')?.kind==='image'&&close(box(byName('n5')).w,85)&&close(box(byName('n5')).h,25);
  await s.dispatch('menu.edit.undo');
  await until(()=>byName('n5')?.attrs.src==='phl68y',15000);
  out.replaceSameUndoOk=byName('n5')?.attrs.src==='phl68y';

  // 9) Convert To Component / Bitmap
  await open('ButtonWithIcon.xml');
  await sleep(500);
  window.prompt=()=> 'LayoutProbeCom';
  s.selectDocIds(ids(n11,title));
  out.convertComponent=await s.docConvertToComponent();
  await until(()=>s.doc.elements.some(e=>e.id&&e.attrs.fileName==='LayoutProbeCom.xml'),15000);
  const comEl=s.doc.elements.find(e=>e.attrs.fileName==='LayoutProbeCom.xml');
  out.convertComponentOk=!!comEl&&comEl.kind==='component';
  const comList=await (await fetch('/api/resources?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic')).json();
  const comRes=comList.resources.find(r=>r.name==='LayoutProbeCom.xml');
  out.convertComponentRes=!!comRes;
  if(comRes){
    const com=await (await fetch('/api/component?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic&component=LayoutProbeCom.xml')).json();
    out.convertComponentContent=com.elements.filter(e=>e.depth===1).length===2;
  }
  await s.dispatch('menu.edit.undo');
  await until(()=>byName('n11')?.kind==='graph',15000);
  out.convertComponentUndoOk=byName('n11')?.kind==='graph';

  window.prompt=()=> 'LayoutProbeBmp';
  s.selectDocIds(ids(n11,title));
  const bmpBefore=[box(n11()),box(title())];
  const bmpW=Math.round(Math.max(...bmpBefore.map(b=>b.right))-Math.min(...bmpBefore.map(b=>b.x)));
  const bmpH=Math.round(Math.max(...bmpBefore.map(b=>b.bottom))-Math.min(...bmpBefore.map(b=>b.y)));
  out.convertBitmap=await s.docConvertToBitmap();
  await until(()=>s.doc.elements.some(e=>e.kind==='image'&&e.attrs.fileName==='LayoutProbeBmp.png'),15000);
  const bmpEl=s.doc.elements.find(e=>e.kind==='image'&&e.attrs.fileName==='LayoutProbeBmp.png');
  out.bmpEl=bmpEl?{kind:bmpEl.kind,attrs:bmpEl.attrs}:null;
  out.convertBitmapOk=!!bmpEl&&close(box(bmpEl).w,bmpW)&&close(box(bmpEl).h,bmpH);
  const bmpList=await (await fetch('/api/resources?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic')).json();
  const bmpRes=bmpList.resources.find(r=>r.name==='LayoutProbeBmp.png');
  out.convertBitmapRes=!!bmpRes;
  if(bmpRes){
    const asset=await fetch('/api/asset?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic&id='+encodeURIComponent(bmpRes.id));
    out.convertBitmapBytes=(await asset.arrayBuffer()).byteLength;
  }
  await s.dispatch('menu.edit.undo');
  await until(()=>byName('n11')?.kind==='graph',15000);
  out.convertBitmapUndoOk=byName('n11')?.kind==='graph';

  // 10) 官方 AlignToolbar：先拉开 x，再点左对齐按钮（owner n33）
  await sleep(800);
  s.selectDocIds(ids(n11,title));
  await s.docArrangeApply(1,4,20,2);
  const spreadX=box(title()).x;
  const frameCanvas=await until(()=>{const c=document.querySelector('.shell-doc-frame canvas');return c&&(c.__scene||[]).length>50?c:null},30000);
  out.alignToolbarReady=!!frameCanvas;
  if(frameCanvas){
    const at=(frameCanvas.__scene||[]).find(it=>it.depth===1&&it.kind==='component'&&it.name==='n33');
    out.alignToolbarButton=at?{x:at.x,y:at.y,w:at.w,h:at.h}:null;
    if(at){
      const r=frameCanvas.getBoundingClientRect();
      const ratio=r.width/(parseFloat(frameCanvas.style.width)||r.width);
      const px=r.left+(at.x+at.w/2)*ratio,py=r.top+(at.y+at.h/2)*ratio;
      frameCanvas.dispatchEvent(new PointerEvent('pointerdown',{clientX:px,clientY:py,bubbles:true}));
      frameCanvas.dispatchEvent(new PointerEvent('pointerup',{clientX:px,clientY:py,bubbles:true}));
      await until(()=>box(n11()).x===box(title()).x&&s.lastCommand?.name==='menu.edit.alignLeft',15000);
    }
  }
  out.alignToolbarOk=spreadX>0&&box(n11()).x===box(title()).x&&s.lastCommand?.name==='menu.edit.alignLeft';
  out.last=s.lastCommand;
  return JSON.stringify(out);
} catch(e) { return JSON.stringify({error:String(e&&e.stack||e)}) }
})()`

const checks = [
  'rightOk',
  'bottomOk',
  'widthOk',
  'heightOk',
  'rowGapOk',
  'columnGapOk',
  'gridOk',
  'exchangeOk',
  'pasteCenterOk',
  'pasteUndoOk',
  'findOk',
  'arrangeDialogOk',
  'arrangeClicked',
  'arrangeClosedOk',
  'replaceCrossOk',
  'replaceUndoOk',
  'replaceSameOk',
  'replaceSameUndoOk',
  'convertComponentOk',
  'convertComponentRes',
  'convertComponentContent',
  'convertComponentUndoOk',
  'convertBitmapOk',
  'convertBitmapRes',
  'convertBitmapUndoOk',
  'alignToolbarReady',
  'alignToolbarOk',
]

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
      'C:/Temp/shell-layout-smoke.png',
      '--wait',
      '9000',
      '--eval',
      expr,
      '--url',
      url,
    ],
    { encoding: 'utf8', timeout: 480000 },
  )
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const failed = checks.filter((k) => got[k] !== true)
  const detail = {
    ok: failed.length === 0,
    failed,
    last: got.last?.name ?? null,
    bitmapBytes: got.convertBitmapBytes ?? 0,
    toolbarButton: got.alignToolbarButton ?? null,
  }
  if (failed.length) {
    console.error(JSON.stringify({ ...detail, got }, null, 2))
    throw new Error(`布局工具验收失败：${failed.join(', ')}`)
  }
  console.log(JSON.stringify({ ...detail, checks: checks.length }))
} finally {
  rmSync(project, { recursive: true, force: true })
}