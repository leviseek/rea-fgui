#!/usr/bin/env node
/**
 * List 布局 / 树设置 / 列表项编辑验收：
 *   - ListPropsPanel 的 layoutEdit 打开官方 ListLayoutPropsPanel，
 *     真实写 autoItemSize / foldInvisibleItems / scrollItemToViewOnClick；
 *   - treeOption 在 treeView=true 时打开官方 TreeSettingsPanel，
 *     真实写 indent / clickToExpand；
 *   - editItems 打开官方 ListItemsEditDialog，工具栏 add/insert/remove/moveUp/moveDown
 *     走 list_item 命令，行字段 url/title/icon/name/level 真实映射 <item> 属性，
 *     clearOnPublish 写 list 属性，save/apply/cancel 语义与撤销。
 *
 *   node scripts/shell_list_items_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-list-items-smoke'
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=ListProbe.xml`
const capture = resolve('scripts/capture_stage.mjs')

const post = async (path, body) => {
  const r = await fetch(base + path, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  })
  const text = await r.text()
  try {
    return JSON.parse(text)
  } catch {
    return { error: text, status: r.status }
  }
}

const expr = `(async()=>{ try {
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const project=${JSON.stringify(project)};
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const s=window.__reaShell;
  if(!s)return JSON.stringify({noShell:true});
  await until(()=>s.ready,30000);
  await s.openDocument('Builder','ListProbe.xml');
  if(!await until(()=>s.doc&&s.doc.component==='ListProbe.xml',20000))return JSON.stringify({openFailed:true});
  await sleep(700);

  const el=()=>s.doc?.elements?.find(e=>e.name==='probeList');
  const attrs=()=>({...el()?.attrs});
  const panelCanvas=()=>document.querySelector('.shell-type-panel canvas');
  const panelScene=()=>panelCanvas()?.__scene||[];
  const waitPanel=async(key,required=[])=>{for(let i=0;i<600;i++){const c=panelCanvas();const sc=c?.__scene||[];if(c&&c.dataset.key==='Builder/'+key&&sc.some(x=>x.kind==='component'&&x.depth===0)&&required.every(n=>sc.some(x=>x.kind==='component'&&x.depth===0&&x.name===n)))return sc;await sleep(100)}return []};
  const select=async(name)=>{const e=s.doc?.elements?.find(x=>x.name===name);if(!e)return false;s.selectDocIds([e.id]);await sleep(700);return true};
  const clickCtrl=async(name)=>{
    const r=s.typePanelControlRect(name);const c=panelCanvas();
    if(!r||!c)return false;
    const x=r.x+Math.min(10,Math.max(2,r.w/2)),y=r.y+Math.min(10,Math.max(2,r.h/2));
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(450);
    return true;
  };
  const clickStage=async(sel,name,rectFn)=>{
    const r=rectFn(name);const c=document.querySelector(sel+' canvas');
    if(!r||!c)return false;
    const x=r.x+Math.min(10,Math.max(2,r.w/2)),y=r.y+Math.min(8,Math.max(2,r.h/2));
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(450);
    return true;
  };
  const typeTreeInput=async(value)=>{
    const r=s.listTreeControlRect('indent');
    if(!await clickStage('.shell-listtree','indent',s.listTreeControlRect))return false;
    const i=document.querySelector('.shell-listtree .stage-input');
    if(!i)return false;
    i.focus();
    i.value=value;
    i.dispatchEvent(new Event('input',{bubbles:true}));
    await sleep(200);
    i.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));
    await sleep(300);
    i.blur();
    await sleep(700);
    return true;
  };
  const row=()=>s.listItems?.rows||[];
  const docItems=()=>{const els=s.doc?.elements||[];const list=els.find(e=>e.name==='probeList');const at=list?els.indexOf(list):-1;return at<0?[]:els.filter((e,i)=>i>at&&e.depth===list.depth+1&&e.kind==='item').map(e=>({title:String(e.attrs?.title??'')}))};
  const waitAttr=async(name,value,ms=15000)=>!!await until(()=>attrs()[name]===value,ms);

  const res={};
  await select('probeList');
  await waitPanel('ListPropsPanel.xml',['layoutEdit','treeViewEnabled','treeOption','editItems'],()=>s.typePanelValue('lineGap')==='2');
  res.panelControls={layoutEdit:!!s.typePanelControlRect('layoutEdit'),treeOption:!!s.typePanelControlRect('treeOption'),editItems:!!s.typePanelControlRect('editItems')};

  // 1) layoutEdit：默认值（单列）→ 关 autoItemSize、开 foldInvisibleItems、关 scrollItemToViewOnClick
  res.layoutOpen=await clickCtrl('layoutEdit');
  res.layoutReady=!!await until(()=>s.listLayout&&s.listLayout.ready,12000);
  res.layoutDraft0=s.listLayout?.draft;
  res.layoutFoldClick=await clickStage('.shell-listlayout','foldInvisibleItems',s.listLayoutControlRect);
  res.layoutFold=await waitAttr('foldInvisibleItems','true');
  res.layoutAutoClick=await clickStage('.shell-listlayout','autoResizeItem',s.listLayoutControlRect);
  res.layoutAuto=await waitAttr('autoItemSize','false');
  res.layoutScrollClick=await clickStage('.shell-listlayout','scrollItemToViewOnClick',s.listLayoutControlRect);
  res.layoutScroll=await waitAttr('scrollItemToViewOnClick','false');
  res.afterLayout=attrs();
  res.layoutUndoAdd=s.docUndoCount>=3;
  s.closeListLayout();
  await sleep(300);
  res.layoutReopen=await clickCtrl('layoutEdit');
  res.layoutReopenReady=!!await until(()=>s.listLayout&&s.listLayout.ready,12000);
  res.layoutDraft1=s.listLayout?.draft;
  s.closeListLayout();

  // 2) treeOption：先 treeView=true，再写 indent / clickToExpand
  res.treeToggle=await clickCtrl('treeViewEnabled');
  res.treeOn=await waitAttr('treeView','true');
  await sleep(500);
  res.treeOptionVisible=!!await until(()=>s.typePanelControlRect('treeOption'),8000);
  res.treeOpen=await clickCtrl('treeOption');
  res.treeReady=!!await until(()=>s.listTree&&s.listTree.ready,12000);
  res.treeInitial={indent:s.listTree?.indent,title:s.listTree?.clickToExpand,draft:s.listTree?.draft};
  res.treeIndentType=await typeTreeInput('22');
  res.treeIndent=await waitAttr('indent','22');
  res.treeClick=await s.applyListTreeClickToExpand(2);
  res.treeClickSaved=await waitAttr('clickToExpand','2');
  res.afterTree=attrs();
  s.closeListTree();
  await sleep(300);
  res.treeReopen=await clickCtrl('treeOption');
  res.treeReopenReady=!!await until(()=>s.listTree&&s.listTree.ready,12000);
  res.treeReopenValue={indent:s.listTree?.indent,title:s.listTree?.clickToExpand};
  s.closeListTree();

  // 3) editItems：工具栏 + 行字段 + clearOnPublish；先 cancel 验证不写盘
  res.itemsOpen=await clickCtrl('editItems');
  res.itemsReady=!!await until(()=>s.listItems&&s.listItems.ready&&s.listItems.prefilled&&row().length===2,15000);
  res.itemsInitial=row().map(r=>({title:r.title}));
  await until(()=>s.listItemsControlRect('cancel'),10000);
  const undoBeforeCancel=s.docUndoCount;
  s.listItemsSet(0,'title','Nope');
  await sleep(200);
  res.itemsCancelClick=await clickStage('.shell-listitems','cancel',s.listItemsControlRect);
  res.itemsCancelClosed=!!await until(()=>!s.listItems,8000);
  res.cancelKept=!!await until(()=>row().length===0&&attrs().title===undefined,8000);
  res.cancelUndoKept=s.docUndoCount===undoBeforeCancel;

  // 重新打开真正的编辑
  res.itemsOpen2=await clickCtrl('editItems');
  res.itemsReady2=!!await until(()=>s.listItems&&s.listItems.ready&&s.listItems.prefilled&&row().length===2,15000);
  await until(()=>s.listItemsControlRect('addItem'),10000);
  // addItem → 末尾 Gamma
  res.addClick=await clickStage('.shell-listitems','addItem',s.listItemsControlRect);
  res.added=!!await until(()=>row().length===3,8000);
  s.listItemsSet(2,'title','Gamma');
  // 选中 0，insertItem → 头部 Inserted
  s.listItemsPick(0);
  res.insertClick=await clickStage('.shell-listitems','insertItem',s.listItemsControlRect);
  res.inserted=!!await until(()=>row().length===4,8000);
  s.listItemsSet(0,'title','Inserted');
  // moveDown → Inserted 到 1
  res.moveDownClick=await clickStage('.shell-listitems','moveDown',s.listItemsControlRect);
  res.movedDown=!!await until(()=>row()[1]?.title==='Inserted',8000);
  // 选中 3（Gamma 原位置现在是 Beta）删除 → [Alpha, Inserted, Beta]
  s.listItemsPick(3);
  res.removeClick=await clickStage('.shell-listitems','removeItem',s.listItemsControlRect);
  res.removed=!!await until(()=>row().length===3,8000);
  // 行字段 + clearOnPublish
  s.listItemsSet(0,'title','Alpha2');
  s.listItemsSet(0,'url','ui://2pshu6oiau3n1p');
  s.listItemsSet(0,'level','1');
  res.clearClick=await clickStage('.shell-listitems','clearOnPublish',s.listItemsControlRect);
  res.clearDraft=!!await until(()=>s.listItems?.clearOnPublish===true,6000);
  res.applyClick=await clickStage('.shell-listitems','apply',s.listItemsControlRect);
  res.applySaved=!!await until(()=>attrs().clearOnPublish==='true'&&!s.listItems?.dirty,15000);
  res.applyStillOpen=!!s.listItems;
  res.afterApply=attrs();
  res.itemsAfterApply=row().map(r=>({title:r.title,url:r.url,level:r.level}));
  // 再改一行，save 关闭
  s.listItemsSet(1,'title','Inserted2');
  res.saveClick=await clickStage('.shell-listitems','save',s.listItemsControlRect);
  res.saveClosed=!!await until(()=>!s.listItems,12000);
  res.saveWritten=!!await until(()=>docItems()[1]?.title==='Inserted2',15000);
  res.afterSave=attrs();
  await sleep(500);

  // 4) 逐条撤销到种子（layout 3 + tree 2 + items 2）
  res.undoStart=Number(s.docUndoCount||0);
  for(let i=0;i<res.undoStart+2;i++){
    if(!s.docUndoCount)break;
    const before=s.docUndoCount;
    await s.dispatch('menu.edit.undo');
    await until(()=>s.docUndoCount<before&&!s.docBusy,12000);
    await sleep(200);
  }
  res.undoEnd=Number(s.docUndoCount||0);
  const disk=await (await fetch('/api/component?project='+encodeURIComponent(project)+'&package=Builder&component=ListProbe.xml')).json();
  const diskList=(disk.elements||[]).find(e=>e.name==='probeList');
  res.finalAttrs={...(diskList?.attrs||{})};
  const at=(disk.elements||[]).indexOf(diskList);
  res.finalRows=(disk.elements||[]).filter((e,i)=>i>at&&e.depth===diskList.depth+1&&e.kind==='item').map(e=>({title:String(e.attrs?.title??'')}));

  const v=await (await fetch('/api/validate?project='+encodeURIComponent(project))).json();
  res.validate={errors:v.errors,total:v.total};
  return JSON.stringify(res);
} catch(err){ return JSON.stringify({exception:String(err&&err.stack||err)}) } })()`

let seedXml = ''
try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cr = await post('/api/create-component', {
    project,
    package: 'Builder',
    name: 'ListProbe.xml',
    width: 300,
    height: 220,
  })
  if (!cr || cr.error) throw new Error(`create-component failed: ${JSON.stringify(cr)}`)
  const setup = await post('/api/commands', {
    project,
    commands: [
      {
        type: 'struct',
        op: 'add',
        package: 'Builder',
        component: 'ListProbe.xml',
        kind: 'list',
        name: 'probeList',
        new_id: 'n1_list',
        attrs: { xy: '10,10', size: '240,160', layout: 'column', lineGap: '2' },
      },
      {
        type: 'list_item',
        op: 'insert',
        package: 'Builder',
        component: 'ListProbe.xml',
        element: 'n1_list',
        index: 0,
        attrs: { title: 'Alpha' },
      },
      {
        type: 'list_item',
        op: 'insert',
        package: 'Builder',
        component: 'ListProbe.xml',
        element: 'n1_list',
        index: 1,
        attrs: { title: 'Beta' },
      },
    ],
  })
  if (!setup || setup.error || setup.written !== true) {
    throw new Error(`setup commands failed: ${JSON.stringify(setup)}`)
  }
  seedXml = readFileSync(`${project}/assets/Builder/ListProbe.xml`, 'utf8')

  const cap = spawnSync(
    process.execPath,
    [
      capture,
      '--selector',
      '.shell-library canvas',
      '--out',
      'C:/Temp/shell-list-items-smoke.png',
      '--wait',
      '9000',
      '--timeout',
      '600000',
      '--eval',
      expr,
      '--url',
      url,
    ],
    { encoding: 'utf8', timeout: 600000 },
  )
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const xml = readFileSync(`${project}/assets/Builder/ListProbe.xml`, 'utf8')
  const required = [
    'panelControls',
    'layoutOpen',
    'layoutReady',
    'layoutFoldClick',
    'layoutFold',
    'layoutAutoClick',
    'layoutAuto',
    'layoutScrollClick',
    'layoutScroll',
    'layoutReopen',
    'layoutReopenReady',
    'treeToggle',
    'treeOn',
    'treeOpen',
    'treeReady',
    'treeIndentType',
    'treeIndent',
    'treeClick',
    'treeClickSaved',
    'treeOptionVisible',
    'treeReopen',
    'treeReopenReady',
    'itemsOpen',
    'itemsReady',
    'itemsCancelClick',
    'itemsCancelClosed',
    'cancelKept',
    'cancelUndoKept',
    'itemsOpen2',
    'itemsReady2',
    'addClick',
    'added',
    'insertClick',
    'inserted',
    'moveDownClick',
    'movedDown',
    'removeClick',
    'removed',
    'clearClick',
    'clearDraft',
    'applyClick',
    'applySaved',
    'saveClick',
    'saveClosed',
    'saveWritten',
  ]
  const missing = required.filter((k) => !got[k])
  const itemOrder = [...xml.matchAll(/<item([^>]*)\/>/g)].map((m) => {
    const t = (m[1].match(/title="([^"]*)"/) ?? [])[1] ?? ''
    return t
  })
  const ok =
    !missing.length &&
    got.panelControls?.layoutEdit === true &&
    got.panelControls?.editItems === true &&
    got.layoutDraft0?.autoResizeItem === true &&
    got.layoutDraft0?.foldInvisibleItems === false &&
    got.layoutDraft0?.scrollItemToViewOnClick === true &&
    got.layoutDraft1?.autoResizeItem === false &&
    got.layoutDraft1?.foldInvisibleItems === true &&
    got.layoutDraft1?.scrollItemToViewOnClick === false &&
    got.treeInitial?.indent === '15' &&
    got.treeInitial?.title === '否' &&
    got.treeReopenValue?.indent === '22' &&
    got.treeReopenValue?.title === '双击' &&
    got.itemsInitial?.length === 2 &&
    got.itemsInitial?.[0]?.title === 'Alpha' &&
    got.itemsInitial?.[1]?.title === 'Beta' &&
    got.afterApply?.clearOnPublish === 'true' &&
    got.itemsAfterApply?.[0]?.title === 'Alpha2' &&
    got.itemsAfterApply?.[0]?.url === 'ui://2pshu6oiau3n1p' &&
    got.itemsAfterApply?.[0]?.level === '1' &&
    got.itemsAfterApply?.[1]?.title === 'Inserted' &&
    got.itemsAfterApply?.[2]?.title === 'Beta' &&
    got.afterSave?.clearOnPublish === 'true' &&
    got.finalAttrs?.clearOnPublish === undefined &&
    got.finalAttrs?.treeView === undefined &&
    got.finalAttrs?.autoItemSize === undefined &&
    got.finalAttrs?.foldInvisibleItems === undefined &&
    got.finalAttrs?.scrollItemToViewOnClick === undefined &&
    got.finalAttrs?.indent === undefined &&
    got.finalAttrs?.clickToExpand === undefined &&
    got.finalRows?.length === 2 &&
    got.finalRows?.[0]?.title === 'Alpha' &&
    got.finalRows?.[1]?.title === 'Beta' &&
    got.undoEnd === 0 &&
    got.validate?.errors === 0 &&
    itemOrder.join('|') === 'Alpha|Beta' &&
    xml === seedXml
  if (!ok) throw new Error(`List 布局/树/列表项不对：${JSON.stringify({ missing, got, itemOrder }, null, 2)}`)
  console.log(JSON.stringify({ ok: true, ...got, itemOrder, restoredBytes: xml === seedXml }))
} finally {
  rmSync(project, { recursive: true, force: true })
}