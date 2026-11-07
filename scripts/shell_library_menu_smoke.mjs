#!/usr/bin/env node
/**
 * Library 右键菜单验收（真实命令）：
 *   Create Folder / Set Exported / Update Resource / Copy URL / Reveal /
 *   Locate Current Document / Favorites / Groups / Package Settings / Remove Package。
 *
 *   node scripts/shell_library_menu_smoke.mjs
 *
 * 使用临时工程副本；所有菜单都走官方 LibraryView 画布 + Shell 的右键层，
 * 不调用坐标硬编码的隐藏方法（Reveal 走 dry_run，避免在测试机弹资源管理器）。
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-lib-menu-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`

const expr = `(async()=>{ try {
  const s=window.__reaShell;
  const lib=document.querySelector('.shell-library canvas');
  if(!s||!lib)return JSON.stringify({shell:false});
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const until=async(fn,ms=20000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const apiJson=async(path)=>await (await fetch(path)).json();
  const proj=encodeURIComponent(${JSON.stringify(project)});
  const resources=async()=>await apiJson('/api/resources?project='+proj);
  const info=async()=>await apiJson('/api/info?project='+proj);
  const findRow=(pred)=> (window.__reaLibraryRows||[]).findIndex(pred);
  const rowPoint=async(idx)=>{
    lib.scrollListTo?.('treeView', Math.max(0, idx*22-180));
    await sleep(350);
    const cur=Number((lib.__listScroll?.()||[]).find(x=>String(x[0]).endsWith(':treeView'))?.[1]||0);
    const r=lib.getBoundingClientRect();
    return {x:r.left+70,y:r.top+28+idx*22-cur};
  };
  const menu=()=>document.querySelector('.shell-context-menu');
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
  const clickRow=async(idx)=>{
    const p=await rowPoint(idx);
    lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:p.x,clientY:p.y,bubbles:true}));
    lib.dispatchEvent(new PointerEvent('pointerup',{clientX:p.x,clientY:p.y,bubbles:true}));
    await sleep(120);
  };
  const dblRow=async(idx)=>{
    const p=await rowPoint(idx);
    const fire=()=>{
      lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:p.x,clientY:p.y,bubbles:true}));
      lib.dispatchEvent(new PointerEvent('pointerup',{clientX:p.x,clientY:p.y,bubbles:true}));
    };
    fire(); await sleep(100); fire();
    return until(()=>s.doc,12000);
  };
  const input=async(sel,value)=>{
    const el=document.querySelector(sel); if(!el)return false;
    el.value=value; el.dispatchEvent(new Event('input',{bubbles:true}));
    return true;
  };
  const out={};

  for(let i=0;i<150&&(!window.__reaLibraryRows||!lib.__scene);i++)await sleep(120);
  await sleep(1200);
  out.rowsLoaded=(window.__reaLibraryRows||[]).length>700;
  out.packages=Array.isArray(s.libraryPackages)&&s.libraryPackages.includes('Basic')&&s.libraryPackages.includes('Builder');
  out.groupCombo=[...(lib.__scene||[])].some(x=>x.name==='group'&&(x.comboItems||[]).includes('All Packages'));

  // 1) 资源右键菜单 + Copy URL
  let idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  out.rowFound=idx>=0;
  let m=await rightClick(idx);
  out.menuOpen=!!m;
  out.menuItems=!!m&&['Copy URL','Copy Name','Update Resource...','Add To Favorites','Locate Current Document'].every(t=>[...m.querySelectorAll('button')].some(b=>b.textContent.trim()===t));
  out.copyUrlClicked=menuClick('Copy URL');
  await until(()=>String(s.clipboardText||'').startsWith('ui://'),3000);
  out.copyUrlOk=/^ui:\\/\\/nk9ejx23xualm$/.test(String(s.clipboardText||''));

  // 2) Set Not Exported / Set Exported（package.xml 真写）
  m=await rightClick(idx);
  out.unexportClicked=menuClick('Set Not Exported');
  out.unexportOk=await until(async()=>{
    const d=await resources();
    return d.resources.some(r=>r.package==='Basic'&&r.name==='Button.xml'&&r.exported===false);
  },8000);
  await until(()=>(window.__reaLibraryRows||[]).some(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml'&&r.resource.exported===false),8000);
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  m=await rightClick(idx);
  out.exportClicked=menuClick('Set Exported');
  out.exportOk=await until(async()=>{
    const d=await resources();
    return d.resources.some(r=>r.package==='Basic'&&r.name==='Button.xml'&&r.exported===true);
  },8000);

  // 3) Create Folder（空目录也能出现在树里）
  idx=findRow(r=>r.packageName==='Basic');
  m=await rightClick(idx);
  out.folderMenu=!!m&&[...m.querySelectorAll('button')].some(b=>b.textContent.trim()==='Create Folder...');
  menuClick('Create Folder...');
  await until(()=>document.querySelector('.shell-resource-action input'),3000);
  await input('.shell-resource-action input','UiSmoke');
  document.querySelector('.shell-resource-action-actions button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  out.folderRowOk=await until(()=>findRow(r=>r.folder&&r.folder.package==='Basic'&&r.folder.path==='/UiSmoke/')>=0,8000);
  out.folderApiOk=await until(async()=>{
    const d=await resources();
    return (d.folders||[]).some(f=>f.package==='Basic'&&f.path==='/UiSmoke/');
  },5000);

  // 4) Update Resource（浏览器 File -> base64 -> 覆盖实体文件）
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  m=await rightClick(idx);
  out.updateMenu=!!m&&menuClick('Update Resource...');
  await until(()=>document.querySelector('.shell-update-file input[type=file]'),3000);
  const up=document.querySelector('.shell-update-file input[type=file]');
  if(up){
    const dt=new DataTransfer();
    dt.items.add(new File(['<component size="85,25"><displayList><text id="t1" name="title" text="LibMenuProbe"/></displayList></component>'],'Button.xml',{type:'text/xml'}));
    up.files=dt.files;
    up.dispatchEvent(new Event('change',{bubbles:true}));
  }
  out.updatePicked=!!(await until(()=>s.libraryUpdate&&s.libraryUpdate.dataBase64,5000));
  document.querySelector('.shell-resource-action-actions button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  out.updateClosed=await until(()=>!s.libraryUpdate,8000);
  const comp=await apiJson('/api/component?project='+proj+'&package=Basic&component=Button.xml');
  out.updateOk=comp.size==='85,25'&&(comp.elements||[]).some(e=>e.name==='title'&&e.attrs&&e.attrs.text==='LibMenuProbe');

  // 5) Locate Current Document：展开折叠的祖先
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  await dblRow(idx);
  // 先等 Library 刷新稳定，再取折叠前基准；否则上一轮 refresh 会在 collapse 后重绘。
  await s.refreshLibrary();
  await sleep(1000);
  const titles=(lib.__scene||[]).filter(x=>x.component==='Basic/EditableTreeItem.xml').length;
  const lr=lib.getBoundingClientRect();
  lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:lr.left+269,clientY:lr.top+12,bubbles:true}));
  await sleep(600);
  const collapsed=(lib.__scene||[]).filter(x=>x.component==='Basic/EditableTreeItem.xml').length;
  const loc=await s.locateCurrentDocument();
  await sleep(900);
  const expanded=(lib.__scene||[]).filter(x=>x.component==='Basic/EditableTreeItem.xml').length;
  out.locateOk=!!loc.located&&expanded>collapsed&&s.selectedLibraryIndex===loc.index&&titles>collapsed;

  // 5b) Library 顶部 btnLocate 也走同一函数
  const lr2=lib.getBoundingClientRect();
  lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:lr2.left+269,clientY:lr2.top+12,bubbles:true}));
  await sleep(600);
  await clickRow(1);
  lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:lr2.left+197,clientY:lr2.top+12,bubbles:true}));
  await sleep(900);
  out.locateButtonOk=await until(()=>s.selectedLibraryIndex===loc.index&&String(s.status||'').includes('定位当前文档'),5000);

  // 6) Favorites：加入/切到 Favorites/移除
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  m=await rightClick(idx);
  out.favMenu=!!m&&menuClick('Add To Favorites');
  out.favSaved=await until(()=>s.libraryPrefs.favorites.some(f=>f.package==='Basic'&&f.id==='xualm'),5000);
  [...document.querySelectorAll('.shell-left-tabs button')].find(b=>b.textContent.trim()==='Favorites')?.click();
  out.favRows=await until(()=> (window.__reaFavoritesRows||[]).some(r=>r.resource&&r.resource.name==='Button.xml'),8000);
  const favCanvas=document.querySelectorAll('.shell-left-pane')[1]?.querySelector('canvas');
  if(favCanvas){
    await until(()=>(favCanvas.__scene||[]).some(x=>String(x.component||'').includes('EditableTreeItem')&&x.text==='Button.xml'),8000);
    const fr=favCanvas.getBoundingClientRect();
    const favRows=window.__reaFavoritesRows||[];
    const favIdx=favRows.findIndex(r=>r.resource&&r.resource.name==='Button.xml');
    if(favIdx>=0){
      const fy=fr.top+28+favIdx*22;
      favCanvas.dispatchEvent(new PointerEvent('pointerdown',{clientX:fr.left+70,clientY:fy,bubbles:true}));
      favCanvas.dispatchEvent(new PointerEvent('pointerup',{clientX:fr.left+70,clientY:fy,bubbles:true}));
      await sleep(400);
    }
  }
  const favActions=document.querySelectorAll('.shell-library-actions button');
  favActions[0]?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  out.favRemoved=await until(()=>s.libraryPrefs.favorites.length===0,5000);
  [...document.querySelectorAll('.shell-left-tabs button')].find(b=>b.textContent.trim()==='Library')?.click();
  await sleep(500);

  // 7) Groups：新建分组 / 勾包 / 保存 / 过滤 / ComboBox 切回 All
  s.openGroupsEditor();
  await until(()=>document.querySelector('.shell-groups'),4000);
  await input('.shell-groups-new input','SmokeGroup');
  document.querySelector('.shell-groups-new button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await until(()=>[...document.querySelectorAll('.shell-groups-list > button')].some(b=>b.textContent.includes('SmokeGroup')),3000);
  const basicBox=[...document.querySelectorAll('.shell-groups-packages input')].find(b=>b.parentElement.textContent.trim()==='Basic');
  if(basicBox){basicBox.checked=true;basicBox.dispatchEvent(new Event('change',{bubbles:true}))}
  [...document.querySelectorAll('.shell-groups .shell-json-actions button')].find(b=>b.textContent.trim()==='保存')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  out.groupSaved=await until(()=>!s.groupsOpen&&s.libraryPrefs.groups.some(g=>g.name==='SmokeGroup'&&g.packages.includes('Basic')),6000);
  await s.applyLibraryGroup('SmokeGroup');
  await sleep(900);
  const grouped=(window.__reaLibraryRows||[]).filter(r=>r.packageName).map(r=>r.packageName);
  out.groupFilterOk=grouped.length===1&&grouped[0]==='Basic';
  await until(()=>[...(lib.__scene||[])].some(x=>x.name==='group'&&(x.comboItems||[]).includes('All Packages')),5000);
  let popup=null, comboSelected=false;
  for(let attempt=0;attempt<3&&!comboSelected;attempt++){
    await sleep(700);
    if(!document.querySelector('.shell-combo-popup')){
      const pt=await rowPoint(0);
      const cy=lib.getBoundingClientRect().top+13;
      lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:pt.x,clientY:cy,bubbles:true}));
      lib.dispatchEvent(new PointerEvent('pointerup',{clientX:pt.x,clientY:cy,bubbles:true}));
    }
    popup=await until(()=>document.querySelector('.shell-combo-popup canvas'),4000);
    if(!popup) continue;
    await until(()=>[...(popup.__scene||[])].some(x=>String(x.component||'').includes('ComboBoxItem')&&x.text==='All Packages'),4000);
    const pr=popup.getBoundingClientRect();
    const item=(popup.__scene||[]).find(x=>String(x.component||'').includes('ComboBoxItem')&&x.text==='All Packages');
    if(!item) continue;
    const px=pr.left+item.x+item.w/2,py=pr.top+item.y+item.h/2;
    popup.dispatchEvent(new PointerEvent('pointerdown',{clientX:px,clientY:py,bubbles:true}));
    popup.dispatchEvent(new PointerEvent('pointerup',{clientX:px,clientY:py,bubbles:true}));
    comboSelected=await until(()=>s.libraryPrefs.activeGroup==='All Packages',5000);
  }
  out.groupComboOk=!!popup&&comboSelected;
  if(s.libraryPrefs.activeGroup!=='All Packages') await s.applyLibraryGroup('All Packages');

  // 8) Package Settings：写 package.xml 根属性
  idx=findRow(r=>r.packageName==='Basic');
  m=await rightClick(idx);
  out.packageSettingsMenu=!!m&&menuClick('Package Settings...');
  await until(()=>document.querySelector('.shell-package-settings'),5000);
  await input('.shell-package-settings input[type=number]','91');
  const sel=document.querySelector('.shell-package-settings select');
  if(sel){sel.value='true';sel.dispatchEvent(new Event('change',{bubbles:true}))}
  [...document.querySelectorAll('.shell-package-settings .shell-json-actions button')].find(b=>b.textContent.trim()==='保存')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  out.packageSettingsOk=await until(async()=>{
    const d=await apiJson('/api/package?project='+proj+'&package=Basic');
    return d.jpeg_quality===91&&d.compress_png===true;
  },6000);
  document.querySelector('.shell-package-settings .shell-doc-close')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));

  // 9) Remove Package：空包可删；有引用的 Basic 必须被拒绝
  window.confirm=()=>true;
  await fetch('/api/create-package',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({project:${JSON.stringify(project)},name:'TrashProbe'})});
  await s.refreshLibrary();
  out.trashRow=await until(()=>findRow(r=>r.packageName==='TrashProbe')>=0,6000);
  idx=findRow(r=>r.packageName==='TrashProbe');
  s.openLibraryMenuAt(idx);
  await sleep(200);
  out.removeMenu=!!menu()&&menuClick('Remove Package...');
  out.removeOk=await until(async()=>{
    const d=await info();
    return !d.packages.TrashProbe;
  },8000);
  idx=findRow(r=>r.packageName==='Basic');
  m=await rightClick(idx);
  menuClick('Remove Package...');
  out.removeGuardOk=await until(()=>String(s.status||'').includes('仍被')&&!!(window.__reaLibraryRows||[]).find(r=>r.packageName==='Basic'),8000);
  const infoAfter=await info();
  out.removeGuardPackage=!!infoAfter.packages.Basic;

  // 10) Reveal：dry_run 只校验路径，不弹资源管理器
  idx=findRow(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  await clickRow(idx);
  const rev=await s.revealLibrarySelection(true);
  out.revealOk=!!rev&&String(rev.path||'').replace(/\\\\/g,'/').endsWith('assets/Basic/Button/Button.xml')&&rev.spawned===false;

  out.last=s.lastCommand?.name||null;
  return JSON.stringify(out);
} catch(e) { return JSON.stringify({error:String(e&&e.stack||e)}) }
})()`

const checks = [
  'rowsLoaded',
  'packages',
  'groupCombo',
  'rowFound',
  'menuOpen',
  'menuItems',
  'copyUrlClicked',
  'copyUrlOk',
  'unexportClicked',
  'unexportOk',
  'exportClicked',
  'exportOk',
  'folderMenu',
  'folderRowOk',
  'folderApiOk',
  'updateMenu',
  'updatePicked',
  'updateClosed',
  'updateOk',
  'locateOk',
  'locateButtonOk',
  'favMenu',
  'favSaved',
  'favRows',
  'favRemoved',
  'groupSaved',
  'groupFilterOk',
  'groupComboOk',
  'packageSettingsMenu',
  'packageSettingsOk',
  'trashRow',
  'removeMenu',
  'removeOk',
  'removeGuardOk',
  'removeGuardPackage',
  'revealOk',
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
      'C:/Temp/shell-library-menu-smoke.png',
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
  const detail = {
    ok: failed.length === 0,
    failed,
    last: got.last ?? null,
    clipboard: got.copyUrlOk ? 'ui://nk9ejx23xualm' : null,
  }
  if (failed.length) {
    console.error(JSON.stringify({ ...detail, got }, null, 2))
    throw new Error(`Library 右键菜单验收失败：${failed.join(', ')}`)
  }
  console.log(JSON.stringify({ ...detail, checks: checks.length }))
} finally {
  rmSync(project, { recursive: true, force: true })
}
