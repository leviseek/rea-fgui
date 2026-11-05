#!/usr/bin/env node
/**
 * 资源管理验收：Library 重命名 + API 复制/移动/删除。
 *
 *   node scripts/shell_resource_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-resource-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{
  const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');
  if(!s||!lib)return JSON.stringify({shell:false});
  for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(r=>setTimeout(r,100));
  const rows=window.__reaLibraryRows||[];const idx=rows.findIndex(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  const lr=lib.getBoundingClientRect();const x=lr.left+70,y=lr.top+28+22*idx;
  lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
  lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
  await new Promise(r=>setTimeout(r,300));
  [...document.querySelectorAll('.shell-library-actions button')].find(b=>b.textContent==='重命名')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,300));
  const inp=document.querySelector('.shell-resource-action input');if(inp){inp.value='ButtonRenamed.xml';inp.dispatchEvent(new Event('input',{bubbles:true}))}
  await new Promise(r=>setTimeout(r,150));
  document.querySelector('.shell-resource-action-actions button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1800));
  let list=await (await fetch('/api/resources?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic')).json();
  const renamed=list.resources.some(x=>x.name==='ButtonRenamed.xml')&&!list.resources.some(x=>x.name==='Button.xml');
  const res=list.resources.find(x=>x.name==='ButtonRenamed.xml');
  const copy=await (await fetch('/api/resource/copy',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({project:${JSON.stringify(project)},package:'Basic',id:res.id,name:'ButtonCopy.xml'})})).json();
  const moved=await (await fetch('/api/resource/move',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({project:${JSON.stringify(project)},package:'Basic',id:res.id,path:'/Buttons/'})})).json();
  await fetch('/api/resource/delete',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({project:${JSON.stringify(project)},package:'Basic',id:copy.id})});
  list=await (await fetch('/api/resources?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic')).json();
  const movedOk=list.resources.some(x=>x.name==='ButtonRenamed.xml'&&x.path==='/Buttons/');
  const copyGone=!list.resources.some(x=>x.name==='ButtonCopy.xml');
  const v=await (await fetch('/api/validate?project='+encodeURIComponent(${JSON.stringify(project)}))).json();
  return JSON.stringify({renamed,copied:copy.id&&copy.name==='ButtonCopy.xml',moved:moved.path==='/Buttons/',movedOk,copyGone,errors:v.errors,status:s.status})
})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-resource-smoke.png', '--wait', '9000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 240000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const ok = got.renamed && got.copied && got.moved && got.movedOk && got.copyGone && got.errors === 0
  if (!ok) throw new Error(`资源管理不对：${JSON.stringify(got)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}