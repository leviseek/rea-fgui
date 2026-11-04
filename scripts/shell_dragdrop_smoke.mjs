#!/usr/bin/env node
/**
 * P4.28：Library 资源拖放到文档画布（Drag/Drop）→ /api/commands struct add。
 * 打开 Basic/Button.xml，把 Basic/Checkbox.xml 拖进画布；断言新元素落盘并重载文档。
 *
 *   node scripts/shell_dragdrop_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-p4-dnd'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');if(!s||!lib)return JSON.stringify({shell:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(r=>setTimeout(r,100));const rows=window.__reaLibraryRows||[];const idxBtn=rows.findIndex(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');const idxChk=rows.findIndex(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Checkbox.xml');if(idxBtn<0||idxChk<0)return JSON.stringify({rows:false,idxBtn,idxChk});const lr=lib.getBoundingClientRect();const clickRow=(idx)=>{const x=lr.left+70,y=lr.top+28+22*idx;lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};clickRow(idxBtn);await new Promise(r=>setTimeout(r,150));clickRow(idxBtn);await new Promise(r=>setTimeout(r,1200));const doc=document.querySelector('.shell-doc-canvas canvas');if(!doc)return JSON.stringify({doc:false,idxBtn,idxChk,last:s.lastCommand});const dr=doc.getBoundingClientRect();const x=lr.left+70,y=lr.top+28+22*idxChk;lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));await new Promise(r=>setTimeout(r,100));window.dispatchEvent(new PointerEvent('pointermove',{clientX:x+12,clientY:y+12,bubbles:true}));window.dispatchEvent(new PointerEvent('pointermove',{clientX:dr.left+40,clientY:dr.top+40,bubbles:true}));await new Promise(r=>setTimeout(r,120));const ghost=!!document.querySelector('.shell-drag-ghost');window.dispatchEvent(new PointerEvent('pointerup',{clientX:dr.left+40,clientY:dr.top+40,bubbles:true}));await new Promise(r=>setTimeout(r,1600));const res=s.lastCommand?.result||{};const c=await (await fetch('/api/component?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic&component=Button.xml')).json();const added=(c.elements||[]).filter(e=>e.kind==='component'&&e.attrs&&e.attrs.fileName==='Button/Checkbox.xml').map(e=>e.name);return JSON.stringify({doc:true,ghost,last:s.lastCommand?.name,applied:res.applied,written:res.written,status:s.status,added})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-dnd.png', '--wait', '9000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const ok =
    got.doc &&
    got.ghost &&
    got.last === 'commands' &&
    got.applied === 1 &&
    got.written === true &&
    String(got.status).includes('Dropped Checkbox.xml') &&
    Array.isArray(got.added) &&
    got.added.length === 1
  if (!ok) throw new Error(`拖放不对：${JSON.stringify(got)}`)
  console.log(JSON.stringify({ ok: true, added: got.added[0], status: got.status }))
} finally {
  rmSync(project, { recursive: true, force: true })
}