#!/usr/bin/env node
/**
 * MovieClip 预览验收：Library 双击 .jta → 帧浏览/播放头。
 *
 *   node scripts/shell_movieclip_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');if(!s||!lib)return JSON.stringify({shell:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(r=>setTimeout(r,100));const rows=window.__reaLibraryRows||[];const idx=rows.findIndex(r=>r.resource&&r.resource.package==='Builder'&&r.resource.name==='loading.jta');if(idx<0)return JSON.stringify({row:false});const lr=lib.getBoundingClientRect();const click=()=>{const x=lr.left+70,y=lr.top+28+22*idx;lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};click();await new Promise(r=>setTimeout(r,150));click();await new Promise(r=>setTimeout(r,1200));const before=document.querySelector('.shell-movieclip-meta')?.textContent||'';
const opened=!!document.querySelector('.shell-movieclip');const buttons=[...document.querySelectorAll('.shell-movieclip-controls button')];buttons.find(b=>b.textContent==='▶')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,200));buttons.find(b=>b.textContent==='▶')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,250));const after=document.querySelector('.shell-movieclip-meta')?.textContent||'';document.querySelector('.shell-movieclip .shell-doc-close')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,200));return JSON.stringify({modal:opened,before,after,closed:!document.querySelector('.shell-movieclip')})})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-movieclip-smoke.png', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
const ok =
  got.modal &&
  String(got.before).includes('1 / 6') &&
  String(got.after).includes('3 / 6') &&
  got.closed
if (!ok) throw new Error(`MovieClip 预览不对：${JSON.stringify(got)}`)
console.log(JSON.stringify({ ok: true, ...got }))
