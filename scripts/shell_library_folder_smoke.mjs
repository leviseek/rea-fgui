#!/usr/bin/env node
/**
 * Library 文件夹操作 + Paste All + Open with Default 验收（真实命令）：
 *   Rename Folder / Delete Folder（含引用保护）/ Copy + Paste All / Open with Default(dry_run)。
 *
 *   node scripts/shell_library_folder_smoke.mjs
 *
 * 使用临时工程副本；所有入口都走官方 LibraryView 画布 + Shell 的右键层，
 * Open with Default 走 dry_run，避免在测试机弹默认程序。
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7878'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-lib-folder-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`

const expr = `(async()=>{ try {
  const s=window.__reaShell;
  // Library 面板里还嵌着预览用的空画布：取“已渲染且面积最大”的那块才是列表本体。
  const lib=[...document.querySelectorAll('.shell-library canvas')]
    .filter((c)=>c.dataset.rendered&&c.width>0&&c.getBoundingClientRect().width>0)
    .sort((a,b)=>b.width*b.height-a.width*a.height)[0];
  if(!s||!lib)return JSON.stringify({shell:false});
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const until=async(fn,ms=20000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const apiJson=async(path)=>await (await fetch(path)).json();
  const proj=encodeURIComponent(${JSON.stringify(project)});
  const resources=async()=>await apiJson('/api/resources?project='+proj);
  const validate=async()=>await apiJson('/api/validate?project='+proj);
  const post=async(path,body)=>await (await fetch(path,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(Object.assign({project:${JSON.stringify(project)}},body))})).json();
  const findRow=(pred)=> (window.__reaLibraryRows||[]).findIndex(pred);
  const rowPoint=async(idx)=>{
    lib.scrollListTo?.('treeView', Math.max(0, idx*22-180));
    await sleep(350);
    const cur=Number((lib.__listScroll?.()||[]).find(x=>String(x[0]).endsWith(':treeView'))?.[1]||0);
    const r=lib.getBoundingClientRect();
    return {x:r.left+70,y:r.top+28+idx*22-cur};
  };
  const menu=()=>document.querySelector('.shell-context-menu');
  const menuHas=(label)=>{const m=menu();return !!m&&[...m.querySelectorAll('button')].some(b=>b.textContent.trim()===label)};
  const menuClick=(label)=>{
    const m=menu(); if(!m)return false;
    const b=[...m.querySelectorAll('button')].find(x=>x.textContent.trim()===label);
    if(!b)return false;
    b.dispatchEvent(new MouseEvent('click',{bubbles:true}));
    return true;
  };
  const rightClick=async(idx)=>{
    const p=await rowPoint(idx);
    lib.dispatchEvent(new MouseEvent('contextmenu',{clientX:p.x,clientY:p.y,bubbles:true,cancelable:true}));
    return until(()=>menu(),5000);
  };
  const typeModal=(value)=>{
    const el=document.querySelector('.shell-resource-action input');
    if(!el)return false;
    el.value=value; el.dispatchEvent(new Event('input',{bubbles:true}));
    return true;
  };
  const modalOk=()=>{
    const b=[...document.querySelectorAll('.shell-resource-action-actions button')].find(x=>x.textContent.trim()==='确定');
    if(!b)return false;
    b.dispatchEvent(new MouseEvent('click',{bubbles:true}));
    return true;
  };
  const out={};
  window.confirm=()=>true;

  for(let i=0;i<150&&(!window.__reaLibraryRows||!lib.__scene);i++)await sleep(120);
  await sleep(1200);
  out.rowsLoaded=(window.__reaLibraryRows||[]).length>700;

  // 1) 文件夹行 + 菜单项
  let idx=findRow(r=>r.folder&&r.folder.package==='Basic'&&r.folder.path==='/Button/');
  out.folderRowFound=idx>=0;
  let m=await rightClick(idx);
  out.folderMenu=!!m&&menuHas('Rename Folder...')&&menuHas('Delete Folder...')&&menuHas('Paste All')&&menuHas('Create Folder...');
  out.pasteDisabled=!!m&&[...m.querySelectorAll('button')].filter(b=>b.textContent.trim()==='Paste All').every(b=>b.disabled);
  menuClick('Create Folder...'); // 关掉菜单，不改状态

  // 2) Rename Folder：Button → Button2 → Button
  idx=findRow(r=>r.folder&&r.folder.package==='Basic'&&r.folder.path==='/Button/');
  m=await rightClick(idx);
  out.renameMenu=!!m&&menuClick('Rename Folder...');
  await sleep(400);
  out.renameModal=typeModal('Button2');
  out.renameClick=modalOk();
  out.renameOk=await until(async()=>{
    const d=await resources();
    return d.folders.some(f=>f.package==='Basic'&&f.path==='/Button2/');
  },15000);
  await s.refreshLibrary();
  idx=findRow(r=>r.folder&&r.folder.package==='Basic'&&r.folder.path==='/Button2/');
  m=await rightClick(idx);
  menuClick('Rename Folder...');
  await sleep(400);
  typeModal('Button'); await sleep(150); modalOk();
  out.renameBackOk=await until(async()=>{
    const d=await resources();
    return d.folders.some(f=>f.package==='Basic'&&f.path==='/Button/')&&!d.folders.some(f=>f.path==='/Button2/');
  },15000);
  out.validateAfterRename=(await validate()).errors===0;
  await s.refreshLibrary();

  // 3) Copy + Paste All（粘到包根目录）
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml'&&r.resource.path==='/Button/');
  m=await rightClick(idx);
  out.copyMenu=!!m&&menuClick('Copy');
  out.clipboardFilled=await until(()=>(s.libraryClipboardItems||[]).length===1,4000);
  idx=findRow(r=>r.packageName==='Basic');
  m=await rightClick(idx);
  out.pasteEnabled=!!m&&[...m.querySelectorAll('button')].filter(b=>b.textContent.trim()==='Paste All').every(b=>!b.disabled);
  out.pasteClick=menuClick('Paste All');
  out.pasteOk=await until(async()=>{
    const d=await resources();
    return d.resources.some(r=>r.package==='Basic'&&r.name==='Button.xml'&&r.path==='/');
  },15000);
  // 再贴一次 → 自动 _copy 改名
  await s.refreshLibrary();
  idx=findRow(r=>r.packageName==='Basic');
  m=await rightClick(idx);
  menuClick('Paste All');
  out.pasteDedupOk=await until(async()=>{
    const d=await resources();
    return d.resources.some(r=>r.package==='Basic'&&r.name==='Button_copy.xml'&&r.path==='/');
  },15000);
  const d2=await resources();
  const pasted=d2.resources.filter(r=>r.package==='Basic'&&r.path==='/'&&/^Button(_copy)?\\.xml$/.test(r.name));
  out.pastedCount=pasted.length===2;
  for(const r of pasted)await post('/api/resource/delete',{package:'Basic',id:r.id});
  await s.refreshLibrary();
  out.pasteCleaned=await until(async()=>{
    const d=await resources();
    return !d.resources.some(r=>r.package==='Basic'&&r.path==='/'&&/^Button(_copy)?\\.xml$/.test(r.name));
  },15000);

  // 4) Delete Folder（空文件夹直接删）
  await post('/api/resource/folder',{package:'Basic',path:'/',name:'TrashProbe'});
  await s.refreshLibrary();
  out.trashRow=await until(()=>findRow(r=>r.folder&&r.folder.package==='Basic'&&r.folder.path==='/TrashProbe/')>=0,8000);
  idx=findRow(r=>r.folder&&r.folder.package==='Basic'&&r.folder.path==='/TrashProbe/');
  m=await rightClick(idx);
  out.deleteMenu=!!m&&menuClick('Delete Folder...');
  out.deleteOk=await until(async()=>{
    const d=await resources();
    return !d.folders.some(f=>f.package==='Basic'&&f.path==='/TrashProbe/');
  },15000);
  out.validateAfterDelete=(await validate()).errors===0;

  // 5) Open with Default（dry_run 只解析路径）
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  const res=(window.__reaLibraryRows||[])[idx];
  const od=await s.openLibraryRowDefault(res,true);
  out.openDefaultOk=!!od&&String(od.path||'').replace(/\\\\/g,'/').endsWith('.xml')&&od.spawned===false;
  await s.refreshLibrary();
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  m=await rightClick(idx);
  out.openDefaultMenu=!!m&&menuHas('Open with Default')&&menuHas('Copy')&&menuHas('Paste All');
  menuClick('Locate Current Document');

  // 6) Duplicate Folder：/Button/ → /Button_copy/
  idx=findRow(r=>r.folder&&r.folder.package==='Basic'&&r.folder.path==='/Button/');
  m=await rightClick(idx);
  out.folderMenuDuplicate=!!m&&menuHas('Duplicate Folder');
  out.duplicateClick=menuClick('Duplicate Folder');
  out.duplicateOk=await until(async()=>{
    const d=await resources();
    return d.folders.some(f=>f.package==='Basic'&&f.path==='/Button_copy/');
  },20000);
  await s.refreshLibrary();
  const dDup=await resources();
  const dup=await (await fetch('/api/resources?project='+proj+'&package=Basic')).json();
  out.duplicateResources=dup.resources.filter(r=>r.path==='/Button_copy/').length>0;
  out.duplicateIdsFresh=!(dup.resources.some(r=>r.path==='/Button_copy/'&&dup.resources.some(o=>o.path!=='/Button_copy/'&&o.id===r.id)));
  const copyFolder=dup.resources.filter(r=>r.path==='/Button_copy/');
  for(const r of copyFolder)await post('/api/resource/delete',{package:'Basic',id:r.id});
  await post('/api/resource/folder/delete',{package:'Basic',path:'/Button_copy/',force:true});
  out.duplicateCleaned=await until(async()=>{
    const d=await resources();
    return !d.folders.some(f=>f.path==='/Button_copy/');
  },15000);
  await s.refreshLibrary();

  // 7) Component Properties（组件定义根属性）
  const compNow=await apiJson('/api/component?project='+proj+'&package=Builder&component=MainView.xml');
  out.componentRootEditable=!!compNow&&typeof compNow.root_attrs==='object';
  // 组件属性对话框要针对“当前打开的组件”：先显式打开它。
  await s.openDocument('Builder','MainView.xml');
  await until(()=>s.docInfo&&s.docInfo.open,20000);
  const openCp=await s.openComponentProps();
  out.componentPropsOpen=!!openCp&&openCp.opened===true;
  out.componentPropsDoc=!!(s.docInfo&&s.docInfo.open);
  const childId=(compNow.elements||[]).find(e=>e.depth===1&&e.id)?.id||'';
  out.componentPropsChild=!!childId;
  s.setComponentPropDraft('mask', childId);
  s.setComponentPropDraft('reversedMask', 'true');
  const saved=await s.saveComponentProps();
  out.componentPropsSaved=!!saved&&saved.saved===true;
  const after=await apiJson('/api/component?project='+proj+'&package=Builder&component=MainView.xml');
  out.componentPropsWritten=String(after.root_attrs?.mask||'')===childId&&String(after.root_attrs?.reversedMask||'')==='true';
  s.setComponentPropDraft('mask', '');
  s.setComponentPropDraft('reversedMask', '');
  const saved2=await s.saveComponentProps();
  const back=await apiJson('/api/component?project='+proj+'&package=Builder&component=MainView.xml');
  out.componentPropsReverted=!!saved2&&saved2.saved===true&&!back.root_attrs?.mask&&!back.root_attrs?.reversedMask;
  out.validateAfterComponentProps=(await validate()).errors===0;

  out.stillThere=(window.__reaLibraryRows||[]).length>700;
  return JSON.stringify(out);
} catch(e) { return JSON.stringify({error:String(e&&e.stack||e)}) }
})()`

const checks = [
  'rowsLoaded',
  'folderRowFound',
  'folderMenu',
  'pasteDisabled',
  'renameMenu',
  'renameModal',
  'renameClick',
  'renameOk',
  'renameBackOk',
  'validateAfterRename',
  'copyMenu',
  'clipboardFilled',
  'pasteEnabled',
  'pasteClick',
  'pasteOk',
  'pasteDedupOk',
  'pastedCount',
  'pasteCleaned',
  'trashRow',
  'deleteMenu',
  'deleteOk',
  'validateAfterDelete',
  'openDefaultOk',
  'openDefaultMenu',
  'folderMenuDuplicate',
  'duplicateClick',
  'duplicateOk',
  'duplicateResources',
  'duplicateIdsFresh',
  'duplicateCleaned',
  'componentRootEditable',
  'componentPropsOpen',
  'componentPropsChild',
  'componentPropsSaved',
  'componentPropsWritten',
  'componentPropsReverted',
  'validateAfterComponentProps',
  'stillThere',
]

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  console.log(`工程副本：${project}`)
  console.log(`页面：${url}`)
  const cap = spawnSync(
    process.execPath,
    [
      capture,
      '--selector',
      '.shell-library',
      '--out',
      'C:/Temp/shell-library-folder-smoke.png',
      '--wait',
      '9000',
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
  const failed = checks.filter((k) => got[k] !== true)
  const detail = { ok: failed.length === 0, failed }
  if (failed.length) {
    console.error(JSON.stringify({ ...detail, got }, null, 2))
    throw new Error(`Library 文件夹操作验收失败：${failed.join(', ')}`)
  }
  console.log(JSON.stringify({ ...detail, checks: checks.length }))
} finally {
  rmSync(project, { recursive: true, force: true })
}
