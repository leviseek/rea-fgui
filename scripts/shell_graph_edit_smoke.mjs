#!/usr/bin/env node
/**
 * Graph 多边形点编辑验收（真实写盘 + 官方面板 + 右键菜单）：
 *   - 选中 polygon graph → GraphPropsPanel 预填 pointIndex/pointX/pointY；
 *   - 面板 polygonEdit 进入顶点编辑，官方 EditingVerticesBar 显示；
 *   - 拖顶点 → /api/commands 写 points，可撤销；
 *   - 面板 pointX/pointY 数值输入 → 应用类型属性写盘；
 *   - shapeLocked 锁定后拖一个顶点 → 所有顶点整体平移；
 *   - 右键边 Add Vertex / 右键顶点 Delete Vertex；
 *   - regular graph 的 distance 写 distances、resetAll 删除 distances、拖顶点改距离；
 *   - 双击空白退出路径编辑，最终 validate.errors=0。
 *
 *   node scripts/shell_graph_edit_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-graph-edit-smoke'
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

  const cr=await post('/api/create-component',{project,package:'Builder',name:'GraphEditProbe.xml',width:300,height:200});
  if(!cr||cr.error)return JSON.stringify({createFailed:cr});
  const ar=await post('/api/commands',{project,commands:[
    {type:'struct',op:'add',package:'Builder',component:'GraphEditProbe.xml',kind:'graph',name:'polyGraph',attrs:{xy:'10,10',size:'120,100',type:'polygon',lineSize:'1',lineColor:'#ff000000',fillColor:'#ff3399ff',points:'0,0,120,0,120,100,0,100'}},
    {type:'struct',op:'add',package:'Builder',component:'GraphEditProbe.xml',kind:'graph',name:'regGraph',attrs:{xy:'160,10',size:'100,100',type:'regular',sides:'5',startAngle:'0',lineSize:'1',lineColor:'#ff000000',fillColor:'#ff33cc66'}},
  ]});
  if(!ar||ar.written!==true)return JSON.stringify({addFailed:ar});

  await s.openDocument('Builder','GraphEditProbe.xml');
  if(!await until(()=>s.doc&&s.doc.component==='GraphEditProbe.xml',20000))return JSON.stringify({openFailed:true});
  await sleep(600);

  const docCanvas=()=>document.querySelector('.shell-doc-canvas canvas');
  const stageScene=()=>docCanvas()?.__scene||[];
  const el=(name)=>s.doc?.elements?.find(e=>e.name===name);
  const pointsOf=(name)=>String(el(name)?.attrs?.points??'');
  const distOf=(name)=>el(name)?.attrs?.distances;
  const pointCount=(name)=>pointsOf(name).split(',').filter(x=>x!=='').length/2;
  const panelCanvas=()=>document.querySelector('.shell-type-panel canvas');
  const panelScene=()=>panelCanvas()?.__scene||[];
  const ctrl=(name)=>panelScene().find(x=>x.kind==='component'&&x.depth===0&&x.name===name);
  const waitPanel=async(key,required=[],ready=null)=>{for(let i=0;i<600;i++){const c=panelCanvas();const sc=c?.__scene||[];if(c&&c.dataset.key==='Builder/'+key&&sc.some(x=>x.kind==='component'&&x.depth===0)&&required.every(n=>sc.some(x=>x.kind==='component'&&x.depth===0&&x.name===n))&&(!ready||ready()))return sc;await sleep(100)}return []};
  const select=async(name)=>{const e=el(name);if(!e)return false;s.selectDocIds([e.id]);await sleep(500);return true};
  const rectOf=async(name)=>{
    for(let i=0;i<80;i++){
      if(s.typePanelSceneCount>0){const r=s.typePanelControlRect(name);if(r)return r}
      await sleep(120);
    }
    return null;
  };
  const scrollToCtrl=async(name)=>{
    let r=await rectOf(name);const ins=document.querySelector('.shell-inspector');
    if(!r||!ins)return null;
    const ir=ins.getBoundingClientRect();
    if(r.y<ir.top+8||r.y+r.h>ir.bottom-8){ins.scrollTop+=r.y-(ir.top+ir.height/2);await sleep(350);r=await rectOf(name)}
    return r;
  };
  const clickCtrl=async(name)=>{
    const r=await scrollToCtrl(name);if(!r)return false;
    const c=panelCanvas();
    const x=r.x+Math.min(10,Math.max(2,r.w/2));
    const y=r.y+Math.min(10,Math.max(2,r.h/2));
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(400);
    return true;
  };
  const inputVal=async(name,value)=>{
    if(!await clickCtrl(name))return false;
    const i=document.querySelector('.shell-type-panel .stage-input');
    if(!i)return false;
    i.value=value;i.dispatchEvent(new Event('input',{bubbles:true}));
    await sleep(200);
    return true;
  };
  const apply=async()=>{
    const b=[...document.querySelectorAll('.shell-official-actions button')].find(x=>x.textContent.includes('应用类型'));
    if(!b)return false;
    b.dispatchEvent(new MouseEvent('click',{bubbles:true}));
    await sleep(1200);
    return true;
  };
  const send=(type,x,y,buttons=1)=>{
    const c=docCanvas();
    c.dispatchEvent(new PointerEvent(type,{clientX:x,clientY:y,bubbles:true,pointerId:1,buttons,button:0}));
  };
  const dragVertex=async(index,dx,dy)=>{
    const v=s.graphVertexClient(index);
    if(!v)return false;
    send('pointerdown',v.x,v.y,1);
    await sleep(80);
    send('pointermove',v.x+dx,v.y+dy,1);
    await sleep(120);
    send('pointerup',v.x+dx,v.y+dy,0);
    await sleep(900);
    return true;
  };
  const menuAt=async(x,y)=>{
    docCanvas().dispatchEvent(new MouseEvent('contextmenu',{clientX:x,clientY:y,bubbles:true,cancelable:true}));
    return await until(()=>s.docMenu&&s.graphMenu,6000);
  };
  const clickMenu=async(label)=>{
    const b=[...document.querySelectorAll('.shell-context-menu button')].find(x=>x.textContent.trim()===label&&!x.disabled);
    if(!b)return false;
    b.dispatchEvent(new MouseEvent('click',{bubbles:true}));
    await sleep(1200);
    return true;
  };
  const pointIndexText=()=>String(panelScene().find(x=>x.name==='pointIndex')?.text??'');

  const res={};
  // 1) polygon 面板预填 + 进入编辑（pointX/pointY 只在顶点编辑时显示）
  await select('polyGraph');
  await waitPanel('GraphPropsPanel.xml',['polygonEdit','lineSize','type'],()=>ctrl('type')?.comboSelected==='多边形');
  res.enter=await clickCtrl('polygonEdit');
  res.editing=!!(await until(()=>s.graphEdit&&s.graphEdit.id===el('polyGraph')?.id,8000));
  await waitPanel('GraphPropsPanel.xml',['pointX','pointY','shapeLocked'],()=>s.typePanelValue('pointX')==='0'&&s.typePanelValue('pointY')==='0'&&pointIndexText()==='点0');
  res.polyPanel={
    type:ctrl('type')?.comboSelected,
    pointX:s.typePanelValue('pointX'),
    pointY:s.typePanelValue('pointY'),
    index:pointIndexText(),
    points:pointsOf('polyGraph'),
  };
  res.bar=await until(()=>{const c=document.querySelector('.shell-vertex-bar canvas');return c&&c.dataset.rendered?true:false},10000);
  res.vertexCount=(s.graphEdit?.info?.vertices||[]).length;

  // 2) 拖顶点 0 → 写 points；撤销恢复
  const before=pointsOf('polyGraph');
  const undoBefore=s.docUndoCount;
  res.drag=await dragVertex(0,18,12);
  res.dragChanged=!!(await until(()=>pointsOf('polyGraph')!==before,12000));
  res.dragPoints=pointsOf('polyGraph');
  res.dragUndoAdded=s.docUndoCount>undoBefore;
  await s.dispatch('menu.edit.undo');
  res.dragUndoRestored=!!(await until(()=>pointsOf('polyGraph')===before,12000));
  res.snapAfterDragUndo=pointsOf('polyGraph');

  // 3) 面板 pointX/pointY → 应用
  const s1=await inputVal('pointX','30');
  const s2=await inputVal('pointY','25');
  const s3=await apply();
  res.numericInputs=s1&&s2&&s3;
  res.numericSaved=!!(await until(()=>pointsOf('polyGraph').startsWith('30,25,'),12000));
  await s.dispatch('menu.edit.undo');
  await until(()=>pointsOf('polyGraph')===before,12000);
  res.numericUndo=pointsOf('polyGraph')===before;
  res.snapAfterNumeric=pointsOf('polyGraph');

  // 4) 锁定形状：拖一个顶点，所有点同向平移
  res.lockOn=await clickCtrl('shapeLocked');
  res.locked=!!(await until(()=>s.graphEdit?.locked===true,6000));
  const lockedBefore=pointsOf('polyGraph').split(',').map(Number);
  await dragVertex(1,12,8);
  const lockedAfter=pointsOf('polyGraph').split(',').map(Number);
  const dxs=[],dys=[];
  for(let i=0;i<Math.min(lockedBefore.length,lockedAfter.length);i+=2){dxs.push(lockedAfter[i]-lockedBefore[i]);dys.push(lockedAfter[i+1]-lockedBefore[i+1])}
  res.lockMoved=lockedAfter.join(',')!==lockedBefore.join(',');
  res.lockUniform=dxs.length>0&&dxs.every(v=>v===dxs[0])&&dys.every(v=>v===dys[0])&&dxs[0]!==0;
  res.lockDelta={dx:dxs[0],dy:dys[0]};
  await s.dispatch('menu.edit.undo');
  await until(()=>pointsOf('polyGraph')===before,12000);
  res.snapAfterLockUndo=pointsOf('polyGraph');
  await clickCtrl('shapeLocked');
  await until(()=>s.graphEdit?.locked===false,6000);

  // 5) 右键边 Add Vertex / 右键新顶点 Delete Vertex
  const v0=s.graphVertexClient(0), v1=s.graphVertexClient(1);
  const mid={x:(v0.x+v1.x)/2,y:(v0.y+v1.y)/2};
  res.edgeMenu=await menuAt(mid.x,mid.y);
  res.edgeMenuKind=s.graphMenu?.kind;
  res.addClicked=await clickMenu('Add Vertex');
  res.added=!!(await until(()=>pointCount('polyGraph')===5,12000));
  res.addedIndex=s.graphEdit?.index;
  res.addedCount=pointCount('polyGraph');
  const newVertex=s.graphVertexClient(res.addedIndex);
  res.newVertexMenu=await menuAt(newVertex.x,newVertex.y);
  res.newVertexMenuKind=s.graphMenu?.kind;
  res.delClicked=await clickMenu('Delete Vertex');
  res.deleted=!!(await until(()=>pointCount('polyGraph')===4,12000));
  res.deletedCount=pointCount('polyGraph');
  res.snapAfterDelete=pointsOf('polyGraph');

  // 6) regular：distance / resetAll / 拖顶点改距离
  await select('regGraph');
  await waitPanel('GraphPropsPanel.xml',['polygonEdit','sides','startAngle'],()=>ctrl('type')?.comboSelected==='正多边形');
  res.regEnter=await clickCtrl('polygonEdit');
  res.regEditing=!!(await until(()=>s.graphEdit?.id===el('regGraph')?.id,8000));
  await waitPanel('GraphPropsPanel.xml',['distance','resetAll'],()=>s.typePanelValue('distance')==='1'&&pointIndexText()==='点0');
  res.regPanel={type:ctrl('type')?.comboSelected,sides:s.typePanelValue('sides'),distance:s.typePanelValue('distance'),index:pointIndexText()};
  res.regDistanceInput=await inputVal('distance','0.5')&&await apply();
  res.regDistanceSaved=!!(await until(()=>String(distOf('regGraph')??'').startsWith('0.5,'),12000));
  res.regDistances=distOf('regGraph');
  res.resetClicked=await clickCtrl('resetAll');
  res.resetSaved=!!(await until(()=>distOf('regGraph')===undefined,12000));
  if(!await until(()=>s.graphEdit?.id===el('regGraph')?.id,6000))await s.graphEnter(el('regGraph')?.id);
  await dragVertex(0,-22,0);
  res.regDragDistance=await until(()=>String(distOf('regGraph')??'').startsWith('0.')||String(distOf('regGraph')??'').startsWith('1,')?distOf('regGraph'):null,12000);
  res.regDragFirst=Number(String(distOf('regGraph')??'').split(',')[0]);
  await s.dispatch('menu.edit.undo');
  await until(()=>distOf('regGraph')===undefined,12000);
  res.regDragUndo=distOf('regGraph')===undefined;

  // 7) 双击空白退出
  const rc=docCanvas().getBoundingClientRect();
  docCanvas().dispatchEvent(new MouseEvent('dblclick',{clientX:rc.left+rc.width/2,clientY:rc.top+rc.height/2,bubbles:true}));
  res.exited=!!(await until(()=>!s.graphEdit,6000));

  const v=await (await fetch('/api/validate?project='+encodeURIComponent(project))).json();
  res.validate={errors:v.errors,total:v.total};
  res.final={poly:pointsOf('polyGraph'),reg:distOf('regGraph')};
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
      'C:/Temp/shell-graph-edit-smoke.png',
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
  const xml = readFileSync(`${project}/assets/Builder/GraphEditProbe.xml`, 'utf8')
  const polyTag = (xml.match(/<graph[^>]*name="polyGraph"[^>]*>/) ?? [''])[0]
  const regTag = (xml.match(/<graph[^>]*name="regGraph"[^>]*>/) ?? [''])[0]
  const required = [
    'polyPanel',
    'enter',
    'editing',
    'bar',
    'drag',
    'dragChanged',
    'dragUndoAdded',
    'dragUndoRestored',
    'numericInputs',
    'numericSaved',
    'numericUndo',
    'lockOn',
    'locked',
    'lockMoved',
    'lockUniform',
    'edgeMenu',
    'edgeMenuKind',
    'addClicked',
    'added',
    'newVertexMenu',
    'newVertexMenuKind',
    'delClicked',
    'deleted',
    'regPanel',
    'regEnter',
    'regEditing',
    'regDistanceInput',
    'regDistanceSaved',
    'resetClicked',
    'resetSaved',
    'regDragFirst',
    'regDragUndo',
    'exited',
  ]
  const missing = required.filter((k) => !got[k])
  const ok =
    !missing.length &&
    got.polyPanel?.type === '多边形' &&
    got.polyPanel?.index === '点0' &&
    got.polyPanel?.points === '0,0,120,0,120,100,0,100' &&
    got.vertexCount === 4 &&
    got.edgeMenuKind === 'edge' &&
    got.newVertexMenuKind === 'vertex' &&
    got.addedCount === 5 &&
    got.deletedCount === 4 &&
    got.regPanel?.type === '正多边形' &&
    got.regPanel?.sides === '5' &&
    got.regPanel?.distance === '1' &&
    got.regPanel?.index === '点0' &&
    got.regDragFirst < 0.999 &&
    got.validate?.errors === 0 &&
    /type="polygon"/.test(polyTag) &&
    /points="/.test(polyTag) &&
    /type="regular"/.test(regTag) &&
    !/distances="/.test(regTag)
  if (!ok) throw new Error(`Graph 编辑不对：${JSON.stringify({ missing, got }, null, 2)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}