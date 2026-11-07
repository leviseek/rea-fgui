#!/usr/bin/env node
/**
 * File 菜单剩余项验收（真实命令）：
 *   Open Recent（动态子菜单/清空）、Revert File（清撤销栈）、
 *   Import Package（官方 ImportPackageDialog + .fairypackage 后端）、
 *   Export Package（官方 ExportPackageDialog + ZIP 输出）、
 *   Close Window / Quit（浏览器边界，dry-run 语义）。
 *
 *   node scripts/shell_file_menu_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-file-menu-smoke'
const archive = `${project}/out/Basic.fairypackage`
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`

const expr = `(async()=>{ try {
  const s=window.__reaShell;
  const main=document.querySelector('.shell-stage canvas');
  if(!s||!main)return JSON.stringify({shell:false});
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const until=async(fn,ms=20000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const click=(c,x,y)=>{const r=c.getBoundingClientRect();c.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+x,clientY:r.top+y,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:r.left+x,clientY:r.top+y,bubbles:true}))};
  const waitHit=(x,y,pred)=>until(()=>{const h=window.__reaHitTest?.(x,y);return h&&pred(h)?h:null},20000);
  const typeAt=async(c,x,y,value)=>{click(c,x,y);const inp=await until(()=>[...document.querySelectorAll('.stage-input')].find(e=>e.getBoundingClientRect().width>0),8000);if(!inp)return false;inp.focus();inp.value=value;inp.dispatchEvent(new Event('input',{bubbles:true}));await sleep(250);return true};
  const out={};

  // 1) Open Recent：当前工程应出现在动态子菜单；清空后为空。
  await until(()=>s.recentProjects.length>0,12000);
  out.recentLoaded=s.recentProjects.some(x=>String(x.path).toLowerCase().includes('rea-file-menu-smoke'));
  out.recentReadProjectSettings=s.recentProjects.some(x=>x.name==='OldProbe');
  click(main,15,10);
  await until(()=>document.querySelector('.shell-popup canvas'),8000);
  const recentItem=await until(()=>{
    const c=document.querySelector('.shell-popup canvas');
    const x=(c?.__scene||[]).find(e=>e.kind==='text'&&String(e.text||'').trim()==='Open Recent');
    return x?{c,x}:null;
  },12000);
  out.recentMenuPath=!!recentItem;
  if(recentItem)click(recentItem.c,recentItem.x.x+5,recentItem.x.y+5);
  out.recentPopup=await until(()=>s.recentPopup,6000);
  out.recentItems=(out.recentPopup||[]).map(x=>x.title);
  out.recentHasProject=(out.recentItems||[]).some(t=>t.includes('rea-file-menu-smoke'));
  await s.dispatch('menu.file.clearRecent');
  out.recentCleared=(s.recentProjects||[]).length===0;
  await sleep(500);

  // 2) Revert File：没有文档时明确提示；有文档时重载并清撤销栈。
  out.revertNoDoc=await s.dispatch('menu.file.revertFile');
  s.openDocument('Builder','MainView.xml');
  await until(()=>s.doc && s.doc.component==='MainView.xml',12000);
  out.openDoc=!!s.doc;
  const roots=(s.doc?.elements||[]).filter(e=>e.depth===1).slice(0,2).map(e=>e.id);
  s.selectDocIds(roots);
  await s.docStructGroup();
  out.undoBefore=s.docUndoCount;
  out.revertHasDoc=await s.dispatch('menu.file.revertFile');
  out.undoAfter=s.docUndoCount;
  out.revertStatus=s.status;

  // 3) Import Package：官方 ImportPackageDialog + 服务器路径预览 + 新包导入。
  await s.dispatch('menu.file.importPackage');
  const dlg=await until(()=>document.querySelector('.shell-package-dialog canvas'),10000);
  out.importDialog=!!dlg;
  const srcInput=document.querySelector('.shell-package-source');
  if(srcInput){srcInput.value=${JSON.stringify(archive)};srcInput.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('.shell-package-load')?.dispatchEvent(new MouseEvent('click',{bubbles:true}))}
  out.importPreview=await until(()=>s.importPackage?.preview?.resources?.length>0,20000);
  out.importResourceCount=s.importPackage?.preview?.resources?.length??0;
  out.importNameOk=!!s.setImportTarget('PkgImport');
  out.importHitTest=await waitHit(173,479,h=>h.name==='title'||h.name==='ok');
  const dlg2=document.querySelector('.shell-package-dialog canvas');
  click(dlg2,173,479);
  out.importStatus=await until(()=>String(s.status||'').includes('已导入资源包'),20000);
  out.importError=s.importPackage?.error ?? null;
  out.importBusy=s.importPackage?.busy ?? null;
  out.importTarget=s.importTargetValue?.();
  out.importClosed=await until(()=>!s.importPackage,5000);

  // 3b) Import 到已有包：切到「导入位置」，目标包/路径落到 Builder/existing_smoke/。
  await s.dispatch('menu.file.importPackage');
  await until(()=>document.querySelector('.shell-package-dialog canvas'),10000);
  const srcInput2=document.querySelector('.shell-package-source');
  if(srcInput2){srcInput2.value=${JSON.stringify(archive)};srcInput2.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('.shell-package-load')?.dispatchEvent(new MouseEvent('click',{bubbles:true}))}
  await until(()=>s.importPackage?.preview?.resources?.length>0,20000);
  out.importExistingHit=await waitHit(50,438,h=>h.name==='n49'||String(h.component||'').endsWith('RadioButton.xml'));
  const dlgE=document.querySelector('.shell-package-dialog canvas');
  click(dlgE,50,438);
  out.importExistingMode=await until(()=>s.importPackage?.mode===1,5000);
  s.setImportTarget('Builder','Builder/existing_smoke/');
  await waitHit(173,479,h=>h.name==='title'||h.name==='ok');
  const dlgE2=document.querySelector('.shell-package-dialog canvas');
  click(dlgE2,173,479);
  out.importExistingStatus=await until(()=>String(s.status||'').includes('已导入资源包 → Builder'),20000);
  out.importExistingClosed=await until(()=>!s.importPackage,5000);
  out.existingResources=await (await fetch('/api/resources?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Builder')).json();
  out.existingResourceCount=(out.existingResources.resources||[]).filter(r=>r.path==='/existing_smoke/').length;
  delete out.existingResources;

  // 4) Export Package：官方 ExportPackageDialog + 输出路径 → ZIP。
  await s.dispatch('menu.file.exportPackage');
  const edlg=await until(()=>document.querySelector('.shell-package-dialog canvas'),10000);
  out.exportDialog=!!edlg;
  out.exportLoaded=await until(()=>s.exportPackage?.packages?.length>0,10000);
  const outInput=document.querySelector('.shell-package-path input');
  if(outInput){outInput.value='out/UiExport.fairypackage';outInput.dispatchEvent(new Event('input',{bubbles:true}))}
  out.exportHitTest=await waitHit(173,427,h=>h.name==='title'||h.name==='ok');
  const edlg2=document.querySelector('.shell-package-dialog canvas');
  click(edlg2,173,427);
  out.exportStatus=await until(()=>String(s.status||'').includes('已导出'),20000);
  out.exportClosed=await until(()=>!s.exportPackage,5000);

  // 5) Close Window / Quit：浏览器壳只能请求 window.close，dry-run 返回边界说明。
  const close=await s.windowClose('close',true);
  const quit=await s.windowClose('quit',true);
  out.closeBoundary=!!(close&&close.reason&&close.reason.includes('浏览器'));
  out.quitBoundary=!!(quit&&quit.reason&&quit.reason.includes('浏览器'));
  out.quitKind=quit?.kind;

  return JSON.stringify(out)
} catch(e){ return JSON.stringify({error:String(e&&e.stack||e)}) } })()`

function occursAt(path) {
  return existsSync(path)
}

function api(path, body) {
  return fetch(`${base}${path}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  }).then(async (r) => {
    const d = await r.json()
    if (!r.ok) throw new Error(d.error || r.statusText)
    return d
  })
}

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  // 预置一条工程内最近工程记录，验证 Open Recent 会读取 settings/Recent.json。
  const recentFile = `${project}/settings/Recent.json`
  const recentDir = `${project}/settings`
  if (!existsSync(recentDir)) mkdirSync(recentDir, { recursive: true })
  writeFileSync(recentFile, JSON.stringify([{ name: 'OldProbe', path: 'C:/Temp/rea-old-probe', at: 1 }], null, 2) + '\n')
  // 先让后端导出一份包，供 UI 的 Import Package 预览/导入使用；同时验证导出后端。
  const exported = await api('/api/package/export', { project, package: 'Basic' })
  if (!existsSync(archive)) throw new Error(`导出文件不存在：${archive}`)

  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-file-menu.png', '--wait', '9000', '--eval', expr, '--url', url, '--timeout', '180000'], {
    encoding: 'utf8',
    timeout: 240000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  if (got.error) throw new Error(got.error)

  const recentSettings = existsSync(recentFile) ? JSON.parse(readFileSync(recentFile, 'utf8')) : null
  const importedPkg = `${project}/assets/PkgImport/package.xml`
  const importedText = existsSync(importedPkg) ? readFileSync(importedPkg, 'utf8') : ''
  const importedExisting = occursAt(`${project}/assets/Builder/existing_smoke/Button.xml`)
  const exportedOut = `${project}/out/UiExport.fairypackage`
  const validate = await fetch(`${base}/api/validate?project=${encodeURIComponent(project)}`).then((r) => r.json())
  const ok =
    got.recentLoaded &&
    got.recentMenuPath &&
    got.recentHasProject &&
    got.recentReadProjectSettings &&
    got.recentCleared &&
    Array.isArray(recentSettings) && recentSettings.length === 0 &&
    got.revertNoDoc?.result?.reason === 'no-document' &&
    got.openDoc &&
    got.revertHasDoc?.result?.reverted === true &&
    got.revertHasDoc?.result?.undoCleared === true &&
    got.undoBefore > 0 &&
    got.undoAfter === 0 &&
    got.importDialog &&
    got.importPreview &&
    got.importResourceCount > 100 &&
    got.importNameOk &&
    got.importStatus &&
    got.importClosed &&
    got.importExistingMode &&
    got.importExistingStatus &&
    got.importExistingClosed &&
    importedExisting &&
    got.existingResourceCount > 100 &&
    importedText.includes('<packageDescription') &&
    existsSync(exportedOut) &&
    got.exportDialog &&
    got.exportLoaded &&
    got.exportStatus &&
    got.exportClosed &&
    got.closeBoundary &&
    got.quitBoundary &&
    validate.errors === 0
  if (!ok) {
    throw new Error(
      `File 菜单验收失败：${JSON.stringify({ got, exported, imported: existsSync(importedPkg), importedExisting, exportFile: existsSync(exportedOut), recentSettings, errors: validate.errors })}`,
    )
  }
  console.log(JSON.stringify({ ok: true, ...got, exportBytes: exported.bytes, validateErrors: validate.errors }))
} finally {
  rmSync(project, { recursive: true, force: true })
}
