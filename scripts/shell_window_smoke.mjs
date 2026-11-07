#!/usr/bin/env node
/**
 * P4.26：窗口管理——拖对话框标题栏、拖 Library 面板右缘改宽。
 *
 *   node scripts/shell_window_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const c=document.querySelector('.shell-stage canvas');if(!s||!c)return JSON.stringify({shell:false});const click=(c,x,y)=>{c.dispatchEvent(new PointerEvent('pointerdown',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}))};click(c,15,10);await new Promise(r=>setTimeout(r,900));const pop=document.querySelector('.shell-popup canvas');if(!pop)return JSON.stringify({popup:false});for(let i=0;i<40&&!pop.dataset.rendered;i++)await new Promise(r=>setTimeout(r,100));const item=(pop.__scene||[]).find(x=>x.kind==='text'&&String(x.text||'').trim().startsWith('Project Settings'));if(!item)return JSON.stringify({settingsItem:false});click(pop,item.x+5,item.y+5);await new Promise(r=>setTimeout(r,1600));const dlg=document.querySelector('.shell-settings');if(!dlg)return JSON.stringify({settings:false});const h=dlg.querySelector('.shell-drag');const hr=h.getBoundingClientRect();h.dispatchEvent(new PointerEvent('pointerdown',{clientX:hr.left+50,clientY:hr.top+10,bubbles:true}));window.dispatchEvent(new PointerEvent('pointermove',{clientX:hr.left+90,clientY:hr.top+40,bubbles:true}));window.dispatchEvent(new PointerEvent('pointerup',{clientX:hr.left+90,clientY:hr.top+40,bubbles:true}));await new Promise(r=>setTimeout(r,250));const offset=s.dialogOffsets.settings;const transform=dlg.style.transform;window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(r=>setTimeout(r,250));const lib=document.querySelector('.shell-library');const handle=document.querySelector('.shell-library-resize');if(!lib||!handle)return JSON.stringify({library:false,offset,transform});const before=lib.offsetWidth;const rr=handle.getBoundingClientRect();handle.dispatchEvent(new PointerEvent('pointerdown',{clientX:rr.left+2,clientY:rr.top+100,bubbles:true}));window.dispatchEvent(new PointerEvent('pointermove',{clientX:rr.left+82,clientY:rr.top+100,bubbles:true}));window.dispatchEvent(new PointerEvent('pointerup',{clientX:rr.left+82,clientY:rr.top+100,bubbles:true}));await new Promise(r=>setTimeout(r,300));const after=lib.offsetWidth;return JSON.stringify({offset,transform,before,after,width:s.libraryWidth})})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-window.png', '--wait', '8000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
const ok =
  got.offset?.x === 40 &&
  got.offset?.y === 30 &&
  got.transform === 'translate(40px, 30px)' &&
  got.after >= 350 &&
  got.after > got.before
if (!ok) throw new Error(`窗口管理不对：${JSON.stringify(got)}`)
console.log(JSON.stringify({ ok: true, dialog: got.offset, library: { before: got.before, after: got.after } }))